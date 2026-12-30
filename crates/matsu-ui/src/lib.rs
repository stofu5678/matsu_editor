//! The window of MATSU Editor, on GPUI (ADR-0004).
//!
//! This crate is the View of ADR-0013: it draws the text and takes keys, text, the IME and the
//! mouse, and hands everything that changes the document to the named commands of
//! `matsu-commands`. The modules:
//!
//! * [`document`]: `Entity<SharedDocument>`, the document and its undo history, shared by views.
//! * [`view`]: `Entity<EditorView>`, the layout, cursor, scroll position and input of one view.
//! * [`app`]: the window, the menu and the status bar.
//! * [`mod@launch`]: starting, and handing a second launch over to the running process.
//! * [`menu`]: Sakura's main menu as a model (labels, shortcuts, what is enabled).
//! * [`ui_command`]: the commands that need the window (the size of the view, dialogs), one per file
//!   under `ui_commands/` like the core commands, found by the same Sakura function codes.
//! * [`macros`]: key macros (record, save, load, play) and macro files (`.mac`, `.mjs`, `.js`, `.ts`, `.py`,
//!   `.rb`, `.php`, `.ps1`, `.pl`, `.el`, `.applescript`, `.lua`, `.mruby`, `.upy`).
//! * [`open`]: where a file is read into a document (encoding detection, BOM, size limit).
//! * `file_ops`: the flows of the file functions: open, save, close, reopen, and the questions
//!   they ask.
//! * the rest is the arithmetic and the glue that need no window and are tested without one:
//!   [`keys`] (GPUI keystroke to key map chord), [`layout_adapter`] (`matsu-layout` as the commands'
//!   `Layout`, kept up to date after every edit), [`geometry`] and [`hit`] (pixels,
//!   rows and columns), [`segments`] (what to paint in a row), [`word`] and [`status`].

mod a11y;
mod access_keys;
mod ai_ask;
mod ai_confirm;
pub(crate) mod ai_log;
mod ai_send;
pub mod app;
mod app_icon;
pub mod back_image;
mod bars;
mod boxes;
mod check_label;
mod clipboard;
mod column_width;
mod combo_rows;
mod command_line;
mod common_settings;
mod copy_html;
mod custom_menu;
mod database;
mod dialog_focus;
#[cfg(test)]
mod dialog_tab_tests;
mod diff;
mod display_language;
mod doc_types;
mod doc_window;
pub mod document;
mod drop_down;
mod exec;
mod file_dialog;
mod file_names;
mod file_ops;
mod file_watch;
mod font_diagnostics;
mod font_dialog;
mod func_name;
pub mod geometry;
mod gpu_diagnostics;
pub mod grep;
mod history;
pub mod hit;
mod input_dialog;
mod input_select;
mod key_help;
pub mod keys;
pub mod launch;
pub mod layout_adapter;
pub mod macros;
pub mod menu;
pub mod menu_bar;
pub(crate) mod menu_icons;
pub(crate) mod menu_label;
mod menu_state;
pub(crate) mod menu_width;
mod minimap;
pub(crate) mod native_menu_icons;
mod oneliner;
pub mod open;
mod outline;
mod panes;
pub(crate) mod plugin_commands;
pub(crate) mod plugin_complement;
pub(crate) mod plugin_events;
mod plugin_options;
pub(crate) mod plugin_outline;
pub(crate) mod preview;
pub mod print;
pub mod print_setting;
mod profile_manager;
mod radio_group;
mod reconvert;
#[cfg(test)]
mod room_tests;
mod saved_state;
pub mod scroll_pos;
mod scroll_row;
pub mod search;
pub mod segments;
pub mod settings;
mod spin;
mod start_language;
pub mod status;
mod status_bar;
mod status_options;
mod support;
mod tabs;
mod tags;
pub(crate) mod terminal;
mod type_settings;
pub mod ui_command;
mod ui_commands;
mod ui_font;
mod unsaved;
pub mod view;
mod win_size_dialog;
mod window_ops;
pub mod word;

pub use launch::launch;

// The commands register themselves with `inventory` when the crate is linked; this makes sure
// that the linker keeps it (ADR-0013, "守ること").
use matsu_commands as _;
