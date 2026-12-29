//! `Entity<EditorView>`: the view layer of ADR-0013 section 3.
//!
//! It owns what belongs to one view of a document: the layout (`matsu-layout`), the cursor, the
//! scroll position, the key map, and the IME composition. The document itself is in an
//! `Entity<SharedDocument>` that other views can share.
//!
//! # Running a command
//!
//! Everything that changes the text or the cursor goes through `EditorView::run_with`: keys,
//! typed text, the IME, the mouse and the menu. It opens a [`CommandContext`] over the document,
//! the cursor and the layout, runs the closure, and then does what ADR-0013 section 4 asks: the
//! layout matches the text, the caret is in view, and the window repaints.
//!
//! The context tells the layout about each edit as it happens (`RowLayout`), so a command that
//! edits and then moves vertically sees the new rows.

mod a11y_text;
pub(crate) mod autoscroll;
pub(crate) mod back_paint;
mod bracket_marks;
mod caret_shape;
mod colors;
mod diff_mark;
mod drag_cursor;
mod element;
pub(crate) mod font_widths;
mod held_buttons;
pub(crate) mod hscroll;
mod input;
mod lines;
pub(crate) mod minimap;
pub(crate) mod mouse;
pub(crate) mod paging;
pub(crate) mod pane;
mod ruler;
mod scan;
mod scan_window;
pub(crate) mod scroll_repeat;
mod settings;
#[cfg(test)]
mod settings_tests;
pub(crate) mod split_box;
mod status_info;
mod syntax;
pub(crate) mod text_font;
pub(crate) mod vscroll;

use std::ops::Range;

use gpui::{
    App, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, ParentElement, Render, SharedString, StatefulInteractiveElement as _, Styled,
    Subscription, Window, actions, div, px,
};
use matsu_commands::command::{Arg, Registration};
use matsu_commands::context::{Changes, CommandContext, TextEdits};
use matsu_commands::keymap::{Key, KeyMap, Lookup};
use matsu_commands::registry::Registry;
use matsu_commands::sakura::FUNCTIONS;
use matsu_core::buffer::{Document, Pos};
use matsu_core::cursor::Cursor;
use matsu_i18n::tr;
use matsu_layout::{DocumentLayout, LayoutConfig, RowPos};

use crate::document::{DocumentEvent, SharedDocument};
use crate::geometry::{Metrics, clamp_scroll, scroll_to_show_row, scroll_x_to_show};
use crate::keys::chord_of;
use crate::layout_adapter::{LAYOUT_BUDGET, RowLayout};
use crate::macros::MacroState;
use crate::scroll_pos::VScroll;
use crate::search::{ISearch, SearchPanel, SearchState};
use crate::status::StatusInfo;
use crate::ui_command::{UiRegistration, UiRegistry};

use element::EditorElement;
use held_buttons::HeldButtons;
pub(crate) use settings::ViewPrefs;

actions!(
    matsu,
    [
        /// Edit > Undo
        Undo,
        /// Edit > Redo
        Redo,
    ]
);

/// A menu item: run the Sakura function with this code on the editor (`EditorView::run_function`).
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = matsu, no_json)]
pub struct RunFunction {
    pub code: u16,
}

/// A menu item of the recent files: open this file. The path is the one the menu showed, so a history
/// that another window changed since cannot make the item open another file.
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = matsu, no_json)]
pub struct OpenRecentFile {
    pub path: String,
}

/// A menu item of the recent folders: show the open dialog in this folder, and open the files
/// chosen. The path is the one the menu showed.
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = matsu, no_json)]
pub struct OpenRecentFolder {
    pub path: String,
}

/// A menu item of the window list: bring this document to the front. `id` is the id of its view as
/// the menu showed it, so a window that closed since cannot make the item bring another one.
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = matsu, no_json)]
pub struct SelectWindow {
    pub id: u64,
}

/// The font of the text, by OS: a Japanese monospaced font, so that full-width characters are
/// twice as wide as half-width ones. GPUI picks a font by family name and falls back to its
/// default when the font is missing (the PoC's list of fonts is in `poc/gpui-textview`).
#[cfg(any(windows, target_os = "macos"))]
pub const FONT_FAMILY: &str = "BIZ UDGothic";
#[cfg(not(any(windows, target_os = "macos")))]
pub const FONT_FAMILY: &str = "Noto Sans Mono CJK JP";

/// `F_INDENT_TAB`, the function of the Tab key (`sakura_core/func/CKeyBind.cpp`).
const F_INDENT_TAB: u16 = 30260;

/// The text of an IME composition: it is in the document, on one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Marked {
    pub line: usize,
    /// Byte columns of the line.
    pub range: Range<usize>,
    /// The spaces right before `range` that the composition put there to fill the gap of the
    /// free cursor mode. They go when the composition is cancelled.
    pub pad: usize,
}

/// What the mouse is doing between button down and button up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Drag {
    None,
    /// Selecting from the range `bgn` (the empty range at the click, or the word, the URL that the
    /// press selected) to the pointer; with `words` both ends snap to word boundaries
    /// (`m_sSelectBgn`, `m_bBeginWordSelect`).
    Select {
        bgn: (Pos, Pos),
        words: bool,
        /// A transient copy of the mark of the click that began the drag ([`DragSelection::bgn_col`]),
        /// held while the button is down. Dropped with the cursor's marks ([`EditorView::drop_free_cols`]).
        bgn_col: Option<usize>,
    },
    /// Selecting rows (the line number column) or logical lines (a triple click) from `bgn`.
    Lines {
        bgn: (Pos, Pos),
        logical: bool,
    },
    /// An Alt drag: the corner of a box selection follows the pointer.
    Box,
    /// The button went down in the selection (with drag and drop on): a click if the pointer stays,
    /// a drag of the text once it moves ([`Drag::Drop`]).
    Press {
        down: gpui::Point<gpui::Pixels>,
    },
    /// Dragging the selected text; [`EditorView::drop_caret`] shows where it would go.
    Drop,
    /// Dragging the scroll bar thumb.
    Thumb {
        start_y: f32,
        start: ThumbStart,
    },
    /// Dragging the thumb of the horizontal scroll bar: where the pointer and the view were.
    HThumb {
        start_x: f32,
        start_col: f32,
    },
    /// An arrow or the track of a scroll bar is held: it repeats (`scroll_repeat.rs`).
    Repeat,
}

/// Where the last paint put the text, in window coordinates.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PaintInfo {
    /// The top left of the text area (right of the line numbers).
    pub origin_x: f32,
    pub origin_y: f32,
    /// The left edge of the scroll bar.
    pub scrollbar_left: f32,
    /// The horizontal scroll bar, if the view has one.
    pub hbar: Option<hscroll::BarPaint>,
    /// Where the vertical scroll bar starts (below its split box, if it has one), and how long it
    /// is, the arrows included.
    pub vbar_top: f32,
    pub vbar_len: f32,
    /// The split boxes (`CSplitBoxWnd`): the one above the vertical bar and the one left of the
    /// horizontal bar.
    pub vbox: Option<split_box::BoxRect>,
    pub hbox: Option<split_box::BoxRect>,
}

