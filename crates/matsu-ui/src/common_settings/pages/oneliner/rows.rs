//! The list of the page 「ワンライナー」: 50 rows of 番号, 名前, コマンド and 結果の置き場所, and what 設定
//! does to them (ADR-0029, decision 7).
//!
//! Sakura has no such page, so this follows the page 「マクロ」 (`CPropMacro`,
//! `sakura_core/prop/CPropComMacro.cpp`): the rows are texts, and the page reads them
//! back when OK is pressed. The history of the input dialog (`Recent`) is not on the page: OK writes it back
//! as the file has it.

use matsu_config::settings::oneliner::{
    COMMAND_MAX_UNITS, MAX_ONELINER, NAME_MAX_UNITS, OneLiner, OneLinerError, OneLiners, OutputTo,
};
use matsu_config::{Profile, ProfileError};
use matsu_i18n::{Key, key, tr};

use super::super::super::label::Label;
use super::super::super::table::{Column, Row, Storage, TableSpec};

/// The three places for the result, as the list and the choice show them.
pub(super) const OUTPUT_OPTIONS: [(Key, i32); 3] = [
    (key!("settings-oneliner-output-replace"), 0),
    (key!("settings-oneliner-output-next-line"), 1),
    (key!("settings-oneliner-output-window"), 2),
];

/// The list: the widths are percents of the width of the list.
static LIST: TableSpec = TableSpec {
    columns: &[
        column(key!("settings-oneliner-list-number"), 7),
        column(key!("settings-oneliner-list-name"), 25),
        column(key!("settings-oneliner-list-command"), 40),
        column(key!("settings-oneliner-list-output"), 16),
        column(key!("settings-oneliner-list-state"), 18),
    ],
    max_rows: MAX_ONELINER,
    // The list has no buttons of its own: 設定 is the page's.
    ops: &[],
    defaults: Vec::new,
    storage: Storage::Custom { load, store },
    full_message: Label::Empty,
    prepare: None,
    confirm: None,
};

const fn column(title: Key, width: u32) -> Column {
    Column {
        title: Label::Key(title),
        edit_label: Label::Empty,
        key: "",
        width,
        max_chars: COMMAND_MAX_UNITS,
    }
}

pub(super) fn spec() -> &'static TableSpec {
    &LIST
}

const NAME: usize = 1;
const COMMAND: usize = 2;
const OUTPUT: usize = 3;
/// The column 状態 holds the [`SlotState`] as its stable token, never a sentence.
const STATE: usize = 4;

/// What 「ワンライナー」 knows of a slot besides what it shows: a slot that `[OneLiner]` still marks `AI=1`
/// (ADR-0035, decision 6, step 4: the move to `[AI]` did not fit) must never run as an ordinary one-liner, so
/// the page does not change it and writes it back as the file has it. The state is what decides that; the
/// words in the list ([`SlotState::label`]) are made only when the list is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SlotState {
    Plain,
    /// Still marked `AI=1`.
    AiMarked,
}

impl SlotState {
    /// The value kept in the column 状態 of the row.
    const fn token(self) -> &'static str {
        match self {
            SlotState::Plain => "",
            SlotState::AiMarked => "ai-marked",
        }
    }

    /// The state of a row; a value that is no token is [`SlotState::Plain`].
    pub(super) fn of(row: &Row) -> Self {
        Self::from_token(row.get(STATE).map(String::as_str).unwrap_or_default())
    }

    fn from_token(text: &str) -> Self {
        if text == Self::AiMarked.token() {
            SlotState::AiMarked
        } else {
            SlotState::Plain
        }
    }

    /// What the list shows for the state (MATSU's own wording, ADR-0018 type F).
    pub(super) fn label(self) -> &'static str {
        match self {
            SlotState::Plain => "",
            SlotState::AiMarked => tr!("settings-oneliner-state-ai"),
        }
    }
}

/// What the list shows in a cell: the text of the row, but the words for the place of the result and for the state
/// instead of their tokens.
pub(super) fn shown(column: usize, text: &str) -> String {
    match column {
        OUTPUT => {
            let number = output_of_token(text).number();
            OUTPUT_OPTIONS
                .iter()
                .find(|(_, n)| *n == number)
                .map_or("", |(label, _)| label.text())
                .to_owned()
        }
        STATE => SlotState::from_token(text).label().to_owned(),
        _ => text.to_owned(),
    }
}

/// The value kept in the column 結果の置き場所 of the row: the number that `Output` has in the file, never the words
/// of the list, which are in the language of the program.
fn output_token(output: OutputTo) -> String {
    output.number().to_string()
}

/// The place that a cell stands for; what is no number is the first place, as the file reads.
fn output_of_token(token: &str) -> OutputTo {
    OutputTo::from_number(token.parse().unwrap_or(0))
}

/// The texts of slot `index` as the row holds them.
fn row_of(index: usize, one: &OneLiner) -> Row {
    vec![
        index.to_string(),
        one.name.clone(),
        one.command.clone(),
        output_token(one.output),
        if one.is_ai_marked() {
            SlotState::AiMarked
        } else {
            SlotState::Plain
        }
        .token()
        .to_owned(),
    ]
}

/// The 50 rows for the registered one-liners.
pub(super) fn rows_of(table: &OneLiners) -> Vec<Row> {
    let empty = OneLiner::default();
    (0..MAX_ONELINER)
        .map(|i| row_of(i, table.get(i).unwrap_or(&empty)))
        .collect()
}

