//! Measuring the print fonts with GDI, as Sakura does (ADR-0034, stage 6).
//!
//! Sakura measures every character with `GetTextExtentPoint32W` on a memory DC made compatible
//! with the screen (`CCharWidthCache::Init`: `CreateCompatibleDC`; the preview and the printing
//! use the same widths, `CPrintPreview::OnChangePrintSetting`). That DC is in `MM_TEXT`, so a
//! font of height 24 is 24 pixels high and its advances come back in pixels: Sakura reads those
//! as 0.1 mm, the unit of the print setting, whatever the resolution of the screen or the
//! printer is. This does the same, so that the widths do not depend on the printer (the
//! preview has none), and are the same in the preview and on paper.
//!
//! The font is made as Sakura makes it, with a positive height: the height of a cell (ascent
//! plus descent, `CPrintPreview::SetPreviewFontHan`). The printer (`Fonts` in `windows.rs`) and
//! the preview ([`em_height`]) draw the same size.

// The GDI calls are `unsafe` (see `windows.rs`).
#![expect(
    unsafe_code,
    reason = "calls the Windows GDI through FFI, which needs unsafe"
)]

use std::sync::Mutex;

use matsu_print::{CharMeasure, FontFacts, FontKind, PrintSetting, half_width_of_letters};
use windows_sys::Win32::Foundation::SIZE;
use windows_sys::Win32::Graphics::Gdi::{
    CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateFontW, DEFAULT_CHARSET, DEFAULT_QUALITY,
    DeleteDC, DeleteObject, FF_DONTCARE, FW_NORMAL, GetDC, GetTextExtentPoint32W, GetTextMetricsW,
    HDC, HFONT, OUT_DEFAULT_PRECIS, ReleaseDC, SelectObject, TEXTMETRICW, TMPF_FIXED_PITCH,
};

/// The 52 letters Sakura measures for the half-width of a font.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// The measure of the print fonts of `setting`, or `None` when GDI cannot make the DC or a
/// font (the layout is then the grid of cells).
pub fn measure_of(setting: &PrintSetting) -> Option<CharMeasure> {
    let gdi = Gdi::new(
        &setting.print_font_face_han,
        &setting.print_font_face_zen,
        setting.print_font_height,
    )?;
    let facts = gdi.facts();
    let gdi = Mutex::new(gdi);
    Some(CharMeasure::sakura(facts, move |c, kind| {
        gdi.lock()
            .map_or(0, |gdi| gdi.advance(c, kind == FontKind::Zen))
    }))
}

/// The em, in 0.1 mm, of the print font `face` made for a cell `height` high:
/// `height * (tmHeight - tmInternalLeading) / tmHeight`. `height` itself when GDI cannot say.
/// It asks GDI each time (a DC and a font are made and deleted), so the owner of a preview calls
/// it once for a setting and keeps the number; a font installed meanwhile is seen at the next
/// setting.
pub fn em_height(face: &str, height: i32) -> f32 {
    cell_metrics(face, height)
        .filter(|&(cell, _)| cell > 0)
        .map_or(height as f32, |(cell, leading)| {
            height as f32 * (cell - leading).max(1) as f32 / cell as f32
        })
}

/// `tmHeight` and `tmInternalLeading` of `face` made with the cell `height`.
fn cell_metrics(face: &str, height: i32) -> Option<(i32, i32)> {
    let dc = Dc(memory_dc()?);
    let font = Font(font(face, height)?);
    let metrics = text_metrics(dc.0, font.0)?;
    Some((metrics.tmHeight, metrics.tmInternalLeading))
}

/// A memory DC compatible with the screen, the way Sakura makes the DC it measures on
/// (`CCharWidthCache::Init`: `CreateCompatibleDC(hdcOrg)`, where `hdcOrg` is the DC of a window,
/// `GetDC(m_pParentWnd->GetHwnd())` in `CPrintPreview::OnChangePrintSetting`, 671 and 687).
///
/// The DC is made from the screen's DC and not from `NULL`: the documentation of
/// `CreateCompatibleDC` says that with `NULL` the DC belongs to the calling thread and is no
/// longer valid when that thread is destroyed, and the preview lays out on a worker thread.
/// The screen DC is released at once, on the thread that got it.
fn memory_dc() -> Option<HDC> {
    // SAFETY: a null window is the screen; the result is checked.
    let screen = unsafe { GetDC(std::ptr::null_mut()) };
    if screen.is_null() {
        return None;
    }
    // SAFETY: `screen` is the live DC just got.
    let dc = unsafe { CreateCompatibleDC(screen) };
    // SAFETY: `screen` was got from `GetDC(NULL)` on this thread and is released once.
    unsafe { ReleaseDC(std::ptr::null_mut(), screen) };
    (!dc.is_null()).then_some(dc)
}