pub struct EditorView {
    pub(crate) document: Entity<SharedDocument>,
    pub(crate) layout: DocumentLayout,
    /// The version of the document that `layout` matches.
    pub(crate) layout_version: u64,
    /// The color state at the start of each line, for the syntax coloring (`view/colors.rs`), and
    /// the version of the document it matches.
    pub(crate) color_states: matsu_coloring::ColorStates,
    pub(crate) color_version: u64,
    /// The colors of the last long line painted (`view/colors.rs`).
    pub(crate) line_color_cache: colors::LineColorCache,
    /// The rows on the screen, left by the last paint for the screen readers (`a11y_text.rs`).
    a11y_text: a11y_text::Shared,
    pub(crate) cursor: Cursor,
    pub(crate) keymap: KeyMap,
    pub(crate) focus_handle: FocusHandle,
    pub(crate) scroll_x: f32,
    /// The vertical position: the top row and the pixels of it above the view. Kept as a row and
    /// not as absolute pixels, which an `f32` cannot hold exactly for 10^7 rows (`crate::scroll_pos`).
    pub(crate) vscroll: VScroll,
    /// The top row may be past the end of the scroll range (Sakura's `MoveViewTopLine`, see
    /// `paging.rs`); any other scrolling clears this.
    pub(crate) scroll_past_end: bool,
    /// The part of a wheel notch that has not made a whole row yet, vertical and horizontal
    /// (`paging.rs`).
    pub(crate) wheel_remainder: [f32; 2],
    /// The mouse buttons that are down now, for the wheel combinations (`paging.rs`).
    pub(crate) held_buttons: HeldButtons,
    /// The buttons that were the key of a wheel combination while the wheel turned, so letting
    /// the button go does nothing (`paging.rs`).
    pub(crate) wheel_used_buttons: HeldButtons,
    pub(crate) metrics: Metrics,
    pub(crate) paint: Option<PaintInfo>,
    /// The widest end column among the rows of the last paint, for the horizontal scroll range.
    pub(crate) widest_cols: u32,
    /// The widest line of the document, for the range of the horizontal scroll bar when the text
    /// does not wrap (`view/hscroll.rs`).
    pub(crate) text_width: hscroll::TextWidth,
    /// The right end of the selection in columns, as of the last paint: the horizontal scroll
    /// range covers it when the text does not wrap.
    pub(crate) h_selection_edge: u32,
    pub(crate) marked: Option<Marked>,
    /// An undo block for the composition is open (it closes when the text is committed).
    pub(crate) composing: bool,
    /// The composition replaced a selection when it started: its commit overwrites nothing more.
    pub(crate) composing_over_selection: bool,
    pub(crate) drag: Drag,
    /// Where a drag of the selected text would drop it: the caret is drawn there meanwhile
    /// (Sakura moves the caret with the pointer, `OnMOUSEMOVE` while `m_bDragMode`).
    pub(crate) drop_caret: Option<Pos>,
    /// The shape of the pointer with what it was made from (`drag_cursor.rs`); render reuses it
    /// while the inputs are the same (see `CursorKey`).
    pub(crate) cursor_memo: Option<drag_cursor::CursorMemo>,
    /// The task that scrolls while a drag of text rests at the edge (`drag_cursor.rs`).
    pub(crate) drag_scroll_task: Option<gpui::Task<()>>,
    /// Which click of a series the last press was: 1 to 4 (single, double, triple, quadruple).
    /// Sakura keeps it as `m_dwTripleClickCheck` (`mouse.rs`).
    pub(crate) click_phase: u8,
    /// The auto scroll of the middle button (`view/autoscroll.rs`).
    pub(crate) autoscroll: autoscroll::AutoScroll,
    pub(crate) notice: Option<String>,
    /// Message boxes that commands asked for (`Changes::message_box`), shown by the next paint,
    /// which has the window.
    pending_message_boxes: Vec<String>,
    /// A jump to a place the scan of the file has not reached, held back until it is done
    /// (`view/scan.rs`).
    pub(crate) pending_scan_jump: Option<scan::PendingScanJump>,
    /// The last command was refused because the document is read-only (`view/scan.rs`).
    refused_edit: bool,
    /// The jump that waited for the scan runs now: it was recorded already.
    replaying_scan_jump: bool,
    /// The caret and the history of a file that was opened while it is scanned, to restore when
    /// the scan is done (`view/scan.rs`).
    pub(crate) pending_scan_restore: Option<scan::ScanRestore>,
    /// The document the caret and the scroll are in, while a file is scanned: see
    /// `SharedDocument::frame_seq` (`view/scan_window.rs`).
    frame_seen: u64,
    /// A move of the window on a huge file is asked for and has not run (`view/scan_window.rs`).
    scan_shift_queued: bool,
    /// The jump list of the file, put aside while a window is shown (`view/scan_window.rs`).
    jumps_stash: Option<matsu_core::jump_history::JumpHistory>,
    /// The top of the view in a new document whose layout is made (`view/scan_window.rs`).
    frame_top: Option<scan_window::FrameTop>,
    /// The top of the view for which no window could be cut (a line too long).
    scan_shift_gave_up: Option<u64>,
    /// The settings of the file and the temporary changes (`view/settings.rs`).
    pub(crate) prefs: ViewPrefs,
    /// The background image of the type, read when the type was chosen or its settings changed
    /// (`CEditDoc::m_hBackImg`). `None`: the type has none, or the file could not be read.
    pub(crate) back_bitmap: Option<std::sync::Arc<crate::back_image::BackBitmap>>,
    /// The size of the selection counted last (`status_info.rs`).
    selection_count: status_info::SelectionCountCache,
    /// The print preview and the print dialog (`crate::print`).
    pub(crate) print: crate::print::PrintState,
    /// Find and replace: the pattern, the options and the marks (`crate::search`).
    pub(crate) search: SearchState,
    /// The incremental search, while its mode is on (`crate::search::isearch`).
    pub(crate) isearch: Option<ISearch>,
    /// The find, replace or go-to-line panel, while it is open.
    pub(crate) panel: Option<Entity<SearchPanel>>,
    /// Grep: the dialog, and whether this window shows a result (`crate::grep`).
    pub(crate) grep: crate::grep::window::GrepWindow,
    /// Key macro recording and the macro that runs (`crate::macros`).
    pub(crate) macros: MacroState,
    /// The Save As options dialog that covers the view, while one is open.
    pub(crate) save_as_dialog: Option<Entity<crate::file_ops::save_as_dialog::SaveAsDialog>>,
    /// The text input dialog (`InputBox`), while it is open.
    pub(crate) input_dialog: Option<Entity<crate::input_dialog::InputDialog>>,
    /// The confirmation before text is sent to an AI (`crate::ai_confirm`, ADR-0030).
    pub(crate) ai_confirm: Option<Entity<crate::ai_confirm::AiConfirmDialog>>,
    /// The window of mode b that takes an instruction and asks the same confirmation (`crate::ai_ask`, ADR-0035).
    pub(crate) ai_ask: Option<Entity<crate::ai_ask::AiAskDialog>>,
    /// The list that chooses a connection of `databases.ini` (ADR-0023).
    pub(crate) connection_dialog: Option<Entity<crate::database::pick::ConnectionDialog>>,
    /// The completion list, the command list and the version dialog (`crate::support`).
    pub(crate) support: crate::support::Support,
    /// The window list (popup or dialog) over the view, while one is open.
    pub(crate) window_list: Option<Entity<crate::window_ops::list::WindowList>>,
    /// The tab list (`CTabWnd::TabListMenu`) over the view, while one is open.
    pub(crate) tab_list: Option<Entity<crate::tabs::list::TabList>>,
    /// The DIFF and compare dialogs, while one is open (`crate::diff`).
    pub(crate) diff: crate::diff::DiffState,
    /// Whether the user chose the document type, and the list of types (`crate::doc_types`).
    pub(crate) doc_type: crate::doc_types::DocTypeState,
    /// The popup of a custom menu or the right-click menu, while one is open (`crate::custom_menu`).
    pub(crate) custom_menu: crate::custom_menu::CustomMenuState,
    /// The window that holds this view among its panes (`crate::panes`).
    pub(crate) split_host: Option<gpui::WeakEntity<crate::app::Workspace>>,
    /// Whether the pane has the split boxes at the ends of its scroll bars (`SplitBoxOnOff`), the
    /// vertical one and the horizontal one; the window says so when it splits.
    pub(crate) split_boxes: split_box::Boxes,
    /// The arrow or the track that is held, and the task that repeats it.
    pub(crate) scroll_repeat: Option<scroll_repeat::ScrollRepeat>,
    scroll_repeat_task: Option<gpui::Task<()>>,
    font_family: SharedString,
    font_size: f32,
    /// The widths of the characters of the font: a table when it is not monospaced
    /// (`font_widths`, ADR-0034 stage 4).
    font_widths: font_widths::FontWidths,
    /// The shaped characters of a proportional font, kept from frame to frame (`element.rs`).
    pub(crate) shapes: element::ShapeCache,
    /// This view's own id, to tell it from the other views of its document.
    pub(crate) entity_id: gpui::EntityId,
    _subscription: Subscription,
}

