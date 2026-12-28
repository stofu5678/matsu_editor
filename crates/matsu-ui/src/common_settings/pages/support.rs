//! 「支援」: `IDD_PROP_HELPER` (`sakura_core/sakura_rc.rc`), `CPropHelper`
//! (`sakura_core/prop/CPropComHelper.cpp`). The keys are in `[Common]`
//! (`CShareData_IO::ShareData_IO_Common`).
//!
//! Live: the keys that choose a candidate of the input completion (Enter, Tab, →,
//! [`crate::support::completion`]), and the external help file and the external HTML help file with
//! the choice of one viewer (`F_EXTHELP1`, `F_EXTHTMLHELP`, [`crate::support::help`]). A type can
//! have its own help files (the type settings, 支援).
//!
//! The font of the keyword help (`khlf`, `khps`) is chosen with the font dialog, shown next to
//! the button as `SetFontLabel` does, and used by the tip from OK on ([`crate::key_help`]).
//!
//! The DLL and the dictionary of migemo are the two boxes of the Migemo search
//! ([`crate::search::migemo`]); the user puts the library and the dictionary there, MATSU Editor
//! does not ship them. The DLL button lists the files of a library of this OS (`*.dll`,
//! `*.dylib` or `*.so`); the dictionary button chooses a folder and gives it relative to the
//! settings file when it is under it (`GetRelPath`).

use super::super::CommonSettingsDialog;
use matsu_config::settings::FontSetting;
use matsu_i18n::{key, tr};

use super::super::Env;
use super::super::label::Label;
use super::super::model::{Control, Item, Values};
use crate::support::browse::{browse_folder_into, browse_into, browse_into_filtered};
use crate::support::prefs::HelperPrefs;

const EXT_HELP: &str = "helper_ext_help";
const EXT_HTML_HELP: &str = "helper_ext_html_help";

/// `IDC_BUTTON_OPENHELP1`: chooses the external help file (`*.hlp;*.chm;*.col`).
fn browse_ext_help(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    browse_into(
        dialog,
        window,
        cx,
        EXT_HELP,
        tr!("settings-support-ext-help-title"),
    );
}

/// `IDC_BUTTON_OPENEXTHTMLHELP`: chooses the external HTML help file (`*.chm;*.col`).
fn browse_ext_html_help(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    browse_into(
        dialog,
        window,
        cx,
        EXT_HTML_HELP,
        tr!("settings-support-ext-html-help-title"),
    );
}

/// The font of the keyword help (`m_sHelper.m_lf`, `m_nPointSize`): not drawn, the button and the
/// label use it.
const FONT: &str = "helper_font_value";

/// `IDC_BUTTON_KEYWORDHELPFONT` (`CPropHelper::DispatchEvent`): the font dialog starts with the
/// font of the file; when it has none, with the default font.
fn choose_font(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    let font = dialog.values().font(FONT);
    let initial = if font.log_font.face_name.is_empty() {
        FontSetting::default()
    } else {
        font
    };
    dialog.choose_font(FONT, initial, window, cx);
}

/// `IDC_STATIC_KEYWORDHELPFONT`: the face and the size of the font.
fn font_label(
    dialog: &CommonSettingsDialog,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) -> gpui::AnyElement {
    let font = dialog.values().font(FONT);
    super::super::model::font_label(Some(&font), cx)
}

const MIGEMO_DLL: &str = "helper_migemo_dll";
const MIGEMO_DICT: &str = "helper_migemo_dict";

/// `IDC_BUTTON_OPENMDLL`: chooses the library of migemo (`SelectFile` with `*.dll`).
fn browse_migemo_dll(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    let wildcard = if cfg!(windows) {
        "*.dll"
    } else if cfg!(target_os = "macos") {
        "*.dylib"
    } else {
        "*.so"
    };
    browse_into_filtered(
        dialog,
        window,
        cx,
        MIGEMO_DLL,
        tr!("settings-support-migemo-dll-title"),
        Some(wildcard),
    );
}

/// `IDC_BUTTON_OPENMDICT`: chooses the folder of the dictionary (`SelectDir`), starting where the
/// box says; a relative path starts at the settings file's folder.
fn browse_migemo_dict(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    browse_folder_into(
        dialog,
        window,
        cx,
        MIGEMO_DICT,
        tr!("settings-support-migemo-dict-title"),
    );
}

