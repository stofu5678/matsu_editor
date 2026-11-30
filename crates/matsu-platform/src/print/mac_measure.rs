//! Measuring the print fonts with Core Text (ADR-0034, stage 6, part 2): the macOS counterpart of
//! `gdi_measure`, so that the layout wraps and the drawer places the characters by the widths of
//! the print fonts as Sakura does.
//!
//! The size is the one Windows draws: the height of the setting is the height of a cell (Core
//! Text's ascent plus descent), as Sakura's positive `lfHeight`, and the em is `height / cell`
//! of it ([`em_height`]). The advance of a character is the one Core Text draws: read from the
//! glyph when the font has one, and, for a character that the font lacks, that of the line
//! shaped with [`super::mac::shape_with`] (the call that draws), so that it is the advance of the
//! fallback font that will really be drawn. Widths come back in 0.1 mm because the fonts are made
//! with the size in 0.1 mm.
//!
//! The layout measures on worker threads ([`super::papers::PaperLayouts::lay_out_ahead`]), so the
//! `CTFont`s of a [`Face`] are used from several threads. Apple documents font objects as
//! immutable and thread-safe; this was written without a Mac at hand, so what backs it here is
//! that the measure only reads from them (the lines it shapes are its own, which nothing else
//! holds) and that the test `the_measure_works_on_another_thread` runs on the macOS job of CI.
//!
//! A job has one [`FaceStore`] (a field of [`super::PrintJob`]): the layouts, the em of the
//! preview and the drawer ([`super::mac`]) all take their [`Face`] from it, so a face is made
//! (the probe font for the em, the attributes, the font for drawing) once for a setting. The
//! layout asks for the width of each character used once (`matsu_layout::WidthTable` keeps the
//! results), so one character costs one measuring; a character that the font has is read from
//! its glyph, and only one that it lacks is shaped, to get the fallback font's advance.

// The Core Text calls are `unsafe` (see `mac.rs`).
#![expect(
    unsafe_code,
    reason = "calls Core Text through FFI, which needs unsafe"
)]

use std::collections::HashMap;
use std::ptr::{self, NonNull};
use std::sync::{Arc, Mutex, PoisonError};

use matsu_print::{CharMeasure, FontFacts, FontKind, PrintSetting, half_width_of_letters};
use objc2_core_foundation::{CFDictionary, CFIndex, CFRetained, CFString, CFType, CGFloat, CGSize};
use objc2_core_graphics::CGGlyph;
use objc2_core_text::{CTFont, CTFontOrientation, CTFontSymbolicTraits};

use super::mac::{attributes, shape_with};

/// The 52 letters Sakura measures for the half-width of a font.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// The size at which the cell of a font is read, big enough that Core Text's numbers are exact.
const PROBE: CGFloat = 1000.0;

/// A print font made for a cell `height` high: the em, the font at that size in 0.1 mm for
/// measuring and the font at the same size in points for drawing.
pub struct Face {
    /// The em in 0.1 mm.
    em: f32,
    /// The font at a size of `em` (0.1 mm), so that its advances are 0.1 mm.
    measuring: CFRetained<CTFont>,
    /// The attributes of text in `measuring`, made once.
    attributes: CFRetained<CFDictionary<CFString, CFType>>,
    drawing: CFRetained<CTFont>,
}

// SAFETY: a `CTFont` and a `CFDictionary` of Core Text's attributes are immutable, and Apple
// documents Core Text's font objects as usable from several threads without locking. A `Face`
// only gives `&CTFont` to shaping and to reading metrics, which do not change it.
unsafe impl Send for Face {}
// SAFETY: as for `Send`.
unsafe impl Sync for Face {}

