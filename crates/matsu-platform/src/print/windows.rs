//! Printing on Windows (ADR-0011): the print dialog and GDI, as Sakura does
//! (sakura_core/print/CPrint.cpp and CPrintPreview.cpp). The pages of the shared layout are laid
//! out again for the paper of the printer that the user picks. Ported from the PoC of 2026-10-11
//! (`poc/gpui-textview/src/print/windows.rs`).

// The Win32 calls are `unsafe`. This module and `mac` are the only places of the program that
// need it (ADR-0013).
#![expect(
    unsafe_code,
    reason = "calls the Windows API through FFI, which needs unsafe"
)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use matsu_i18n::tr;
use matsu_print::{FontKind, HAlign, Layout, Page, Paper, PrintSetting, Printer};
use raw_window_handle::RawWindowHandle;
use windows_sys::Win32::Foundation::{GlobalFree, HWND};
use windows_sys::Win32::Graphics::Gdi::{
    CLIP_DEFAULT_PRECIS, CreateDCW, CreateFontW, CreatePen, DEFAULT_CHARSET, DEFAULT_QUALITY,
    DEVMODEW, DM_ORIENTATION, DM_OUT_BUFFER, DM_PAPERSIZE, DeleteDC, DeleteObject, ExtTextOutW,
    FF_DONTCARE, FW_BOLD, FW_NORMAL, GetDeviceCaps, HDC, HFONT, LOGPIXELSX, LOGPIXELSY, LineTo,
    MoveToEx, OUT_DEFAULT_PRECIS, PHYSICALHEIGHT, PHYSICALOFFSETX, PHYSICALOFFSETY, PHYSICALWIDTH,
    PS_SOLID, SelectObject, SetBkMode, SetTextAlign, SetTextColor, TA_BASELINE, TA_CENTER, TA_LEFT,
    TA_RIGHT, TRANSPARENT,
};
use windows_sys::Win32::Graphics::Printing::{
    ClosePrinter, DocumentPropertiesW, GetDefaultPrinterW, OpenPrinterW, PRINTER_HANDLE,
};
use windows_sys::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows_sys::Win32::System::Memory::{
    GMEM_MOVEABLE, GMEM_ZEROINIT, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows_sys::Win32::UI::Controls::Dialogs::{
    CommDlgExtendedError, PD_HIDEPRINTTOFILE, PD_NONETWORKBUTTON, PD_NOPAGENUMS, PD_NOSELECTION,
    PD_PRINTSETUP, PD_RETURNDC, PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGW, PrintDlgW,
};

use super::devmode::{self, PrinterChoice};
use super::devnames;
use super::draw::{cell_spans, font_spec};
use super::{Error, Outcome, PrintJob};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// The Win32 window to own the print dialog. A number rather than an `HWND`, so that it can go
/// to the thread that shows the dialog. 0 (no owner) for a handle that is not a Win32 window.
pub fn owner(handle: RawWindowHandle) -> isize {
    match handle {
        RawWindowHandle::Win32(handle) => handle.hwnd.get(),
        _ => 0,
    }
}

/// A movable global block with `block`, for `PRINTDLG::hDevNames`. The dialog takes it over (it
/// frees and may reallocate it); null when the memory is not there.
fn global_devnames(block: &[u16]) -> *mut core::ffi::c_void {
    let bytes = std::mem::size_of_val(block);
    // SAFETY: a plain allocation; checked for null below.
    let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes) };
    if handle.is_null() {
        return handle;
    }
    // SAFETY: `handle` is a moveable block that is not null; it stays locked until the unlock below.
    let ptr = unsafe { GlobalLock(handle) }.cast::<u16>();
    if ptr.is_null() {
        // SAFETY: `handle` is the block made above, which is not locked and is ours to free.
        unsafe { GlobalFree(handle) };
        return std::ptr::null_mut();
    }
    // SAFETY: `ptr` is the locked block of `bytes` bytes, which is `block.len()` units of 16 bits;
    // `block` is another allocation, so the two do not overlap.
    unsafe { std::ptr::copy_nonoverlapping(block.as_ptr(), ptr, block.len()) };
    // SAFETY: `handle` was locked above.
    unsafe { GlobalUnlock(handle) };
    handle
}

