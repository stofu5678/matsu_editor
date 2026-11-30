//! Measuring the print fonts with Core Text (ADR-0034, stage 6, part 2): the macOS counterpart of
//! `gdi_measure`, so that the layout wraps and the drawer places the characters by the widths of
//! the print fonts as Sakura does.
//!
//! The size is the one Windows draws: the height of the setting is the height of a cell (Core
//! Text's ascent plus descent), as Sakura's positive `lfHeight`, and the em is `height / cell`
//! of it ([`em_height`]). The advance of a character is that of the line Core Text shapes for it
//! with [`super::mac::shape`], the very call that draws it, so a character that the font lacks
//! gets the advance of the fallback font that will really be drawn. Widths come back in 0.1 mm
//! because the fonts are made with the size in 0.1 mm.
//!
//! The layout measures on worker threads ([`super::papers::PaperLayouts::lay_out_ahead`]), so the
//! `CTFont`s held by the measure are used from several threads. Apple documents font objects as
//! immutable and thread-safe; this was written without a Mac at hand, so what backs it here is
//! that the measure only reads from them (it shapes lines of its own, which nothing else holds)
//! and that the test `the_measure_works_on_another_thread` runs on the macOS job of CI.

// The Core Text calls are `unsafe` (see `mac.rs`).
#![expect(
    unsafe_code,
    reason = "calls Core Text through FFI, which needs unsafe"
)]

use std::ptr;

use matsu_print::{CharMeasure, FontFacts, FontKind, PrintSetting, half_width_of_letters};
use objc2_core_foundation::{CFRetained, CFString, CGFloat};
use objc2_core_text::{CTFont, CTFontSymbolicTraits, CTLine};

use super::mac::shape;

/// The 52 letters Sakura measures for the half-width of a font.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// The size at which the cell of a font is read, big enough that Core Text's numbers are exact.
const PROBE: CGFloat = 1000.0;

/// A print font made for a cell `height` high: its size is the em, in 0.1 mm.
struct Face(CFRetained<CTFont>);

// SAFETY: a `CTFont` is immutable, and Apple documents Core Text's font objects as usable from
// several threads without locking. The value only gives `&CTFont` to the shaping and the reading
// of metrics, which do not change it.
unsafe impl Send for Face {}
// SAFETY: as for `Send`.
unsafe impl Sync for Face {}

impl Face {
    fn new(name: &str, height: i32) -> Self {
        let size = em_height(name, height);
        // SAFETY: no transform; Core Text finds the font by name, or a fallback.
        Self(unsafe {
            CTFont::with_name(&CFString::from_str(name), CGFloat::from(size), ptr::null())
        })
    }

    /// The advance of `text` in 0.1 mm, as the line Core Text shapes for drawing it: with the
    /// fallback fonts that it picks.
    fn advance(&self, text: &str) -> CGFloat {
        shape(text, &self.0).map_or(0.0, |line| line_width(&line))
    }

    fn is_monospaced(&self) -> bool {
        // SAFETY: `self.0` is a CTFont.
        unsafe { self.0.symbolic_traits() }.contains(CTFontSymbolicTraits::TraitMonoSpace)
    }
}

/// The typographic width of a line, in the units of its font's size.
pub(super) fn line_width(line: &CTLine) -> CGFloat {
    // SAFETY: the three out-parameters may be null.
    unsafe { line.typographic_bounds(ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) }
}

/// The measure of the print fonts of `setting`: one `CTFont` for each of the two print fonts (one
/// when they are the same family).
pub fn measure_of(setting: &PrintSetting) -> Option<CharMeasure> {
    let height = setting.print_font_height;
    let han = Face::new(&setting.print_font_face_han, height);
    let zen = (setting.print_font_face_zen != setting.print_font_face_han)
        .then(|| Face::new(&setting.print_font_face_zen, height));
    let letters = |face: &Face| half_width_of_letters(face.advance(LETTERS).round() as u32);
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
        let mut buf = [0u8; 4];
        face.advance(c.encode_utf8(&mut buf)).round().max(0.0) as u32
    }))
}

/// The em, in 0.1 mm, of the print font `name` made for a cell `height` high:
/// `height / (ascent + descent)` of the font per em. The cell is Core Text's ascent plus descent,
/// where Windows has `tmHeight`; `height` itself when the font has none.
pub fn em_height(name: &str, height: i32) -> f32 {
    // SAFETY: no transform; Core Text finds the font by name, or a fallback.
    let probe = unsafe { CTFont::with_name(&CFString::from_str(name), PROBE, ptr::null()) };
    // SAFETY: `probe` is a CTFont.
    let ascent = unsafe { probe.ascent() };
    // SAFETY: the same.
    let descent = unsafe { probe.descent() };
    let cell = (ascent + descent) / PROBE;
    if cell > 0.0 {
        (CGFloat::from(height) / cell) as f32
    } else {
        height as f32
    }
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
        let measure = measure_of(&setting("Helvetica")).unwrap();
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
        let measure = measure_of(&setting("Helvetica")).unwrap();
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
        let measure = measure_of(&setting("Helvetica")).unwrap();
        assert!(measure.width('あ', FontKind::Zen).raw() >= 2);
        assert!(measure.width('\0', FontKind::Han).raw() >= 1);
    }

    #[test]
    fn the_em_is_the_height_over_the_cell() {
        let em = em_height("Helvetica", 240);
        assert!(em > 150.0 && em < 300.0, "em {em}");
    }
}
