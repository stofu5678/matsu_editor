//! Grep in a window: where the result goes, the search that runs off the UI thread, and what makes
//! the window a Grep window.
//!
//! Sakura: `CViewCommander::Command_GREP` (`sakura_core/cmd/CViewCommander_Grep.cpp`) writes the
//! result into this window when it is a Grep window that is not searching, or an untitled window
//! without changes; else it opens a new window for it. `CGrepAgent::DoGrep` shows the cancel
//! dialog while the search runs, writes the heading and the hits at the end of the text, moves the
//! caret back to where the result begins and marks the text as not changed. A Grep window has the
//! title `【Grep】key` (`${w?【Grep】$h$:...}`, the key cut at 32 characters,
//! `CSakuraEnvironment::ExpandParameter`), is not a window for loading files
//! (`CEditDoc::IsAcceptLoad`), cannot be closed while it searches (`CGrepAgent::OnBeforeClose`)
//! and does not ask to save when it is closed (`m_bGrepExitConfirm` is off by default,
//! `CEditDoc::OnFileClose`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::a11y::Labelled as _;
use crate::boxes::BoxButton;
use crate::check_label::WholeLabel as _;
use gpui::{
    App, Context, Entity, Global, InteractiveElement, IntoElement, ParentElement, PromptLevel,
    Styled, Window, div, px, rgb,
};
use gpui_component::button::Button;
use gpui_component::checkbox::Checkbox;
use matsu_commands::clipboard::{ClipKind, Clipboard};
use matsu_commands::command::CommandError;
use matsu_config::settings::language_defaults::grep_mark;
use matsu_core::buffer::{Eol, Pos};
use matsu_core::search::AppliedEdit;
use matsu_i18n::{Key, key, tr};

use super::engine::{self, GrepError, GrepInfo, Outcome, Sink, TextShift, WindowSource};
use super::panel::GrepPanel;
use super::settings::{DialogError, GrepSettings};
use crate::clipboard::GpuiClipboard;
use crate::document::SharedDocument;
use crate::file_ops::windows::{editors, open_editor_window};
use crate::view::EditorView;

/// The extension whose document type a Grep window takes (`Command_GREP`).
const GREP_TYPE_EXT: &str = "grepout";

/// The start of the file box when the text of a window is searched (`szTargetPrefix` of
/// `GetHwndTitle`, and `CDlgGrep::GetData`).
pub const WINDOW_PREFIX: &str = ":HWND:";

/// `STR_DLGGREP_THISDOC`: what the boxes of the file and the folder show while the check box
/// 「この編集中のテキストから検索する」 is on.
pub const THIS_DOCUMENT: Key = key!("grep-this-document");

/// The text of the file box that names the document `id` (`auto_sprintf(L":HWND:%016I64x")`). A
/// document is named by the id of its entity, which stays the same when its tab moves to another
/// window; Sakura names the window.
pub fn window_token(id: u64) -> String {
    format!("{WINDOW_PREFIX}{id:016x}")
}

/// The document a file box names: `None` if it does not start with `:HWND:`, `Some(None)` if the
/// number after it cannot be read (`swscanf_s(L"%zx")`).
pub fn parse_window_token(file: &str) -> Option<Option<u64>> {
    let rest = file.strip_prefix(WINDOW_PREFIX)?;
    let digits: String = rest.chars().take_while(char::is_ascii_hexdigit).collect();
    Some(u64::from_str_radix(&digits, 16).ok())
}

/// The title of the message boxes of Grep.
const BOX_TITLE: &str = "MATSU Editor";

/// How many pieces of the result wait for the window at most (the engine sends 32 KB at most in
/// one).
const QUEUE_LEN: usize = 64;

/// How much of the result is held back at most while the real-time display is off. The result
/// is written when this much has come, so that the memory and the time of one write stay bounded
/// (Sakura writes every piece and only stops drawing).
const HELD_LIMIT: usize = 1 << 20;

/// The progress is sent at most this often.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(50);

/// What the dialog remembers from one Grep to the next, for every window
/// (the members of `CDlgGrep` and `CDlgGrepReplace`). It lives as long as the program. The
/// choices that Sakura keeps in the shared data (`m_Common.m_sSearch`) and writes to its file are
/// not taken from here when a dialog opens but from [`crate::saved_state::grep`].
///
/// The second value is the document that the last search read when it was a search of the text of
/// a window: `F_GREP` without arguments repeats it, as Sakura's dialog keeps `:HWND:` in its file
/// box (`CDlgGrep::GetData`).
#[derive(Default)]
struct GrepMemory(GrepSettings, Option<u64>);

impl Global for GrepMemory {}

