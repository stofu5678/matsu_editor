//! 「シェル」: the settings of the shell tab (ADR-0028, decision 7). Sakura has no such page, so it is
//! MATSU Editor's own, after the pages of Sakura, and its keys are in the section `[Terminal]` of the settings
//! file (`matsu_config::terminal`), not in `[Common]`.
//!
//! * the shell: one command line, the program and its arguments as they would be typed (empty: the default
//!   shell). A line that cannot be read (a quote that is not closed) is said so under the box; the tab starts
//!   with the default shell then.
//! * the length of the scrollback, in lines (`0` to `MAX_SCROLLBACK_LINES`; OK takes a number outside of it
//!   into the range, as the other pages do).
//! * on macOS only: 「Option を Meta として使う」.
//!
//! OK writes the section and tells the shell tabs: a tab that starts afterwards uses the shell and the
//! scrollback; the tabs that are open keep theirs, and "Option as Meta" reaches them at once
//! (`terminal::settings`).

use gpui::{AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, div, rgb};
use matsu_config::terminal::{
    DEFAULT_SCROLLBACK_LINES, KEY_OPTION_AS_META, KEY_SCROLLBACK_LINES, KEY_SHELL,
    MAX_SCROLLBACK_LINES, SECTION, TerminalSettings,
};
use matsu_i18n::{Key, key, tr};
use matsu_terminal::{CommandLineError, ShellCommand};

use super::super::Env;
use super::super::dialog::CommonSettingsDialog;
use super::super::model::{Control, Item, Values};

pub(in crate::common_settings) const SHELL: &str = "terminal_shell";
pub(in crate::common_settings) const SCROLLBACK: &str = "terminal_scrollback";
pub(in crate::common_settings) const OPTION_AS_META: &str = "terminal_option_as_meta";

/// The color of a warning.
const WARNING: u32 = 0xc00000;

/// An example of a command line, in the form of this OS.
const EXAMPLE: Key = if cfg!(windows) {
    key!("settings-terminal-example-windows")
} else {
    key!("settings-terminal-example-unix")
};

pub(in crate::common_settings) fn items() -> Vec<Item> {
    items_for(cfg!(target_os = "macos"))
}

/// The controls of the page; `mac` adds the one that only macOS has.
pub(in crate::common_settings) fn items_for(mac: bool) -> Vec<Item> {
    let mut items = vec![
        Item::group(
            key!("settings-terminal-group-shell"),
            vec![
                Control::text(SHELL, key!("settings-terminal-shell"), KEY_SHELL, "")
                    .in_section(SECTION)
                    .into(),
                Item::Custom(draw_shell_note),
                Item::label(EXAMPLE),
                Item::label(key!("settings-terminal-shell-note")),
            ],
        ),
        Item::group(
            key!("settings-terminal-group-scrollback"),
            vec![
                Control::number(
                    SCROLLBACK,
                    key!("settings-terminal-scrollback"),
                    KEY_SCROLLBACK_LINES,
                    DEFAULT_SCROLLBACK_LINES as i32,
                    0,
                    MAX_SCROLLBACK_LINES as i32,
                )
                .in_section(SECTION)
                .into(),
                Item::label(key!("settings-terminal-scrollback-note")),
            ],
        ),
        Item::label(key!("settings-terminal-new-tabs-note")),
    ];
    if mac {
        items.push(Item::group(
            key!("settings-terminal-group-keyboard"),
            vec![
                Control::check(
                    OPTION_AS_META,
                    key!("settings-terminal-option-as-meta"),
                    KEY_OPTION_AS_META,
                    false,
                )
                .in_section(SECTION)
                .into(),
                Item::label(key!("settings-terminal-option-as-meta-note")),
            ],
        ));
    }
    items
}

/// Why the command line in the box cannot be the shell; `None` when it can, or when it is empty (the default).
pub(in crate::common_settings) fn problem(line: &str) -> Option<CommandLineError> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    ShellCommand::from_command_line(line).err()
}

/// The words under the box when the command line cannot be used.
pub(in crate::common_settings) fn problem_text(error: CommandLineError) -> &'static str {
    match error {
        CommandLineError::UnclosedQuote => {
            tr!("settings-terminal-problem-quote")
        }
        CommandLineError::Empty => tr!("settings-terminal-problem-no-program"),
    }
}

fn draw_shell_note(
    dialog: &CommonSettingsDialog,
    cx: &mut Context<CommonSettingsDialog>,
) -> AnyElement {
    // The text in the box now: the values hold it only once OK commits the boxes.
    let line = dialog
        .input_text(SHELL, cx)
        .unwrap_or_else(|| dialog.values().text(SHELL).to_owned());
    match problem(&line) {
        Some(error) => div()
            .text_color(rgb(WARNING))
            .child(problem_text(error))
            .into_any_element(),
        None => div().into_any_element(),
    }
}

/// The settings that the values of the page say (the numbers are taken into their range).
pub(in crate::common_settings) fn settings_of(values: &Values) -> TerminalSettings {
    TerminalSettings::from_values(
        values.text(SHELL),
        i64::from(values.int(SCROLLBACK)),
        values.bool(OPTION_AS_META),
    )
}

/// What OK does besides writing `matsu.ini` (and what the start does with the file): the shell tabs that start
/// afterwards take the settings. The check box is only on the page of macOS; elsewhere the setting is off,
/// which is what it means there, and the file keeps what it says.
pub(in crate::common_settings) fn apply(env: &mut Env, after: &Values, _before: Option<&Values>) {
    crate::terminal::settings::set(env.cx, settings_of(after));
}

#[cfg(test)]
mod tests;