pub(in crate::common_settings) fn items() -> Vec<Item> {
    vec![
        Item::group(
            key!("settings-support-group-hokan"),
            vec![Item::Row(vec![
                Item::label(key!("settings-support-hokan-keys")),
                Control::check(
                    "helper_hokan_return",
                    key!("settings-support-hokan-return"),
                    "bHokanKey_RETURN",
                    true,
                )
                .into(),
                Control::check(
                    "helper_hokan_tab",
                    key!("settings-support-hokan-tab"),
                    "bHokanKey_TAB",
                    false,
                )
                .into(),
                Control::check(
                    "helper_hokan_right",
                    key!("settings-support-hokan-right"),
                    "bHokanKey_RIGHT",
                    true,
                )
                .into(),
            ])],
        ),
        Item::group(
            key!("settings-support-group-ext-help"),
            vec![Item::Row(vec![
                Control::text(EXT_HELP, Label::Empty, "szExtHelp", "")
                    .named(key!("settings-support-ext-help-name"))
                    .into(),
                Control::button(
                    "helper_ext_help_ref",
                    key!("settings-support-ext-help-ref"),
                    browse_ext_help,
                )
                .named(key!("settings-support-ext-help-ref-name"))
                .into(),
            ])],
        ),
        Item::group(
            key!("settings-support-group-ext-html-help"),
            vec![
                Item::Row(vec![
                    Control::text(EXT_HTML_HELP, Label::Empty, "szExtHtmlHelp", "")
                        .named(key!("settings-support-ext-html-help-name"))
                        .into(),
                    Control::button(
                        "helper_ext_html_help_ref",
                        key!("settings-support-ext-html-help-ref"),
                        browse_ext_html_help,
                    )
                    .named(key!("settings-support-ext-html-help-ref-name"))
                    .into(),
                ]),
                Control::check(
                    "helper_html_help_single",
                    key!("settings-support-html-help-single"),
                    "bHtmlHelpIsSingle",
                    true,
                )
                .into(),
            ],
        ),
        Item::group(
            key!("settings-support-group-key-help"),
            vec![Item::Row(vec![
                Item::Custom(font_label),
                Control::button(
                    "helper_font_button",
                    key!("settings-support-font-button"),
                    choose_font,
                )
                .into(),
                Item::Hidden(vec![Control::font(FONT, "khlf", Some("khps"), None)]),
            ])],
        ),
        Item::group(
            key!("settings-support-group-migemo"),
            vec![
                Item::Row(vec![
                    Control::text(
                        MIGEMO_DLL,
                        key!("settings-support-migemo-dll"),
                        "szMigemoDll",
                        "",
                    )
                    .into(),
                    Control::button(
                        "helper_migemo_dll_ref",
                        key!("settings-support-migemo-dll-ref"),
                        browse_migemo_dll,
                    )
                    .named(key!("settings-support-migemo-dll-ref-name"))
                    .into(),
                ]),
                Item::Row(vec![
                    Control::text(
                        MIGEMO_DICT,
                        key!("settings-support-migemo-dict"),
                        "szMigemoDict",
                        "",
                    )
                    .into(),
                    Control::button(
                        "helper_migemo_dict_ref",
                        key!("settings-support-migemo-dict-ref"),
                        browse_migemo_dict,
                    )
                    .named(key!("settings-support-migemo-dict-ref-name"))
                    .into(),
                ]),
            ],
        ),
    ]
}

/// The settings of the page as the windows use them.
fn prefs(values: &Values) -> HelperPrefs {
    HelperPrefs {
        hokan_key_return: values.bool("helper_hokan_return"),
        hokan_key_tab: values.bool("helper_hokan_tab"),
        hokan_key_right: values.bool("helper_hokan_right"),
        ext_help: values.text(EXT_HELP).to_owned(),
        ext_html_help: values.text(EXT_HTML_HELP).to_owned(),
        html_help_is_single: values.bool("helper_html_help_single"),
        migemo_dll: values.text(MIGEMO_DLL).to_owned(),
        migemo_dict: values.text(MIGEMO_DICT).to_owned(),
        key_help_font: Some(values.font(FONT)).filter(|f| !f.log_font.face_name.is_empty()),
    }
}

/// What OK does to the windows: the keys of the completion list and the help files are the new
/// ones from the next key and the next call.
pub(in crate::common_settings) fn apply(env: &mut Env, after: &Values, _before: Option<&Values>) {
    env.cx.set_global(prefs(after));
}

#[cfg(test)]
mod tests;