/// The values the dialog starts with.
/// Before anything was remembered the boxes of the files and the exclusions are empty, so that
/// the dialog fills them from the histories (`CDlgGrep::DoModal`).
pub(crate) fn remembered(cx: &App) -> GrepSettings {
    cx.try_global::<GrepMemory>()
        .map(|memory| memory.0.clone())
        .unwrap_or_else(|| GrepSettings {
            file: String::new(),
            exclude_file: String::new(),
            exclude_folder: String::new(),
            ..GrepSettings::default()
        })
}

pub(crate) fn remember(cx: &mut App, settings: GrepSettings) {
    let window = remembered_window(cx);
    cx.set_global(GrepMemory(settings, window));
}

/// The document the last search of the text of a window read, if the last search was one.
pub(crate) fn remembered_window(cx: &App) -> Option<u64> {
    cx.try_global::<GrepMemory>().and_then(|memory| memory.1)
}

/// Notes which document the search that starts now reads (`None`: a search of files).
pub(crate) fn remember_window(cx: &mut App, window: Option<u64>) {
    let settings = remembered(cx);
    cx.set_global(GrepMemory(settings, window));
}

/// The text of the clipboard for クリップボードの内容で置換 (`MyGetClipboardData` in
/// `CGrepAgent::DoGrep`), or `None` when there is none. A copy of a row ends with a line break
/// (the line ending of the result window, CR LF, is added if it has none).
pub(crate) fn clipboard_replacement(cx: &mut App) -> Option<String> {
    let data = GpuiClipboard(cx).get()?;
    if data.text.is_empty() {
        return None;
    }
    let mut text = data.text;
    if data.kind == ClipKind::Line && !text.ends_with(['\r', '\n']) {
        text.push_str("\r\n");
    }
    Some(text)
}

/// The events of a `-GREPDLG` launch that wait for the dialog of the window. The window owns the task: it ends
/// with the window (the wait only matters while the window lives).
#[derive(Default)]
enum LaunchEvents {
    #[default]
    None,
    /// The dialog is open. The launch tells the plugins `DocumentOpen` of the Grep itself, in its own place in
    /// the order (`plugin_events::start_after_grep`), so the Grep that the dialog starts does not tell it.
    /// `panel`: the dialog of the launch. It is told apart from another Grep dialog that opens later (a new panel
    /// is another entity), so the wait is for this one only.
    Waiting {
        task: gpui::Task<()>,
        panel: Option<gpui::EntityId>,
    },
    /// The dialog is gone; the task goes on to tell the events (it must not be dropped before it ends).
    /// `started_here`: the Grep of the dialog started in this window and left its `DocumentOpen` to the launch.
    /// It is recorded by the step that ends the wait, not worked out again later from the state of the window
    /// (a Grep that the user starts meanwhile is not the dialog's).
    Settled {
        _task: gpui::Task<()>,
        started_here: bool,
    },
}

/// The events of a new window that a Grep fills (`CNormalProcess.cpp`): after the search, `EditorStart` and then
/// `DocumentOpen`. The window was made with its `EditorStart` deferred.
fn tell_events_after_grep(
    handle: gpui::AnyWindowHandle,
    target: &gpui::Entity<EditorView>,
    cx: &mut gpui::App,
) {
    let weak = target.downgrade();
    handle
        .update(cx, |_, window, app| {
            // Detached on purpose: it holds the window's view weakly and ends when the search is over or the
            // window is gone.
            window
                .spawn(app, async move |cx| {
                    crate::plugin_events::start_after_grep(&weak, false, cx).await;
                })
                .detach();
        })
        .ok();
}

/// What a window knows about Grep.
#[derive(Default)]
pub struct GrepWindow {
    /// The key of the Grep whose result the window shows (`m_bGrepMode` and `m_szGrepKey`); a
    /// window that has one is a Grep window.
    key: Option<String>,
    /// The flag that stops the search that is running.
    pub(super) running: Option<Arc<AtomicBool>>,
    /// The macro of タイプ変更後 runs before a search that is about to begin here: the window is
    /// taken, as if the search ran.
    starting: bool,
    /// The launch of `-GREPDLG` and its wait for this window's dialog.
    launch: LaunchEvents,
    /// The file being searched and the hits so far, for the bar that stops the search.
    progress: Option<(String, usize)>,
    /// The line where the result of the search that runs (or ran last) begins.
    start_line: usize,
    /// The result is shown while the search runs (`SetDrawSwitch` in `CGrepAgent::DoGrep`, from
    /// `m_bGrepRealTimeView`; the check box of the cancel dialog changes it while the search
    /// runs).
    real_time: bool,
    /// The result that is not written yet because `real_time` is off, up to [`HELD_LIMIT`].
    /// Sakura writes it as it comes and only stops drawing; the text is the same when the search
    /// ends.
    held: String,
    /// The document a Grep 置換 of a window's text replaces in: its id and the version that the
    /// search read. Set when the search begins, taken when the edits come.
    pub(super) replace_target: Option<(u64, u64)>,
    /// The edits of a Grep 置換 of a window were not made (the document changed). Told when the search
    /// ends: the text of the result that comes after would clear a notice set earlier.
    pub(super) replace_refused: bool,
    /// The dialog, while it is open.
    pub(crate) panel: Option<Entity<GrepPanel>>,
}

