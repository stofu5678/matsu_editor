//! The print preview (ADR-0011): draws the pages of the shared layout (`matsu-print`) with GPUI, as
//! Sakura's print preview does (`sakura_core/print/CPrintPreview.cpp`). It takes the place of the
//! text in the window, under a bar of buttons like Sakura's (`IDD_PRINTPREVIEWBAR` in
//! `sakura_core/sakura_rc.rc`). Ported from the PoC of 2026-10-11
//! (`poc/gpui-textview/src/print/preview.rs`).
//!
//! The preview owns a snapshot of the document ([`PrintJob`]), so the pages do not change under
//! it. It does not print or close itself: it tells whoever shows it ([`PreviewEvent`]).

use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, AppContext as _, BorderStyle, Bounds, ContentMask, Context, Element, ElementId, Entity,
    EventEmitter, FocusHandle, Focusable, Font, FontFeatures, GlobalElementId, InspectorElementId,
    IntoElement, KeyDownEvent, LayoutId, Pixels, Point, Render, ScrollWheelEvent, SharedString,
    Size, Style, TextRun, Window, black, div, fill, font, outline, point, prelude::*, px, relative,
    rgb, size,
};
use gpui_component::button::Button;
use gpui_component::{Disableable as _, Sizable as _, h_flex};
use matsu_i18n::{Key, Language, key, tr};
use matsu_platform::print::PrintJob;
use matsu_platform::print::draw::{DrawOp, cell_positions, font_spec, on_grid, underline_of};
use matsu_print::{
    FontKind, HAlign, Layout, LayoutControl, Orientation, Paper, PlacedText, PrintError,
    PrintSetting, Rgb, find_paper_info, line_number_cells,
};

/// What the preview asks of whoever shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvent {
    /// The user wants to print (the button, `P`, Ctrl+P).
    Print,
    /// The user wants the print setting dialog (the button, `S`).
    PageSetup,
    /// The user wants to choose the printer (the button, `R`; Windows only, see
    /// [`PrintPreview::has_printer_button`]).
    SelectPrinter,
    /// The user leaves the preview (the button, `Q`, Esc).
    Close,
    /// The pages of a big document are laid out ([`PrintPreview::is_laying_out`] is false now).
    Laid,
}

/// Logical pixels in an inch at 100 %: points on a Mac, and Windows' 96 elsewhere.
const PIXELS_PER_INCH: f32 = if cfg!(target_os = "macos") { 72. } else { 96. };
/// Sakura's zoom: from 10 % to 400 %, in steps of 10 (`CPrintPreview::OnPreviewZoom`).
pub const ZOOM_MIN: i32 = 10;
pub const ZOOM_MAX: i32 = 400;
/// The space around the paper: 8 mm (`m_nPreview_ViewMarginLeft` and `m_nPreview_ViewMarginTop`).
const VIEW_MARGIN: i32 = 80;

/// A label with its access key, as Windows shows it: "印刷(P)". macOS has none.
fn label(name: &str, key: char) -> String {
    if cfg!(target_os = "macos") {
        name.to_owned()
    } else {
        format!("{name}({key})")
    }
}

/// `IDC_BUTTON_HELP` of the bar: `CPrintPreview::DispatchEvent_PPB` opens the page of
/// `F_PRINT_PREVIEW` and the preview stays.
fn open_help(cx: &mut App) {
    crate::support::help::open_function_page(cx, "F_PRINT_PREVIEW");
}

/// A document of more lines than this is laid out on a thread of its own, with the progress on the
/// bar and the preview usable meanwhile. A million lines of 100 characters (100 MB) take about a
/// second in a release build (`timing_of_the_layout_of_a_100_mb_text` in `matsu-print`); below this
/// the layout is under 30 ms, which no one sees, and it is made at once.
const BACKGROUND_LINES: usize = 20_000;
/// How often the bar shows the progress of the layout.
const PROGRESS_TICK: Duration = Duration::from_millis(100);

/// The layout running on its own thread. The preview owns it; dropping it (a new layout, or the
/// preview closing) cancels the layout and the task that waits for it (ADR-0033: the owner of a
/// long job ends it, as `ScanJob` does).
struct LayoutJob {
    control: Arc<LayoutControl>,
    /// The number of lines being laid out, for the percentage.
    lines: usize,
    _task: gpui::Task<()>,
}

impl Drop for LayoutJob {
    fn drop(&mut self) {
        self.control.cancel();
    }
}

