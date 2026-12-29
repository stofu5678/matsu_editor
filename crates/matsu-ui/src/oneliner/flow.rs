//! What running a one-liner does in the window (ADR-0029). Sakura has nothing like it; the nearest thing is 外部コマンド実行
//! (`crate::exec::flow`), whose box, whose guard against two runs and whose way of reading the selection are used
//! here.
//!
//! # The input
//!
//! The selection, or the whole document when nothing is selected, goes to the standard input with the line breaks made
//! LF (`matsu_core::oneliner::feed_lf`); the document is read by lines, never made into one string.
//!
//! A box selection is handled as 外部コマンド実行 handles it: the text of the box (one line for each row) is the input,
//! and when the result replaces it the box is deleted and the result is inserted at the caret once, not into every
//! row. For 次の行に入れる the result goes after the last row of the box.
//!
//! # While it runs
//!
//! The box 「コマンド実行中・・・」 of 外部コマンド実行 covers the view and has the keys, so nothing is typed into the text
//! meanwhile. キャンセル (or Escape) stops the process and the processes it started, and nothing changes. The box owns
//! that stop: it also ends the process when its window closes and when the app ends (`crate::exec::running`);
//! until the box is there, [`super::starting`] does it for the end of the app.
//!
//! What the window, the document and its version are is looked at again after every wait: a window that is gone ends
//! the run, and a document that changed in spite of the box, or was replaced, gets nothing and the output window
//! says so.
//!
//! # The end
//!
//! | what happened | the document | where it is said |
//! |---|---|---|
//! | exit code 0, 置き換える / 次の行に入れる | the result, one undo step, the new text selected | stderr, if any: the output window |
//! | exit code 0, アウトプットに出す | as it was | the result and stderr: the output window |
//! | exit code not 0 | as it was | the code and stderr (for an AI the standard output too): the output window |
//! | キャンセル | as it was | the status bar |
//! | cannot start, cannot be written for `cmd`, too large, cannot be read | as it was | a message box, as 外部コマンド実行 tells a command that cannot start |
//!
//! The line breaks of the result are made the ones of the document.
//!
//! # Sending to a generative AI (ADR-0030, ADR-0035)
//!
//! A destination of `[AI]` run in mode a (`crate::ai_send`) goes through the same flow with three more steps. Its
//! place of the result 「ログのタブだけ」 is [`OutputTo::OutputWindow`] here, but the output window stays untouched
//! when the run succeeds: the answer is in the log. A one-liner of `[OneLiner]` never takes these steps: a slot
//! that is still marked `AI=1` is refused ([`run_slot`]).
//!
//! 1. Before anything starts, when `AskBeforeSend[nnn]` is 1, the confirmation window (`ask_ai_confirm`) shows what
//!    would be sent: the same range as the input. 「送らない」, Escape or closing the window runs nothing and changes
//!    nothing (the status bar says so, and the log has a record that nothing was sent). 「送る」 with
//!    「次から聞かない」 writes `AskBeforeSend[nnn]=0` of `[AI]`. The state is looked at again after the wait.
//! 2. The working folder is a new, empty folder for each run ([`workdir`]), removed when the run ends.
//! 3. The log tab (`crate::ai_log`) gets a record before the process starts, and the end of the run completes it,
//!    whatever the end is.
//!
//! Mode b (`F_AI_ASK`, [`run_ask`]) goes through the same steps with one difference at the first: the window of
//! `crate::ai_ask` takes the place of the confirmation, so it asks for the instruction and the destination too, and
//! it is shown whatever `AskBeforeSend[nnn]` says. What goes to the standard input is the instruction, a blank line
//! and `---`, then the same text as in mode a (`matsu_core::ai_send::instruction_head`); the log has the instruction.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Local;
use gpui::{App, AsyncWindowContext, Context, PromptLevel, WeakEntity, Window};
use matsu_commands::command::{CommandError, Result as CommandResult};
use matsu_commands::context::CommandContext;
use matsu_commands::convert::datetime::{
    Clock, DEFAULT_DATE_PICTURE, DEFAULT_TIME_PICTURE, SystemClock, format_date, format_time,
};
use matsu_config::settings::ai::{AiDestinations, AiOutput};
use matsu_config::settings::oneliner::OutputTo;
use matsu_core::ai_send::{TextPreview, instruction_head};
use matsu_core::buffer::{Document, Pos};
use matsu_core::encoding::Eol;
use matsu_core::exec::header_text;
use matsu_core::oneliner::{OUTPUT_CAP_BYTES, feed_lf, for_next_line, for_replace};
use matsu_i18n::tr;
use matsu_oneliner::{Event, Finished, Input, OutputKind, Request, RunError, StartError, TextFor};

use crate::ai_ask::Asked;
use crate::ai_confirm::{Answer, Request as ConfirmRequest};
use crate::ai_log::{self, Kept, RecordHandle, Sending};
use crate::ai_send::Target;
use crate::exec::flow::exit_code_text;
use crate::file_ops::ask::tell;
use crate::file_ops::start as spawn_flow;
use crate::view::EditorView;

use super::starting::start_run;
use super::workdir::WorkDir;

/// How often the end of the process is looked for when it has not ended (as 外部コマンド実行 does).
const POLL: Duration = Duration::from_millis(15);