/// What the thumb of the vertical scroll bar was dragged from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ThumbStart {
    /// The top of the view, when the bar is the one of the rows.
    Top(VScroll),
    /// Where the thumb was on the bar of a scan, in pixels from the top of its track
    /// (`view/scan_window.rs`).
    ScanBar(f32),
}

/// Where the top of the view is, by line, as [`EditorView::top_anchor`] finds it.
struct TopAnchor {
    row: usize,
    line: usize,
    row_in_line: usize,
    cut_off: f32,
}

impl EditorView {
    pub fn new(document: Entity<SharedDocument>, cx: &mut Context<Self>) -> Self {
        let mut layout = DocumentLayout::new(document.read(cx).doc(), initial_layout_config())
            .unwrap_or_else(|_| empty_layout());
        let _ = layout.layout_for(document.read(cx).doc(), LAYOUT_BUDGET);
        let layout_version = document.read(cx).version();
        let frame_seen = document.read(cx).frame_seq();
        let subscription = cx.subscribe(&document, |this, _, event, cx| match event {
            DocumentEvent::Changed { version, edited } => {
                this.document_changed(*version, edited.as_ref(), cx)
            }
            DocumentEvent::TypeChanged { index } => this.follow_document_type(*index, cx),
        });
        // The typing mode changes only notify the document (no `Changed` event, no new layout):
        // repaint for the caret and the status bar.
        cx.observe(&document, |_, _, cx| cx.notify()).detach();
        let weak = cx.weak_entity();
        document.update(cx, |shared, _| shared.add_view(weak));
        Self {
            entity_id: cx.entity_id(),
            document,
            layout,
            layout_version,
            color_states: Default::default(),
            color_version: layout_version,
            line_color_cache: Default::default(),
            a11y_text: Default::default(),
            cursor: Cursor::default(),
            keymap: KeyMap::default(),
            focus_handle: cx.focus_handle(),
            scroll_x: 0.0,
            vscroll: VScroll::TOP,
            scroll_past_end: false,
            wheel_remainder: [0.0; 2],
            held_buttons: HeldButtons::default(),
            wheel_used_buttons: HeldButtons::default(),
            metrics: Metrics::default(),
            paint: None,
            widest_cols: 0,
            text_width: Default::default(),
            h_selection_edge: 0,
            marked: None,
            composing: false,
            composing_over_selection: false,
            drag: Drag::None,
            drop_caret: None,
            cursor_memo: None,
            drag_scroll_task: None,
            click_phase: 1,
            autoscroll: Default::default(),
            notice: None,
            pending_message_boxes: Vec::new(),
            pending_scan_jump: None,
            refused_edit: false,
            replaying_scan_jump: false,
            pending_scan_restore: None,
            frame_seen,
            scan_shift_queued: false,
            jumps_stash: None,
            frame_top: None,
            scan_shift_gave_up: None,
            prefs: ViewPrefs::new(Default::default()),
            back_bitmap: None,
            selection_count: Default::default(),
            print: Default::default(),
            search: SearchState::default(),
            isearch: None,
            panel: None,
            grep: Default::default(),
            macros: MacroState::default(),
            save_as_dialog: None,
            input_dialog: None,
            ai_confirm: None,
            ai_ask: None,
            connection_dialog: None,
            support: Default::default(),
            window_list: None,
            tab_list: None,
            diff: Default::default(),
            doc_type: Default::default(),
            custom_menu: Default::default(),
            split_host: None,
            split_boxes: split_box::Boxes::ALL,
            scroll_repeat: None,
            scroll_repeat_task: None,
            font_family: FONT_FAMILY.into(),
            font_size: crate::settings::ViewSettings::default().font_px(),
            font_widths: Default::default(),
            shapes: Default::default(),
            _subscription: subscription,
        }
    }

