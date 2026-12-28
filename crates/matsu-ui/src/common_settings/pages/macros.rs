//! 「マクロ」: `IDD_PROP_MACRO` (`sakura_core/sakura_rc.rc`), `CPropMacro`
//! (`sakura_core/prop/CPropComMacro.cpp`).
//!
//! The page registers up to 50 macros (a name, a file, and whether the file is read again each
//! time the macro runs) that keys, menus and the toolbar call as `F_USERMACRO_0 + n`, and names
//! the macros that run by themselves after a file is opened, after the type changed and before a
//! file is saved. OK writes `[Macro]` (`ShareData_IO_Macro`) and `szMACROFOLDER` of `[Folders]`
//! (`ShareData_IO_Folders`) under the lock of the settings file; the rest of the file stays.
//!
//! * [`rows`]: the list (a [`Kind::Table`] control that the page draws itself) and what 設定 does
//!   to it.
//! * [`list`]: the widgets: the list, the click on a row, 設定 and the folder button.
//!
//! The runtime side is in [`crate::macros`] (`registered.rs`).
//!
//! Not available here (shown greyed out, never written):
//!
//! * `Pythonフォルダー`: the macro host finds its Python itself (ADR-0007).
//!
//! `キャンセル確認待ち時間` (`nMacroCancelTimer`) is live: Sakura waits that many seconds and then
//! shows the cancel dialog for a Windows Script Host macro (`CWSH`, `AbortMacroProc`); a script
//! here is asked about the same way ([`crate::macros::CancelWait`]). The panel has the button 中止
//! from the start as well.
//!
//! The file box is an edit box, not a drop-down list of the files of the macro folder.

mod list;
mod rows;

use matsu_i18n::key;

use super::super::Env;
use super::super::label::{Choices, Label};
use super::super::model::{Control, Item, Values};

/// `STR_PROPCOMMACR_*` and the dialog `IDD_PROP_MACRO`. The controls with the prefix `macro_` hold
/// only the state of the page (no key in the file).
pub(in crate::common_settings) fn items() -> Option<Vec<Item>> {
    Some(vec![
        Item::Row(vec![
            Control::text("macro_dir", key!("settings-macro-dir"), "szMACROFOLDER", "")
                .in_section("Folders")
                .into(),
            Control::button(
                "macro_dir_ref",
                key!("settings-macro-dir-ref"),
                list::browse_folder,
            )
            .named(key!("settings-macro-dir-ref-name"))
            .into(),
        ]),
        Item::Row(vec![
            Control::text(
                "macro_python_dir",
                key!("settings-macro-python-dir"),
                "nMacroPythonDirectory",
                "",
            )
            .in_section("Macro")
            .unavailable()
            .into(),
            Control::button(
                "macro_python_ref",
                key!("settings-macro-python-ref"),
                list::browse_python,
            )
            .named(key!("settings-macro-python-ref-name"))
            .unavailable()
            .into(),
        ]),
        Item::Custom(list::draw),
        Item::Row(vec![
            Control::text(list::NAME, key!("settings-macro-name"), "", "").into(),
            Control::number(list::ID, key!("settings-macro-id"), "", 0, 0, 49).into(),
        ]),
        Item::Row(vec![
            Control::text(list::FILE, key!("settings-macro-file"), "", "").into(),
            Control::button(
                "macro_register",
                key!("settings-macro-register"),
                list::register,
            )
            .into(),
        ]),
        Item::Row(vec![
            Control::check(list::RELOAD, key!("settings-macro-reload"), "", false).into(),
        ]),
        Item::Row(vec![
            Control::number(
                "macro_cancel_timer",
                key!("settings-macro-cancel-timer"),
                "nMacroCancelTimer",
                10,
                0,
                9999,
            )
            .in_section("Macro")
            .into(),
            Item::label(key!("settings-macro-cancel-timer-after")),
        ]),
        Item::Row(vec![
            Item::label(key!("settings-macro-auto-run")),
            Control::check(list::ON_OPENED, key!("settings-macro-on-opened"), "", false).into(),
            Control::check(
                list::ON_TYPE_CHANGED,
                key!("settings-macro-on-type-changed"),
                "",
                false,
            )
            .into(),
            Control::check(list::ON_SAVE, key!("settings-macro-on-save"), "", false).into(),
        ]),
        // The state of the list: the rows (`IDC_MACROLIST`), kept in the file as `[Macro]`, and
        // the row that is selected (-1: none). The list is last, so that its write also puts the
        // backslash at the end of the macro folder written before it.
        Item::Hidden(vec![
            Control::choice(list::SELECTED, Label::Empty, "", -1, Choices::NONE),
            Control::table(list::LIST, Label::Empty, rows::spec())
                .named(key!("settings-macro-list")),
        ]),
    ])
}

/// What OK does to the windows. The settings are the new ones when this runs, and a macro is
/// found in them each time it runs; the wait before the question about stopping a script is kept
/// for the windows.
pub(in crate::common_settings) fn apply(env: &mut Env, after: &Values, _before: Option<&Values>) {
    let seconds = u32::try_from(after.int("macro_cancel_timer")).unwrap_or(0);
    env.cx.set_global(crate::macros::CancelWait(seconds));
}

#[cfg(test)]
mod tests;