impl GrepWindow {
    /// The document was replaced (the file was closed): it is not a Grep result any more
    /// (`m_bGrepMode` is cleared). A search that is running keeps the window, which cannot be
    /// closed meanwhile.
    pub(crate) fn forget_result(&mut self) {
        if self.running.is_none() {
            self.key = None;
        }
    }

    /// Whether the window shows the result of a Grep.
    pub fn is_grep(&self) -> bool {
        self.key.is_some()
    }

    /// Whether a search is running in the window.
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }
}

/// What the search tells the window.
pub(super) enum Event {
    /// A piece of the result.
    Text(String),
    /// The file being searched and the hits so far.
    Progress(String, usize),
    /// The edits of a Grep 置換 of the text of a window, to make in the document that was read.
    Replaced(Vec<AppliedEdit>, Vec<TextShift>),
    /// The last line, with the number the engine counted.
    Count(usize, bool),
    /// The end.
    Done(Result<Outcome, GrepError>),
}

/// The sink that sends to the window. A closed window stops the search.
struct ChannelSink {
    sender: async_channel::Sender<Event>,
    cancel: Arc<AtomicBool>,
    last_progress: Instant,
}

impl ChannelSink {
    fn send(&self, event: Event) {
        if self.sender.send_blocking(event).is_err() {
            self.cancel.store(true, Ordering::Relaxed);
        }
    }
}

impl Sink for ChannelSink {
    fn write(&mut self, text: &str) {
        self.send(Event::Text(text.to_owned()));
    }

    fn replaced(&mut self, edits: Vec<AppliedEdit>, shifts: Vec<TextShift>) {
        self.send(Event::Replaced(edits, shifts));
    }

    fn count(&mut self, hits: usize, replace: bool) {
        self.send(Event::Count(hits, replace));
    }

    fn progress(&mut self, file: &str, hits: usize) {
        if self.last_progress.elapsed() >= PROGRESS_INTERVAL {
            self.last_progress = Instant::now();
            self.send(Event::Progress(file.to_owned(), hits));
        }
    }
}

/// The key as the title shows it: at most 32 UTF-16 code units, then `...`
/// (`CSakuraEnvironment::ExpandParameter`, `$h`).
pub fn title_key(key: &str) -> String {
    let cut = super::format::truncate_utf16(key, 32);
    if cut.len() < key.len() {
        format!("{cut}...")
    } else {
        cut.to_owned()
    }
}

impl EditorView {
    /// Whether the window shows the result of a Grep.
    pub fn is_grep_window(&self) -> bool {
        self.grep.is_grep()
    }

    /// Whether a Grep is running in the window.
    pub fn is_grep_running(&self) -> bool {
        self.grep.is_running()
    }

    /// A Grep runs in the window, or is about to (a macro of the type change goes first).
    pub(crate) fn grep_busy(&self) -> bool {
        self.grep.is_running() || self.grep.starting
    }

    /// The key the window searched for, or none for a window that is not a Grep window.
    pub(crate) fn grep_key(&self) -> Option<&str> {
        self.grep.key.as_deref()
    }

    /// The text of a Grep window's tab, `【Grep】key`.
    pub(crate) fn grep_title(&self) -> Option<String> {
        self.grep
            .key
            .as_deref()
            .map(|key| format!("{}{}", grep_mark(matsu_i18n::language()), title_key(key)))
    }

    /// For tests of what a running search changes in the window: a search that never ends.
    #[cfg(test)]
    pub(crate) fn pretend_grep_running(&mut self, cx: &mut Context<Self>) {
        self.grep.key = Some(String::new());
        self.grep.running = Some(Arc::new(AtomicBool::new(false)));
        cx.notify();
    }

    #[cfg(test)]
    pub(crate) fn stop_pretending_grep(&mut self, cx: &mut Context<Self>) {
        self.grep.running = None;
        cx.notify();
    }

    /// Stops the Grep that is running (the cancel button).
    pub fn stop_grep(&mut self, cx: &mut Context<Self>) {
        if let Some(cancel) = &self.grep.running {
            cancel.store(true, Ordering::Relaxed);
            cx.notify();
        }
    }

    /// Whether `Command_GREP` writes the result here: this is a Grep window that is not
    /// searching, or an untitled window without changes.
    pub(crate) fn grep_output_here(&self, cx: &App) -> bool {
        if self.grep.is_running() || self.grep.starting {
            return false;
        }
        let shared = self.document.read(cx);
        // A window in view mode refuses the text of the result.
        !shared.view_mode()
            && (self.grep.is_grep() || (shared.path().is_none() && !shared.model().is_modified()))
    }