/// What to run: one line and where its result goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Job {
    pub line: String,
    pub output: OutputTo,
    /// The destination, when this sends to a generative AI (a destination of `[AI]`, mode a). `None` for every
    /// one-liner.
    pub ai: Option<AiSlot>,
}

/// What the flow needs of a destination of `[AI]` (ADR-0030, ADR-0035).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AiSlot {
    /// The number of the destination, to write `AskBeforeSend` back.
    pub index: usize,
    /// The name shown in the confirmation window and the log.
    pub name: String,
    /// `AskBeforeSend[nnn]`: the confirmation window comes first.
    pub ask: bool,
    /// Mode b (ADR-0035, 4): the instruction (trimmed, in LF) that goes before the target text on the standard input.
    /// `None` is mode a, where the text goes alone. Mode b has been confirmed in its own window (`crate::ai_ask`), so
    /// `ask` is false for it.
    pub instruction: Option<String>,
}

/// What is read from the window before the process starts.
struct Prepared {
    source: Source,
    editable: bool,
    doc: Document,
    /// The document that was read and its version, to see that nothing changed it while the process ran.
    generation: u64,
    version: u64,
    folder: Option<PathBuf>,
    eol: Eol,
    /// `[Terminal]` `Shell=` as it is now.
    shell: String,
}

impl Prepared {
    /// What the words of the windows and of the log call the text.
    fn target(&self) -> Target {
        match &self.source {
            Source::Whole => Target::Document,
            Source::Range(..) | Source::Box { .. } => Target::Selection,
        }
    }

    /// There is nothing to send: the document is empty and nothing is selected, or the box has no text. (A range
    /// selection is never empty.)
    fn target_is_empty(&self) -> bool {
        match &self.source {
            Source::Whole => self.doc.end_pos().is_ok_and(|end| end == Pos::new(0, 0)),
            Source::Range(from, to) => from == to,
            Source::Box { text, .. } => text.is_empty(),
        }
    }
}

/// The text that goes to the standard input.
enum Source {
    /// Nothing is selected: the whole document.
    Whole,
    Range(Pos, Pos),
    /// A box: its text, and the corners of the selection (the first one is the smaller).
    Box {
        text: String,
        selection: (Pos, Pos),
    },
}

/// Whether the text of the document of `view` can be changed: not in view mode, not a file that cannot be written
/// (`uneditable_if_unwritable`), not the scanned start of a big file. The same as what the commands refuse
/// (`EditorView::run_with`).
pub(crate) fn can_edit(view: &EditorView, cx: &App) -> bool {
    let shared = view.document().read(cx);
    let uneditable = crate::file_ops::prefs::prefs(cx).uneditable_if_unwritable;
    !(shared.view_mode() || shared.locked_by_unwritable(uneditable) || shared.is_partial())
}

/// `F_ONELINER_0 + index`: runs one-liner `index` of the settings. A slot with no command does nothing but say so
/// (a key or a macro can name any slot), and so does a one-liner that needs a document that can be edited when it
/// cannot be: nothing is run and the macro goes on, as for the other commands that are refused.
pub(crate) fn run_slot(
    view: &mut EditorView,
    index: usize,
    window: &mut Window,
    cx: &mut Context<EditorView>,
) -> CommandResult {
    let table = super::table(cx);
    let Some(one) = table.get(index).filter(|one| one.is_registered()) else {
        view.notice = Some(tr!("oneliner-not-registered", number = index));
        cx.notify();
        return Ok(());
    };
    // A slot that the move to `[AI]` could not take (ADR-0035, 6, step 4) must not run as a one-liner: it would send
    // without the confirmation.
    if one.is_ai_marked() {
        view.notice = Some(tr!("oneliner-ai-slot").to_owned());
        cx.notify();
        return Ok(());
    }
    run_job(
        view,
        Job {
            line: one.command.clone(),
            output: one.output,
            ai: None,
        },
        window,
        cx,
    )
}

/// What the status bar says when `job` would change a document that cannot be changed.
fn not_editable_text(ai: bool) -> &'static str {
    if ai {
        tr!("ai-send-cannot-edit")
    } else {
        tr!("oneliner-cannot-edit")
    }
}

/// Starts the flow of `job`; a macro that called it waits until the flow has ended.
pub(crate) fn run_job(
    view: &mut EditorView,
    job: Job,
    window: &mut Window,
    cx: &mut Context<EditorView>,
) -> CommandResult {
    if job.output != OutputTo::OutputWindow && !can_edit(view, cx) {
        view.notice = Some(not_editable_text(job.ai.is_some()).to_owned());
        cx.notify();
        return Ok(());
    }
    spawn_flow(window, cx, async move |view, cx| {
        run(&view, cx, job).await;
    });
    Ok(())
}

/// Reads what the process needs from the window.
fn prepare(view: &mut EditorView, cx: &mut Context<EditorView>) -> Prepared {
    let editable = can_edit(view, cx);
    let is_box = view.cursor().is_box() && view.cursor().has_selection();
    let selection = view.cursor().selection();
    let source = match (is_box, selection) {
        (true, Some(selection)) => {
            let text = view
                .run_with(cx, |c| c.box_text_with_eol("\n"))
                .ok()
                .flatten()
                .unwrap_or_default();
            Source::Box { text, selection }
        }
        (false, Some((from, to))) => Source::Range(from, to),
        _ => Source::Whole,
    };
    let shared = view.document().read(cx);
    let folder = shared
        .path()
        .and_then(std::path::Path::parent)
        .filter(|dir| dir.is_dir())
        .map(PathBuf::from)
        .or_else(crate::terminal::home_dir);
    Prepared {
        source,
        editable,
        doc: shared.doc().clone(),
        generation: shared.generation(),
        version: shared.version(),
        folder,
        eol: shared.new_line(),
        shell: crate::terminal::settings::current(cx).shell,
    }
}

