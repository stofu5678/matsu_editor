//! Writes the pages of the layout to a PDF with krilla (MIT OR Apache-2.0), embedding only the
//! glyphs used. Linux prints this PDF through the print portal; the tests use it to check the
//! pages without a printer. Ported from the PoC of 2026-10-11 (`poc/gpui-textview/src/print/pdf.rs`).
//!
//! krilla neither shapes the text nor falls back to other fonts: each character is drawn on its
//! own in the print font, so a character that the font lacks prints as the font's empty glyph
//! (ADR-0011, "残っている確認"). So the widths of the characters, which the layout is made from,
//! are read from the same font file ([`measure_of`], `super::sfnt`), and a header or a footer in
//! a font of its own is centered or right-aligned by the width of its text in that font.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point};
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::text::{Font, TextDirection};
use matsu_i18n::tr;
use matsu_print::{CharMeasure, FontKind, HAlign, Paper, PrintSetting, Rgb, TextStyle};

use super::draw::{DrawOp, font_spec, page_ops, points};
use super::sfnt::Sfnt;
use super::{Error, PrintJob};

/// Lays the document out on `paper` and writes the pages to a PDF. Returns the PDF and the
/// number of pages.
pub fn render(job: &PrintJob, paper: Paper) -> Result<(Vec<u8>, usize), Error> {
    let layout = job.layout(paper)?;
    let pages = layout.page_count();
    if pages == 0 {
        // Sakura's STR_ERR_DLGPRNPRVW7.
        return Err(tr!("windows-preview-no-pages").into());
    }
    let setting = layout.setting();
    let mut fonts = Fonts::new(&job.fonts.pdf);
    let settings = PageSettings::from_wh(points(paper.width), points(paper.height))
        .ok_or_else(|| tr!("system-print-bad-paper"))?;
    let mut document = Document::new();
    for page in job.pages(&layout, 0..pages) {
        let mut pdf_page = document.start_page_with(settings.clone());
        let mut surface = pdf_page.surface();
        let mut buf = [0u8; 4];
        let ops = page_ops(&layout, &page);
        // One character at a time, so that each lands on its cell whatever its advance in the
        // font is.
        for op in &ops {
            match op {
                DrawOp::Char {
                    ch,
                    x,
                    baseline,
                    font,
                    style,
                } => {
                    let spec = font_spec(setting, *font);
                    set_text_color(&mut surface, *style);
                    let loaded = fonts.get(spec.face)?;
                    let size = loaded.size(*font, spec.height);
                    let font = loaded.font()?;
                    let text = ch.encode_utf8(&mut buf);
                    // krilla has no bold: the glyph is drawn again a little to the right, which
                    // thickens its vertical strokes (a pen-width of the line numbers' rules).
                    let shifts: &[i32] = if style.is_some_and(|s| s.bold) {
                        &[0, spec.height / 40 + 1]
                    } else {
                        &[0]
                    };
                    for shift in shifts {
                        surface.draw_text(
                            Point::from_xy(points(*x + shift), points(*baseline)),
                            font.clone(),
                            size,
                            text,
                            false,
                            TextDirection::Auto,
                        );
                    }
                }
                DrawOp::Text {
                    text,
                    x,
                    baseline,
                    font,
                    align,
                    style,
                } => {
                    let spec = font_spec(setting, *font);
                    set_text_color(&mut surface, *style);
                    let loaded = fonts.get(spec.face)?;
                    // The width of the whole text in its own font, to center or right-align it
                    // (Windows: `TA_CENTER`, `TA_RIGHT`).
                    let width = loaded
                        .sfnt
                        .as_ref()
                        .map_or(0, |sfnt| sfnt.text_width(text, spec.height));
                    let x = aligned_x(*x, *align, width);
                    surface.draw_text(
                        Point::from_xy(points(x), points(*baseline)),
                        loaded.font()?.clone(),
                        points(spec.height),
                        text,
                        false,
                        TextDirection::Auto,
                    );
                }
                DrawOp::Line { .. } | DrawOp::Underline { .. } => {}
            }
        }
        // The underlines of the colors, in the color of their text.
        for op in &ops {
            if let DrawOp::Underline { from, to, color } = op {
                surface.set_stroke(Some(Stroke {
                    paint: paint_of(*color),
                    width: 0.5,
                    ..Stroke::default()
                }));
                let mut path = PathBuilder::new();
                path.move_to(points(from.0), points(from.1));
                path.line_to(points(to.0), points(to.1));
                if let Some(path) = path.finish() {
                    surface.draw_path(&path);
                }
            }
        }
        // The rules between the line numbers and the text, 0.5 pt wide as on the Mac.
        surface.set_stroke(Some(Stroke {
            width: 0.5,
            ..Stroke::default()
        }));
        for op in &ops {
            if let DrawOp::Line { from, to } = op {
                let mut path = PathBuilder::new();
                path.move_to(points(from.0), points(from.1));
                path.line_to(points(to.0), points(to.1));
                if let Some(path) = path.finish() {
                    surface.draw_path(&path);
                }
            }
        }
        surface.finish();
        pdf_page.finish();
    }
    let pdf = document
        .finish()
        .map_err(|err| Error(tr!("system-print-no-pdf", reason = format!("{err:?}"))))?;
    Ok((pdf, pages))
}