    /// Runs a Grep. The result goes to this window when Sakura would write it here (unless
    /// `new_window`), else to a new window. A wrong condition is told in a box, in this window,
    /// and nothing starts. Returns whether the search started.
    pub fn start_grep(
        &mut self,
        info: GrepInfo,
        new_window: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.start_grep_in(info, new_window, true, window, cx)
    }

    /// [`start_grep`](Self::start_grep). `command`: the Grep is the command `F_GREP` (the dialog,
    /// a key, a macro) and not the `-GREPMODE` of the command line, which calls `DoGrep` directly.
    /// Only the command gives an empty window the type `grepout` and runs the macro of
    /// タイプ変更後 (`Command_GREP` calls `OnChangeType`).
    pub(crate) fn start_grep_in(
        &mut self,
        mut info: GrepInfo,
        new_window: bool,
        command: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // 「この編集中のテキストから検索する」: the document is taken now, here, because only the
        // windows can reach the documents (`GetHwndTitle`).
        if let Some(id) = parse_window_token(&info.file) {
            match id.and_then(|id| self.window_source(id, cx)) {
                Some(source) => info.window = Some(source),
                // The window is gone: the search writes "HWND handle error." to the result, as
                // `DoGrep` does.
                None => info.window_gone = true,
            }
        }
        if let Err(error) = engine::check(&info) {
            self.grep_error_box(&error, window, cx);
            return false;
        }
        // A Grep 置換 of the text of this very document cannot write its result here: the text the
        // search read would change under it (and the edits would be refused). The result goes to a
        // window of its own, as for a document with changes.
        let replaces_here = info.replace.is_some()
            && info
                .window
                .as_ref()
                .is_some_and(|w| w.id == self.document.entity_id().as_u64());
        if !new_window && !replaces_here && self.grep_output_here(cx) {
            // Whether `DocumentOpen` follows is decided now, before the macro of タイプ変更後 takes the window:
            // the Grep is the user's (or a macro's) as it starts, not as the macro ends.
            let claimed = command && self.claim_launch_grep();
            let tells_open = command && !claimed && self.document_open_due(cx);
            if command
                && self.use_grep_type(cx)
                && self.run_auto_macro(crate::macros::Auto::TypeChanged, None, window, cx)
            {
                // The macro of タイプ変更後 goes on beside the window (a script, or a key macro
                // that waits for a dialog): the search begins when it has ended, as in Sakura,
                // where the call does not return before. (The macro cannot have been started by
                // a call that waits for this: a window with a macro refuses a second one.)
                self.grep.starting = true;
                cx.spawn(async move |this, cx| {
                    while this
                        .read_with(cx, |view, _| view.macros.is_suspended())
                        .unwrap_or(false)
                    {
                        cx.background_executor()
                            .timer(Duration::from_millis(50))
                            .await;
                    }
                    this.update(cx, |view, cx| {
                        view.grep.starting = false;
                        view.begin_grep(info, cx);
                    })
                    .ok();
                })
                .detach();
                if tells_open {
                    self.tell_document_open_after_grep(window, cx);
                }
                return true;
            }
            self.begin_grep(info, cx);
            if tells_open {
                self.tell_document_open_after_grep(window, cx);
            }
            return true;
        }
        // The result goes to a new tab of this window in tab mode, else to a new window
        // (`OpenNewEditor`). The tab changes the panes of this window, which hold this view, so it
        // is made after the command ends.
        let from = window.window_handle();
        if crate::tabs::settings::current(cx).bound() && !new_window {
            // A macro that called this waits for the tab to be made and the search to begin.
            let tracked = crate::macros::track(cx);
            let tells_open = self.new_target_events_due(command, cx);
            window.defer(cx, move |window, app| {
                let _tracked = tracked;
                let opened = crate::tabs::flows::open_document(
                    app,
                    Some(window),
                    from,
                    false,
                    SharedDocument::empty(),
                    None,
                );
                if let Ok((_, target)) = opened {
                    target.update(app, |view, cx| {
                        view.use_grep_type(cx);
                        view.begin_grep(info, cx);
                    });
                    // A tab gets `DocumentOpen` only: MATSU tells `EditorStart` to a window, and the window
                    // has had it (a file opened in a tab is told the same way).
                    if tells_open {
                        let weak = target.downgrade();
                        // Detached on purpose: it holds the tab weakly and ends when the search is over or
                        // the tab is gone.
                        window
                            .spawn(app, async move |cx| {
                                crate::plugin_events::document_open_after_grep(&weak, cx).await;
                            })
                            .detach();
                    }
                }
            });
            return true;
        }
        // The new window has its events after the search, as the `-GREPMODE` process of Sakura has
        // (`CNormalProcess.cpp`: `DoGrep`, `EditorStart`, `DocumentOpen`): its `EditorStart` waits for the search.
        let tells_events = self.new_target_events_due(command, cx);
        if tells_events {
            crate::file_ops::start_options::defer_editor_start(cx);
        }
        let opened = open_editor_window(cx, SharedDocument::empty(), None);
        crate::file_ops::start_options::take_deferred_editor_start(cx);
        match opened {
            Ok(handle) => {
                let target = editors(cx)
                    .into_iter()
                    .find(|(h, _)| *h == handle)
                    .map(|(_, view)| view);
                if let Some(target) = target {
                    target.update(cx, |view, cx| {
                        view.use_grep_type(cx);
                        view.begin_grep(info, cx);
                    });
                    if tells_events {
                        tell_events_after_grep(handle, &target, cx);
                    }
                    true
                } else {
                    false
                }
            }
            Err(error) => {
                self.notice = Some(tr!("grep-no-result-window", reason = error.to_string()));
                cx.notify();
                false
            }
        }
    }