/// The text for the standard input, read from the snapshot that [`prepare`] took. Mode b has the instruction, a blank
/// line and `---` before the text (`matsu_core::ai_send::instruction_head`); the text is not changed by it.
fn input_of(prepared: &Prepared, ai: Option<&AiSlot>) -> Input {
    let text = text_input_of(prepared);
    let head = ai
        .and_then(|ai| ai.instruction.as_deref())
        .and_then(|instruction| instruction_head(instruction).ok());
    match head {
        Some(head) => Arc::new(move |sink| if sink(&head) { text(sink) } else { Ok(()) }),
        None => text,
    }
}

/// The target text for the standard input.
fn text_input_of(prepared: &Prepared) -> Input {
    match &prepared.source {
        Source::Box { text, .. } => {
            let text = text.clone();
            Arc::new(move |sink| {
                if !text.is_empty() {
                    sink(&text);
                }
                Ok(())
            })
        }
        Source::Range(from, to) => feed_input(prepared.doc.clone(), Some((*from, *to))),
        Source::Whole => feed_input(prepared.doc.clone(), None),
    }
}

fn feed_input(doc: Document, range: Option<(Pos, Pos)>) -> Input {
    Arc::new(move |sink| feed_lf(&doc, range, |piece| sink(piece)).map_err(|e| e.to_string()))
}

/// The date and time as the output window's header shows them.
fn now_texts() -> (String, String) {
    let now = SystemClock.now();
    (
        format_date(&now, DEFAULT_DATE_PICTURE.text()),
        format_time(&now, DEFAULT_TIME_PICTURE.text()),
    )
}

/// Runs the one-liner and waits for it, with the window usable but for the text, which the box covers.
pub(crate) async fn run(view: &WeakEntity<EditorView>, cx: &mut AsyncWindowContext, job: Job) {
    let Some((login_path, prepared)) = read_window(view, cx).await else {
        return;
    };
    if job.output != OutputTo::OutputWindow && !prepared.editable {
        say(view, cx, not_editable_text(job.ai.is_some()));
        return;
    }
    if job.ai.is_some() && prepared.target_is_empty() {
        say(view, cx, tr!("ai-send-no-text"));
        return;
    }
    if !reserve(view, cx) {
        tell_busy(cx).await;
        return;
    }
    execute(view, cx, job, prepared, login_path).await;
}

/// What the run needs of the window before anything is asked: the `PATH` of the login shell and the text.
async fn read_window(
    view: &WeakEntity<EditorView>,
    cx: &mut AsyncWindowContext,
) -> Option<(Option<std::ffi::OsString>, Prepared)> {
    // The `PATH` of the login shell (macOS started from Finder or the Dock), waited for off the thread of the window
    // and before the text is read, as 外部コマンド実行 does: then the text that is sent and the place the result goes
    // into are from the same moment.
    let login_path = if matsu_platform::login_path::is_pending() {
        cx.background_executor()
            .spawn(async { matsu_platform::login_path::wait() })
            .await
    } else {
        matsu_platform::login_path::get()
    };
    let prepared = view
        .update_in(cx, |view, _window, cx| prepare(view, cx))
        .ok()?;
    Some((login_path, prepared))
}

/// `F_AI_ASK` (mode b, ADR-0035, 4): opens the window where the instruction is typed and the destination chosen, and
/// when 「送る」 is pressed runs the destination on the instruction and the target text. Whatever else happens, nothing
/// is sent. A macro that called it waits until the flow has ended.
pub(crate) fn run_ask(
    _view: &mut EditorView,
    window: &mut Window,
    cx: &mut Context<EditorView>,
) -> CommandResult {
    spawn_flow(window, cx, async move |view, cx| {
        ask_and_run(&view, cx).await;
    });
    Ok(())
}

/// The destinations that the window of mode b offers: those with a command, and, when the result goes into the
/// document, only if the document can be edited.
fn ask_destinations(table: &AiDestinations, editable: bool) -> Vec<crate::ai_ask::Destination> {
    table
        .slots
        .iter()
        .enumerate()
        .filter(|(_, d)| d.is_registered() && (editable || d.output == AiOutput::LogOnly))
        .map(|(index, d)| crate::ai_ask::Destination {
            index,
            name: d.title().to_owned(),
            command_line: d.command.clone(),
        })
        .collect()
}