fn paint_of(color: Rgb) -> krilla::paint::Paint {
    rgb::Color::new((color >> 16) as u8, (color >> 8) as u8, color as u8).into()
}

/// The fill color of the text that follows: the color of its style, or black.
fn set_text_color(surface: &mut krilla::surface::Surface<'_>, style: Option<TextStyle>) {
    surface.set_fill(Some(Fill {
        paint: paint_of(style.map_or(0, |s| s.color)),
        ..Fill::default()
    }));
}

/// A font family that is loaded: for krilla to embed, and for measuring.
struct Loaded {
    /// What krilla embeds; `None` when it cannot read the file ([`render`] then reports it, the
    /// measuring does not need it).
    font: Option<Font>,
    /// The same file read for its metrics; `None` when it has none that can be read (the text
    /// is then drawn at the height as the size and aligned from its left edge).
    sfnt: Option<Sfnt>,
}

impl Loaded {
    fn font(&self) -> Result<&Font, Error> {
        self.font
            .as_ref()
            .ok_or_else(|| Error(tr!("system-print-unreadable-font").to_owned()))
    }

    /// The size, in points, in which text of `kind` is drawn when the setting gives `height`
    /// (0.1 mm). The print fonts are made for a cell of that height, as on Windows, so their em is
    /// smaller by the internal leading of the font; the header's and the footer's own fonts are
    /// sized by the em already.
    fn size(&self, kind: FontKind, height: i32) -> f32 {
        match (&self.sfnt, kind) {
            (Some(sfnt), FontKind::Han | FontKind::Zen) => sfnt.em(height) * 72.0 / 254.0,
            _ => points(height),
        }
    }
}

/// The `x` at which text `width` wide starts, when `x` is its left edge, its middle or its right
/// edge (`align`).
fn aligned_x(x: i32, align: HAlign, width: i32) -> i32 {
    match align {
        HAlign::Left => x,
        HAlign::Center => x - width / 2,
        HAlign::Right => x - width,
    }
}

/// The font files of one print job, loaded once each (ADR-0033, ownership 2): the layout
/// ([`measure_of`]), the em of the preview ([`em_height`]) and [`render`] all read from here, so
/// that a face is found (`fc-match`, a process) and read (tens of MB for a CJK collection) once,
/// whoever asks and on whichever thread. A clone is the same store.
///
/// An entry is kept until the job ends (the store is a field of [`PrintJob`], and a clone of the
/// job shares it) and is keyed by the face and by [`FONT_ENV`], so a changed variable is another
/// entry. A font installed or removed meanwhile is not seen by a job that has loaded the face;
/// a face that could not be loaded is not kept, so that it is tried again.
#[derive(Clone, Default)]
pub struct FontStore {
    loaded: Arc<Mutex<LoadedFaces>>,
    /// How many files were loaded, for the tests.
    #[cfg(test)]
    loads: Arc<std::sync::atomic::AtomicUsize>,
}

/// The loaded faces by the value of [`FONT_ENV`] and the family.
type LoadedFaces = HashMap<(Option<String>, String), Arc<Loaded>>;

impl FontStore {
    fn get(&self, family: &str) -> Result<Arc<Loaded>, Error> {
        self.get_with(family, load_font)
    }

    /// The loaded face `family`, made by `load` when it is not there. The lock is held while
    /// loading, so two threads asking for the same face do not both read the file.
    fn get_with(
        &self,
        family: &str,
        load: impl FnOnce(&str) -> Result<Loaded, Error>,
    ) -> Result<Arc<Loaded>, Error> {
        let key = (std::env::var(FONT_ENV).ok(), family.to_owned());
        let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = loaded.get(&key) {
            return Ok(Arc::clone(found));
        }
        let made = Arc::new(load(family)?);
        #[cfg(test)]
        self.loads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        loaded.insert(key, Arc::clone(&made));
        Ok(made)
    }

    fn sfnt(&self, family: &str) -> Option<Sfnt> {
        self.get(family).ok()?.sfnt.clone()
    }
}