impl LayoutJob {
    /// How far the layout has come, in percent. Never 100: that is the layout being there.
    fn percent(&self) -> usize {
        (self.control.lines_done() * 100 / self.lines.max(1)).min(99)
    }
}

/// The pages of the document: being laid out, or laid out.
enum Pages {
    Laying(LayoutJob),
    /// The layout is boxed: it is far bigger than a running job.
    Ready(Result<Box<Layout>, PrintError>),
}

impl Pages {
    fn layout(&self) -> Option<&Layout> {
        match self {
            Self::Ready(Ok(layout)) => Some(&**layout),
            _ => None,
        }
    }
}

pub struct PrintPreview {
    focus_handle: FocusHandle,
    job: PrintJob,
    layout: Pages,
    page: usize,
    zoom: i32,
    /// How far the paper is scrolled.
    scroll: Point<Pixels>,
    /// The size of the view at the last paint, which limits the scrolling.
    view: Size<Pixels>,
    /// What became of the last print, for the bar.
    pub notice: Option<SharedString>,
    /// The size of the characters of the two print fonts, made once for the setting of the last
    /// layout (the preview paints every piece of text on every frame). A big document's layout
    /// brings them from its own thread; they are the old ones until then.
    ems: PrintEms,
}

/// The em (0.1 mm) in which each print font is drawn (`drawn_em_height`).
#[derive(Clone, Copy, Debug)]
struct PrintEms {
    han: f32,
    zen: f32,
}

impl PrintEms {
    fn of(job: &PrintJob) -> Self {
        let em = |kind| {
            let spec = font_spec(&job.setting, kind);
            job.drawn_em_height(spec.face, spec.height)
        };
        Self {
            han: em(FontKind::Han),
            zen: em(FontKind::Zen),
        }
    }

    /// The em for text of `kind`: the print fonts', or `own` (the height of the font of a header
    /// or a footer of its own, which is an em already).
    fn of_kind(self, kind: FontKind, own: i32) -> f32 {
        match kind {
            FontKind::Han => self.han,
            FontKind::Zen => self.zen,
            FontKind::Header | FontKind::Footer => own as f32,
        }
    }
}

impl EventEmitter<PreviewEvent> for PrintPreview {}