/// The flow of mode b: the window, then the same run as mode a.
async fn ask_and_run(view: &WeakEntity<EditorView>, cx: &mut AsyncWindowContext) {
    let Some((login_path, prepared)) = read_window(view, cx).await else {
        return;
    };
    let table = cx
        .update(|_, app| crate::ai_send::table(app))
        .unwrap_or_default();
    let destinations = ask_destinations(&table, prepared.editable);
    if destinations.is_empty() {
        let text = if table.slots.iter().any(|d| d.is_registered()) {
            not_editable_text(true)
        } else {
            tr!("ai-send-no-destination")
        };
        say(view, cx, text);
        return;
    }
    if prepared.target_is_empty() {
        say(view, cx, tr!("ai-send-no-text"));
        return;
    }
    if !reserve(view, cx) {
        tell_busy(cx).await;
        return;
    }
    let material = match material_preview(&prepared) {
        Ok(material) => material,
        Err(why) => {
            release(view, cx);
            tell(
                cx,
                PromptLevel::Warning,
                &tr!("ai-send-cannot-read", reason = why),
                None,
            )
            .await;
            return;
        }
    };
    let asked = view.update_in(cx, |view, window, cx| {
        let request = crate::ai_ask::Request {
            material,
            target: prepared.target(),
            initial: crate::ai_ask::initial_destination(
                &destinations,
                crate::ai_ask::history::last_destination(cx),
            ),
            history: crate::ai_ask::history::items(cx),
            destinations,
        };
        view.ask_ai_instruction(request, window, cx)
    });
    let asked = match asked {
        Ok(wait) => wait.await,
        // the window is gone
        Err(_) => return,
    };
    let chosen = match asked {
        Asked::Send(chosen) => chosen,
        Asked::DontSend => {
            release(view, cx);
            say(view, cx, tr!("ai-send-declined"));
            return;
        }
        Asked::NotShown => {
            release(view, cx);
            say(view, cx, tr!("ai-send-not-shown"));
            return;
        }
    };
    let Some(destination) = table.get(chosen.index).filter(|d| d.is_registered()) else {
        release(view, cx);
        say(view, cx, tr!("ai-send-changed"));
        return;
    };
    let job = Job {
        line: destination.command.clone(),
        output: crate::ai_send::output_to(destination.output),
        ai: Some(AiSlot {
            index: chosen.index,
            name: destination.title().to_owned(),
            // the window was the confirmation
            ask: false,
            instruction: Some(chosen.instruction),
        }),
    };
    // After the wait the state is looked at again: the window, and the document that was read.
    let unchanged = view
        .update_in(cx, |view, _window, cx| {
            still_the_same(view, &prepared, &job, cx)
        })
        .unwrap_or(false);
    if !unchanged {
        release(view, cx);
        say(view, cx, tr!("ai-send-changed"));
        return;
    }
    execute(view, cx, job, prepared, login_path).await;
}

/// The run itself, from the reservation on: the confirmation of mode a, the record in the log, the process, the
/// result. The caller has reserved the window ([`reserve`]); every way out releases it.
async fn execute(
    view: &WeakEntity<EditorView>,
    cx: &mut AsyncWindowContext,
    job: Job,
    prepared: Prepared,
    login_path: Option<std::ffi::OsString>,
) {
    // An AI one-liner: the confirmation, the record in the log and its own working folder (ADR-0030).
    let mut began = Instant::now();
    let mut log = None;
    let mut workdir = None;
    if let Some(ai) = &job.ai {
        let Some(handle) = begin_ai(view, cx, &prepared, &job, ai, began).await else {
            return;
        };
        // the time of the run starts when it is approved, not when the window was shown
        began = Instant::now();
        match WorkDir::create() {
            Ok(dir) => workdir = Some(dir),
            Err(error) => {
                let why = tr!("ai-send-no-folder", reason = error.to_string());
                end_log(cx, Some(&handle), || {
                    failed_log(&why, Sending::NotSent, began)
                });
                release(view, cx);
                tell(
                    cx,
                    PromptLevel::Warning,
                    &failure_message(&job.line, &why),
                    None,
                )
                .await;
                return;
            }
        }
        log = Some(handle);
    }

    let request = Request {
        shell: prepared.shell.clone(),
        line: job.line.clone(),
        folder: match &workdir {
            Some(dir) => Some(dir.path().to_owned()),
            None => prepared.folder.clone(),
        },
        input: input_of(&prepared, job.ai.as_ref()),
        // a tool of an AI reads the prompt from its standard input
        text_for: if job.ai.is_some() {
            TextFor::Program
        } else {
            TextFor::Line
        },
        // always the output as it is: `finish` finishes it off for the place of the result
        output: OutputKind::Window,
        path: login_path,
    };
    let Some(started) = start_run(cx, request).await else {
        // the window is gone, and the record with it
        return;
    };
    let until_box = started.until_box;
    let mut run = match started.run {
        Ok(run) => run,
        Err(error) => {
            let why = start_error_text(&error);
            end_log(cx, log.as_ref(), || {
                failed_log(&why, Sending::NotSent, began)
            });
            release(view, cx);
            tell(
                cx,
                PromptLevel::Warning,
                &failure_message(&job.line, &why),
                None,
            )
            .await;
            return;
        }
    };
    let stopper = run.stopper();

    // Nothing awaits between the check and the box: the box is the guard against two runs at once, shared with
    // 外部コマンド実行.
    let line = job.line.clone();
    let opened = view.update_in(cx, {
        let stopper = stopper.clone();
        move |view, window, cx| {
            if view.support.exec_running.is_some() {
                return false;
            }
            view.support.oneliner_starting = false;
            view.open_exec_running(&line, stopper, true, window, cx);
            true
        }
    });
    // from here on the box ends the process with the window and with the app; without a box it is stopped below, before
    // anything else, on this thread
    drop(until_box);
    match opened {
        Ok(true) => {}
        Ok(false) => {
            stopper.stop();
            end_log(cx, log.as_ref(), || {
                failed_log(tr!("oneliner-log-busy"), Sending::Sent, began)
            });
            release(view, cx);
            tell_busy(cx).await;
            return;
        }
        Err(_) => {
            // the window is gone, and the app may end before another thread runs: stopped here
            stopper.stop();
            end_log(cx, log.as_ref(), || {
                failed_log(tr!("oneliner-log-closed"), Sending::Sent, began)
            });
            return;
        }
    }

    let event = loop {
        let event = run.poll(Duration::ZERO);
        // a run that ended by itself is recorded as it ended, whether the editor is there or not
        let ended_by_itself = matches!(&event, Some(Event::Failed(_)))
            || matches!(&event, Some(Event::Finished(f)) if !f.exit.stopped);
        if !ended_by_itself && view.read_with(cx, |_, _| ()).is_err() {
            // The editor is gone (the log may still be open). With its window the box is gone too and has stopped the
            // run. When only the tab was closed, the last frame still holds the box, so the run is stopped here. Its
            // end may be here already: the record says that the document was closed, not that キャンセル was pressed.
            stopper.stop();
            end_log(cx, log.as_ref(), || {
                failed_log(tr!("oneliner-log-closed"), Sending::Sent, began)
            });
            return;
        }
        if let Some(event) = event {
            break event;
        }
        cx.background_executor().timer(POLL).await;
    };

    // The process is over: the log has the end, whatever it was. The answer is the standard output as the command
    // wrote it, whatever the place of the result (the finishing of 置き換える and 次の行に入れる is in `finish`).
    let recorded = end_log(cx, log.as_ref(), || log_end(&event, began));

    let stopped = matches!(&event, Event::Finished(f) if f.exit.stopped);

    // The state is looked at again, in the same step that puts the result in.
    let message = view
        .update_in(cx, |view, window, cx| {
            finish(view, &prepared, &job, event, window, cx)
        })
        .ok()
        .flatten();
    // The box is gone and the result is placed: only now the working folder is removed, so that キャンセル cannot
    // meet a result that is already final.
    if let Some(dir) = workdir {
        cx.background_executor()
            .spawn(async move { dir.remove() })
            .await;
    }
    // Last of all, so that the status of the new selection does not hide it: where the run was recorded. A run that
    // was cancelled or has a message box to tell has its own words.
    if log.is_some() && !stopped && message.is_none() {
        say(view, cx, &recorded_text(recorded));
    }
    if let Some(message) = message {
        tell(cx, PromptLevel::Warning, &message, None).await;
    }
}