/// What [`render`] looks the fonts up in: the store of the job, with the faces it has asked for.
struct Fonts<'a> {
    store: &'a FontStore,
    asked: HashMap<String, Arc<Loaded>>,
}

impl<'a> Fonts<'a> {
    fn new(store: &'a FontStore) -> Self {
        Self {
            store,
            asked: HashMap::new(),
        }
    }

    fn get(&mut self, family: &str) -> Result<Arc<Loaded>, Error> {
        if let Some(loaded) = self.asked.get(family) {
            return Ok(Arc::clone(loaded));
        }
        let loaded = self.store.get(family)?;
        self.asked.insert(family.to_owned(), Arc::clone(&loaded));
        Ok(loaded)
    }
}

fn load_font(family: &str) -> Result<Loaded, Error> {
    let (data, index) = read_font(family)?;
    Ok(Loaded {
        font: Font::new(Arc::clone(&data).into(), index),
        sfnt: Sfnt::new(data, index),
    })
}

/// The bytes of the font file of `family` and the index of the font in it.
#[expect(
    clippy::rc_buffer,
    reason = "krilla takes the font data as an `Arc<Vec<u8>>`, so the file is shared with it and not copied"
)]
fn read_font(family: &str) -> Result<(Arc<Vec<u8>>, u32), Error> {
    let (path, index) = find_font(family)?;
    let data = std::fs::read(&path).map_err(|err| Error(format!("{}: {err}", path.display())))?;
    Ok((Arc::new(data), index))
}

/// The measure of the print fonts of `setting`, read from the font files that [`render`] embeds,
/// or `None` when a font cannot be found or read (the layout is then the grid of cells, and
/// [`render`] reports the font).
pub fn measure_of(store: &FontStore, setting: &PrintSetting) -> Option<CharMeasure> {
    let han = store.sfnt(&setting.print_font_face_han)?;
    let zen = if setting.print_font_face_zen == setting.print_font_face_han {
        han.clone()
    } else {
        store.sfnt(&setting.print_font_face_zen)?
    };
    Some(super::sfnt::measure_of(setting, han, zen))
}

/// The em, in 0.1 mm, in which the print font `face` is drawn for a cell `height` high; `height`
/// itself when the font cannot be read.
pub fn em_height(store: &FontStore, face: &str, height: i32) -> f32 {
    store
        .sfnt(face)
        .map_or(height as f32, |sfnt| sfnt.em(height))
}

/// The environment variable that names a font file (`<path>` or `<path>:<index>`) to use for
/// every family, for a machine where the print font is not installed.
pub const FONT_ENV: &str = "MATSU_PRINT_FONT";

/// The file of a font family and the index of the font in it.
fn find_font(family: &str) -> Result<(PathBuf, u32), Error> {
    if let Ok(spec) = std::env::var(FONT_ENV) {
        return Ok(match spec.rsplit_once(':') {
            Some((path, index)) if let Ok(index) = index.parse() => (path.into(), index),
            _ => (spec.into(), 0),
        });
    }
    system_font(family).ok_or_else(|| {
        Error(tr!(
            "system-print-no-font",
            font = family,
            variable = FONT_ENV,
        ))
    })
}

/// fontconfig finds the font, and the face of a collection such as Noto Serif CJK that has the
/// Japanese glyphs. For a family that is not installed, it gives the font it would use instead.
#[cfg(not(windows))]
fn system_font(family: &str) -> Option<(PathBuf, u32)> {
    let out = std::process::Command::new("fc-match")
        .args(["-f", "%{file}\n%{index}", family])
        .output()
        .ok()?;
    let out = String::from_utf8_lossy(&out.stdout);
    let mut lines = out.lines();
    let file = lines.next().filter(|file| !file.is_empty())?;
    Some((file.into(), lines.next()?.parse().unwrap_or(0)))
}