impl PrintPreview {
    pub fn new(job: PrintJob, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            focus_handle: cx.focus_handle(),
            job,
            layout: Pages::Ready(Err(PrintError::NoPrintableArea)),
            page: 0,
            zoom: 100,
            scroll: Point::default(),
            view: Size::default(),
            notice: None,
            ems: PrintEms { han: 0., zen: 0. },
        };
        this.relayout(cx);
        this
    }

    /// Lays the document out again, as Sakura does when the setting changes
    /// (`CPrintPreview::OnChangePrintSetting`). A big document is laid out on its own thread
    /// ([`BACKGROUND_LINES`]); the layout that was running is cancelled.
    fn relayout(&mut self, cx: &mut Context<Self>) {
        let paper = self.job.setting_paper();
        if self.job.source.line_count() <= BACKGROUND_LINES {
            self.ems = PrintEms::of(&self.job);
            self.layout = Pages::Ready(self.job.layout(paper).map(Box::new));
            self.page = self.page.min(self.page_count().saturating_sub(1));
            return;
        }
        let control = Arc::new(LayoutControl::default());
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let job = self.job.clone();
        let worker = (control.clone(), done.clone());
        let laying = cx.background_spawn(async move {
            let (control, done) = worker;
            let layout = job.layout_controlled(paper, &control);
            // The ems come with the layout, from this thread: the first use of a face reads the
            // font file (`fc-match` and the whole file), which the UI thread must not wait for.
            let ems = PrintEms::of(&job);
            done.store(true, std::sync::atomic::Ordering::Release);
            (layout, ems)
        });
        let flag = done;
        let task = cx.spawn(async move |this, cx| {
            while !flag.load(std::sync::atomic::Ordering::Acquire) {
                cx.background_executor().timer(PROGRESS_TICK).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
            let (layout, ems) = laying.await;
            this.update(cx, |this, cx| {
                // Until now the preview kept the old ems (nothing is painted while laying out).
                this.ems = ems;
                this.layout = Pages::Ready(layout.map(Box::new));
                this.page = this.page.min(this.page_count().saturating_sub(1));
                cx.emit(PreviewEvent::Laid);
                cx.notify();
            })
            .ok();
        });
        // The old value is dropped here, which cancels the layout it ran.
        self.layout = Pages::Laying(LayoutJob {
            control,
            lines: self.job.source.line_count(),
            _task: task,
        });
    }

    /// Whether the pages are still being laid out.
    pub fn is_laying_out(&self) -> bool {
        matches!(self.layout, Pages::Laying(_))
    }

    pub fn page_count(&self) -> usize {
        self.layout.layout().map_or(0, Layout::page_count)
    }

    /// The page shown (from 0) and the zoom in percent.
    pub fn state(&self) -> (usize, i32) {
        (self.page, self.zoom)
    }

    pub fn job(&self) -> &PrintJob {
        &self.job
    }

    /// A copy of the layout for the paper of the setting, once it is made. It holds only where
    /// each page begins, so the copy is small however big the document is. The macOS print panel
    /// takes it when it opens on the same paper, instead of laying the document out again.
    pub fn layout_snapshot(&self) -> Option<Layout> {
        self.layout.layout().cloned()
    }

    /// What printing needs, or why there is nothing to print.
    pub fn printable(&self) -> Result<PrintJob, SharedString> {
        match &self.layout {
            Pages::Laying(_) => Err(tr!("windows-preview-wait").into()),
            Pages::Ready(Err(err)) => Err(err.to_string().into()),
            // Sakura's STR_ERR_DLGPRNPRVW7.
            Pages::Ready(Ok(layout)) if layout.page_count() == 0 => {
                Err(tr!("windows-preview-no-pages").into())
            }
            Pages::Ready(Ok(_)) => Ok(self.job.clone()),
        }
    }

    /// The paper as the bar shows it, such as "A4  縦" (Sakura's `STR_ERR_DLGPRNPRVW1` style).
    pub fn paper_name(&self) -> String {
        self.paper_name_in(matsu_i18n::language())
    }

    fn paper_name_in(&self, language: Language) -> String {
        let setting = &self.job.setting;
        let name = find_paper_info(setting.print_paper_size).map_or("", |info| info.name);
        let orientation = match setting.print_paper_orientation {
            Orientation::Portrait => key!("windows-preview-portrait"),
            Orientation::Landscape => key!("windows-preview-landscape"),
        };
        format!("{name}  {}", orientation.text_for(language))
    }

    pub fn prev_page(&mut self, cx: &mut Context<Self>) {
        if self.page > 0 {
            self.page -= 1;
            cx.notify();
        }
    }

    pub fn next_page(&mut self, cx: &mut Context<Self>) {
        if self.page + 1 < self.page_count() {
            self.page += 1;
            cx.notify();
        }
    }

    /// Whether the bar has Sakura's printer button (`IDC_BUTTON_PRINTERSELECT`, 「プリンター(&R)」).
    /// Only on Windows, where the printer is part of the print setting and the setup dialog of the
    /// OS can be shown on its own. The print panel of macOS and the portal of Linux choose the
    /// printer when they print and remember it themselves, so there is nothing for a button to
    /// open before that (type B of ADR-0018).
    pub fn has_printer_button() -> bool {
        cfg!(windows)
    }

    pub fn zoom_in(&mut self, cx: &mut Context<Self>) {
        self.zoom = (self.zoom + 10).min(ZOOM_MAX);
        cx.notify();
    }

    pub fn zoom_out(&mut self, cx: &mut Context<Self>) {
        self.zoom = (self.zoom - 10).max(ZOOM_MIN);
        // Sakura goes back to the top-left corner when it zooms out.
        self.scroll = Point::default();
        cx.notify();
    }

    /// The setting of the window changed (`CPrintPreview::OnChangeSetting`): the document is laid
    /// out again with it.
    pub fn set_setting(&mut self, setting: PrintSetting, cx: &mut Context<Self>) {
        self.job.setting = setting;
        self.relayout(cx);
        cx.notify();
    }

    /// The width of the line numbers in characters, as the print setting dialog needs it
    /// (`DetectWidthOfLineNumberArea_calculate`), whether or not the setting prints them now.
    pub fn line_number_columns(&self) -> u32 {
        match self.layout.layout() {
            Some(layout) => {
                let numbered = if self.job.options.line_number_is_crlf {
                    layout.line_count()
                } else {
                    layout.row_count()
                };
                line_number_cells(&self.job.options, numbered)
            }
            // The least, while the pages are not there.
            None => 3,
        }
    }

    fn on_scroll(&mut self, event: &ScrollWheelEvent, _: &mut Window, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(px(20.));
        self.scroll = point(self.scroll.x - delta.x, self.scroll.y - delta.y);
        self.clamp_scroll();
        cx.notify();
    }

    /// The keys of the preview: the arrows and page keys, zoom, Esc, and the access keys of
    /// Sakura's bar (P, V, N, O, I, Q), which work without Alt.
    fn on_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let k = &event.keystroke;
        let command = k.modifiers.secondary();
        let plain = !k.modifiers.control && !k.modifiers.alt && !k.modifiers.platform;
        let handled = match k.key.as_str() {
            "left" | "pageup" => {
                self.prev_page(cx);
                true
            }
            "right" | "pagedown" => {
                self.next_page(cx);
                true
            }
            "escape" => {
                cx.emit(PreviewEvent::Close);
                true
            }
            // Cmd on a Mac, Ctrl elsewhere; on a Mac Ctrl too, as the font size keys.
            "=" | "+" if command || k.modifiers.control => {
                self.zoom_in(cx);
                true
            }
            "-" if command || k.modifiers.control => {
                self.zoom_out(cx);
                true
            }
            "p" if command => {
                cx.emit(PreviewEvent::Print);
                true
            }
            "p" if plain => {
                cx.emit(PreviewEvent::Print);
                true
            }
            "s" if plain => {
                cx.emit(PreviewEvent::PageSetup);
                true
            }
            "r" if plain && Self::has_printer_button() => {
                cx.emit(PreviewEvent::SelectPrinter);
                true
            }
            "v" if plain => {
                self.prev_page(cx);
                true
            }
            "n" if plain => {
                self.next_page(cx);
                true
            }
            "o" if plain => {
                self.zoom_out(cx);
                true
            }
            "i" if plain => {
                self.zoom_in(cx);
                true
            }
            "q" if plain => {
                cx.emit(PreviewEvent::Close);
                true
            }
            // ヘルプ(H) (`IDC_BUTTON_HELP`) and F1 (`WM_HELP`)
            "h" if plain => {
                open_help(cx);
                true
            }
            "f1" if plain && !k.modifiers.shift => {
                open_help(cx);
                true
            }
            _ => false,
        };
        if handled {
            cx.stop_propagation();
        }
    }

    /// Pixels in 0.1 mm.
    fn scale(&self) -> f32 {
        self.zoom as f32 / 100. * PIXELS_PER_INCH / 254.
    }

    fn paper(&self) -> Paper {
        self.layout
            .layout()
            .map_or_else(|| self.job.setting_paper(), Layout::paper)
    }

    fn clamp_scroll(&mut self) {
        let scale = self.scale();
        let paper = self.paper();
        let content = size(
            px((paper.width + VIEW_MARGIN * 2) as f32 * scale),
            px((paper.height + VIEW_MARGIN * 2) as f32 * scale),
        );
        let max = point(
            (content.width - self.view.width).max(px(0.)),
            (content.height - self.view.height).max(px(0.)),
        );
        self.scroll = point(
            self.scroll.x.clamp(px(0.), max.x),
            self.scroll.y.clamp(px(0.), max.y),
        );
    }
}