/// The steps before the process of an AI one-liner (ADR-0030): asks when the slot says so, and puts the record in
/// the log. Returns the record, or `None` when nothing is to run: the reservation is released and the reason is said
/// (the status bar for a refusal, a message box for a failure).
async fn begin_ai(
    view: &WeakEntity<EditorView>,
    cx: &mut AsyncWindowContext,
    prepared: &Prepared,
    job: &Job,
    ai: &AiSlot,
    began: Instant,
) -> Option<RecordHandle> {
    let started_with = |input: String, input_size: Option<usize>| ai_log::Started {
        name: ai.name.clone(),
        command_line: job.line.clone(),
        // mode a: the text goes as the prompt, with no instruction (ADR-0035, 3); mode b has the instruction
        instruction: ai.instruction.clone(),
        target: prepared.target(),
        input,
        input_size,
        started_at: Local::now(),
    };

    if ai.ask {
        let asked = view.update_in(cx, |view, window, cx| {
            confirm_request(prepared, job, ai)
                .map(|request| view.ask_ai_confirm(request, window, cx))
        });
        let answer = match asked {
            Ok(Ok(wait)) => wait.await,
            Ok(Err(why)) => {
                release(view, cx);
                tell(
                    cx,
                    PromptLevel::Warning,
                    &failure_message(&job.line, &why),
                    None,
                )
                .await;
                return None;
            }
            // the window is gone
            Err(_) => return None,
        };
        // After the wait the state is looked at again: the window, and the document that was read. 「次から聞かない」
        // is the user's own setting, so it is written even when the document changed meanwhile.
        let unchanged = view
            .update_in(cx, |view, _window, cx| {
                if let Answer::Send {
                    dont_ask_again: true,
                } = answer
                {
                    crate::ai_send::store::stop_asking(cx, ai.index, &job.line);
                }
                still_the_same(view, prepared, job, cx)
            })
            .ok()?;
        // why nothing is sent, for the log and for the status bar
        let refused = match answer {
            Answer::Send { .. } => None,
            Answer::DontSend => Some((
                tr!("ai-send-log-declined", button = tr!("ai-confirm-dont-send")),
                tr!("ai-send-declined"),
            )),
            Answer::NotShown => Some((
                tr!("ai-send-not-shown").to_owned(),
                tr!("ai-send-not-shown"),
            )),
        };
        if let Some((why, notice)) = refused {
            // nothing runs; the log says that nothing was sent
            if let Some(handle) = begin_log(view, cx, started_with(String::new(), None)).await {
                end_log(cx, Some(&handle), || {
                    failed_log(&why, Sending::NotSent, began)
                });
            }
            release(view, cx);
            say(view, cx, notice);
            return None;
        }
        if !unchanged {
            release(view, cx);
            say(view, cx, tr!("ai-send-changed"));
            return None;
        }
    }

    // Approved: the text for the log is read now (not before the window, which must not wait for a large input),
    // from the snapshot that the input is read from.
    let input = input_of(prepared, Some(ai));
    let (text, size) = cx
        .background_executor()
        .spawn(async move { log_input(&input) })
        .await;
    // The window was usable while a large input was read: the document is looked at once more.
    let unchanged = view
        .update_in(cx, |view, _window, cx| {
            still_the_same(view, prepared, job, cx)
        })
        .ok()?;
    if !unchanged {
        release(view, cx);
        say(view, cx, tr!("ai-send-document-changed"));
        return None;
    }
    let handle = begin_log(view, cx, started_with(text, size)).await;
    if handle.is_none() {
        release(view, cx);
        say(view, cx, tr!("ai-send-no-log"));
    }
    handle
}

