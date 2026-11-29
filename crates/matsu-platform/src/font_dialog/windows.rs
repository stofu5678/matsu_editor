//! `ChooseFontW` with the flags of Sakura's `MySelectFont` (`sakura_core/util/shell.cpp`):
//! `CF_SCREENFONTS | CF_INITTOLOGFONTSTRUCT | CF_EFFECTS`, and `CF_FIXEDPITCHONLY` when only
//! fixed-pitch fonts are wanted. MATSU Editor adds `CF_NOVERTFONTS` and `CF_SCALABLEONLY` (see
//! [`run`]). (Sakura also sets `CF_ENABLEHOOK` for its dark mode; MATSU Editor has
//! no such hook.) The `LOGFONT` and `iPointSize` the dialog returns are the result, as they are.
//!
//! Not run by CI, which has no desktop; the user checks it. Like the file dialogs, it runs on a
//! thread of its own, so that the UI thread keeps running while it is open.

// The Win32 API is `unsafe` (ADR-0013).
#![expect(
    unsafe_code,
    reason = "calls the Windows API through FFI, which needs unsafe"
)]

use futures_channel::oneshot;
use matsu_config::settings::{FontSetting, LogFont};
use windows_sys::Win32::Graphics::Gdi::LOGFONTW;
use windows_sys::Win32::UI::Controls::Dialogs::{
    CF_EFFECTS, CF_FIXEDPITCHONLY, CF_INITTOLOGFONTSTRUCT, CF_NOVERTFONTS, CF_SCALABLEONLY,
    CF_SCREENFONTS, CHOOSEFONTW, ChooseFontW,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};

use super::{Error, Owner, Request, face_name_from_units, face_name_units};

pub(super) async fn show(owner: Owner, request: Request) -> Result<Option<FontSetting>, Error> {
    let (done, answer) = oneshot::channel();
    std::thread::Builder::new()
        .name("font dialog".to_owned())
        .spawn(move || {
            done.send(run(owner, &request)).ok();
        })
        .map_err(|e| Error::Failed(e.to_string()))?;
    answer
        .await
        .map_err(|_| Error::Failed("the dialog thread ended".to_owned()))?
}

fn to_logfont(font: &LogFont) -> LOGFONTW {
    LOGFONTW {
        lfHeight: font.height,
        lfWidth: font.width,
        lfEscapement: font.escapement,
        lfOrientation: font.orientation,
        lfWeight: font.weight,
        lfItalic: font.italic,
        lfUnderline: font.underline,
        lfStrikeOut: font.strike_out,
        lfCharSet: font.char_set,
        lfOutPrecision: font.out_precision,
        lfClipPrecision: font.clip_precision,
        lfQuality: font.quality,
        lfPitchAndFamily: font.pitch_and_family,
        lfFaceName: face_name_units(&font.face_name),
    }
}

fn from_logfont(font: &LOGFONTW) -> LogFont {
    LogFont {
        height: font.lfHeight,
        width: font.lfWidth,
        escapement: font.lfEscapement,
        orientation: font.lfOrientation,
        weight: font.lfWeight,
        italic: font.lfItalic,
        underline: font.lfUnderline,
        strike_out: font.lfStrikeOut,
        char_set: font.lfCharSet,
        out_precision: font.lfOutPrecision,
        clip_precision: font.lfClipPrecision,
        quality: font.lfQuality,
        pitch_and_family: font.lfPitchAndFamily,
        face_name: face_name_from_units(&font.lfFaceName),
    }
}

/// The resolution that `ChooseFontW` turns the height into points with: the DPI of the monitor the
/// dialog opens on, which is the one of its owner window (the window the dialog is centered on). With
/// several monitors of different scales this is the monitor's DPI, not the system DPI.
fn dialog_dpi(owner: Owner) -> i32 {
    // SAFETY: both calls only read; a window handle that is not valid gives 0.
    let dpi = unsafe {
        match owner.hwnd() {
            0 => 0,
            hwnd => GetDpiForWindow(hwnd as _),
        }
    };
    if dpi > 0 {
        dpi as i32
    } else {
        // No owner (or a dead one): the dialog opens on the monitor of the cursor or the primary one;
        // the system DPI is the best guess left.
        // SAFETY: only reads.
        let system = unsafe { GetDpiForSystem() };
        if system > 0 { system as i32 } else { 96 }
    }
}

fn run(owner: Owner, request: &Request) -> Result<Option<FontSetting>, Error> {
    let mut log_font = to_logfont(&request.initial.log_font);
    // `CF_INITTOLOGFONTSTRUCT` starts at the height, which the dialog reads at the DPI of its monitor.
    log_font.lfHeight = super::starting_height(&request.initial, dialog_dpi(owner));
    // Sakura's flags (`MySelectFont`, `sakura_core/util/shell.cpp`) plus two that MATSU Editor needs
    // because it draws with GPUI (DirectWrite) and not with GDI:
    // - `CF_NOVERTFONTS`: no `@Name` faces. In GDI they draw the full-width glyphs on their side,
    //   but DirectWrite has no such families and MATSU Editor draws text horizontally only.
    // - `CF_SCALABLEONLY`: no raster fonts (Terminal, Fixedsys, System, ...), which DirectWrite
    //   cannot draw. Vector fonts (Modern, Roman, Script) stay listed, as do TrueType and OpenType.
    let mut flags =
        CF_SCREENFONTS | CF_INITTOLOGFONTSTRUCT | CF_EFFECTS | CF_NOVERTFONTS | CF_SCALABLEONLY;
    if request.fixed_pitch_only {
        flags |= CF_FIXEDPITCHONLY;
    }
    // SAFETY: `CHOOSEFONTW` is plain data for which all zeros is the empty request (no hook, no
    // template, no device context).
    let mut choose: CHOOSEFONTW = unsafe { std::mem::zeroed() };
    choose.lStructSize = std::mem::size_of::<CHOOSEFONTW>() as u32;
    choose.hwndOwner = owner.hwnd() as _;
    choose.lpLogFont = &mut log_font;
    choose.Flags = flags;
    // SAFETY: `choose` and the `LOGFONTW` it points to outlive the call, which is modal.
    let chosen = unsafe { ChooseFontW(&mut choose) };
    if chosen == 0 {
        // Cancelled, or failed; Sakura treats both as "not chosen".
        return Ok(None);
    }
    Ok(Some(FontSetting {
        log_font: from_logfont(&log_font),
        point_size: choose.iPointSize,
    }))
}
