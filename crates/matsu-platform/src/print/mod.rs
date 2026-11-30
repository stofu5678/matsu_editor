//! Printing (ADR-0011). The page layout is `matsu-print`'s; the modules here put the pages on
//! paper, each in the way of its OS:
//!
//! * [`draw`]: what every drawer draws, as a list of characters and lines per page. No OS.
//! * the widths of the characters in the print fonts, which the layout puts the characters by
//!   (ADR-0034, stage 6): `gdi_measure` (Windows: GDI, as Sakura measures), `mac_measure` (macOS:
//!   Core Text) and `sfnt` (the PDF of Linux: the advances in the font file that is embedded).
//! * [`devmode`]: the paper and its direction in the `DEVMODE` of the Windows dialogs. No OS.
//! * [`papers`]: the layouts of a job for the papers a print panel asks about, with the next one
//!   laid out ahead on a worker. No OS (`mac` uses it).
//! * `windows`: the print dialog (`PrintDlgW`) and GDI, as Sakura does
//!   (`sakura_core/print/CPrint.cpp`, `CPrintPreview.cpp`).
//! * `mac`: AppKit's `NSPrintOperation`, with the pages drawn by Core Text.
//! * `linux`: a PDF ([`pdf`]) handed to the print portal (`org.freedesktop.portal.Print`),
//!   which shows the desktop's print dialog. GTK's own dialog is LGPL and is not used.

pub mod devmode;
pub mod devnames;
pub mod draw;
#[cfg(windows)]
mod gdi_measure;
#[cfg(not(any(windows, target_os = "macos")))]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod mac;
#[cfg(target_os = "macos")]
mod mac_measure;
pub mod papers;
#[cfg(not(target_os = "macos"))]
pub mod pdf;
#[cfg(not(target_os = "macos"))]
mod sfnt;
#[cfg(windows)]
pub mod windows;

use std::fmt;
use std::sync::Arc;

use matsu_print::{
    HeaderContext, Layout, LineSource, LineStyler, Page, Paper, PrintError, PrintSetting,
    TypeOptions,
};

/// What printing needs, taken from the editor when the user prints. It owns everything, so that
/// it can go to the thread that shows the print dialog.
#[derive(Clone)]
pub struct PrintJob {
    /// The lines of the document. A snapshot: editing goes on while the dialog is open.
    pub source: Arc<dyn LineSource + Send + Sync>,
    pub setting: PrintSetting,
    pub options: TypeOptions,
    /// What `$f` and the other variables of the header and the footer show.
    pub header: HeaderContext,
    /// The name of the print job in the print queue.
    pub title: String,
    /// The colors of the text for a setting that prints in color (`color_print`): the coloring of
    /// the window, over the same snapshot as `source`. Without one the print is black.
    pub styler: Option<Arc<dyn LineStyler + Send + Sync>>,
    /// The print fonts that were loaded for this job, shared by its clones (the layouts, the
    /// preview's sizes, the drawing). Make it with `PrintFonts::default()`.
    pub fonts: PrintFonts,
}

/// The fonts a job has loaded or measured, so that each face is found and read once per job
/// whoever asks (ADR-0033, ownership 2). Cheap to clone: a clone is the same store. Windows
/// has none for its measuring (GDI keeps the fonts), but the PDF writer, which the tests use on
/// every OS but macOS, has.
#[derive(Clone, Default)]
pub struct PrintFonts {
    #[cfg(not(target_os = "macos"))]
    pdf: pdf::FontStore,
    #[cfg(target_os = "macos")]
    mac: mac_measure::FaceStore,
}