    pub fn document(&self) -> &Entity<SharedDocument> {
        &self.document
    }

    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }

    pub fn layout(&self) -> &DocumentLayout {
        &self.layout
    }

    /// The vertical position in pixels, for the tests (a small document).
    #[cfg(test)]
    pub fn scroll_y(&self) -> f32 {
        self.vscroll.px(self.metrics.line_height)
    }

    /// The vertical position.
    pub fn vscroll(&self) -> VScroll {
        self.vscroll
    }

    pub fn metrics(&self) -> &Metrics {
        &self.metrics
    }

    /// Sets the size of the text area, as the paint does. For tests, which have no paint.
    pub fn set_metrics(&mut self, metrics: Metrics) {
        self.metrics = metrics;
    }

    /// The font family and size of the text, for what is drawn over it.
    pub(crate) fn font(&self) -> (SharedString, f32) {
        (self.font_family.clone(), self.font_size)
    }

    /// The font of the text: the family of the view, or what stands in for it when the OS does not
    /// have it ([`text_font`]).
    pub(crate) fn text_font(&self, cx: &App) -> text_font::TextFont {
        text_font::for_family(Some(&self.font_family), cx)
    }

    /// The document of a view (the text only).
    fn doc<'a>(&self, cx: &'a App) -> &'a Document {
        self.document.read(cx).doc()
    }

    // ---- commands ----

    /// Runs `f` on a [`CommandContext`] over the document, the cursor and the layout, then brings
    /// the view up to date with what the context recorded.
    pub(crate) fn run_with<R>(
        &mut self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut CommandContext<'_>) -> R,
    ) -> R {
        // The free column means nothing once the mode is off: it must not come back when the mode
        // is turned on again (the dialog changes the options of the process, not the cursor). The
        // end of a wrapped row is no free column: the caret is there in every mode.
        if !matsu_commands::edit_options::get().free_cursor
            && !crate::hit::is_wrapped_row_end_mark(&self.layout, self.doc(cx), &self.cursor)
        {
            self.cursor.set_free_col(None);
        }
        // The same for the mark of the anchor.
        if !matsu_commands::edit_options::get().free_cursor
            && !crate::hit::is_anchor_wrapped_row_end_mark(&self.layout, self.doc(cx), &self.cursor)
        {
            self.cursor.set_anchor_free_col(None);
        }
        let document = self.document.clone();
        // The macro that runs before a save is told the file it will be written to.
        let save_path = self.macros.save_path();
        // `bInsSpace` of the view, which `ChangeInsertSpace` and the type settings change.
        let ins_space = self.prefs.settings.ins_space;
        // Lent to the context: the view's own copy, made when the type settings are applied.
        let input = &self.prefs.settings.input;
        // The states the lines start in, which the C/C++ smart indent looks at.
        let start_states = colors::StartStates {
            states: &self.color_states,
            rules: &self.prefs.settings.coloring,
        };
        let layout = &mut self.layout;
        let cursor = &mut self.cursor;
        let (result, changes) = document.update(cx, |shared, cx| {
            let overwrite = shared.overwrite();
            // View mode, or a file that cannot be written (`CEditDoc::IsEditable`).
            let uneditable = crate::file_ops::prefs::prefs(cx).uneditable_if_unwritable;
            // A document that shows only the scanned start of its file is read-only too.
            let view_mode = shared.view_mode()
                || shared.locked_by_unwritable(uneditable)
                || shared.is_partial()
                // The file gets the text a save began with (`file_ops::save_job`).
                || shared.is_saving();
            let (model, path) = shared.parts_mut();
            let mut adapter = RowLayout(layout);
            let quote = cx
                .try_global::<crate::clipboard::QuoteString>()
                .map(|quote| quote.0.clone());
            let mut clipboard = crate::clipboard::GpuiClipboard(cx);
            let mut command_cx = CommandContext::new(model, cursor, &mut adapter, path)
                .with_clipboard(&mut clipboard)
                .with_overwrite(overwrite)
                .with_ins_space(ins_space)
                .with_input_options(input)
                .with_line_start_colors(&start_states)
                .with_save_path(save_path)
                .with_view_mode(view_mode);
            if let Some(quote) = quote {
                command_cx = command_cx.with_quote_string(quote);
            }
            let result = f(&mut command_cx);
            let mut changes = command_cx.finish();
            if let Some(quote) = changes.quote_string.take() {
                cx.set_global(crate::clipboard::QuoteString(quote));
            }
            shared.set_overwrite(changes.overwrite, cx);
            if changes.bookmarks_changed {
                // the other views of the document draw the marks too
                cx.notify();
            }
            (result, changes)
        });
        self.after_command(changes, cx);
        result
    }

    /// Runs the command `reg` with `args`. A failure goes to the status bar; the result says
    /// whether the command succeeded.
    pub(crate) fn run_registration(
        &mut self,
        reg: &'static Registration,
        args: &[Arg],
        cx: &mut Context<Self>,
    ) -> bool {
        if self.refuse_while_saving(reg.source, cx) {
            return false;
        }
        // Any function but F_AUTOSCROLL ends the auto scroll (`CViewCommander::HandleCommand`).
        self.autoscroll_exit();
        // What the user does is not part of the undo step of a smart indent that runs.
        self.cut_indent_undo_step(cx);
        self.interrupt_composition(cx);
        // Before the recording, as in `CViewCommander::HandleCommand`: the typed chars of the
        // incremental search are not edits, so a macro does not replay them as such.
        if self.isearch_intercept(reg.sakura, args, cx) {
            return true;
        }
        // While the file is scanned, a jump to a place it has not reached shows a window on the
        // file there, or waits for the scan.
        if self.jump_in_scan(reg, args, cx) || self.defer_for_scan(reg, args, cx) {
            return true;
        }
        // A jump that waited for the scan was recorded when it was asked for.
        if !std::mem::take(&mut self.replaying_scan_jump) {
            self.record_call(reg.sakura, args);
        }
        self.completion_before_command(reg.sakura);
        // `MoveCursorLayout(row, ..)` names a row of the whole text, and `MoveCursor` with a box
        // needs the row of its target: a document that is still being laid out in the background
        // has estimates for the rest.
        if matches!(reg.sakura, "F_MOVECURSORLAYOUT" | "F_MOVECURSOR") && !self.layout.is_complete()
        {
            let _ = self.layout.layout_all(self.document.read(cx).doc());
        }
        // Cleared before the command, which may leave a notice of its own (`Changes::status_message`).
        self.notice = None;
        let result = self.run_with(cx, |command_cx| reg.run(command_cx, args));
        let ok = result.is_ok();
        if let Err(e) = result {
            self.notice = Some(format!("{}: {e}", reg.id));
        }
        self.say_why_refused(cx);
        cx.notify();
        ok
    }

    /// Runs the command with the ID `id` (menus, tests, macros).
    pub fn run_command(&mut self, id: &str, args: &[Arg], cx: &mut Context<Self>) {
        match Registry::global().get(id) {
            Some(reg) => {
                self.run_registration(reg, args, cx);
            }
            None => {
                self.notice = Some(format!("no command {id}"));
                cx.notify();
            }
        }
    }

    /// Runs Sakura's function `code` the way a key or a menu item does: the core command for it if
    /// there is one, else the UI command ([`crate::ui_command`]), else a notice that it is not
    /// there yet. Returns whether a command ran and succeeded (a key macro stops at `false`).
    pub fn run_function(
        &mut self,
        code: u16,
        args: &[Arg],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // Whatever runs the function (a menu, a macro), the tip goes and the wait starts again.
        self.key_help_restart(window, cx);

        if let Some(reg) = Registry::global().get_by_code(code) {
            self.run_registration(reg, args, cx)
        } else if let Some(reg) = UiRegistry::global().get_by_code(code) {
            self.run_ui_registration(reg, args, window, cx)
        } else if let Some(index) = matsu_config::settings::macros::index_of_function(code) {
            // A registered macro (`F_USERMACRO_0 + n`) is not in Sakura's table of functions.
            self.run_registered_macro(index, true, window, cx)
        } else if matsu_commands::plugin_commands::is_plugin_code(code) {
            // A command of a plugin (`F_PLUGCOMMAND_FIRST` and on) is not in the table either.
            self.run_plugin_command(code, cx)
        } else if let Some(ok) = self.run_function_statement(code, args, window, cx) {
            ok
        } else {
            let name = FUNCTIONS
                .iter()
                .find(|f| f.code == code)
                .map_or_else(|| code.to_string(), |f| f.name.to_owned());
            // A function without a command still ends the incremental search (or is taken by
            // it).
            if self.isearch_intercept(&name, args, cx) {
                return true;
            }
            self.notice = Some(tr!("files-function-not-ready", name = name));
            cx.notify();
            false
        }
    }

    /// Runs the UI command `reg` with `args`. A failure goes to the status bar; the result says
    /// whether the command succeeded.
    fn run_ui_registration(
        &mut self,
        reg: &'static UiRegistration,
        args: &[Arg],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.refuse_while_saving(reg.source, cx) {
            return false;
        }
        if reg.sakura != "F_AUTOSCROLL" {
            self.autoscroll_exit();
        }
        // What the user does is not part of the undo step of a smart indent that runs.
        self.cut_indent_undo_step(cx);
        self.interrupt_composition(cx);
        // Before the recording, as in `CViewCommander::HandleCommand`: the typed chars of the
        // incremental search are not edits, so a macro does not replay them as such.
        if self.isearch_intercept(reg.sakura, args, cx) {
            return true;
        }
        self.record_call(reg.sakura, args);
        self.completion_before_command(reg.sakura);
        // The command may leave a message of its own (a search that wrapped around), so only a
        // failure replaces it.
        self.notice = None;
        let result = reg.run(self, args, window, cx);
        let ok = result.is_ok();
        if let Err(e) = result {
            self.notice = Some(format!("{}: {e}", reg.id));
        }
        self.say_why_refused(cx);
        cx.notify();
        ok
    }

    /// The one rule of "not while this document saves" for commands (`file_ops::save_job`): the file
    /// gets the text a save began with, so what the save writes must not change, and no other
    /// command may write that file. Every command that runs, from a key, a menu, the status bar or
    /// a macro, passes the two runners that call this. Text edits are refused in `run_with` (the
    /// context is in view mode); here the commands that do not edit through it are: those of the
    /// groups `file` (open, close, reopen, save, print) and `mode` (the encoding, the BOM, the line
    /// ending), and `PutFile`, `InsFile`, `FileOpen2` and the change of the type. The ones that
    /// only read (moving, selecting, copying, searching) go on. Returns whether `source`, the file
    /// that registered the command, is refused; the status bar says so.
    fn refuse_while_saving(&mut self, source: &str, cx: &mut Context<Self>) -> bool {
        if !self.document.read(cx).is_saving() || !changes_the_document_or_its_file(source) {
            return false;
        }
        self.notice = Some(tr!("files-save-running").to_owned());
        cx.notify();
        true
    }

    /// Queues a message box for the next paint, as one that a command asked for
    /// (`Changes::message_box`). The view stays the only writer of the queue.
    pub(crate) fn queue_message_box(&mut self, text: String, cx: &mut Context<Self>) {
        self.pending_message_boxes.push(text);
        cx.notify();
    }

    /// Shows the message boxes that commands asked for: the caption, the text and an OK button.
    /// A box does not make a macro wait, as for `StatusMsg`.
    fn show_pending_message_boxes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending_message_boxes.is_empty() {
            return;
        }
        let texts = std::mem::take(&mut self.pending_message_boxes);
        // not while painting: a box opened there would be asked for in the middle of the frame
        cx.defer_in(window, move |_, window, cx| {
            for text in &texts {
                crate::boxes::tell(
                    window,
                    gpui::PromptLevel::Info,
                    crate::boxes::CAPTION,
                    Some(text),
                    cx,
                );
            }
        });
    }

    /// Types one character the way the keyboard does (Enter is `'\r'`).
    pub(crate) fn type_char(&mut self, c: char, cx: &mut Context<Self>) {
        self.run_command("input_char", &[Arg::Char(c)], cx);
    }

    /// What ADR-0013 section 4 wants after a command: the layout matches the text, the caret is
    /// in view, and the window repaints.
    fn after_command(&mut self, mut changes: Changes, cx: &mut Context<Self>) {
        // Before the edits move into the event of the document.
        let text_changed = changes.text_changed();
        if text_changed {
            // The context has already told the layout about every edit (`RowLayout`).
            let version = self.document.read(cx).next_version();
            self.colors_after_edit(&changes, version, cx);
            let entity_id = self.entity_id;
            // Undo and redo know the edits they amount to; the other panes move their carets with them.
            let text = std::mem::take(&mut changes.text);
            self.layout_version = self.document.update(cx, |shared, cx| match text {
                TextEdits::Edited(edits) | TextEdits::Replaced(edits) => {
                    shared.edited(entity_id, edits, cx)
                }
                TextEdits::ReplacedUnknown => shared.changed(cx),
            });
            debug_assert_eq!(self.layout_version, version);
        }
        if text_changed || changes.caret_moved || changes.selection_changed {
            self.marked = None;
            self.notice = None;
        }
        self.refused_edit = changes.refused_in_view_mode;
        // After the clearing above: what the command says is for this very state of the text.
        if let Some(text) = changes.status_message.take() {
            self.notice = Some(text);
        }
        if let Some(text) = changes.message_box.take() {
            self.pending_message_boxes.push(text);
        }
        self.completion_after_command(text_changed, &changes, cx);
        if let Some(call) = changes.smart_indent_plugin {
            self.call_smart_indent_plugin(call, cx);
        }
        // While a macro runs, a command that moved nothing leaves the view where it is:
        // `SetViewTop` scrolls away from the caret, and the calls after it must not scroll back
        // (Sakura scrolls to the caret when the caret moves). Outside a macro every command
        // brings the caret into view, as before.
        if !self.macros.is_suspended()
            || text_changed
            || changes.caret_moved
            || changes.selection_changed
        {
            self.ensure_caret_visible(cx);
        }
        cx.notify();
    }

    /// Another view (or code that is not a command) changed the text.
    fn document_changed(
        &mut self,
        version: u64,
        edited: Option<&crate::document::EditedBy>,
        cx: &mut Context<Self>,
    ) {
        if version == self.layout_version {
            return; // our own change, already laid out
        }
        // A window on a huge file, or the whole file after the scan: the caret and the top of the
        // view move to the same place of the new document (`view/scan_window.rs`).
        let moved = self.take_frame_move(cx);
        let doc = self.document.read(cx).doc();
        let _ = self.layout.resync(doc);
        let _ = self.layout.layout_for(doc, LAYOUT_BUDGET);
        // The document holds the stops for all its panes: they are worked out again when the
        // scan of a large file has ended or another pane loaded a file.
        if self.tsv_stops_changed(cx) {
            self.relayout_in(cx);
        }
        if let Some(moved) = moved {
            self.apply_frame_move(&moved, cx);
        }
        // The caret and the selection of this pane follow the edit that another pane made.
        // (The view that made them has followed them already, also when its events come late, after
        // the commands of a macro.)
        if let Some(edited) = edited.filter(|e| e.view != self.entity_id) {
            self.cursor
                .map_positions(|p| edited.edits.iter().fold(p, |p, e| e.follow(p)));
        }
        // The events of several commands can come together, each with the edits of its own
        // version: the caret is put back into the text only by the last one (a clamp against the
        // final text in between would lose the position that a later edit moves it back to).
        let shared = self.document.read(cx);
        if edited.is_none() || version == shared.version() {
            let _ = self.cursor.clamp_if_outside(shared.doc());
        }
        // The text of the line may have grown under a caret that stood right of its end.
        self.drop_free_cols();
        self.layout_version = version;
        self.drop_composition(cx);
        // the candidates were made for the old text
        self.support.completion = None;
        self.clamp_scroll();
        self.rebase_frame_top();
        cx.notify();
        self.run_pending_scan_jump(cx);
        self.apply_scan_restore(cx);
    }

    /// Lays out some more of a large document each frame, until it is all done.
    fn advance_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.layout.is_complete() {
            return;
        }
        // The top of the view stays on its line: lines above it that turn out to wrap move the
        // row numbers (ADR-0020, chapter 6), and the pixel offset has to move with them. A view
        // that holds the top of a scan window does it itself (`hold_frame_top`).
        let anchor = self.top_anchor();
        let doc = self.document.read(cx).doc();
        let _ = self.layout.layout_for(doc, LAYOUT_BUDGET);
        if let Some(anchor) = anchor {
            self.restore_top_anchor(&anchor);
        }
        if !self.layout.is_complete() {
            window.request_animation_frame();
        }
    }

    /// The line at the top of the view, the row in it, and the pixels of the row that are cut
    /// off. `None` when the view is past the end of the text, or holds the top of a scan window.
    fn top_anchor(&self) -> Option<TopAnchor> {
        let lh = self.metrics.line_height;
        if self.scroll_past_end || self.frame_top.is_some() || lh <= 0.0 {
            return None;
        }
        let row = self.vscroll.row();
        if row >= self.layout.row_count() {
            return None;
        }
        let at = self.layout.locate_row(row);
        Some(TopAnchor {
            row,
            line: at.line,
            row_in_line: at.row_in_line,
            cut_off: self.vscroll.offset(),
        })
    }

    fn restore_top_anchor(&mut self, anchor: &TopAnchor) {
        let in_line = self.layout.rows_in_line(anchor.line).unwrap_or(1).max(1);
        let row = self.layout.first_row_of_line(anchor.line) + anchor.row_in_line.min(in_line - 1);
        if row != anchor.row {
            self.vscroll = VScroll::new(row, anchor.cut_off, self.metrics.line_height);
        }
    }

    // ---- scrolling ----

    pub(crate) fn clamp_scroll(&mut self) {
        if !self.scroll_past_end {
            self.vscroll = clamp_scroll(&self.metrics, self.layout.row_count(), self.vscroll);
        }
        self.scroll_x = self.scroll_x.max(0.0);
    }

    /// Where the caret is on the screen: row and column.
    pub(crate) fn caret_row(&self, cx: &App) -> RowPos {
        self.caret_row_checked(cx).unwrap_or(RowPos {
            row: 0,
            x: matsu_layout::X::ZERO,
        })
    }

    /// Like [`caret_row`](Self::caret_row), but `None` when the layout cannot say (for a caller
    /// that must not put something at the top left of the view then).
    pub(crate) fn caret_row_checked(&self, cx: &App) -> Option<RowPos> {
        let free = matsu_commands::edit_options::get().free_cursor;
        crate::hit::caret_row_pos(&self.layout, self.doc(cx), &self.cursor, free).ok()
    }

    /// The `X` of the caret on its row. In a box selection the caret can be to the right of the
    /// end of the text (see `matsu_core::cursor::Cursor::box_caret_col`), and so can the caret of
    /// the free cursor mode (`Cursor::free_col`).
    pub(crate) fn caret_x(&self, cx: &App) -> matsu_layout::X {
        let at = self.caret_row(cx).x;
        // The free cursor mode: the caret to the right of the end of the line.
        let free = self
            .cursor
            .free_col()
            .filter(|_| matsu_commands::edit_options::get().free_cursor);
        self.cursor.box_caret_col().or(free).map_or(at, |stored| {
            matsu_commands::context::cursor_x(stored).max(at)
        })
    }

    /// The pixels of the layout's `X`, for the width of a column as of the last paint.
    pub(crate) fn x_scale(&self) -> crate::geometry::XScale {
        self.x_scale_for(self.metrics.cell_width)
    }

    /// The pixels of the layout's `X` where a column is `cell` pixels wide (the minimap draws the
    /// layout of the view in a font of its own).
    pub(crate) fn x_scale_for(&self, cell: f32) -> crate::geometry::XScale {
        crate::geometry::XScale::new(cell, self.layout.config().width.per_column())
    }

    /// Scrolls so that the caret's row is `offset` rows below the top of the view, as Sakura's
    /// `MoveViewTopLine` does (`sakura_core/cmd/CViewCommander_Cursor.cpp`): the top is never above
    /// the first row, and it may be past the end of the scroll range. The caret does not move.
    pub fn scroll_caret_row_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        let top = self.caret_row(cx).row as isize - offset as isize;
        self.move_view_top_line(top, cx);
    }

    /// Scrolls so that the caret is in view.
    pub fn ensure_caret_visible(&mut self, cx: &App) {
        let at = self.caret_row(cx);
        let m = self.metrics;
        let before = self.vscroll;
        self.vscroll = scroll_to_show_row(&m, self.vscroll, at.row);
        if self.vscroll != before {
            self.scroll_past_end = false;
        }
        let x = self.x_scale().px(self.caret_x(cx));
        self.scroll_x = scroll_x_to_show(&m, self.scroll_x, x, x);
        self.clamp_scroll();
    }

    // ---- what the window shows about the editor ----

    pub fn status(&self, cx: &App) -> StatusInfo {
        let shared = self.document.read(cx);
        let options = crate::status_options::current(cx);
        let (line, column) = self.status_position(options, cx);
        // In a window on a huge file the lines are counted from the start of the file, "about"
        // while the scan has not passed the window (`view/scan_window.rs`).
        let base = shared.line_base();
        StatusInfo {
            line: line + usize::try_from(base.lines_before).unwrap_or(usize::MAX - line),
            line_approx: base.approx,
            column,
            char_code: self.caret_char_code(options, cx),
            selection: self.selection_message(options, cx),
            lines: self.status_line_count(cx),
            modified: shared.model().is_modified(),
            overwrite: shared.overwrite(),
            charset: crate::status::charset_label(shared.file().encoding, shared.file().bom),
            eol: crate::status::eol_name(shared.new_line()),
            recording: self.is_recording_key_macro(),
            zoom: self.prefs.zoom,
            // the incremental search shows its pattern where the notice goes
            notice: self
                .isearch
                .as_ref()
                .map(|a| a.message().to_owned())
                .or_else(|| self.notice.clone())
                .or_else(|| shared.scan_text())
                .or_else(crate::settings::startup_notice),
            message_only: false,
        }
    }

    /// The title of the window while it is active (`szWinCaptionActive`).
    pub fn title(&self, cx: &App) -> String {
        self.title_for(true, cx)
    }

    /// The title of the window (`CEditWnd::UpdateCaption`): the format of the active or the
    /// inactive window, expanded for this document (`file_names::title`).
    pub fn title_for(&self, active: bool, cx: &App) -> String {
        self.expand_format(&crate::file_names::title::format(cx, active), cx)
    }

    /// `ExpandParameter` of a title or caption `format` for this document: the title of the
    /// window and the caption of the tab (`file_names::title`).
    pub(crate) fn expand_format(&self, format: &str, cx: &App) -> String {
        let context = self.header_context_for(Some(format), cx);
        // `$p` and `$P` are the page and the number of pages while the print preview is open
        // (`m_pPrintPreview->GetCurPageNum() + 1`, `GetAllPageNum()`); otherwise they are the
        // notice that they are for the preview only.
        match self.print_preview().map(|preview| preview.read(cx)) {
            Some(preview) => {
                let (page, _) = preview.state();
                let setting = preview.job().setting.name.as_str();
                let info = matsu_print::PageInfo {
                    number: page + 1,
                    total: preview.page_count(),
                    setting_name: setting,
                };
                matsu_print::expand_parameter(format, &context, Some(&info))
            }
            None => matsu_print::expand_parameter(format, &context, None),
        }
    }

    /// What `ExpandParameter` reads from this window: the file, the marks, the caret and the
    /// number of an untitled document. The title, the caption of the tab and the headers of the
    /// print take it.
    pub(crate) fn header_context(&self, cx: &App) -> matsu_print::HeaderContext {
        self.header_context_for(None, cx)
    }

    /// [`Self::header_context`] for the expansion of `format`: the selection (`$C`) and the column
    /// of the caret (`$x`) read the text of the document, so they are made only when `format`
    /// has them (`None`: all of them, for the headers of the print).
    pub(crate) fn header_context_for(
        &self,
        format: Option<&str>,
        cx: &App,
    ) -> matsu_print::HeaderContext {
        let wants = |code: &str| format.is_none_or(|f| f.contains(code));
        let shared = self.document.read(cx);
        let path = shared.path().map(|p| p.to_string_lossy());
        // The key of a Grep window; its title is the key, and the tab shows `【Grep】key`.
        let grep_key = self.grep_key();
        let subject = crate::file_names::title::Subject {
            path: path.as_deref(),
            modified: shared.model().is_modified(),
            view_mode: shared.view_mode(),
            unwritable: shared.disk().unwritable,
            recording_macro: self.is_recording_key_macro(),
            grep_key,
            caret: (self.cursor.caret().line, self.cursor.caret().col),
            untitled_number: shared.untitled_number(),
        };
        let mut ctx = crate::file_names::title::context(&subject, &crate::file_names::current(cx));
        // `$x` counts UTF-16 units from the start of the line (`GetCaretLogicPos().x + 1`), not
        // the bytes of UTF-8 that a position holds. A very long line (1 MiB or more, ADR-0020) is
        // not decoded for it: the byte column stands for the units, as in the status bar.
        if wants("$x") {
            let caret = self.cursor.caret();
            let doc = shared.doc();
            if matches!(doc.line_raw_len(caret.line), Ok(Some(_))) {
                ctx.caret_x = doc.utf16_col(caret.line, caret.col) + 1;
            }
        }
        if wants("$C") {
            ctx.selected_text = self.search_seed(cx).unwrap_or_default();
        }
        if wants("$B") && self.prefs.settings.type_index > 0 {
            let index = self.prefs.settings.type_index;
            ctx.type_name = crate::doc_types::with_user(cx, |user| {
                user.document_types()
                    .get(index)
                    .map(|t| t.type_name.clone())
            });
        }
        if wants("$Q") {
            ctx.print_setting_name = self.current_print_setting(cx).name;
        }
        if wants("$d") || wants("$t") {
            let options = matsu_commands::format_options::get();
            let now = matsu_commands::convert::datetime::Clock::now(
                &matsu_commands::convert::datetime::SystemClock,
            );
            ctx.date = matsu_commands::convert::datetime::format_date(&now, options.date_picture());
            ctx.time = matsu_commands::convert::datetime::format_time(&now, options.time_picture());
        }
        // `$D` and `$T`: the time stamp the file had when it was read or written last
        // (`GetFileSysTime`); none for a document without a file.
        if let Some(stamp) = shared.disk().stamp.filter(|_| shared.path().is_some()) {
            let options = matsu_commands::format_options::get();
            let time = local_time_of(stamp);
            ctx.file_date = Some(matsu_commands::convert::datetime::format_date(
                &time,
                options.date_picture(),
            ));
            ctx.file_time = Some(matsu_commands::convert::datetime::format_time(
                &time,
                options.time_picture(),
            ));
        }
        ctx.exe_path = std::env::current_exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        ctx.ini_path = crate::unsaved::keeper::settings_path(cx)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        // `$M`: the macro that runs now (`CSMacroMgr::GetCurrentIdx`).
        ctx.macro_path = self.macros.running_path();
        ctx.profile = matsu_config::location::process_profile_name()
            .unwrap_or_default()
            .to_owned();
        ctx
    }

    // ---- keys ----

    /// Takes Tab and Shift+Tab out of the key bindings while the editor has the focus.
    /// gpui-component's `Root` binds them to "move the focus to the next control", and GPUI runs
    /// the key bindings before the key listeners, so without this the editor never sees the keys:
    /// Tab (`F_INDENT_TAB`) typed nothing and the focus went to the menu bar. Call it after
    /// `gpui_component::init`: the later binding wins, and the "Editor" context is deeper than
    /// "Root".
    pub(crate) fn bind_keys(cx: &mut App) {
        cx.bind_keys([
            gpui::KeyBinding::new("tab", gpui::NoAction, Some("Editor")),
            gpui::KeyBinding::new("shift-tab", gpui::NoAction, Some("Editor")),
            // The confirmation before text goes to an AI is a sibling of the editor, not inside its context: its
            // own Tab handling (`crate::ai_confirm`) needs the key as well.
            gpui::KeyBinding::new("tab", gpui::NoAction, Some("AiConfirmDialog")),
            gpui::KeyBinding::new("shift-tab", gpui::NoAction, Some("AiConfirmDialog")),
            gpui::KeyBinding::new("tab", gpui::NoAction, Some("AiAskDialog")),
            gpui::KeyBinding::new("shift-tab", gpui::NoAction, Some("AiAskDialog")),
        ]);
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.autoscroll_key_pressed(&event.keystroke);
        self.key_help_restart(window, cx);
        // Esc ends a drag of the selected text: nothing is dropped (`drag_cursor.rs`).
        if event.keystroke.key == "escape" && self.cancel_drag(cx) {
            cx.stop_propagation();
            return;
        }
        // Esc stops a save that runs on another thread (`file_ops::save_job`).
        if event.keystroke.key == "escape" && {
            let shared = self.document.read(cx);
            shared.is_saving() || shared.is_in_save_flow()
        } {
            self.document.read(cx).cancel_saving();
            cx.stop_propagation();
            return;
        }
        // The completion list takes its keys first (Sakura: `CHokanMgr::KeyProc`).
        if self.completion_key(event, cx) {
            cx.stop_propagation();
            return;
        }
        if event.prefer_character_input {
            return; // AltGr and the like: the character, not a command
        }
        let Some(chord) = chord_of(&event.keystroke) else {
            return;
        };
        match self.keymap.lookup(chord) {
            Lookup::Command(reg) => {
                // A held key repeats the command (`bRepeat` of `Command_UP`/`Command_DOWN`).
                for _ in 0..self.key_repeat_count(reg.sakura, event.is_held, cx) {
                    self.run_registration(reg, &[], cx);
                }
                cx.stop_propagation();
            }
            Lookup::NotImplemented { code, function } => {
                // A function that is not there yet still ends the incremental search (Esc is
                // `F_CANCEL_MODE`), and Tab and Space are chars in it.
                if let Some(f) = function
                    && self.isearch.is_some()
                    && UiRegistry::global().get_by_code(code).is_none()
                {
                    self.interrupt_composition(cx);
                    if self.isearch_intercept(f.name, &[], cx) {
                        cx.stop_propagation();
                        return;
                    }
                }
                // A function that needs the window is not a core command.
                if let Some(reg) = UiRegistry::global().get_by_code(code) {
                    self.run_ui_registration(reg, &[], window, cx);
                    cx.stop_propagation();
                    return;
                }
                // A command of a plugin runs as from a menu (`run_function`).
                if matsu_commands::plugin_commands::is_plugin_code(code) {
                    self.run_plugin_command(code, cx);
                    cx.stop_propagation();
                    return;
                }
                // A registered macro (`F_USERMACRO_0 + n`) is not in Sakura's table of functions;
                // it runs as from a menu (`run_function`).
                if let Some(index) = matsu_config::settings::macros::index_of_function(code) {
                    self.run_registered_macro(index, true, window, cx);
                    cx.stop_propagation();
                    return;
                }
                // Sakura's Tab key is `F_INDENT_TAB`, which types a tab when nothing is selected.
                // The command comes later; until then the key types the tab.
                if code == F_INDENT_TAB
                    && chord.mods == matsu_commands::keymap::Modifiers::NONE
                    && !self.cursor.has_selection()
                {
                    self.type_char('\t', cx);
                    cx.stop_propagation();
                    return;
                }
                let name = function.map_or_else(|| code.to_string(), |f| f.name.to_owned());
                self.notice = Some(tr!("files-function-not-ready", name = name));
                cx.notify();
                cx.stop_propagation();
            }
            Lookup::PassThrough => {}
            Lookup::Unbound => {
                // Enter has no binding in Sakura's table; the window types it (`F_WCHAR` with '\r').
                let plain = !chord.mods.ctrl && !chord.mods.alt && !chord.mods.meta;
                // In the result of a Grep the line break is a tag jump instead (Ctrl: and the window
                // the jump started from closes), unless the setting is off.
                if chord.key == Key::Enter
                    && !chord.mods.alt
                    && !chord.mods.meta
                    && self.grep_enter_jump(chord.mods.ctrl, window, cx)
                {
                    cx.stop_propagation();
                    return;
                }
                let typed = match chord.key {
                    Key::Enter if plain => Some('\r'),
                    _ => None,
                };
                if let Some(c) = typed {
                    self.type_char(c, cx);
                    cx.stop_propagation();
                }
            }
        }
    }
}

