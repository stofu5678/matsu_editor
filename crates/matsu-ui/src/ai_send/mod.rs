//! Sending to a generative AI, mode a (ADR-0035, 3): runs destination `n` of `[AI]` on the target text, which goes as
//! the prompt on the standard input, nothing added.
//!
//! The machinery is the one-liners' (ADR-0030 option a; ADR-0035, 8): `crate::oneliner::flow` starts the process,
//! shows the box 「コマンド実行中・・・」, asks the confirmation (`crate::ai_confirm`), keeps the record in the log tab and
//! puts the result in. This module is the entry: it reads the destination and says what is different from a
//! one-liner.
//!
//! * The target is the selection, or the whole document when nothing is selected; a box selection is the text of
//!   the box (as for the one-liners, ADR-0029). The line breaks are LF. An empty target sends nothing and says so.
//! * Where the result goes is [`AiOutput`]: 置き換える, 次の行に入れる, or the log tab only.
//! * The confirmation window says at its top which text goes ([`Target::plain_notice`]).
//!
//! Its tests are with the one-liners' (`crate::oneliner::tests::ai`), whose harness they share.
//!
//! The functions are `ui_commands/ai/`: `F_AI_PROMPT_0` to `F_AI_PROMPT_49`, `F_AI_ASK` and `F_AI_SETTINGS`; the menus
//! take the destinations from [`list`], and [`startup`] moves the AI one-liners at start.
//!
//! Mode b (`F_AI_ASK`, ADR-0035, 4) is the other entry: `crate::ai_ask` is its window (the instruction, the
//! destination, the confirmation and the history of the instructions) and `crate::oneliner::flow::run_ask` runs the
//! chosen destination on the instruction and the same target text, through the same flow. Its tests are
//! `crate::oneliner::tests::ai_ask`.

use std::sync::Arc;

use gpui::{Context, Window};
use matsu_commands::command::Result as CommandResult;
use matsu_config::settings::ai::{AiDestinations, AiOutput};
use matsu_config::settings::oneliner::OutputTo;
use matsu_i18n::{Key, key, tr};

use crate::oneliner::flow::{AiSlot, Job, run_job};
use crate::settings::UserSettings;
use crate::view::EditorView;

pub(crate) mod list;
pub(crate) mod startup;
pub(crate) mod store;

pub(crate) use list::AiPromptList;

/// Which text is sent, for the words of the windows and of the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// What is selected (a range or a box).
    Selection,
    /// Nothing is selected: the whole document.
    Document,
}

impl Target {
    /// The line at the top of the confirmation window in mode a (ADR-0035, 3).
    pub(crate) fn plain_notice(self) -> Key {
        match self {
            Self::Selection => key!("ai-send-plain-notice"),
            Self::Document => key!("ai-send-plain-notice-document"),
        }
    }
}

/// The destinations of `[AI]` now, as a shared handle (nothing is copied; a caller that changes them clones the
/// table it works on).
pub(crate) fn table(cx: &gpui::App) -> Arc<AiDestinations> {
    cx.try_global::<UserSettings>()
        .map(UserSettings::shared_ai_destinations)
        .unwrap_or_default()
}

/// `F_AI_PROMPT_0 + index`: sends the target text to destination `index` of `[AI]` as the prompt. A destination
/// with no command does nothing but say so (a key or a macro can name any number), as for the one-liners.
pub(crate) fn run_prompt(
    view: &mut EditorView,
    index: usize,
    window: &mut Window,
    cx: &mut Context<EditorView>,
) -> CommandResult {
    let table = table(cx);
    let Some(destination) = table.get(index).filter(|d| d.is_registered()) else {
        view.notice = Some(tr!("ai-send-not-registered", number = index));
        cx.notify();
        return Ok(());
    };
    run_job(
        view,
        Job {
            line: destination.command.clone(),
            output: output_to(destination.output),
            ai: Some(AiSlot {
                index,
                name: destination.title().to_owned(),
                ask: destination.ask_before_send,
                instruction: None,
            }),
        },
        window,
        cx,
    )
}

/// The place of the result as the flow of the one-liners has it. The log tab only is the one that is not the
/// document: for an AI job the flow does not use the output window (see `crate::oneliner::flow`).
pub(crate) fn output_to(output: AiOutput) -> OutputTo {
    match output {
        AiOutput::Replace => OutputTo::Replace,
        AiOutput::NextLine => OutputTo::NextLine,
        AiOutput::LogOnly => OutputTo::OutputWindow,
    }
}