/// The printer in a `DEVNAMES` the dialog returned, if it names one.
fn printer_of(hdevnames: *mut core::ffi::c_void) -> Option<Printer> {
    if hdevnames.is_null() {
        return None;
    }
    // SAFETY: `hdevnames` is the handle of the global block that the dialog returned, not null.
    let size = unsafe { GlobalSize(hdevnames) } / 2;
    // SAFETY: the same block; it stays locked until the unlock below.
    let ptr = unsafe { GlobalLock(hdevnames) }.cast::<u16>();
    if ptr.is_null() {
        return None;
    }
    // SAFETY: the locked block is `size` units of 16 bits (its size in bytes, halved) and nothing
    // writes to it while `parse` reads it.
    let printer = devnames::parse(unsafe { std::slice::from_raw_parts(ptr, size) });
    // SAFETY: `hdevnames` was locked above.
    unsafe { GlobalUnlock(hdevnames) };
    printer
}

/// The flags of the print dialog. No page range; the printer driver makes the copies. Print to
/// File is hidden: Sakura shows it and then ignores it, printing to the printer.
const PRINT_FLAGS: u32 = PD_RETURNDC
    | PD_NOSELECTION
    | PD_NOPAGENUMS
    | PD_HIDEPRINTTOFILE
    | PD_USEDEVMODECOPIESANDCOLLATE;

/// The flags of the print setup dialog of the printer button of the preview bar
/// (`CPrintPreview::DispatchEvent_PPB`: `PD_PRINTSETUP | PD_NONETWORKBUTTON`).
const SETUP_FLAGS: u32 = PD_PRINTSETUP | PD_NONETWORKBUTTON;

/// Shows the print dialog owned by `owner` and prints. The dialog starts on the printer the
/// setting remembers (`Printer`; the default printer when it has none or the printer is gone),
/// on the paper and in the direction the setting has (`CPrint::PrintDlg`). Returns the printer the
/// user printed on, for the caller to remember in the setting as Sakura does (`CPrint::PrintDlg`
/// copies the `DEVNAMES` into the setting), or `None` when the user cancels. It blocks until the
/// dialog closes, so call it off the UI thread, as GPUI does for its own dialogs.
pub fn print(owner: isize, job: &PrintJob) -> Result<Outcome, Error> {
    let Some(pd) = ask(owner, &job.setting, PRINT_FLAGS)? else {
        return Ok(Outcome::Cancelled);
    };
    let printer = printer_of(pd.hDevNames);
    let result = print_dc(pd.hDC, job, None);
    // SAFETY: `pd.hDC` is the device context that the dialog made for the print (`PD_RETURNDC`);
    // it is deleted once, here.
    unsafe { DeleteDC(pd.hDC) };
    free_handles(&pd);
    result.map(|_| Outcome::Printed(printer)).map_err(Error)
}

/// The print setup dialog of the printer button of the preview bar
/// (`CPrintPreview::DispatchEvent_PPB`): shows it owned by `owner`, on the printer, the paper and
/// the direction of `setting`, and gives back what the user chose, for the caller to write into
/// the print setting; `None` when the user cancels. It blocks until the dialog closes, so call it
/// off the UI thread.
pub fn select_printer(
    owner: isize,
    setting: &PrintSetting,
) -> Result<Option<PrinterChoice>, Error> {
    let Some(pd) = ask(owner, setting, SETUP_FLAGS)? else {
        return Ok(None);
    };
    let printer = printer_of(pd.hDevNames);
    let (paper_size, orientation) = match paper_of(pd.hDevMode) {
        Some((fields, size, orientation)) => {
            devmode::after_dialog(setting, fields, size, orientation)
        }
        None => (setting.print_paper_size, setting.print_paper_orientation),
    };
    free_handles(&pd);
    Ok(Some(PrinterChoice {
        printer,
        paper_size,
        orientation,
    }))
}

/// Shows a dialog with `flags` and, when the user presses OK, gives the structure with its
/// handles, which the caller frees (`free_handles`); `None` when the user cancels.
fn ask(owner: isize, setting: &PrintSetting, flags: u32) -> Result<Option<PRINTDLGW>, Error> {
    let remembered = setting.printer.as_ref();
    let (mut pd, mut ok) = show_dialog(owner, setting, remembered, flags);
    if ok == 0 {
        // SAFETY: takes no argument; reads the error of the dialog that just failed.
        let err = unsafe { CommDlgExtendedError() };
        // A printer that was removed or renamed can make `PrintDlg` fail instead of falling back
        // to the default printer: ask again without a printer, so the user can still choose one.
        if devnames::retry_without_printer(err, remembered.is_some()) {
            free_handles(&pd);
            (pd, ok) = show_dialog(owner, setting, None, flags);
        } else {
            return finish_failed(&pd, err).map(|()| None);
        }
    }
    if ok == 0 {
        // SAFETY: takes no argument; reads the error of the dialog that just failed.
        let err = unsafe { CommDlgExtendedError() };
        return finish_failed(&pd, err).map(|()| None);
    }
    Ok(Some(pd))
}