/// The Japanese fonts that come with Windows, by the names that GDI also takes.
#[cfg(windows)]
fn system_font(family: &str) -> Option<(PathBuf, u32)> {
    let file = match family {
        "MS Mincho" | "ＭＳ 明朝" => "msmincho.ttc",
        "MS Gothic" | "ＭＳ ゴシック" => "msgothic.ttc",
        "BIZ UDMincho" | "BIZ UD明朝" => "BIZ-UDMinchoM.ttc",
        "BIZ UDGothic" | "BIZ UDゴシック" => "BIZ-UDGothicR.ttc",
        _ => return None,
    };
    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into());
    let path = PathBuf::from(windir).join("Fonts").join(file);
    path.exists().then_some((path, 0))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use matsu_print::{HeaderContext, TypeOptions};

    use super::*;
    use crate::print::default_setting;

    fn job(lines: Vec<String>) -> PrintJob {
        PrintJob {
            source: Arc::new(lines),
            setting: default_setting(),
            options: TypeOptions::default(),
            header: HeaderContext::default(),
            title: "test".into(),
            styler: None,
            fonts: crate::print::PrintFonts::default(),
        }
    }

    /// A face is loaded once for a store: the layouts (each measures, here through a clone, as a
    /// worker does) and the em of the preview all read from it. This goes through the store and
    /// the functions of this module directly, not through `PrintJob`, which measures with GDI on
    /// Windows and Core Text on macOS, so that it runs the same on every OS.
    #[test]
    fn a_face_is_loaded_once_for_a_store() {
        let mut setting = default_setting();
        setting.print_font_face_han = "Test Face".into();
        setting.print_font_face_zen = "Test Face".into();
        setting.print_font_height = 24;
        let store = FontStore::default();
        let seeded = store.get_with("Test Face", |_| {
            Ok(Loaded {
                font: None,
                sfnt: Some(crate::print::sfnt::tests::test_font(false)),
            })
        });
        assert!(seeded.is_ok());
        let worker = store.clone();
        let first = measure_of(&store, &setting).unwrap();
        let second = measure_of(&worker, &setting).unwrap();
        assert_eq!(em_height(&store, "Test Face", 24), 20.0);
        // Measured by the font, not the grid: `i` is narrower than `W`.
        for measure in [&first, &second] {
            assert!(
                measure.width('i', FontKind::Han).raw() < measure.width('W', FontKind::Han).raw()
            );
        }
        let loads = store.loads.load(std::sync::atomic::Ordering::Relaxed);
        assert_eq!(loads, 1, "one load, for the seeded face");
    }

    /// A header or a footer in a font of its own is placed by the width of its text in the font:
    /// from its left edge, centered on `x`, or ending at `x`.
    #[test]
    fn a_header_in_its_own_font_is_centered_and_right_aligned_by_its_width() {
        let font = crate::print::sfnt::tests::test_font(false);
        // "Wi" at an em of 20 (0.1 mm): 950 + 250 units of 1000 to the em.
        let width = font.text_width("Wi", 20);
        assert_eq!(width, 24);
        assert_eq!(aligned_x(1000, HAlign::Left, width), 1000);
        assert_eq!(aligned_x(1000, HAlign::Center, width), 988);
        assert_eq!(aligned_x(1000, HAlign::Right, width), 976);
    }

    #[test]
    fn an_empty_document_has_nothing_to_print() {
        // Sakura's STR_ERR_DLGPRNPRVW7. Needs no font.
        let err = render(&job(Vec::new()), Paper::A4).unwrap_err();
        assert_eq!(err.0, "印刷するページがありません。");
    }

    /// The font needs a machine that has it; without one the test says so and passes (CI images
    /// have no Japanese font on some of the OSes).
    #[test]
    fn the_pages_are_written() {
        let lines: Vec<String> = (0..90).map(|i| format!("line {i} 日本語")).collect();
        let mut lines = lines;
        lines.push(String::new());
        let job = job(lines);
        let (pdf, pages) = match render(&job, Paper::A4) {
            Ok(done) => done,
            Err(err) => {
                eprintln!("skipped: {err}");
                return;
            }
        };
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pages > 1, "90 lines do not fit a page");
        let layout = job.layout(Paper::A4).unwrap();
        assert_eq!(pages, layout.page_count());
        assert!(pdf.ends_with(b"%%EOF\n") || pdf.ends_with(b"%%EOF"));
    }

    struct Red;

    impl matsu_print::LineStyler for Red {
        fn plain(&self) -> TextStyle {
            TextStyle {
                color: 0,
                bold: false,
                underline: false,
            }
        }

        fn style_line(&self, _: usize, text: &str, _: bool, out: &mut Vec<matsu_print::StyleRun>) {
            out.clear();
            out.push(matsu_print::StyleRun {
                range: 0..text.len(),
                style: TextStyle {
                    color: 0xff0000,
                    bold: false,
                    underline: true,
                },
            });
        }
    }

    /// A color print writes a PDF that differs from the black one (the color and the underline are
    /// in the page's drawing commands).
    #[test]
    fn a_color_print_writes_the_colors() {
        let lines = vec!["red text".to_string(), String::new()];
        let mut black = job(lines);
        black.setting.color_print = true;
        let mut colored = black.clone();
        colored.styler = Some(Arc::new(Red));
        // Without a styler a color print is black.
        let Ok((plain, _)) = render(&black, Paper::A4) else {
            eprintln!("skipped: no print font");
            return;
        };
        let (pdf, _) = render(&colored, Paper::A4).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert_ne!(pdf, plain);
    }
}