impl Focusable for PrintPreview {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl PrintPreview {
    /// The bar with the buttons, in `language`: the tests look into another one than the one of the program.
    fn bar(&self, language: Language, cx: &mut Context<Self>) -> gpui::Div {
        let pages = self.page_count();
        let status: SharedString = match &self.layout {
            Pages::Laying(job) => {
                tr!("windows-preview-laying-out", percent = job.percent(); language).into()
            }
            Pages::Ready(Err(err)) => err.to_string().into(),
            Pages::Ready(Ok(_)) => self.notice.clone().unwrap_or_default(),
        };
        let text = |name: Key, key: char| label(name.text_for(language), key);
        let button = |id: &'static str, text: String| {
            Button::new(id)
                .debug_selector(move || format!("preview-{id}"))
                .small()
                .compact()
                .tab_stop(false)
                .label(text)
        };
        let printer_button = Self::has_printer_button().then(|| {
            button("printer", text(key!("windows-preview-printer"), 'R'))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(PreviewEvent::SelectPrinter)))
        });
        h_flex()
            // in a window that is too narrow for one line, the rest goes to the next one
            .flex_wrap()
            .gap_1()
            .px_2()
            .py_1()
            .bg(rgb(0xf0f0f0))
            .border_b_1()
            .border_color(rgb(0xd0d0d0))
            .text_size(px(12.))
            .child(
                button(
                    "print",
                    format!("{}...", text(key!("windows-preview-print"), 'P')),
                )
                .on_click(cx.listener(|_, _, _, cx| cx.emit(PreviewEvent::Print))),
            )
            .child(
                button("prev", text(key!("windows-preview-prev"), 'V'))
                    .disabled(self.page == 0)
                    .on_click(cx.listener(|this, _, _, cx| this.prev_page(cx))),
            )
            .child(
                button("next", text(key!("windows-preview-next"), 'N'))
                    .disabled(self.page + 1 >= pages)
                    .on_click(cx.listener(|this, _, _, cx| this.next_page(cx))),
            )
            // Sakura's STR_ERR_DLGPRNPRVW6.
            .child(div().min_w(px(56.)).child(tr!(
                "windows-preview-page",
                page = self.page + 1,
                pages = pages; language
            )))
            .child(
                button("zoom-out", text(key!("windows-preview-zoom-out"), 'O'))
                    .disabled(self.zoom <= ZOOM_MIN)
                    .on_click(cx.listener(|this, _, _, cx| this.zoom_out(cx))),
            )
            .child(
                button("zoom-in", text(key!("windows-preview-zoom-in"), 'I'))
                    .disabled(self.zoom >= ZOOM_MAX)
                    .on_click(cx.listener(|this, _, _, cx| this.zoom_in(cx))),
            )
            .child(div().min_w(px(44.)).child(format!("{} %", self.zoom)))
            .children(printer_button)
            .child(
                button(
                    "page-setup",
                    format!("{}...", text(key!("windows-preview-page-setup"), 'S')),
                )
                .on_click(cx.listener(|_, _, _, cx| cx.emit(PreviewEvent::PageSetup))),
            )
            .child(
                button("help", text(key!("windows-preview-help"), 'H'))
                    .on_click(|_, _, cx| open_help(cx)),
            )
            .child(
                button("close", text(key!("windows-preview-close"), 'Q'))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(PreviewEvent::Close))),
            )
            .child(
                div()
                    .text_color(rgb(0x555555))
                    .child(self.paper_name_in(language)),
            )
            // an empty text would take a line of its own where the others fill theirs
            .children((!status.is_empty()).then(|| div().text_color(rgb(0xb00000)).child(status)))
    }
}

