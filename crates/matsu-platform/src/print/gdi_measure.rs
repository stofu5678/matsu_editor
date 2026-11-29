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
    let dc = memory_dc()?;
    let font = font(face, height);
    let metrics = font.and_then(|font| {
        let mut metrics = unsafe { std::mem::zeroed::<TEXTMETRICW>() };
        let known = unsafe {
            let old = SelectObject(dc, font);
            let known = GetTextMetricsW(dc, &mut metrics);
            SelectObject(dc, old);
            known
        };
        (known != 0).then_some((metrics.tmHeight, metrics.tmInternalLeading))
    });
    unsafe {
        if let Some(font) = font {
            DeleteObject(font);
        }
        DeleteDC(dc);
    }
    metrics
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
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        if screen.is_null() {
            return None;
        }
        let dc = CreateCompatibleDC(screen);
        ReleaseDC(std::ptr::null_mut(), screen);
        (!dc.is_null()).then_some(dc)
    }
}

/// A memory DC with the half-width and the full-width print font in it.
struct Gdi {
    dc: HDC,
    han: HFONT,
    /// `None` when both print fonts are the same (Sakura then has one font, `m_bMultiFont`).
    zen: Option<HFONT>,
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
        let dc = memory_dc()?;
        // Dropped (and cleaned up) on every early return from here on.
        let mut gdi = Self {
            dc,
            han: std::ptr::null_mut(),
            zen: None,
        };
        gdi.han = font(face_han, height)?;
        if face_zen != face_han {
            gdi.zen = Some(font(face_zen, height)?);
        }
        Some(gdi)
    }

    fn font_of(&self, full_width: bool) -> HFONT {
        match self.zen {
            Some(zen) if full_width => zen,
            _ => self.han,
        }
    }

    /// The advance of `c` in the font, in pixels; 0 when GDI fails.
    fn advance(&self, c: char, full_width: bool) -> u32 {
        let mut buf = [0u16; 2];
        let units = c.encode_utf16(&mut buf);
        self.extent(self.font_of(full_width), units)
    }

    fn extent(&self, font: HFONT, units: &[u16]) -> u32 {
        let mut size = SIZE { cx: 0, cy: 0 };
        let ok = unsafe {
            let old = SelectObject(self.dc, font);
            let ok = GetTextExtentPoint32W(self.dc, units.as_ptr(), units.len() as i32, &mut size);
            SelectObject(self.dc, old);
            ok
        };
        if ok == 0 { 0 } else { size.cx.max(0) as u32 }
    }

    /// `m_han_size.cx` (the larger of the two fonts') and whether the half-width font has a
    /// fixed pitch (`TMPF_FIXED_PITCH` is set for a font that is *not* fixed).
    fn facts(&self) -> FontFacts {
        let letters: Vec<u16> = LETTERS.encode_utf16().collect();
        let mut half = half_width_of_letters(self.extent(self.han, &letters));
        if let Some(zen) = self.zen {
            half = half.max(half_width_of_letters(self.extent(zen, &letters)));
        }
        let mut metrics = unsafe { std::mem::zeroed::<TEXTMETRICW>() };
        let known = unsafe {
            let old = SelectObject(self.dc, self.han);
            let known = GetTextMetricsW(self.dc, &mut metrics);
            SelectObject(self.dc, old);
            known
        };
        FontFacts {
            half_width: half,
            fixed_pitch: known != 0 && metrics.tmPitchAndFamily & TMPF_FIXED_PITCH == 0,
        }
    }

    /// The face GDI really gave for the half-width font (it substitutes when there is none).
    #[cfg(test)]
    fn face(&self) -> String {
        use windows_sys::Win32::Graphics::Gdi::GetTextFaceW;
        let mut name = [0u16; 64];
        let len = unsafe {
            let old = SelectObject(self.dc, self.han);
            let len = GetTextFaceW(self.dc, name.len() as i32, name.as_mut_ptr());
            SelectObject(self.dc, old);
            len
        };
        let len = (len.max(1) as usize - 1).min(name.len());
        String::from_utf16_lossy(&name[..len])
    }
}

impl Drop for Gdi {
    fn drop(&mut self) {
        unsafe {
            for font in [Some(self.han), self.zen].into_iter().flatten() {
                if !font.is_null() {
                    DeleteObject(font);
                }
            }
            DeleteDC(self.dc);
        }
    }
}

/// A font of `face` of `height` pixels, as `lfHeight`: positive for the height of a cell,
/// negative for the em.
fn font(face: &str, height: i32) -> Option<HFONT> {
    let face: Vec<u16> = face.encode_utf16().chain(Some(0)).collect();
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