/// The layout settings of a view before `relayout_in` sets the rest: a column is the 64 `X` of
/// a half-width character (ADR-0034), with no character spacing.
pub(crate) fn initial_layout_config() -> LayoutConfig {
    LayoutConfig {
        width: matsu_layout::Widths::grid_scaled(
            matsu_layout::WidthRule::default(),
            crate::geometry::X_PER_HALF_WIDTH,
        ),
        ..LayoutConfig::default()
    }
}

fn empty_layout() -> DocumentLayout {
    DocumentLayout::new(&Document::empty(), initial_layout_config())
        .expect("the layout of an empty document")
}

impl Focusable for EditorView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A tip does not outlive the focus of the view (another pane, a panel).
        if self.support.key_help.tip.is_some() && !self.focus_handle.is_focused(window) {
            self.support.key_help.tip = None;
        }
        self.show_pending_message_boxes(window, cx);
        self.follow_window_width(cx);
        // First: a complete count changes the layout, which the next two then go on with.
        if !self.step_tsv_stops(hscroll::WIDTH_BUDGET, cx) {
            window.request_animation_frame();
        }
        {
            let _measure = matsu_core::measure::span("ui.advance_layout");
            self.advance_layout(window, cx);
        }
        self.hold_frame_top(cx);
        {
            let _measure = matsu_core::measure::span("ui.advance_text_width");
            self.advance_text_width(window, cx);
        }
        {
            let _measure = matsu_core::measure::span("ui.advance_colors");
            self.advance_colors(window, cx);
        }
        self.settle_caret(cx);
        let focused = self.focus_handle.is_focused(window);
        self.queue_scan_window_shift(focused, cx);
        // macOS: whatever changed the view (a key, the mouse, a function) repaints it; the marks of
        // the native menu follow, if they differ from what it shows.
        crate::app::defer_refresh_menu_states(cx, false);
        // The print preview takes the place of the text, and the keys of the text stay out of it.
        if let Some(preview) = &self.print.preview {
            return crate::a11y::group(div().id("editor-print"), tr!("a11y-print-preview"))
                .relative()
                .size_full()
                .overflow_hidden()
                .child(preview.clone())
                .children(self.print.setup_dialog.clone())
                .children(self.input_dialog.clone())
                .children(self.ai_confirm.clone())
                .children(self.ai_ask.clone())
                .children(self.connection_dialog.clone())
                .into_any_element();
        }
        let a11y_text = self.a11y_text.clone();
        let text_font = self.text_font(cx);
        // The pointer shape from the drag, the pointer and the modifiers of the window now.
        let cursor = self.current_cursor(window.mouse_position(), window.modifiers(), cx);
        let mut editor = text_font
            .apply(crate::a11y::focusable_editor(
                div().id("editor"),
                &self.focus_handle,
            ))
            // The text runs, the caret and the selection, written when a screen reader is connected.
            .a11y_synthetic_children(move |builder| a11y_text::write(&a11y_text, builder))
            .size_full()
            .overflow_hidden()
            .key_context("Editor")
            .cursor(cursor)
            // Ctrl pressed or released with the mouse still changes the shape of a drag.
            .on_modifiers_changed(cx.listener(|this, _, window, cx| {
                this.cursor_changed(window, cx);
            }))
            // `lfWeight` and `lfItalic` of the font (`ViewSettings`)
            .font_weight(gpui::FontWeight(self.prefs.settings.gpui_font_weight()))
            .text_size(px(self.font_size))
            .line_height(px((self.font_size * 1.5).round()))
            .capture_key_down(cx.listener(Self::on_key_down))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.run_command("undo", &[], cx)))
            .on_action(cx.listener(|this, _: &Redo, _, cx| this.run_command("redo", &[], cx)))
            .on_action(cx.listener(|this, a: &RunFunction, window, cx| {
                this.run_function(a.code, &[], window, cx);
            }))
            .on_action(
                cx.listener(|this, _: &crate::key_help::CopyKeyHelp, _, cx| {
                    this.copy_key_help(cx);
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::key_help::OpenKeyHelpDict, window, cx| {
                    this.open_key_help_dict(window, cx);
                }),
            )
            .on_action(cx.listener(|this, a: &OpenRecentFile, window, cx| {
                this.open_recent_file(a.path.clone(), window, cx);
            }))
            .on_action(cx.listener(|this, a: &OpenRecentFolder, window, cx| {
                this.open_recent_folder(a.path.clone(), window, cx);
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up_outside))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::on_middle_mouse_down))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::on_middle_mouse_up))
            .on_mouse_up_out(
                MouseButton::Middle,
                cx.listener(Self::on_middle_mouse_up_outside),
            )
            .on_mouse_down(
                MouseButton::Navigate(gpui::NavigationDirection::Back),
                cx.listener(Self::on_side_mouse_down),
            )
            .on_mouse_up(
                MouseButton::Navigate(gpui::NavigationDirection::Back),
                cx.listener(Self::on_side_mouse_up),
            )
            .on_mouse_down(
                MouseButton::Navigate(gpui::NavigationDirection::Forward),
                cx.listener(Self::on_side_mouse_down),
            )
            .on_mouse_up(
                MouseButton::Navigate(gpui::NavigationDirection::Forward),
                cx.listener(Self::on_side_mouse_up),
            )
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_mouse_down))
            .on_mouse_up(MouseButton::Right, cx.listener(Self::on_right_mouse_up))
            .on_scroll_wheel(cx.listener(Self::on_scroll))
            .child(EditorElement::new(cx.entity()));
        if self.prefs.settings.font_italic {
            editor = editor.italic();
        }
        let editor = held_buttons::track(editor, cx);
        // The panel is a sibling, so that keys typed in its inputs do not reach the editor's.
        // The Save As options cover the view (and take the keys) while they are open.
        div()
            .size_full()
            .relative()
            .child(editor)
            .children(self.panel.clone())
            .children(self.grep.panel.clone())
            .children(self.grep_progress_bar(cx))
            .children(self.support_overlays(cx))
            .children(self.window_list.clone())
            .children(self.tab_list.clone())
            .children(self.diff.panel.clone())
            .children(self.diff.compare.clone())
            .children(self.doc_type.list.clone())
            .children(self.custom_menu_popup(window, cx))
            // Above the window list: Save from the list can ask for the options.
            .children(self.save_as_dialog.clone())
            .children(self.print.setup_dialog.clone())
            .children(self.input_dialog.clone())
            .children(self.ai_confirm.clone())
            .children(self.ai_ask.clone())
            .children(self.connection_dialog.clone())
            .into_any_element()
    }
}