/// What a failed (or cancelled, error 0) dialog is, after its handles are freed.
fn finish_failed(pd: &PRINTDLGW, err: u32) -> Result<(), Error> {
    free_handles(pd);
    match err {
        0 => Ok(()),
        err => Err(Error(tr!(
            "system-print-dialog-error",
            code = format!("{err:#x}")
        ))),
    }
}

/// The dialog allocates the handles; the app owns them after it returns.
fn free_handles(pd: &PRINTDLGW) {
    if !pd.hDevMode.is_null() {
        // SAFETY: the dialog allocated the block and gave it to the app, which frees it once.
        unsafe { GlobalFree(pd.hDevMode) };
    }
    if !pd.hDevNames.is_null() {
        // SAFETY: the dialog allocated the block and gave it to the app, which frees it once.
        unsafe { GlobalFree(pd.hDevNames) };
    }
}

/// Shows a dialog with `flags`, starting on `printer` when there is one, with the paper and the
/// direction of `setting`. Returns the structure and `PrintDlgW`'s result.
fn show_dialog(
    owner: isize,
    setting: &PrintSetting,
    printer: Option<&Printer>,
    flags: u32,
) -> (PRINTDLGW, i32) {
    // SAFETY: `PRINTDLGW` is a C structure of integers and pointers, for which all zeros is the
    // value that the API asks the caller to start from.
    let mut pd: PRINTDLGW = unsafe { std::mem::zeroed() };
    pd.lStructSize = std::mem::size_of::<PRINTDLGW>() as u32;
    pd.hwndOwner = owner as HWND;
    pd.Flags = flags;
    pd.nCopies = 1;
    // Sakura gives the dialog the DEVNAMES of the printer it remembers (`m_hDevNames`) and its
    // DEVMODE, with the paper and the direction of the print setting (`m_hDevMode`).
    if let Some(block) = printer.and_then(devnames::build) {
        pd.hDevNames = global_devnames(&block);
    }
    pd.hDevMode = global_devmode(setting, printer);
    // SAFETY: `pd` is filled as the API asks (its size, the owner, the flags, and blocks from
    // `GlobalAlloc` or null) and lives until the call returns.
    let ok = unsafe { PrintDlgW(&mut pd) };
    (pd, ok)
}

/// The name of the printer a dialog starts on, as a NUL-terminated string: `printer`, or the
/// default printer of the user. `None` when there is none.
fn start_printer_name(printer: Option<&Printer>) -> Option<Vec<u16>> {
    if let Some(printer) = printer {
        return Some(wide(&printer.device));
    }
    let mut len = 0u32;
    // SAFETY: a null buffer asks for the length, which goes into `len`.
    unsafe { GetDefaultPrinterW(std::ptr::null_mut(), &mut len) };
    if len == 0 {
        return None;
    }
    let mut name = vec![0u16; len as usize];
    // SAFETY: `name` has `len` units of 16 bits, which is the size that the call asked for.
    (unsafe { GetDefaultPrinterW(name.as_mut_ptr(), &mut len) } != 0).then_some(name)
}

/// A movable global block with the `DEVMODE` of the printer, in which the paper and its direction
/// are those of `setting` (`CPrint::PrintDlg` puts `dmOrientation` and `dmPaperSize` of the print
/// setting into it before the dialog opens, so the dialog starts on what the preview shows). A
/// value is only set when the driver says it has it (`dmFields`): Sakura notes that a bit the
/// driver does not support makes some drivers unstable (`CPrint.cpp` 155-159). Null when the
/// driver's `DEVMODE` is not there; the dialog then starts on its own defaults.
fn global_devmode(setting: &PrintSetting, printer: Option<&Printer>) -> *mut core::ffi::c_void {
    let Some(name) = start_printer_name(printer) else {
        return std::ptr::null_mut();
    };
    let mut handle = PRINTER_HANDLE::default();
    // SAFETY: `name` ends with a 0; `handle` is a place for the printer handle; no defaults.
    if unsafe { OpenPrinterW(name.as_ptr(), &mut handle, std::ptr::null()) } == 0 {
        return std::ptr::null_mut();
    }
    // SAFETY: `handle` is the printer opened above and `name` is its NUL-terminated name.
    let block = unsafe { devmode_block(handle, &name, setting) };
    // SAFETY: `handle` was opened above and is closed once.
    unsafe { ClosePrinter(handle) };
    block
}