/// The document is the one that was read, and can still take the result.
fn still_the_same(
    view: &EditorView,
    prepared: &Prepared,
    job: &Job,
    cx: &mut Context<EditorView>,
) -> bool {
    let shared = view.document().read(cx);
    shared.generation() == prepared.generation
        && shared.version() == prepared.version
        && (job.output == OutputTo::OutputWindow || can_edit(view, cx))
}

/// What the confirmation window shows: the name, the command line and the same range that the input is read from
/// (a box: the text of the box).
fn confirm_request(prepared: &Prepared, job: &Job, ai: &AiSlot) -> Result<ConfirmRequest, String> {
    Ok(ConfirmRequest {
        name: ai.name.clone(),
        command_line: job.line.clone(),
        preview: material_preview(prepared)?,
        lead: Some(prepared.target().plain_notice()),
    })
}

/// The head, the tail and the counts of the text that is read for the standard input (the same range as the input).
fn material_preview(prepared: &Prepared) -> Result<TextPreview, String> {
    let boxed;
    let (doc, from, to) = match &prepared.source {
        Source::Whole => {
            let end = prepared.doc.end_pos().map_err(|e| e.to_string())?;
            (&prepared.doc, Pos::new(0, 0), end)
        }
        Source::Range(from, to) => (&prepared.doc, *from, *to),
        Source::Box { text, .. } => {
            boxed = Document::from_utf8(text.clone().into_bytes()).map_err(|e| e.to_string())?;
            let end = boxed.end_pos().map_err(|e| e.to_string())?;
            (&boxed, Pos::new(0, 0), end)
        }
    };
    matsu_core::ai_send::preview_range(
        doc,
        from,
        to,
        &matsu_core::ai_send::PreviewLimits::default(),
    )
    .map_err(|e| e.to_string())
}

/// The head of the input for the log, up to the size the log keeps, and the size of the whole when it is more.
fn log_input(input: &Input) -> (String, Option<usize>) {
    let mut text = String::new();
    let mut total = 0usize;
    let mut cut = false;
    // an input that cannot be read ends here: the log has what was read
    let _ = input(&mut |piece| {
        total += piece.len();
        // only the part that still fits, cut on a character boundary; the size of the whole is counted anyway
        if !cut {
            let room = ai_log::records::MAX_TEXT_BYTES - text.len();
            let mut end = piece.len().min(room);
            while !piece.is_char_boundary(end) {
                end -= 1;
            }
            text.push_str(&piece[..end]);
            // after the first cut nothing more is kept: the log has the head of the input and no gaps
            cut = end < piece.len();
        }
        true
    });
    let size = (total > text.len()).then_some(total);
    (text, size)
}

/// Opens the log (behind the document) and adds the running record. `None` when the window has no workspace.
async fn begin_log(
    view: &WeakEntity<EditorView>,
    cx: &mut AsyncWindowContext,
    started: ai_log::Started,
) -> Option<RecordHandle> {
    let host = view
        .read_with(cx, |view, _| view.split_host.clone())
        .ok()??;
    cx.update(|window, app| {
        host.update(app, |workspace, cx| {
            ai_log::begin(workspace, started, window, cx)
        })
        .ok()
    })
    .ok()
    .flatten()
}

/// Ends the record of a run, if it has one; returns how much of the run the log has.
/// `finished` is asked only for a run with a record: for a plain one-liner the copy of the whole output, which can be
/// large, would be thrown away.
fn end_log(
    cx: &mut AsyncWindowContext,
    handle: Option<&RecordHandle>,
    finished: impl FnOnce() -> ai_log::Finished,
) -> Option<Kept> {
    let handle = handle?;
    cx.update(|_, app| handle.finish(finished(), app))
        .ok()
        .flatten()
}

/// What the status bar says about the record of a run that has ended. Short: it stands beside the selection.
fn recorded_text(recorded: Option<Kept>) -> String {
    let command = tr!("command-f-ai-log-show");
    match recorded {
        Some(Kept::Whole) => tr!("ai-send-recorded", command = command),
        Some(Kept::Part) => tr!("ai-send-recorded-part", command = command),
        None => tr!("ai-send-not-recorded").to_owned(),
    }
}

/// A record of a run that did not happen or did not get a result: only what is known. `sending` is whether the command
/// was started, since it may have read the text then.
fn failed_log(why: &str, sending: Sending, began: Instant) -> ai_log::Finished {
    ai_log::Finished {
        sending,
        output: String::new(),
        stderr: why.to_owned(),
        stderr_kept: Kept::Whole,
        exit_code: None,
        elapsed: began.elapsed(),
    }
}