/// A DC that is deleted when dropped.
struct Dc(HDC);

impl Drop for Dc {
    fn drop(&mut self) {
        // SAFETY: the DC was made by `memory_dc` and nothing else deletes it.
        unsafe { DeleteDC(self.0) };
    }
}

/// A font that is deleted when dropped.
struct Font(HFONT);

impl Drop for Font {
    fn drop(&mut self) {
        // SAFETY: the font was made by `font` and nothing else deletes it; it is not selected
        // into a DC any more (`with_font` selects the old object back).
        unsafe { DeleteObject(self.0) };
    }
}

/// Selects `font` into `dc`, runs `f`, and selects what was there back.
fn with_font<T>(dc: HDC, font: HFONT, f: impl FnOnce() -> T) -> T {
    // SAFETY: `dc` and `font` are live handles of the caller.
    let old = unsafe { SelectObject(dc, font) };
    let out = f();
    // SAFETY: `old` is the object `dc` had selected.
    unsafe { SelectObject(dc, old) };
    out
}

/// The advance of `units` (UTF-16) in `font`, in pixels; 0 when GDI fails.
fn text_extent(dc: HDC, font: HFONT, units: &[u16]) -> u32 {
    let mut size = SIZE { cx: 0, cy: 0 };
    let ok = with_font(dc, font, || {
        // SAFETY: `units` is a slice of the length given and `size` is a place for the result.
        unsafe { GetTextExtentPoint32W(dc, units.as_ptr(), units.len() as i32, &mut size) }
    });
    if ok == 0 { 0 } else { size.cx.max(0) as u32 }
}

/// The metrics of `font`, or `None` when GDI cannot say.
fn text_metrics(dc: HDC, font: HFONT) -> Option<TEXTMETRICW> {
    // SAFETY: `TEXTMETRICW` is plain numbers, for which all zero is a value.
    let mut metrics = unsafe { std::mem::zeroed::<TEXTMETRICW>() };
    let known = with_font(dc, font, || {
        // SAFETY: `metrics` is a place for the result.
        unsafe { GetTextMetricsW(dc, &mut metrics) }
    });
    (known != 0).then_some(metrics)
}

/// A memory DC with the half-width and the full-width print font in it.
struct Gdi {
    dc: Dc,
    han: Font,
    /// `None` when both print fonts are the same (Sakura then has one font, `m_bMultiFont`).
    zen: Option<Font>,
}

// SAFETY: the DC is made from the screen's DC (`memory_dc`) and not from `NULL`. The documentation
// of `CreateCompatibleDC` says that a DC made with `NULL` is owned by the calling thread and is
// invalid when that thread is destroyed, and that is the only thread-bound case; a DC made from
// a real DC may be used by the other threads of the process, which the test
// `the_measure_works_after_its_thread_ended` also checks on a worker that has ended. Fonts are
// process-wide GDI objects. Nothing else holds the handles: they are used only through `&self`
// under the `Mutex` that `measure_of` puts the value in, so one thread at a time selects a font
// into the DC, and they are deleted when the value is dropped.
unsafe impl Send for Gdi {}

impl Gdi {
    /// `height` is the height of the cell in 0.1 mm, taken as pixels (see the module).
    fn new(face_han: &str, face_zen: &str, height: i32) -> Option<Self> {
        let dc = Dc(memory_dc()?);
        let han = Font(font(face_han, height)?);
        let zen = if face_zen == face_han {
            None
        } else {
            Some(Font(font(face_zen, height)?))
        };
        Some(Self { dc, han, zen })
    }

    fn font_of(&self, full_width: bool) -> HFONT {
        match &self.zen {
            Some(zen) if full_width => zen.0,
            _ => self.han.0,
        }
    }

    /// The advance of `c` in the font, in pixels; 0 when GDI fails.
    fn advance(&self, c: char, full_width: bool) -> u32 {
        let mut buf = [0u16; 2];
        let units = c.encode_utf16(&mut buf);
        text_extent(self.dc.0, self.font_of(full_width), units)
    }

    /// `m_han_size.cx` (the larger of the two fonts') and whether the half-width font has a
    /// fixed pitch (`TMPF_FIXED_PITCH` is set for a font that is *not* fixed).
    fn facts(&self) -> FontFacts {
        let letters: Vec<u16> = LETTERS.encode_utf16().collect();
        let mut half = half_width_of_letters(text_extent(self.dc.0, self.han.0, &letters));
        if let Some(zen) = &self.zen {
            half = half.max(half_width_of_letters(text_extent(
                self.dc.0, zen.0, &letters,
            )));
        }
        let metrics = text_metrics(self.dc.0, self.han.0);
        FontFacts {
            half_width: half,
            fixed_pitch: metrics.is_some_and(|m| m.tmPitchAndFamily & TMPF_FIXED_PITCH == 0),
        }
    }