/// The part of [`global_devmode`] that needs the printer open.
#[expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "one sequence on one locked block (size, allocate, lock, fill, edit, unlock); a block for each call would repeat the same SAFETY text"
)]
unsafe fn devmode_block(
    printer: PRINTER_HANDLE,
    name: &[u16],
    setting: &PrintSetting,
) -> *mut core::ffi::c_void {
    // SAFETY: as the caller promises: `printer` is open and `name` is its NUL-terminated name.
    // The block is allocated, locked, written and unlocked here, and it is freed on every path
    // that does not return it.
    unsafe {
        let size = DocumentPropertiesW(
            std::ptr::null_mut(),
            printer,
            name.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null(),
            0,
        );
        if size <= 0 {
            return std::ptr::null_mut();
        }
        let block = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, size as usize);
        if block.is_null() {
            return block;
        }
        let ptr = GlobalLock(block).cast::<DEVMODEW>();
        if ptr.is_null() {
            GlobalFree(block);
            return std::ptr::null_mut();
        }
        // `IDOK` is 1; a failure is 0 or less.
        let got = DocumentPropertiesW(
            std::ptr::null_mut(),
            printer,
            name.as_ptr(),
            ptr,
            std::ptr::null(),
            DM_OUT_BUFFER,
        );
        if got != 1 {
            GlobalUnlock(block);
            GlobalFree(block);
            return std::ptr::null_mut();
        }
        let devmode = &mut *ptr;
        if devmode.dmFields & DM_ORIENTATION != 0 {
            devmode.Anonymous1.Anonymous1.dmOrientation =
                devmode::orientation_value(setting.print_paper_orientation);
        }
        if devmode.dmFields & DM_PAPERSIZE != 0 {
            devmode.Anonymous1.Anonymous1.dmPaperSize = setting.print_paper_size;
            // The driver's own length and width would override the size.
            devmode.dmFields = devmode::fields_for_standard_paper(devmode.dmFields);
            devmode.Anonymous1.Anonymous1.dmPaperLength = 0;
            devmode.Anonymous1.Anonymous1.dmPaperWidth = 0;
        }
        GlobalUnlock(block);
        block
    }
}

/// `dmFields`, `dmPaperSize` and `dmOrientation` of the `DEVMODE` a dialog returned, or `None`
/// when there is none or it is too short to have them.
fn paper_of(hdevmode: *mut core::ffi::c_void) -> Option<(u32, i16, i16)> {
    if hdevmode.is_null() {
        return None;
    }
    let needed = std::mem::offset_of!(DEVMODEW, Anonymous1) + 2 * std::mem::size_of::<i16>();
    // SAFETY: `hdevmode` is the handle of the global block that the dialog returned, not null.
    if unsafe { GlobalSize(hdevmode) } < needed {
        return None;
    }
    // SAFETY: the same block; it stays locked until the unlock below.
    let ptr = unsafe { GlobalLock(hdevmode) }.cast::<DEVMODEW>();
    if ptr.is_null() {
        return None;
    }
    // SAFETY: the locked block is at least as long as the fields read here (checked above), and
    // nothing writes to it meanwhile.
    let devmode = unsafe { &*ptr };
    // SAFETY: the union has the fields of the paper for a printer; the dialog wrote them.
    let paper = unsafe { devmode.Anonymous1.Anonymous1 };
    let fields = devmode.dmFields;
    // SAFETY: `hdevmode` was locked above.
    unsafe { GlobalUnlock(hdevmode) };
    Some((fields, paper.dmPaperSize, paper.dmOrientation))
}