impl fmt::Debug for PrintJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PrintJob")
            .field("lines", &self.source.line_count())
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl PrintJob {
    /// The measure of the print fonts of this job's setting (Windows: GDI, as Sakura measures;
    /// macOS: Core Text; Linux: the font file that the PDF embeds), or `None` when the font
    /// cannot be measured and the layout keeps the grid of cells, which is what a monospaced print
    /// font gives. It is made from the setting each time, so it cannot be out of date with the
    /// print font (ADR-0034, stage 6).
    fn measure(&self) -> Option<matsu_print::CharMeasure> {
        #[cfg(windows)]
        {
            gdi_measure::measure_of(&self.setting)
        }
        #[cfg(target_os = "macos")]
        {
            mac_measure::measure_of(&self.fonts.mac, &self.setting)
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            pdf::measure_of(&self.fonts.pdf, &self.setting)
        }
    }

    /// Lays the document out on `paper`.
    pub fn layout(&self, paper: Paper) -> Result<Layout, PrintError> {
        self.layout_controlled(paper, &matsu_print::LayoutControl::default())
    }

    /// Lays the document out like [`PrintJob::layout`] on the paper of the setting, so that
    /// `control` can stop it and show how far it has come (a big document on its own thread).
    pub fn layout_controlled(
        &self,
        paper: Paper,
        control: &matsu_print::LayoutControl,
    ) -> Result<Layout, PrintError> {
        Layout::new_with_measure(
            &*self.source,
            &self.setting,
            paper,
            &self.options,
            self.measure().as_ref(),
            control,
        )
    }

    /// The pages `range` of `layout`, in color when the setting says so and the job has a styler.
    pub fn pages<'a>(
        &'a self,
        layout: &'a Layout,
        range: std::ops::Range<usize>,
    ) -> Box<dyn Iterator<Item = Page> + 'a> {
        match &self.styler {
            Some(styler) => Box::new(layout.pages_styled(
                range,
                &*self.source,
                &self.header,
                &**styler as &dyn LineStyler,
            )),
            None => Box::new(layout.pages(range, &*self.source, &self.header)),
        }
    }

    /// The page `index` of `layout` (see [`PrintJob::pages`]).
    pub fn page(&self, layout: &Layout, index: usize) -> Option<Page> {
        match &self.styler {
            Some(styler) => layout.page_styled(index, &*self.source, &self.header, &**styler),
            None => layout.page(index, &*self.source, &self.header),
        }
    }

    /// The size of the characters (em, in 0.1 mm) in which the print font `face` is drawn when
    /// the setting gives `height`. On Windows `height` is the height of a cell (ascent plus
    /// descent), as in Sakura (`lfHeight` positive: `CPrintPreview::SetPreviewFontHan`), so the
    /// em is `height * (tmHeight - tmInternalLeading) / tmHeight` of the font; for ＭＳ 明朝 and ＭＳ
    /// ゴシック (no internal leading) it is `height`. macOS and the PDF of Linux do the same
    /// with the cell of their font (Core Text's ascent plus descent; `usWinAscent` plus
    /// `usWinDescent`), so that one setting gives the same layout on the three OSes as far as
    /// the fonts allow (ADR-0034, stage 6, part 2). On macOS and Linux the font is read from
    /// the job's store (once per face); on Windows GDI is asked each time, so the owner of a
    /// preview makes it once per setting and keeps it.
    pub fn drawn_em_height(&self, face: &str, height: i32) -> f32 {
        #[cfg(windows)]
        {
            gdi_measure::em_height(face, height)
        }
        #[cfg(target_os = "macos")]
        {
            mac_measure::em_height(&self.fonts.mac, face, height)
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            pdf::em_height(&self.fonts.pdf, face, height)
        }
    }

    /// The paper of the setting, or Sakura's A4 portrait when it has none
    /// (`CPrintPreview::OnChangePrintSetting`).
    pub fn setting_paper(&self) -> Paper {
        Paper::of_setting(&self.setting).unwrap_or(Paper::A4)
    }
}

/// What became of the print dialog of the OS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The user cancelled.
    Cancelled,
    /// The pages went to the printer. The printer is what the dialog gave back, for the setting
    /// to remember (Windows only: the print panel of macOS and the portal of Linux keep the
    /// printer they were last used with themselves), or `None` when it named none.
    Printed(Option<matsu_print::Printer>),
}

impl Outcome {
    /// For the OS that only says whether it printed.
    #[cfg(not(windows))]
    pub fn from_printed(printed: bool) -> Self {
        if printed {
            Self::Printed(None)
        } else {
            Self::Cancelled
        }
    }
}

/// A print that did not happen, with the reason for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<String> for Error {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<&str> for Error {
    fn from(message: &str) -> Self {
        Self(message.to_owned())
    }
}

impl From<PrintError> for Error {
    fn from(err: PrintError) -> Self {
        Self(err.to_string())
    }
}

/// Sakura prints in ＭＳ 明朝 by default. These are the Mincho fonts that each OS has
/// (the same choice as the PoC of 2026-10-11).
#[cfg(target_os = "macos")]
pub const PRINT_FONT: &str = "Hiragino Mincho ProN";
#[cfg(windows)]
pub const PRINT_FONT: &str = "MS Mincho";
#[cfg(not(any(windows, target_os = "macos")))]
pub const PRINT_FONT: &str = "Noto Serif CJK JP";

/// Sakura's default print setting (`CPrint::SettingInitialize`), in the Mincho font of the OS.
pub fn default_setting() -> PrintSetting {
    PrintSetting {
        print_font_face_han: PRINT_FONT.into(),
        print_font_face_zen: PRINT_FONT.into(),
        ..PrintSetting::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_setting_is_sakuras_in_the_font_of_the_os() {
        let s = default_setting();
        let sakura = PrintSetting::default();
        assert_eq!(s.print_font_face_han, PRINT_FONT);
        assert_eq!(s.print_font_face_zen, PRINT_FONT);
        // Everything else is Sakura's.
        let same = PrintSetting {
            print_font_face_han: sakura.print_font_face_han.clone(),
            print_font_face_zen: sakura.print_font_face_zen.clone(),
            ..s
        };
        assert_eq!(same, sakura);
    }

    #[test]
    fn a_job_lays_out_on_the_paper_of_its_setting() {
        let job = PrintJob {
            source: Arc::new(vec!["a".to_string(), String::new()]),
            setting: default_setting(),
            options: TypeOptions::default(),
            header: HeaderContext::default(),
            title: "t".into(),
            styler: None,
            fonts: PrintFonts::default(),
        };
        assert_eq!(job.setting_paper(), Paper::A4);
        assert_eq!(job.layout(job.setting_paper()).unwrap().page_count(), 1);
    }
}