    /// The face GDI really gave for the half-width font (it substitutes when there is none).
    #[cfg(test)]
    fn face(&self) -> String {
        use windows_sys::Win32::Graphics::Gdi::GetTextFaceW;
        let mut name = [0u16; 64];
        let len = with_font(self.dc.0, self.han.0, || {
            // SAFETY: `name` holds the number of units given.
            unsafe { GetTextFaceW(self.dc.0, name.len() as i32, name.as_mut_ptr()) }
        });
        let len = (len.max(1) as usize - 1).min(name.len());
        String::from_utf16_lossy(&name[..len])
    }
}

/// A font of `face` of `height` pixels, as `lfHeight`: positive for the height of a cell,
/// negative for the em.
fn font(face: &str, height: i32) -> Option<HFONT> {
    let face: Vec<u16> = face.encode_utf16().chain(Some(0)).collect();
    // SAFETY: `face` ends with a 0 and lives until the call returns; the other arguments are
    // numbers. A null result is checked below.
    let font = unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            FW_NORMAL as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            DEFAULT_QUALITY as u32,
            FF_DONTCARE as u32,
            face.as_ptr(),
        )
    };
    (!font.is_null()).then_some(font)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Arial is a proportional font: `i` is narrower than `W` in it. Skipped where Windows has
    /// no Arial (GDI then gives another face).
    #[test]
    fn arial_has_a_narrow_i_and_a_wide_w() {
        let gdi = Gdi::new("Arial", "Arial", 24).expect("a memory DC and a font");
        if !gdi.face().eq_ignore_ascii_case("Arial") {
            eprintln!("skipped: no Arial here (GDI gave {})", gdi.face());
            return;
        }
        let (i, w, m) = (
            gdi.advance('i', false),
            gdi.advance('W', false),
            gdi.advance('m', false),
        );
        assert!(i > 0 && i < w && i < m, "i {i}, W {w}, m {m}");
        // The measure the layout gets: 0.1 mm units, the same numbers.
        let measure = measure_of(&PrintSetting {
            print_font_face_han: "Arial".into(),
            print_font_face_zen: "Arial".into(),
            print_font_height: 24,
            ..PrintSetting::default()
        })
        .unwrap();
        assert!(measure.width('i', FontKind::Han) < measure.width('W', FontKind::Han));
    }

    /// A DC made on a worker thread (the preview lays out on one) is used after the thread has
    /// ended: the widths are those the creating thread got. Needs Arial for the `i` < `W` check.
    #[test]
    fn the_measure_works_after_its_thread_ended() {
        let setting = PrintSetting {
            print_font_face_han: "Arial".into(),
            print_font_face_zen: "Arial".into(),
            print_font_height: 24,
            ..PrintSetting::default()
        };
        let chars = ['i', 'W', 'm', 'a', '1', ' ', 'あ'];
        let (measure, on_worker) = std::thread::spawn(move || {
            let measure = measure_of(&setting).unwrap();
            let widths: Vec<u32> = chars
                .iter()
                .map(|&c| measure.width(c, matsu_print::font_kind_of(c)).raw())
                .collect();
            (measure, widths)
        })
        .join()
        .unwrap();
        // The worker is gone; this thread measures with its DC.
        let here: Vec<u32> = chars
            .iter()
            .map(|&c| measure.width(c, matsu_print::font_kind_of(c)).raw())
            .collect();
        assert_eq!(here, on_worker);
        assert!(here.iter().all(|&w| w >= 1));
        let gdi = Gdi::new("Arial", "Arial", 24).unwrap();
        if gdi.face().eq_ignore_ascii_case("Arial") {
            assert!(here[0] < here[1], "i {} < W {}", here[0], here[1]);
        }
    }

    /// The default print fonts have no internal leading: a cell as high as the em, so their size
    /// does not change with the cell height. Skipped where the font is missing.
    #[test]
    fn the_default_fonts_keep_their_size() {
        for face in ["ＭＳ 明朝", "ＭＳ ゴシック"] {
            let gdi = Gdi::new(face, face, 24).unwrap();
            if gdi.face() != face {
                eprintln!("skipped: no {face} here (GDI gave {})", gdi.face());
                continue;
            }
            let em = em_height(face, 240);
            assert!(
                (em - 240.0).abs() < 1.0,
                "{face}: em {em} for a cell of 240"
            );
        }
    }

    #[test]
    fn a_missing_character_still_has_a_width() {
        let measure = measure_of(&PrintSetting::default()).unwrap();
        assert!(measure.width('a', FontKind::Han).raw() >= 1);
        assert!(measure.width('\0', FontKind::Han).raw() >= 1);
    }
}