/// Prints without a dialog to `printer`, writing the job to `output` (the PDF file for
/// "Microsoft Print to PDF"). Returns the number of pages. For `--print-test` and the self-check.
pub fn print_to_file(printer: &str, output: &Path, job: &PrintJob) -> Result<usize, Error> {
    let device = wide(printer);
    // SAFETY: `device` ends with a 0; the driver and the port are null (the name says which
    // printer) and so is the initialization data.
    let hdc = unsafe {
        CreateDCW(
            std::ptr::null(),
            device.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if hdc.is_null() {
        return Err(Error(tr!("system-print-no-printer", printer = printer)));
    }
    let result = print_dc(hdc, job, Some(output));
    // SAFETY: `hdc` is the device context made above and is deleted once.
    unsafe { DeleteDC(hdc) };
    result.map_err(Error)
}

/// 0.1 mm in device pixels, rounded.
fn pixels(v: i32, dpi: i32) -> i32 {
    (v * dpi + 127) / 254
}

/// The printer's paper and how to turn 0.1 mm on it into device pixels.
struct Device {
    dpi_x: i32,
    dpi_y: i32,
    /// The printable area's origin, in device pixels from the paper's corner. GDI draws from it.
    offset_x: i32,
    offset_y: i32,
    paper: Paper,
}

impl Device {
    fn of(hdc: HDC) -> Result<Self, String> {
        // SAFETY: `hdc` is a device context of a printer, which the caller keeps open.
        let caps = |i| unsafe { GetDeviceCaps(hdc, i as i32) };
        let (dpi_x, dpi_y) = (caps(LOGPIXELSX), caps(LOGPIXELSY));
        if dpi_x <= 0 || dpi_y <= 0 {
            return Err(tr!("system-print-no-resolution").into());
        }
        Ok(Self {
            dpi_x,
            dpi_y,
            offset_x: caps(PHYSICALOFFSETX),
            offset_y: caps(PHYSICALOFFSETY),
            // Rounded, so that A4 is 2100 x 2970 as in the preview: 2099 would take a cell off
            // each line.
            paper: Paper {
                width: (caps(PHYSICALWIDTH) * 254 + dpi_x / 2) / dpi_x,
                height: (caps(PHYSICALHEIGHT) * 254 + dpi_y / 2) / dpi_y,
            },
        })
    }

    /// 0.1 mm across the paper to device pixels. Each position is rounded on its own, so that
    /// the cells of a long line do not drift.
    fn x(&self, v: i32) -> i32 {
        pixels(v, self.dpi_x) - self.offset_x
    }

    fn y(&self, v: i32) -> i32 {
        pixels(v, self.dpi_y) - self.offset_y
    }
}

/// The fonts of a setting, as Sakura makes them (CPrintPreview::CreateFonts): the print fonts
/// for half-width and full-width characters and, when the setting has them, the header's and the
/// footer's. The height of a print font is the height of the cell of the GDI font (ascent plus
/// descent), as in Sakura (`lfHeight` positive), and that is the height the layout measured the
/// characters at (`gdi_measure`); the header's and the footer's own fonts are sized in points.
/// The preview draws the same size (`PrintJob::drawn_em_height`).
///
/// Color printing also needs the bold and underlined variants of the print fonts
/// (`m_hFontHan_b`, `_u` and `_bu`); they are made when a text asks for one.
struct Fonts {
    setting: PrintSetting,
    dpi_y: i32,
    /// The kind, bold and underline of each font made so far.
    made: RefCell<HashMap<(u8, bool, bool), HFONT>>,
}

impl Fonts {
    fn new(layout: &Layout, device: &Device) -> Result<Self, String> {
        // `Fonts` is dropped on an error, which deletes what was made so far.
        let fonts = Self {
            setting: layout.setting().clone(),
            dpi_y: device.dpi_y,
            made: RefCell::new(HashMap::new()),
        };
        // The plain fonts first, so that a font that cannot be made fails before printing.
        fonts.of(FontKind::Han, false, false)?;
        fonts.of(FontKind::Zen, false, false)?;
        fonts.of(FontKind::Header, false, false)?;
        fonts.of(FontKind::Footer, false, false)?;
        Ok(fonts)
    }

    /// The font for `kind` with the bold and the underline. A header or a footer without a font
    /// of its own has the half-width print font.
    fn of(&self, kind: FontKind, bold: bool, underline: bool) -> Result<HFONT, String> {
        let kind = match kind {
            FontKind::Header if !has_own(self.setting.header_font.as_ref()) => FontKind::Han,
            FontKind::Footer if !has_own(self.setting.footer_font.as_ref()) => FontKind::Han,
            _ => kind,
        };
        let key = (kind as u8, bold, underline);
        if let Some(font) = self.made.borrow().get(&key) {
            return Ok(*font);
        }
        let spec = font_spec(&self.setting, kind);
        let wide_face = wide(spec.face);
        // The print fonts by the height of the cell, the own fonts of the header and the footer
        // (`HeaderFooterFont`, a point size) by the em.
        let height = match kind {
            FontKind::Han | FontKind::Zen => pixels(spec.height, self.dpi_y),
            FontKind::Header | FontKind::Footer => -pixels(spec.height, self.dpi_y),
        };
        // SAFETY: `wide_face` ends with a 0 and lives until the call returns; the other arguments
        // are numbers. A null result is checked below.
        let font = unsafe {
            CreateFontW(
                height,
                // The width follows the height; the cells come from ExtTextOutW's advances.
                0,
                0,
                0,
                if bold { FW_BOLD } else { FW_NORMAL } as i32,
                0,
                u32::from(underline),
                0,
                DEFAULT_CHARSET as u32,
                OUT_DEFAULT_PRECIS as u32,
                CLIP_DEFAULT_PRECIS as u32,
                DEFAULT_QUALITY as u32,
                FF_DONTCARE as u32,
                wide_face.as_ptr(),
            )
        };
        if font.is_null() {
            return Err(tr!("system-print-cannot-make-font", font = spec.face));
        }
        self.made.borrow_mut().insert(key, font);
        Ok(font)
    }
}

fn has_own(font: Option<&matsu_print::HeaderFooterFont>) -> bool {
    font.is_some_and(|f| !f.face.is_empty())
}

impl Drop for Fonts {
    fn drop(&mut self) {
        for font in self.made.get_mut().values().filter(|font| !font.is_null()) {
            // SAFETY: the font was made by `CreateFontW` in `of`, is not selected into a device
            // context now and is deleted once, here.
            unsafe { DeleteObject(*font) };
        }
    }
}

/// Lays the text out for the printer's paper and prints every page. Returns the number of pages.
fn print_dc(hdc: HDC, job: &PrintJob, output: Option<&Path>) -> Result<usize, String> {
    let device = Device::of(hdc)?;
    let layout = job.layout(device.paper).map_err(|err| err.to_string())?;
    let pages = layout.page_count();
    if pages == 0 {
        // Sakura's STR_ERR_DLGPRNPRVW7.
        return Err(tr!("windows-preview-no-pages").into());
    }
    let fonts = Fonts::new(&layout, &device)?;
    let doc_name = wide(&job.title);
    let output = output.map(|path| wide(&path.to_string_lossy()));
    let info = DOCINFOW {
        cbSize: std::mem::size_of::<DOCINFOW>() as i32,
        lpszDocName: doc_name.as_ptr(),
        lpszOutput: output.as_ref().map_or(std::ptr::null(), |o| o.as_ptr()),
        lpszDatatype: std::ptr::null(),
        fwType: 0,
    };
    // SAFETY: `info` and the strings it points to (`doc_name`, `output`) live until the call
    // returns; `hdc` is a device context of the printer.
    if unsafe { StartDocW(hdc, &info) } <= 0 {
        return Err(tr!("system-print-cannot-start").into());
    }
    for page in job.pages(&layout, 0..pages) {
        // SAFETY: `hdc` is the device context of the document started above.
        let started = unsafe { StartPage(hdc) } > 0;
        let printed = if !started {
            Err(tr!("system-print-cannot-start-page"))
        } else if !draw_page(hdc, &page, &layout, &fonts, &device) {
            Err(tr!("system-print-cannot-draw"))
        // SAFETY: the page was started above.
        } else if unsafe { EndPage(hdc) } <= 0 {
            Err(tr!("system-print-cannot-end-page"))
        } else {
            Ok(())
        };
        if let Err(err) = printed {
            // SAFETY: the document was started above and is not ended.
            unsafe { AbortDoc(hdc) };
            return Err(err.into());
        }
    }
    // SAFETY: the document was started above and every page of it is ended.
    if unsafe { EndDoc(hdc) } <= 0 {
        // SAFETY: the document was started above and `EndDoc` failed, so it is still open.
        unsafe { AbortDoc(hdc) };
        return Err(tr!("system-print-cannot-end").into());
    }
    Ok(pages)
}

/// Draws a page. Returns whether all its text was drawn.
fn draw_page(hdc: HDC, page: &Page, layout: &Layout, fonts: &Fonts, device: &Device) -> bool {
    // StartPage resets the attributes of the DC on some drivers, so they are set on every page.
    // The text is placed by its baseline, which the layout gives.
    let Ok(han) = fonts.of(FontKind::Han, false, false) else {
        return false;
    };
    // SAFETY: `hdc` is the device context of the page being drawn.
    unsafe { SetBkMode(hdc, TRANSPARENT as i32) };
    // SAFETY: `han` is a font made by `fonts`, which outlives the page.
    let old_font = unsafe { SelectObject(hdc, han) };
    let mut drawn = true;
    for text in &page.texts {
        // Each character's advance is its width in the layout (the cells of the grid, or the
        // width measured in the print font), as Sakura gives ExtTextOut the width of each
        // character (`GenerateDxArray`). A character outside the BMP takes two UTF-16 units, and
        // the advance goes on the first. A header or a footer in a font of its own is not on the
        // grid: GDI places it by the alignment.
        let mut units = Vec::new();
        let mut dx = Vec::new();
        let on_grid = super::draw::on_grid(text.font);
        if on_grid {
            for (_, ch, x, width) in cell_spans(text, layout) {
                let mut buf = [0u16; 2];
                let encoded = ch.encode_utf16(&mut buf);
                units.extend_from_slice(encoded);
                dx.push(device.x(x + width) - device.x(x));
                if encoded.len() == 2 {
                    dx.push(0);
                }
            }
        } else {
            units.extend(text.text.encode_utf16());
        }
        if units.is_empty() {
            continue;
        }
        let align = match text.align {
            HAlign::Left => TA_LEFT,
            HAlign::Center => TA_CENTER,
            HAlign::Right => TA_RIGHT,
        };
        // The color, bold and underline of color printing (`Print_DrawBlock`). The color is a
        // COLORREF: 0x00BBGGRR.
        let style = text.style;
        let Ok(font) = fonts.of(
            text.font,
            style.is_some_and(|s| s.bold),
            style.is_some_and(|s| s.underline),
        ) else {
            drawn = false;
            continue;
        };
        let color = style.map_or(0, |s| {
            ((s.color & 0xff) << 16) | (s.color & 0xff00) | ((s.color >> 16) & 0xff)
        });
        // SAFETY: `hdc` is the device context of the page being drawn.
        unsafe { SetTextAlign(hdc, TA_BASELINE | align) };
        // SAFETY: the same device context.
        unsafe { SetTextColor(hdc, color) };
        // SAFETY: `font` is a font made by `fonts`, which outlives the page.
        unsafe { SelectObject(hdc, font) };
        // SAFETY: `units` is `units.len()` units of 16 bits; `dx` has one advance for each of
        // them when it is passed (`on_grid`), else the advances are null.
        drawn &= unsafe {
            ExtTextOutW(
                hdc,
                device.x(text.x),
                device.y(text.baseline),
                0,
                std::ptr::null(),
                units.as_ptr(),
                units.len() as u32,
                if on_grid {
                    dx.as_ptr()
                } else {
                    std::ptr::null()
                },
            )
        } != 0;
    }
    // The rules between the line numbers and the text (CPrintPreview::DrawPageText). Sakura
    // draws them in the DC's pen, a pixel wide; this pen is 0.5 pt wide, as on the Mac.
    if !page.rules.is_empty() {
        // SAFETY: only numbers; the pen is deleted below.
        let pen = unsafe { CreatePen(PS_SOLID, (device.dpi_x / 144).max(1), 0) };
        // SAFETY: `hdc` is the device context of the page and `pen` the pen made above.
        let old_pen = unsafe { SelectObject(hdc, pen) };
        for rule in &page.rules {
            // SAFETY: `hdc` is the device context of the page; the old position is not wanted.
            unsafe {
                MoveToEx(
                    hdc,
                    device.x(rule.from.0),
                    device.y(rule.from.1),
                    std::ptr::null_mut(),
                )
            };
            // SAFETY: the same device context.
            unsafe { LineTo(hdc, device.x(rule.to.0), device.y(rule.to.1)) };
        }
        // SAFETY: gives the pen of the device context back, so that the pen made above is free.
        unsafe { SelectObject(hdc, old_pen) };
        // SAFETY: `pen` is the pen made above and is not selected now.
        unsafe { DeleteObject(pen) };
    }
    // SAFETY: gives the font of the device context back.
    unsafe { SelectObject(hdc, old_font) };
    drawn
}