    /// The launch of `-GREPDLG` takes the events of this window: `task` waits for the dialog and tells them.
    pub(crate) fn hold_launch_events(&mut self, task: gpui::Task<()>) {
        let panel = self.grep.panel.as_ref().map(gpui::Entity::entity_id);
        self.grep.launch = LaunchEvents::Waiting { task, panel };
    }

    /// Whether the dialog of the launch is gone: it is not the panel of the window any more (closed, or
    /// another dialog took the place; a Grep dialog that opens later is another panel).
    fn launch_dialog_gone(&self) -> bool {
        match &self.grep.launch {
            LaunchEvents::Waiting { panel, .. } => {
                panel.is_none() || self.grep.panel.as_ref().map(gpui::Entity::entity_id) != *panel
            }
            _ => false,
        }
    }

    /// For the task of the launch: a dialog that went without a Grep of its own (replaced by another dialog)
    /// settles the launch, so the wait is led by the recorded state and not by whether some Grep panel is open.
    pub(crate) fn settle_launch_if_dialog_gone(&mut self) {
        if self.launch_dialog_gone() {
            self.settle_launch(false);
        }
    }

    /// Whether the launch still waits for its dialog.
    pub(crate) fn launch_waits(&self) -> bool {
        matches!(self.grep.launch, LaunchEvents::Waiting { .. })
    }

    /// The dialog of the launch is gone and no Grep of it started here (it was cancelled, or went another way:
    /// a window that replaced it): a Grep of this window tells its own `DocumentOpen` again.
    pub(crate) fn release_launch_open(&mut self) {
        self.settle_launch(false);
    }

    /// A waiting launch becomes a settled one, with the outcome. A settled one keeps its task and its outcome
    /// (dropping the task would cancel the events).
    fn settle_launch(&mut self, started_here: bool) {
        if matches!(self.grep.launch, LaunchEvents::Waiting { .. })
            && let LaunchEvents::Waiting { task, .. } = std::mem::take(&mut self.grep.launch)
        {
            self.grep.launch = LaunchEvents::Settled {
                _task: task,
                started_here,
            };
        }
    }

    /// The Grep that starts now is the one of the dialog of the launch (the dialog has just closed with OK):
    /// the launch takes its `DocumentOpen`, and records that the Grep started here (`LaunchEvents::Settled`).
    /// Returns whether it is.
    fn claim_launch_grep(&mut self) -> bool {
        if self.launch_dialog_gone() {
            self.settle_launch(true);
            true
        } else {
            false
        }
    }

    /// Whether the Grep of the dialog of the launch started in this window (see `LaunchEvents::Settled`).
    pub(crate) fn launch_grep_started_here(&self) -> bool {
        matches!(
            self.grep.launch,
            LaunchEvents::Settled {
                started_here: true,
                ..
            }
        )
    }

    /// The launch has told all its events: the window lets go of its task. The last thing the task does.
    pub(crate) fn finish_launch_events(&mut self) {
        self.grep.launch = LaunchEvents::None;
    }

    /// Whether `DocumentOpen` follows the Grep that starts now in this window (`Command_GREP` calls the plugins
    /// after `DoGrep`, `CViewCommander_Grep.cpp`; `CJackManager::InvokePlugins` has no guard of its own).
    ///
    /// Not told (the state is looked at when the Grep starts, not when it ends):
    /// * while the dialog of a `-GREPDLG` launch waits: the launch tells the events of its window in its own
    ///   place (`LaunchEvents`, `claim_launch_grep`);
    /// * a Grep that a macro or a plugin command (or an event handler) starts: MATSU gives no event to what
    ///   one of them does (`Turn::Taken`, `plugin_events`), so a handler of `DocumentOpen` that greps does not
    ///   call itself again.
    fn document_open_due(&self, cx: &Context<Self>) -> bool {
        !matches!(self.grep.launch, LaunchEvents::Waiting { .. })
            && self.event_turn(cx) == crate::macros::plugin_call::Turn::Free
    }