impl Render for PrintPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = self.bar(matsu_i18n::language(), cx);
        div()
            .id("print-preview")
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0xffffff))
            .key_context("PrintPreview")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .child(bar)
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .on_scroll_wheel(cx.listener(Self::on_scroll))
                    .child(PageView {
                        preview: cx.entity(),
                    }),
            )
    }
}

/// The paper of the current page, on gray as in Sakura.
struct PageView {
    preview: Entity<PrintPreview>,
}

impl IntoElement for PageView {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

impl Element for PageView {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.preview.update(cx, |preview, _| {
            // the area grows when the window does and when the bar needs fewer lines
            preview.view = bounds.size;
            preview.clamp_scroll();
        });
        // Sakura's GRAY_BRUSH.
        window.paint_quad(fill(bounds, rgb(0x808080)));
        let preview = self.preview.read(cx);
        let scale = preview.scale();
        let to_px = |v: i32| px(v as f32 * scale);
        let paper = preview.paper();
        let paper_size = size(to_px(paper.width), to_px(paper.height));
        let margin = to_px(VIEW_MARGIN);
        // The paper is centered while it fits across, and scrolls when it does not.
        let left = if paper_size.width + margin * 2. <= bounds.size.width {
            bounds.left() + (bounds.size.width - paper_size.width) / 2.
        } else {
            bounds.left() + margin - preview.scroll.x
        };
        let origin = point(left, bounds.top() + margin - preview.scroll.y);
        let at = |x: i32, y: i32| point(origin.x + to_px(x), origin.y + to_px(y));
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            let sheet = Bounds::new(origin, paper_size);
            window.paint_quad(fill(sheet, rgb(0xffffff)));
            window.paint_quad(outline(sheet, rgb(0x000000), BorderStyle::Solid));
            let Some(layout) = preview.layout.layout() else {
                return;
            };
            let s = layout.setting();
            // The margins, in gray as Sakura draws them.
            window.paint_quad(outline(
                Bounds::from_corners(
                    at(s.print_margin_lx, s.print_margin_ty),
                    at(
                        paper.width - s.print_margin_rx,
                        paper.height - s.print_margin_by,
                    ),
                ),
                rgb(0x808080),
                BorderStyle::Solid,
            ));
            let Some(page) = preview.job.page(layout, preview.page) else {
                return;
            };
            for text in &page.texts {
                paint_text(text, layout, preview.ems, scale, &at, window);
                // The underline of color printing, in the color of the text.
                if let Some(DrawOp::Underline { from, to, color }) = underline_of(text, layout) {
                    window.paint_quad(fill(
                        Bounds::from_corners(
                            at(from.0, from.1),
                            at(to.0, to.1) + point(px(0.), px(1.)),
                        ),
                        rgb(color),
                    ));
                }
            }
            for rule in &page.rules {
                let (from, to) = (at(rule.from.0, rule.from.1), at(rule.to.0, rule.to.1));
                window.paint_quad(fill(
                    Bounds::from_corners(from, point(to.x + px(1.), to.y + px(1.))),
                    rgb(0x000000),
                ));
            }
        });
    }
}