impl Face {
    fn new(name: &str, height: i32) -> Self {
        let name = CFString::from_str(name);
        // The em, in 0.1 mm, that makes the cell of the font `height` high: `height / cell`
        // with the cell of Core Text (ascent plus descent) per em, where Windows has `tmHeight`;
        // `height` itself when the font has none.
        // SAFETY: no transform; Core Text finds the font by name, or a fallback.
        let probe = unsafe { CTFont::with_name(&name, PROBE, ptr::null()) };
        // SAFETY: `probe` is a CTFont.
        let ascent = unsafe { probe.ascent() };
        // SAFETY: the same.
        let descent = unsafe { probe.descent() };
        let cell = (ascent + descent) / PROBE;
        let em = if cell > 0.0 {
            (CGFloat::from(height) / cell) as f32
        } else {
            height as f32
        };
        // SAFETY: no transform; Core Text finds the font by name, or a fallback.
        let measuring = unsafe { CTFont::with_name(&name, CGFloat::from(em), ptr::null()) };
        // SAFETY: the same, at the em in points.
        let drawing =
            unsafe { CTFont::with_name(&name, CGFloat::from(em) * 72.0 / 254.0, ptr::null()) };
        Self {
            em,
            attributes: attributes(&measuring),
            measuring,
            drawing,
        }
    }

    /// The font to draw with: the same face at the same em, in points.
    pub(super) fn drawn(&self) -> CFRetained<CTFont> {
        self.drawing.clone()
    }

    /// The advance of `text` in 0.1 mm as the line Core Text shapes for drawing it, with the
    /// fallback fonts that it picks.
    fn shaped_advance(&self, text: &str) -> CGFloat {
        shape_with(text, &self.attributes).map_or(0.0, |line| line_width(&line))
    }

    /// The advance of `c` in 0.1 mm: read from the glyph when the font has one (no allocation),
    /// and shaped (the fallback font's advance, which is what will be drawn) when it has not.
    fn advance(&self, c: char) -> CGFloat {
        let mut units = [0u16; 2];
        let units = c.encode_utf16(&mut units);
        // A character outside the BMP is a surrogate pair, whose glyph the shaping finds.
        if let [unit] = *units {
            let mut glyph: CGGlyph = 0;
            // SAFETY: one UTF-16 unit and one glyph, as the count says.
            let found = unsafe {
                self.measuring.glyphs_for_characters(
                    NonNull::from(&unit),
                    NonNull::from(&mut glyph),
                    1,
                )
            };
            if found {
                let mut size = CGSize {
                    width: 0.0,
                    height: 0.0,
                };
                // SAFETY: one glyph, and room for one advance.
                return unsafe {
                    self.measuring.advances_for_glyphs(
                        CTFontOrientation::Horizontal,
                        NonNull::from(&mut glyph),
                        &mut size,
                        1 as CFIndex,
                    )
                };
            }
        }
        let mut buf = [0u8; 4];
        self.shaped_advance(c.encode_utf8(&mut buf))
    }

    fn is_monospaced(&self) -> bool {
        // SAFETY: `self.measuring` is a CTFont.
        unsafe { self.measuring.symbolic_traits() }.contains(CTFontSymbolicTraits::TraitMonoSpace)
    }
}

/// The typographic width of a line, in the units of its font's size.
pub(super) fn line_width(line: &objc2_core_text::CTLine) -> CGFloat {
    // SAFETY: the three out-parameters may be null.
    unsafe { line.typographic_bounds(ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) }
}

/// The faces of one print job, made once each (ADR-0033, ownership 2). A clone is the same
/// store. An entry is keyed by the font name and holds the face of the latest height asked for (the
/// setting changes the height, and the faces of the heights it passed through are of no use, so
/// they are not kept); whoever still holds an older face keeps it alive until it lets go. A
/// font installed meanwhile is not seen by a job that has made the face.
#[derive(Clone, Default)]
pub struct FaceStore(Arc<Mutex<Faces>>);

/// The latest face of each font name, with the height it was made for.
type Faces = HashMap<String, (i32, Arc<Face>)>;

impl FaceStore {
    pub(super) fn face(&self, name: &str, height: i32) -> Arc<Face> {
        let mut faces = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match faces.get(name) {
            Some((made_for, face)) if *made_for == height => Arc::clone(face),
            _ => {
                let face = Arc::new(Face::new(name, height));
                faces.insert(name.to_owned(), (height, Arc::clone(&face)));
                face
            }
        }
    }
}