    /// Whether the events of a window or tab that the Grep makes for its result are due: the Grep is the user's
    /// (the command, not a launch), and not one that a macro or a plugin command (or an event handler) starts,
    /// since MATSU gives no event to what those do (`Turn::Taken`), so a handler that greps does not call itself
    /// again. Not led by the wait of a `-GREPDLG` launch: Sakura's launch has its own events whatever its Grep
    /// does with its result, and the new window is another process there.
    fn new_target_events_due(&self, command: bool, cx: &Context<Self>) -> bool {
        command && self.event_turn(cx) == crate::macros::plugin_call::Turn::Free
    }

    /// Tells the plugins `DocumentOpen` when the search of this window is over.
    fn tell_document_open_after_grep(&self, window: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        // Detached on purpose: the task holds the view only weakly and its loop ends when the view is gone
        // or the search is over, so it needs no owner.
        window
            .spawn(cx, async move |cx| {
                crate::plugin_events::document_open_after_grep(&weak, cx).await;
            })
            .detach();
    }

    /// The text of the open document `id` as a search reads it (`GetHwndTitle`,
    /// `CFileLoadOrWnd`): a snapshot with its unsaved changes, and the names the result shows.
    /// `None` if no window has the document any more.
    pub(crate) fn window_source(&self, id: u64, cx: &mut Context<Self>) -> Option<WindowSource> {
        let own = cx.entity_id();
        let (document, grep) = if self.document.entity_id().as_u64() == id {
            (self.document.clone(), self.is_grep_window())
        } else {
            editors(cx).into_iter().find_map(|(_, view)| {
                // this view is being updated: it cannot be read, and it was looked at above
                if view.entity_id() == own {
                    return None;
                }
                let view = view.read(cx);
                (view.document().entity_id().as_u64() == id)
                    .then(|| (view.document().clone(), view.is_grep_window()))
            })?
        };
        let names = crate::file_names::current(cx);
        let shared = document.read(cx);
        let path = shared.path();
        // `GetHwndTitle`: a document with a file is shown by its folder and name; one without
        // (untitled, or the result of a Grep) by `:HWND:[id]` and its title, so that the tag jump
        // finds the window.
        let (folder, name, title) = match path {
            Some(path) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let folder = path
                    .parent()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                (folder, name.clone(), name)
            }
            None => {
                let title = names.name_of(None, shared.untitled_number(), false);
                // A Grep result has so many keys that it is only called (Grep), so that the key
                // does not look like the tag.
                let tag = if grep { "(Grep)" } else { title.as_str() };
                (
                    String::new(),
                    format!("{WINDOW_PREFIX}[{id:016x}]{tag}"),
                    title,
                )
            }
        };
        // While the scan of a huge file runs, the document has only the scanned start of it.
        let scanning = shared.scan_index();
        Some(WindowSource {
            id,
            version: shared.version(),
            document: shared.doc().clone(),
            encoding: shared.file().encoding,
            folder,
            name,
            title,
            scanning,
        })
    }

    /// The box for a mistake in the dialog (`WarningMessage`, `CheckRegexpSyntax`).
    pub(crate) fn grep_dialog_error_box(
        &self,
        error: &DialogError,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = if error.regex {
            crate::search::state::REGEX_ERROR_TITLE.text()
        } else {
            BOX_TITLE
        };
        let answer = crate::boxes::prompt(
            window,
            PromptLevel::Warning,
            title,
            Some(&error.message),
            &[BoxButton::ok()],
            cx,
        );
        crate::macros::keep_box(answer, window, cx);
    }

    /// The settings of a Grep 置換 as the `GrepInfo` of one. With `check` they are checked as the
    /// dialog does (`GetData`); the macro form does not (`CMacro::MakeGrepInfo`), `start_grep`
    /// still refuses a condition that is wrong. A clipboard that has no text is told in a box.
    pub(crate) fn grep_replace_info(
        &self,
        settings: &mut GrepSettings,
        check: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<GrepInfo, CommandError> {
        let clipboard = if settings.paste {
            let Some(text) = clipboard_replacement(cx) else {
                // `ErrorMessage( STR_DLGREPLC_CLIPBOARD )`
                let message = super::panel::NO_CLIPBOARD.text();
                let answer = crate::boxes::prompt(
                    window,
                    PromptLevel::Critical,
                    BOX_TITLE,
                    Some(message),
                    &[BoxButton::ok()],
                    cx,
                );
                crate::macros::keep_box(answer, window, cx);
                return Err(CommandError::BadArgs(message.to_owned()));
            };
            Some(text)
        } else {
            None
        };
        if !check {
            return Ok(settings.replace_info(clipboard));
        }
        settings.check_replace(clipboard).map_err(|error| {
            self.grep_dialog_error_box(&error, window, cx);
            CommandError::BadArgs(error.message)
        })
    }

    /// The box for a condition that is wrong (`ErrorMessage` and `CheckRegexpSyntax`).
    pub(crate) fn grep_error_box(
        &self,
        error: &GrepError,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = match error {
            GrepError::Pattern(_) => crate::search::state::REGEX_ERROR_TITLE.text(),
            _ => BOX_TITLE,
        };
        let answer = crate::boxes::prompt(
            window,
            PromptLevel::Warning,
            title,
            Some(&error.message()),
            &[BoxButton::ok()],
            cx,
        );
        crate::macros::keep_box(answer, window, cx);
    }

    /// An empty window without changes takes the type of the extension `grepout` and keeps it
    /// (`Command_GREP`: `SetDocumentTypeIdx`, `LockDocumentType`, `OnChangeType`). A window that
    /// the Grep opened for its result has the type as well (`-GREPMODE` gives `-TYPE=grepout`).
    /// Returns whether the type was applied.
    fn use_grep_type(&mut self, cx: &mut Context<Self>) -> bool {
        let shared = self.document.read(cx);
        if shared.model().is_modified() || shared.doc().line_count() != 0 {
            return false;
        }
        let index = crate::doc_types::with_user(cx, |user| {
            user.document_types().type_index_for_ext(GREP_TYPE_EXT)
        });
        self.change_type(i64::try_from(index).unwrap_or(0) + 1, cx)
    }

    /// Starts the search with the result in this window. The search runs on a background task;
    /// the window gets the pieces of the result as they come.
    pub(crate) fn begin_grep(&mut self, mut info: GrepInfo, cx: &mut Context<Self>) {
        let prefs = crate::file_ops::prefs::prefs(cx);
        info.mime_decode = prefs.auto_mime_decode;
        info.type_detect = crate::doc_types::with_user(cx, |user| user.grep_type_detect());
        // A file as big as this is opened by ranges, so Grep reads it in order too (ADR-0020).
        info.huge_file_len = Some(prefs.huge_file_len());
        // The key is marked in the result (`m_strCurSearchKey`, `m_bCurSrchKeyMark`).
        self.search.set_options(info.options);
        self.search.set_pattern(&info.key);
        self.search.set_mark(true);
        // The key goes in the history (`CDlgGrep::GetData`, `CNormalProcess` for the command line).
        self.remember_search_key(cx);
        // The type of a Grep window (`grepout`) writes CR LF, as the result does.
        let empty = self.document.read(cx).doc().line_count() == 0;
        if empty {
            let mut defaults = crate::settings::new_document_defaults(cx, None);
            defaults.eol = Eol::CrLf;
            self.document
                .update(cx, |shared, _| shared.set_new_document_defaults(&defaults));
        }
        self.grep.start_line = self
            .document
            .read(cx)
            .doc()
            .end_pos()
            .map_or(0, |pos| pos.line);
        let cancel = Arc::new(AtomicBool::new(false));
        self.grep.replace_target = info
            .window
            .as_ref()
            .filter(|_| info.replace.is_some())
            .map(|w| (w.id, w.version));
        self.grep.key = Some(info.key.clone());
        self.grep.running = Some(cancel.clone());
        self.grep.progress = None;
        self.grep.real_time = crate::search::prefs::prefs(cx).grep_real_time;
        self.grep.held.clear();
        cx.notify();

        // Bounded: a search that finds faster than the window writes waits for it, so that the
        // pieces do not pile up in memory and a stop is not behind a long queue.
        let (sender, receiver) = async_channel::bounded::<Event>(QUEUE_LEN);
        let flag = cancel.clone();
        let task = cx.background_executor().spawn(async move {
            let mut sink = ChannelSink {
                sender: sender.clone(),
                cancel: flag.clone(),
                last_progress: Instant::now() - PROGRESS_INTERVAL,
            };
            let result = engine::run(&info, &flag, &mut sink);
            let _ = sender.send_blocking(Event::Done(result));
        });
        cx.spawn(async move |this, cx| {
            while let Ok(event) = receiver.recv().await {
                let finished = this.update(cx, |view, cx| view.grep_event(event, cx));
                match finished {
                    Ok(false) => {}
                    Ok(true) => break,
                    Err(_) => {
                        // the window is gone
                        cancel.store(true, Ordering::Relaxed);
                        break;
                    }
                }
            }
            task.await;
        })
        .detach();
    }

    /// Takes what the search sends. Returns whether it has ended.
    pub(super) fn grep_event(&mut self, event: Event, cx: &mut Context<Self>) -> bool {
        match event {
            Event::Text(text) => {
                if self.grep.real_time {
                    self.grep_append(&text, cx);
                } else {
                    self.grep.held.push_str(&text);
                    // Bounded: a large result is written in blocks, not kept whole.
                    if self.grep.held.len() >= HELD_LIMIT {
                        self.write_held_result(cx);
                    }
                }
                false
            }
            Event::Progress(file, hits) => {
                self.grep.progress = Some((file, hits));
                cx.notify();
                false
            }
            Event::Replaced(edits, shifts) => {
                self.replace_in_window(&edits, &shifts, cx);
                false
            }
            Event::Count(hits, replace) => {
                // The edits of a window may have been refused: the count is of what was made.
                let hits = if self.grep.replace_refused { 0 } else { hits };
                let line = if replace {
                    super::format::replace_count_line(hits)
                } else {
                    super::format::count_line(hits)
                };
                self.grep_event(Event::Text(line), cx)
            }
            Event::Done(result) => {
                // Whatever the search ended with (also a stop or an error), what it found is shown.
                self.write_held_result(cx);
                self.grep.running = None;
                self.grep.progress = None;
                match result {
                    Ok(_) => {
                        self.finish_grep(cx);
                        if std::mem::take(&mut self.grep.replace_refused) {
                            self.notice = Some(super::replace_window::CHANGED.text().to_owned());
                        }
                    }
                    Err(error) => {
                        self.notice = Some(error.message());
                    }
                }
                cx.notify();
                true
            }
        }
    }

    /// Writes the result that was held back.
    fn write_held_result(&mut self, cx: &mut Context<Self>) {
        let held = std::mem::take(&mut self.grep.held);
        if !held.is_empty() {
            self.grep_append(&held, cx);
        }
    }

    /// Whether the result is shown while the search runs.
    #[cfg(test)]
    pub(crate) fn grep_real_time(&self) -> bool {
        self.grep.real_time
    }

    /// The check box 「リアルタイム表示」 of the bar that stops the search (`ApplyRealTimeView`):
    /// turned on, the result so far is written at once.
    pub(crate) fn set_grep_real_time(&mut self, on: bool, cx: &mut Context<Self>) {
        self.grep.real_time = on;
        if on {
            self.write_held_result(cx);
        }
        cx.notify();
    }

    /// `AddTail`: adds the text at the end of the document. The caret stays where it was.
    fn grep_append(&mut self, text: &str, cx: &mut Context<Self>) {
        for attempt in 0..2 {
            let result = self.run_with(cx, |c| -> Result<(), CommandError> {
                let end = c.doc().end_pos()?;
                c.begin_block();
                let result = c.replace(end, end, text);
                c.end_block();
                result.map(|_| ())
            });
            if result.is_ok() {
                return;
            }
            if attempt == 0 {
                // A box selection refuses to be edited around: end it, and write again.
                let caret = self.cursor.caret();
                self.run_with(cx, |c| c.move_caret(caret, false)).ok();
            }
        }
        // View mode, turned on while the search runs.
        self.notice = Some(tr!("grep-result-not-written").to_owned());
        cx.notify();
    }

    /// The end of a search: the caret goes back to where the result begins and the text counts as
    /// not changed (`DoGrep`).
    fn finish_grep(&mut self, cx: &mut Context<Self>) {
        let start = Pos::new(self.grep.start_line, 0);
        self.run_with(cx, |c| c.move_caret(start, false)).ok();
        let cursor = self.cursor.clone();
        self.document.update(cx, |shared, _| {
            shared.parts_mut().0.mark_saved(&cursor);
        });
        self.ensure_caret_visible(cx);
    }

    /// The bar over the window that shows the search and stops it (the cancel dialog of Sakura:
    /// the file, the hits and the button).
    pub(crate) fn grep_progress_bar(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.grep.is_running() {
            return None;
        }
        let (file, hits) = self.grep.progress.clone().unwrap_or_default();
        Some(
            div()
                .id("grep-progress")
                .absolute()
                .occlude()
                .bottom(px(8.))
                .right(px(24.))
                .p_2()
                .gap_2()
                .flex()
                .items_center()
                .bg(rgb(0xf6f6f6))
                .text_color(rgb(0x1e1e1e))
                .text_size(px(13.))
                .border_1()
                .border_color(rgb(0xb0b0b0))
                .rounded_md()
                .shadow_md()
                .child(tr!("grep-progress", hits = hits, file = file))
                .child(
                    Checkbox::new("grep-real-time")
                        .whole_label(tr!("grep-real-time"))
                        .checked(self.grep.real_time)
                        .on_click(cx.listener(|view, checked: &bool, _, cx| {
                            view.set_grep_real_time(*checked, cx);
                        })),
                )
                .child(
                    Button::new("grep-stop")
                        .labelled(tr!("grep-stop"))
                        .on_click(cx.listener(|view, _, _, cx| view.stop_grep(cx))),
                ),
        )
    }
}