#[cfg(test)]
mod colors_tests;
#[cfg(test)]
mod hscroll_tests;
#[cfg(test)]
mod huge_scroll_tests;
#[cfg(all(test, feature = "measure"))]
mod long_line_bounds;
#[cfg(test)]
mod long_line_measure;
#[cfg(test)]
mod mouse_tests;
#[cfg(test)]
mod paging_tests;
#[cfg(test)]
mod repeat_keys_tests;
#[cfg(test)]
mod ruler_tests;
#[cfg(test)]
mod status_info_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod vscroll_tests;

/// A time stamp as a wall clock time of the computer, for `$D` and `$T`.
fn local_time_of(stamp: std::time::SystemTime) -> matsu_commands::convert::datetime::LocalTime {
    use chrono::{Datelike, Timelike};
    let t = chrono::DateTime::<chrono::Local>::from(stamp);
    matsu_commands::convert::datetime::LocalTime {
        year: t.year(),
        month: t.month(),
        day: t.day(),
        weekday: t.weekday().num_days_from_sunday(),
        hour: t.hour(),
        minute: t.minute(),
        second: t.second(),
    }
}

/// Whether the command registered by `source` (its `file!()`) changes the document, its format or
/// a file, outside the context of text edits (see `EditorView::refuse_while_saving`).
pub(crate) fn changes_the_document_or_its_file(source: &str) -> bool {
    let source = source.replace('\\', "/");
    let Some((_, tail)) = source
        .rsplit_once("/ui_commands/")
        .or_else(|| source.rsplit_once("/commands/"))
    else {
        return false;
    };
    let mut parts = tail.split('/');
    let (Some(group), Some(file)) = (parts.next(), parts.next()) else {
        return false;
    };
    let file = file.trim_end_matches(".rs");
    matches!(group, "file" | "mode")
        || matches!(
            (group, file),
            ("macro_only", "putfile" | "insfile" | "fileopen2") | ("settings", "changetype")
        )
}