/// The measure of the print fonts of `setting`: one face for each of the two print fonts (one
/// when they are the same family).
pub fn measure_of(store: &FaceStore, setting: &PrintSetting) -> Option<CharMeasure> {
    let height = setting.print_font_height;
    let han = store.face(&setting.print_font_face_han, height);
    let zen = (setting.print_font_face_zen != setting.print_font_face_han)
        .then(|| store.face(&setting.print_font_face_zen, height));
    let letters = |face: &Face| half_width_of_letters(face.shaped_advance(LETTERS).round() as u32);
    let facts = FontFacts {
        half_width: zen
            .as_ref()
            .map_or(letters(&han), |zen| letters(&han).max(letters(zen))),
        fixed_pitch: han.is_monospaced(),
    };
    Some(CharMeasure::sakura(facts, move |c, kind| {
        let face = match (&zen, kind) {
            (Some(zen), FontKind::Zen) => zen,
            _ => &han,
        };
        face.advance(c).round().max(0.0) as u32
    }))
}

/// The em, in 0.1 mm, of the print font `name` made for a cell `height` high.
pub fn em_height(store: &FaceStore, name: &str, height: i32) -> f32 {
    store.face(name, height).em
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(face: &str) -> PrintSetting {
        PrintSetting {
            print_font_face_han: face.into(),
            print_font_face_zen: face.into(),
            print_font_height: 24,
            ..PrintSetting::default()
        }
    }

    /// Helvetica is on every Mac and proportional: `i` is narrower than `W`.
    #[test]
    fn helvetica_has_a_narrow_i_and_a_wide_w() {
        let measure = measure_of(&FaceStore::default(), &setting("Helvetica")).unwrap();
        let (i, w) = (
            measure.width('i', FontKind::Han).raw(),
            measure.width('W', FontKind::Han).raw(),
        );
        assert!(i >= 1 && i < w, "i {i}, W {w}");
        // 0.1 mm: a cell of 24 is about 2.4 mm, so a letter is a few millimetres, not hundreds.
        assert!(w < 40, "W {w}");
    }

    /// The layout measures on a worker (`lay_out_ahead`): the same widths from another thread.
    #[test]
    fn the_measure_works_on_another_thread() {
        let measure = measure_of(&FaceStore::default(), &setting("Helvetica")).unwrap();
        let chars = ['i', 'W', 'a', ' ', 'あ'];
        let here: Vec<u32> = chars
            .iter()
            .map(|&c| measure.width(c, matsu_print::font_kind_of(c)).raw())
            .collect();
        let there = std::thread::spawn(move || {
            chars
                .iter()
                .map(|&c| measure.width(c, matsu_print::font_kind_of(c)).raw())
                .collect::<Vec<u32>>()
        })
        .join()
        .unwrap();
        assert_eq!(here, there);
    }

    /// A character the font lacks is measured in the fallback font that draws it, not as 0.
    #[test]
    fn a_missing_character_has_the_width_of_its_fallback() {
        let measure = measure_of(&FaceStore::default(), &setting("Helvetica")).unwrap();
        assert!(measure.width('あ', FontKind::Zen).raw() >= 2);
        assert!(measure.width('\0', FontKind::Han).raw() >= 1);
    }

    #[test]
    fn the_em_is_the_height_over_the_cell() {
        let em = em_height(&FaceStore::default(), "Helvetica", 240);
        assert!(em > 150.0 && em < 300.0, "em {em}");
    }

    #[test]
    fn the_store_keeps_the_latest_height_of_a_name_only() {
        let store = FaceStore::default();
        let a = store.face("Helvetica", 24);
        // The same height is the same face.
        assert!(Arc::ptr_eq(&a, &store.face("Helvetica", 24)));
        let b = store.face("Helvetica", 30);
        assert!(!Arc::ptr_eq(&a, &b));
        // One entry for the name, whatever heights the setting passed through.
        assert_eq!(store.0.lock().unwrap().len(), 1);
        let _ = store.face("Courier", 24);
        assert_eq!(store.0.lock().unwrap().len(), 2);
    }
}
