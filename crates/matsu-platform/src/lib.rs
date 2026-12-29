//! What GPUI does not have and the OS does: printing, opening a shell in a folder, placing
//! windows, handing a second launch over to the running MATSU Editor, and file dialogs that start
//! in a given folder ([ADR-0011], [ADR-0013]).
//!
//! Keeping an open file locked against other programs (`file_lock`) needs no `unsafe`: the
//! standard library has the share mode of Windows and `flock`.
//!
//! Running an external command (`exec`) is the same on every OS but for the shell it falls back to
//! and the way it ends a process and the ones it started.
//!
//! This crate is below `matsu-ui` and knows nothing of GPUI. The pages come from `matsu-print`
//! (the layout, the same for the preview and for every OS); this crate prints them: the print
//! dialog and GDI on Windows, AppKit's print panel and Core Text on macOS, and a PDF handed to
//! the print portal on Linux. `unsafe` code is in the OS modules `print::windows`, `print::mac`, `caret_width::windows`,
//! `window::windows`, `window::mac`, `reconvert::windows`, `ime_mode::windows`, `doc_icon::windows`, `clipboard_html::windows`, `clipboard_html::mac`, `shell::windows`, `instance::windows`, `instance::unix`,
//! `dialog::windows`, `dialog::mac`, `dialog_title::windows`, `file_association::windows`, `font_dialog::windows`, `folders::windows`, `free_space::windows`, `free_space::unix`, `long_path::windows`, `help::windows` and
//! `exec::unix`, `migemo::native`, `migemo::sys_unix` and `migemo::sys_windows` only.
//!
//! [ADR-0011]: https://github.com/stofu5678/matsu_editor/blob/main/docs/adr/0011-printing.md
//! [ADR-0013]: https://github.com/stofu5678/matsu_editor/blob/main/docs/adr/0013-module-structure.md

pub mod caret_width;
pub mod clipboard_html;
pub mod dialog;
pub mod dialog_title;
pub mod doc_icon;
pub mod drive;
pub mod exec;
pub mod file_association;
pub mod file_id;
pub mod file_lock;
pub mod folders;
pub mod font_dialog;
pub mod free_space;
pub mod help;
pub mod ime_mode;
pub mod instance;
pub mod locale;
pub mod login_path;
pub mod long_path;
pub mod menu_icons;
pub mod migemo;
#[cfg(not(any(windows, target_os = "macos")))]
mod portal;
pub mod print;
pub mod reconvert;
pub mod shell;
pub mod trash;
pub mod window;