/// A font for printing, without ligatures, so that each character keeps its own glyph. A vertical
/// font (`@Name`) is drawn upright and a Windows-only name is the family of DirectWrite, as
/// everywhere else (`font_family_for`).
fn print_font(face: &str, bold: bool) -> Font {
    use crate::settings::view_settings::{font_family_for, upright_face};
    let family = font_family_for(face, matsu_config::location::Os::current())
        .unwrap_or_else(|| upright_face(face).to_owned());
    Font {
        features: FontFeatures::disable_ligatures(),
        weight: if bold {
            gpui::FontWeight::BOLD
        } else {
            gpui::FontWeight::NORMAL
        },
        ..font(family)
    }
}

/// Paints text: GPUI shapes it, picking fallback fonts for characters that the font lacks. On
/// the grid, each glyph goes to the cell of its character; a header or a footer in a font of its
/// own goes with the advances of the font, from its `x`, centered on it or ending at it, by the
/// width of the shaped line (Windows: `TA_CENTER`, `TA_RIGHT`).
fn paint_text(
    text: &PlacedText,
    layout: &Layout,
    ems: PrintEms,
    scale: f32,
    at: &impl Fn(i32, i32) -> Point<Pixels>,
    window: &mut Window,
) {
    let spec = font_spec(layout.setting(), text.font);
    // The print fonts are sized by the height of the cell on Windows, as in Sakura: their em is
    // what the drawing needs (`drawn_em_height`, made once per setting). The header's and
    // footer's own fonts are ems.
    let font_size = px(ems.of_kind(text.font, spec.height) * scale);
    // Color printing: the color and the bold of the style (the underline is a line, see above).
    let color = text
        .style
        .map_or_else(black, |s| rgb(s.color as Rgb).into());
    let bold = text.style.is_some_and(|s| s.bold);
    let runs = [TextRun {
        len: text.text.len(),
        font: print_font(spec.face, bold),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    }];
    let line = window
        .text_system()
        .layout_line(&text.text, font_size, &runs, None);
    let grid = on_grid(text.font);
    // Where the line starts, left of its `x` by half or all of its width.
    let line_left = match text.align {
        HAlign::Left => px(0.),
        HAlign::Center => line.width / 2.,
        HAlign::Right => line.width,
    };
    let xs: Vec<(usize, i32)> = if grid {
        cell_positions(text, layout)
            .map(|(i, _, x)| (i, x))
            .collect()
    } else {
        Vec::new()
    };
    for run in &line.runs {
        for glyph in &run.glyphs {
            let origin = if grid {
                let x = match xs.binary_search_by_key(&glyph.index, |&(i, _)| i) {
                    Ok(k) => xs[k].1,
                    Err(k) => xs[k.saturating_sub(1)].1,
                };
                at(x, text.baseline)
            } else {
                at(text.x, text.baseline) + point(glyph.position.x - line_left, px(0.))
            };
            // The vertical offset of shaping (combining marks), as GPUI's text painter adds it.
            let origin = origin + point(px(0.), glyph.position.y);
            if glyph.is_emoji {
                window
                    .paint_emoji(origin, run.font_id, glyph.id, font_size)
                    .ok();
            } else {
                window
                    .paint_glyph(origin, run.font_id, glyph.id, font_size, color)
                    .ok();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::TestAppContext;
    use matsu_platform::print::default_setting;
    use matsu_print::{HeaderContext, PrintSetting, TypeOptions};

    use super::*;

    fn job(lines: usize) -> PrintJob {
        let mut text: Vec<String> = (0..lines).map(|i| format!("line {i}")).collect();
        text.push(String::new());
        PrintJob {
            source: Arc::new(text),
            setting: default_setting(),
            options: TypeOptions::default(),
            header: HeaderContext::default(),
            title: "t".into(),
            styler: None,
            fonts: matsu_platform::print::PrintFonts::default(),
        }
    }

    #[gpui::test]
    fn the_pages_turn_and_stop_at_the_ends(cx: &mut TestAppContext) {
        let preview = cx.new(|cx| PrintPreview::new(job(200), cx));
        let pages = preview.read_with(cx, |p, _| p.page_count());
        assert!(pages >= 3, "200 lines are {pages} pages");
        preview.update(cx, |p, cx| {
            p.prev_page(cx);
            assert_eq!(p.state().0, 0);
            p.next_page(cx);
            p.next_page(cx);
            assert_eq!(p.state().0, 2);
            for _ in 0..pages {
                p.next_page(cx);
            }
            assert_eq!(p.state().0, pages - 1);
        });
    }

    /// Waits for the layout on its thread: the test executor does not run it, so look now and then.
    fn wait_for_the_layout(preview: &Entity<PrintPreview>, cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        for _ in 0..1000 {
            cx.run_until_parked();
            if !preview.read_with(cx, |p, _| p.is_laying_out()) {
                return;
            }
            // The test clock stands still until it is moved: the ticker waits on it.
            cx.executor().advance_clock(PROGRESS_TICK);
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the layout did not end");
    }

    #[gpui::test]
    fn a_big_document_is_laid_out_on_its_own_thread_and_then_has_its_pages(
        cx: &mut TestAppContext,
    ) {
        let lines = BACKGROUND_LINES + 1000;
        let preview = cx.new(|cx| PrintPreview::new(job(lines), cx));
        // The UI thread did not wait for it: there are no pages and nothing to print yet.
        assert!(preview.read_with(cx, |p, _| p.is_laying_out()));
        assert_eq!(preview.read_with(cx, |p, _| p.page_count()), 0);
        let err = preview.read_with(cx, |p, _| p.printable().unwrap_err());
        assert!(err.contains("割り付け"), "{err}");

        wait_for_the_layout(&preview, cx);
        let pages = preview.read_with(cx, |p, _| p.page_count());
        // The same pages as the layout made at once.
        let at_once = job(lines).layout(Paper::A4).unwrap().page_count();
        assert_eq!(pages, at_once);
        assert!(preview.read_with(cx, |p, _| p.printable().is_ok()));
    }

    #[gpui::test]
    fn a_new_setting_cancels_the_layout_that_runs(cx: &mut TestAppContext) {
        let lines = BACKGROUND_LINES + 1000;
        let preview = cx.new(|cx| PrintPreview::new(job(lines), cx));
        let one = preview.read_with(cx, |p, _| p.job().setting.clone());
        let two = PrintSetting {
            print_dansuu: 2,
            ..one
        };
        let control = preview.read_with(cx, |p, _| match &p.layout {
            Pages::Laying(job) => job.control.clone(),
            Pages::Ready(_) => panic!("laid out at once"),
        });
        preview.update(cx, |p, cx| p.set_setting(two.clone(), cx));
        // The first layout was stopped by the owner letting it go.
        assert!(control.is_cancelled());
        wait_for_the_layout(&preview, cx);
        let pages = preview.read_with(cx, |p, _| p.page_count());
        let mut expected = job(lines);
        expected.setting = two;
        assert_eq!(pages, expected.layout(Paper::A4).unwrap().page_count());
    }

    #[gpui::test]
    fn closing_the_preview_cancels_the_layout(cx: &mut TestAppContext) {
        let preview = cx.new(|cx| PrintPreview::new(job(BACKGROUND_LINES + 1000), cx));
        let control = preview.read_with(cx, |p, _| match &p.layout {
            Pages::Laying(job) => job.control.clone(),
            Pages::Ready(_) => panic!("laid out at once"),
        });
        drop(preview);
        // The entity is released when the app next settles its effects.
        cx.update(|_| {});
        cx.run_until_parked();
        assert!(control.is_cancelled());
    }

    #[gpui::test]
    fn the_zoom_stays_between_sakuras_limits(cx: &mut TestAppContext) {
        let preview = cx.new(|cx| PrintPreview::new(job(3), cx));
        preview.update(cx, |p, cx| {
            for _ in 0..100 {
                p.zoom_in(cx);
            }
            assert_eq!(p.state().1, ZOOM_MAX);
            for _ in 0..100 {
                p.zoom_out(cx);
            }
            assert_eq!(p.state().1, ZOOM_MIN);
        });
    }

    #[gpui::test]
    fn a_changed_setting_lays_the_pages_out_again(cx: &mut TestAppContext) {
        let preview = cx.new(|cx| PrintPreview::new(job(120), cx));
        let before = preview.read_with(cx, |p, _| p.page_count());
        let one = preview.read_with(cx, |p, _| p.job().setting.clone());
        let two = PrintSetting {
            print_dansuu: 2,
            ..one.clone()
        };
        preview.update(cx, |p, cx| {
            p.next_page(cx);
            p.set_setting(two, cx);
        });
        let (columns, page) = preview.read_with(cx, |p, _| (p.page_count(), p.state().0));
        // Two columns hold twice the rows, so there are fewer pages, and the page shown is kept
        // in range.
        assert!(
            columns < before,
            "{columns} pages in two columns, {before} in one"
        );
        assert!(page < columns);
        preview.update(cx, |p, cx| p.set_setting(one, cx));
        assert_eq!(preview.read_with(cx, |p, _| p.page_count()), before);
    }

    #[gpui::test]
    fn the_line_numbers_make_room_for_the_digits_of_the_document(cx: &mut TestAppContext) {
        // The least is 2 digits and the space after them; 1000 lines need 4.
        let few = cx.new(|cx| PrintPreview::new(job(5), cx));
        assert_eq!(few.read_with(cx, |p, _| p.line_number_columns()), 3);
        let many = cx.new(|cx| PrintPreview::new(job(1000), cx));
        assert_eq!(many.read_with(cx, |p, _| p.line_number_columns()), 5);
    }

    #[gpui::test]
    fn an_empty_document_cannot_be_printed(cx: &mut TestAppContext) {
        let preview = cx.new(|cx| PrintPreview::new(job(0), cx));
        // Sakura's STR_ERR_DLGPRNPRVW7.
        let err = preview.read_with(cx, |p, _| p.printable().unwrap_err());
        assert_eq!(err.as_ref(), "印刷するページがありません。");
    }

    #[gpui::test]
    fn the_paper_is_named_like_the_bar_of_sakura(cx: &mut TestAppContext) {
        let preview = cx.new(|cx| PrintPreview::new(job(1), cx));
        let name = preview.read_with(cx, |p, _| p.paper_name());
        assert!(name.starts_with("A4"), "{name}");
        assert!(name.ends_with("縦"), "{name}");
    }

    /// The bar of a preview in a language, over an area that takes the rest of the window.
    struct BarIn(Entity<PrintPreview>, Language);

    impl Render for BarIn {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let bar = self.0.update(cx, |preview, cx| preview.bar(self.1, cx));
            div().flex().flex_col().size_full().child(bar).child(
                div()
                    .debug_selector(|| "preview-area".to_owned())
                    .flex_1()
                    .overflow_hidden(),
            )
        }
    }

    #[gpui::test]
    fn every_button_of_the_bar_is_inside_a_narrow_window(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut buttons = vec![
            "preview-print",
            "preview-prev",
            "preview-next",
            "preview-zoom-out",
            "preview-zoom-in",
            "preview-page-setup",
            "preview-help",
            "preview-close",
        ];
        if PrintPreview::has_printer_button() {
            buttons.push("preview-printer");
        }
        for language in Language::ALL {
            let preview = cx.new(|cx| PrintPreview::new(job(1), cx));
            let (_, cx) = cx.add_window_view(|_, _| BarIn(preview, language));
            let mut lines = Vec::new();
            for width in [2000., 720., 400.] {
                cx.simulate_resize(size(px(width), px(500.)));
                cx.run_until_parked();
                let area = cx.debug_bounds("preview-area").expect("the page area");
                let mut tops = Vec::new();
                for id in &buttons {
                    let button = cx.debug_bounds(id).expect("the button is drawn");
                    let at = format!("{language:?}, {width} px, {id}: {button:?}");
                    assert!(
                        button.left() >= px(0.) && button.right() <= px(width),
                        "{at}"
                    );
                    // the page is under the bar, however many lines that has
                    assert!(button.bottom() <= area.top(), "{at}");
                    tops.push(button.top());
                }
                assert_eq!(area.bottom(), px(500.));
                tops.dedup();
                lines.push(tops.len());
            }
            assert_eq!(lines[0], 1, "{language:?}: one line when it fits");
            assert!(lines[2] > 1, "{language:?}: {lines:?}");
        }
    }
}