/// Whether the row is a slot that `[OneLiner]` still marks `AI=1`.
pub(super) fn is_ai_row(row: &Row) -> bool {
    SlotState::of(row) == SlotState::AiMarked
}

/// The one-liners that the rows stand for, with `recent` as the history. `current` is what the file has now:
/// a row that shows a slot still marked `AI=1` stands for that slot as the file has it (the page cannot change
/// it), and the other slots keep the `AskBeforeSend` the file has (the page does not edit it, and the key stays).
pub(super) fn table_of(rows: &[Row], recent: Vec<String>, current: &OneLiners) -> OneLiners {
    let mut table = OneLiners {
        recent,
        ..OneLiners::default()
    };
    for (i, (slot, row)) in table.slots.iter_mut().zip(rows).enumerate() {
        let text = |column: usize| row.get(column).cloned().unwrap_or_default();
        let kept = current
            .get(i)
            .filter(|c| is_ai_row(row) && c.is_ai_marked());
        *slot = match kept {
            Some(kept) => kept.clone(),
            None => OneLiner {
                name: text(NAME),
                command: text(COMMAND),
                output: output_of_token(&text(OUTPUT)),
                ai: false,
                ask_before_send: current.get(i).is_none_or(|c| c.ask_before_send),
            },
        };
    }
    table
}

fn load(profile: &Profile) -> Option<Vec<Row>> {
    Some(rows_of(&OneLiners::from_profile(profile)))
}

/// Writes `[OneLiner]`: the slots from the rows, the history and the keys this program does not know as the
/// file has them. The rows come from [`register`], which refuses what the file would refuse.
fn store(rows: &[Row], profile: &mut Profile) -> Result<bool, ProfileError> {
    let current = OneLiners::from_profile(profile);
    table_of(rows, current.recent.clone(), &current)
        .store(profile)
        .map_err(|error| match error {
            OneLinerError::Profile(e) => e,
            other => ProfileError::InvalidValue(other.to_string()),
        })
}

/// The fields of the page about one row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub name: String,
    pub command: String,
    pub output: OutputTo,
}

pub(super) fn fields_of(row: &Row) -> Fields {
    let text = |column: usize| row.get(column).map(String::as_str).unwrap_or_default();
    Fields {
        name: text(NAME).to_owned(),
        command: text(COMMAND).to_owned(),
        output: output_of_token(text(OUTPUT)),
    }
}

/// Why a value of the fields is refused. The page says so and does not change the row; it never cuts a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::common_settings) enum Problem {
    NameBreak,
    CommandBreak,
    NameTooLong,
    CommandTooLong,
    /// A name with no command to run.
    NameWithoutCommand,
    /// The slot is still marked `AI=1`; the page does not change it.
    AiSlot,
}

impl Problem {
    /// The words for the user (MATSU's own wording, ADR-0018 type F).
    pub(in crate::common_settings) fn text(self) -> String {
        match self {
            Problem::NameBreak => tr!("settings-oneliner-problem-name-break").to_owned(),
            Problem::CommandBreak => tr!("settings-oneliner-problem-command-break").to_owned(),
            Problem::NameTooLong => tr!(
                "settings-oneliner-problem-name-too-long",
                max = NAME_MAX_UNITS - 1
            ),
            Problem::CommandTooLong => tr!(
                "settings-oneliner-problem-command-too-long",
                max = COMMAND_MAX_UNITS - 1
            ),
            Problem::NameWithoutCommand => tr!("settings-oneliner-problem-no-command").to_owned(),
            Problem::AiSlot => tr!("settings-oneliner-problem-ai-slot").to_owned(),
        }
    }
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

fn has_break(text: &str) -> bool {
    text.contains(['\r', '\n'])
}

/// What is wrong with a name and a command, if anything. The name is taken without the spaces around it (the
/// file reads it so); a command is kept as it is typed.
pub(in crate::common_settings) fn problem(name: &str, command: &str) -> Option<Problem> {
    let name = name.trim();
    if has_break(name) {
        Some(Problem::NameBreak)
    } else if has_break(command) {
        Some(Problem::CommandBreak)
    } else if units(name) >= NAME_MAX_UNITS {
        Some(Problem::NameTooLong)
    } else if units(command) >= COMMAND_MAX_UNITS {
        Some(Problem::CommandTooLong)
    } else if command.trim().is_empty() && !name.is_empty() {
        Some(Problem::NameWithoutCommand)
    } else {
        None
    }
}

/// 設定: puts the fields into row `index`. A command that is empty or only spaces, with no name, empties the
/// slot (it is not registered, and the file drops it). A row past the list changes nothing.
pub(super) fn register(rows: &mut [Row], index: usize, fields: &Fields) -> Result<(), Problem> {
    if let Some(problem) = problem(&fields.name, &fields.command) {
        return Err(problem);
    }
    let Some(row) = rows.get_mut(index) else {
        return Ok(());
    };
    if is_ai_row(row) {
        return Err(Problem::AiSlot);
    }
    let one = if fields.command.trim().is_empty() {
        OneLiner::default()
    } else {
        OneLiner {
            name: fields.name.trim().to_owned(),
            command: fields.command.clone(),
            output: fields.output,
            ..OneLiner::default()
        }
    };
    *row = row_of(index, &one);
    Ok(())
}

/// The number the page's Id box holds, in the range of the rows (the box is a number from 0 to 49).
pub(in crate::common_settings) fn index_of(text: &str) -> usize {
    usize::try_from(super::super::super::dialog::parse_number(text))
        .unwrap_or(0)
        .min(MAX_ONELINER - 1)
}