/// What the log keeps of the end of a run: the answer, the standard error, the exit code. A run stopped by キャンセル
/// says so in the standard error's place, above what the process wrote.
fn log_end(event: &Event, began: Instant) -> ai_log::Finished {
    match event {
        Event::Failed(error) => failed_log(&run_error_text(error), Sending::Sent, began),
        Event::Finished(finished) => {
            let mut stderr = String::new();
            if finished.exit.stopped {
                stderr.push_str(tr!("oneliner-log-canceled"));
                stderr.push('\n');
            }
            stderr.push_str(&finished.error);
            if finished.error_truncated {
                stderr.push_str(&format!("\n{}\n", tr!("oneliner-truncated")));
            }
            ai_log::Finished {
                sending: Sending::Sent,
                output: finished.output.concat(),
                stderr,
                stderr_kept: if finished.error_truncated {
                    Kept::Part
                } else {
                    Kept::Whole
                },
                exit_code: finished.exit.code,
                elapsed: began.elapsed(),
            }
        }
    }
}

/// Takes the place of the one command that takes the window, before the process is started (which waits): `false`
/// when a command has the box or another one-liner is starting. Released by [`release`], or by the box that takes
/// over.
fn reserve(view: &WeakEntity<EditorView>, cx: &mut AsyncWindowContext) -> bool {
    view.update(cx, |view, cx| {
        if view.support.exec_running.is_some() || view.support.oneliner_starting {
            return false;
        }
        view.support.oneliner_starting = true;
        cx.notify();
        true
    })
    .unwrap_or(false)
}

fn release(view: &WeakEntity<EditorView>, cx: &mut AsyncWindowContext) {
    view.update(cx, |view, cx| {
        view.support.oneliner_starting = false;
        cx.notify();
    })
    .ok();
}

async fn tell_busy(cx: &mut AsyncWindowContext) {
    tell(cx, PromptLevel::Info, tr!("exec-busy"), None).await;
}

/// A notice in the status bar.
fn say(view: &WeakEntity<EditorView>, cx: &mut AsyncWindowContext, text: &str) {
    let text = text.to_owned();
    view.update(cx, |view, cx| {
        view.notice = Some(text);
        cx.notify();
    })
    .ok();
}

/// 外部コマンド実行's `STR_EDITVIEW_EXECCMD_ERR` in this program's words: the one-liner and why it did not run.
fn failure_message(line: &str, why: &str) -> String {
    tr!("oneliner-failed", line = line, reason = why)
}

fn start_error_text(error: &StartError) -> String {
    match error {
        StartError::EmptyLine => tr!("oneliner-error-empty").to_owned(),
        StartError::Shell(e) => tr!("oneliner-error-shell", reason = e.to_string()),
        StartError::CannotEncode => tr!("oneliner-error-encoding").to_owned(),
        StartError::Input(message) => {
            tr!("oneliner-error-input", reason = message.as_str())
        }
        StartError::Process { program, message } => {
            tr!(
                "oneliner-error-shell-start",
                program = program.as_str(),
                reason = message.as_str(),
            )
        }
    }
}

fn run_error_text(error: &RunError) -> String {
    match error {
        RunError::OutputTooLarge => tr!(
            "oneliner-error-output-too-large",
            size = OUTPUT_CAP_BYTES / (1024 * 1024),
        ),
        RunError::Input(message) => {
            tr!("oneliner-error-input-unchanged", reason = message.as_str())
        }
    }
}

/// Takes the box away and puts the result where it goes. Returns the text of a message box to show, for a run that
/// has no result to show elsewhere.
fn finish(
    view: &mut EditorView,
    prepared: &Prepared,
    job: &Job,
    event: Event,
    window: &mut Window,
    cx: &mut Context<EditorView>,
) -> Option<String> {
    view.close_exec_running(cx);
    window.focus(&view.focus_handle, cx);
    cx.notify();
    let mut finished = match event {
        Event::Failed(error) => return Some(failure_message(&job.line, &run_error_text(&error))),
        Event::Finished(finished) => finished,
    };
    // キャンセル: nothing changes
    if finished.exit.stopped {
        view.notice = Some(tr!("oneliner-canceled").to_owned());
        return None;
    }
    let code = finished.exit.code.unwrap_or(-1);
    if code != 0 {
        // A tool of an AI can write why it failed to its standard output (Claude Code that is not logged in).
        let mut body = if job.ai.is_some() {
            output_section(&finished)
        } else {
            String::new()
        };
        body.push_str(&error_section(&finished));
        write_panel(
            view,
            cx,
            &job.line,
            &format!("{body}{}", exit_code_text(code, "\n")),
        );
        return None;
    }
    // The document is the one that was read? It cannot be changed while the box covers it, but a document that
    // was replaced or edited anyway gets nothing.
    let shared = view.document().read(cx);
    if shared.generation() != prepared.generation || shared.version() != prepared.version {
        write_panel(
            view,
            cx,
            &job.line,
            &format!(
                "\n{}\n{}",
                tr!("oneliner-document-changed"),
                error_section(&finished)
            ),
        );
        return None;
    }
    match job.output {
        // an AI destination that goes to the log tab only: the answer is in the log, not in the output window
        OutputTo::OutputWindow if job.ai.is_some() => {}
        OutputTo::OutputWindow => {
            let mut body = output_section(&finished);
            body.push_str(&error_section(&finished));
            write_panel(
                view,
                cx,
                &job.line,
                &format!("{body}{}", exit_code_text(0, "\n")),
            );
        }
        OutputTo::Replace | OutputTo::NextLine => {
            // the output finished off for the place (ADR-0029): 置き換える drops the line break that the input did
            // not have, 次の行に入れる ends with one
            if job.output == OutputTo::Replace {
                for_replace(&mut finished.output, finished.input_ended_with_break);
            } else {
                for_next_line(&mut finished.output);
            }
            let result = apply(view, prepared, &finished.output, job.output, cx);
            if let Err(why) = result {
                return Some(failure_message(
                    &job.line,
                    &tr!("oneliner-error-cannot-insert", reason = why),
                ));
            }
            if !finished.error.is_empty() {
                let body = error_section(&finished);
                write_panel(
                    view,
                    cx,
                    &job.line,
                    &format!("{body}{}", exit_code_text(0, "\n")),
                );
            }
        }
    }
    None
}

/// The standard output for the output window. Empty when there is none.
fn output_section(finished: &Finished) -> String {
    let mut text = finished.output.concat();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// The standard error for the output window, under a line that says what it is. Empty when there is none.
fn error_section(finished: &Finished) -> String {
    if finished.error.is_empty() {
        return String::new();
    }
    let mut text = format!("#{}\n", tr!("oneliner-stderr"));
    text.push_str(&finished.error);
    if !text.ends_with('\n') {
        text.push('\n');
    }
    if finished.error_truncated {
        text.push_str(tr!("oneliner-truncated"));
        text.push('\n');
    }
    text
}

/// Shows a run in the output window: the header of 外部コマンド実行 with the one-liner, then `body`.
fn write_panel(view: &mut EditorView, cx: &mut Context<EditorView>, line: &str, body: &str) {
    let (date, time) = now_texts();
    let text = format!("{}{body}", header_text(&date, &time, line, "\n"));
    view.macros.output.trace_jump(&text, None);
    cx.notify();
}

/// Puts the result into the document as one undo step with the new text selected.
fn apply(
    view: &mut EditorView,
    prepared: &Prepared,
    output: &[String],
    to: OutputTo,
    cx: &mut Context<EditorView>,
) -> Result<(), String> {
    let eol = prepared.eol.as_str();
    let pieces: Vec<String> = output
        .iter()
        .map(|piece| {
            if eol == "\n" {
                piece.clone()
            } else {
                piece.replace('\n', eol)
            }
        })
        .collect();
    view.run_with(cx, |c| {
        let depth = c.undo_depth();
        c.begin_block();
        let result = apply_in(c, prepared, &pieces, to);
        c.end_block();
        if let Err(e) = result {
            // what was done is taken back; nothing is when the first edit was refused
            if c.undo_depth() > depth {
                c.undo();
            }
            return Err(e.to_string());
        }
        Ok(())
    })
}

fn apply_in(
    c: &mut CommandContext<'_>,
    prepared: &Prepared,
    pieces: &[String],
    to: OutputTo,
) -> CommandResult {
    // no result for the next line: not even the line break that the last line lacks
    if to == OutputTo::NextLine && pieces.iter().all(String::is_empty) {
        return Ok(());
    }
    let from = match to {
        OutputTo::NextLine => {
            let (at, prefix) = after_input(c, prepared)?;
            c.move_caret(at, false)?;
            let mut from = at;
            if !prefix.is_empty() {
                c.insert_text(prefix)?;
                from = c.caret();
            }
            from
        }
        _ => match &prepared.source {
            Source::Box { selection, .. } => {
                if c.cursor().selection() != Some(*selection) {
                    return Err(CommandError::Refused("the box selection changed"));
                }
                c.delete_selection()?;
                c.caret()
            }
            Source::Range(from, to) => {
                c.select_range(*from, *to)?;
                *from
            }
            Source::Whole => {
                let end = c.doc().end_pos()?;
                c.select_range(Pos::new(0, 0), end)?;
                Pos::new(0, 0)
            }
        },
    };
    let mut inserted = false;
    for piece in pieces.iter().filter(|piece| !piece.is_empty()) {
        c.insert_text(piece)?;
        inserted = true;
    }
    // no result: the input is replaced by nothing
    if !inserted && to == OutputTo::Replace {
        c.delete_selection()?;
    }
    let end = c.caret();
    if end != from {
        c.select_range(from, end)?;
    }
    Ok(())
}

/// Where 次の行に入れる puts the result: after the line where the input ends (for the whole document, its last line),
/// and the line break that line lacks when it is the last one of the document and has text.
fn after_input(c: &CommandContext<'_>, prepared: &Prepared) -> CommandResult<(Pos, &'static str)> {
    let doc = c.doc();
    let target = match &prepared.source {
        Source::Whole => doc.line_count().saturating_sub(1),
        // a selection that ends at the start of a line ends with the line break before it
        Source::Range(from, to) if to.col == 0 && to.line > from.line => to.line - 1,
        Source::Range(_, to) => to.line,
        Source::Box { selection, .. } => selection.1.line,
    };
    let has_break = doc.line_eol(target)?.is_some();
    let len = doc.line_len(target)?.unwrap_or(0);
    let eol = prepared.eol.as_str();
    Ok(if has_break {
        (Pos::new(target + 1, 0), "")
    } else if len > 0 {
        (Pos::new(target, len), eol)
    } else {
        (Pos::new(target, 0), "")
    })
}
