//! 「支援」: `IDD_PROP_SUPPORT` (`sakura_core/sakura_rc.rc`), `CPropTypesSupport`
//! (`sakura_core/typeprop/CPropTypesSupport.cpp`).
//!
//! Live: the input completion (入力補完): the word file, 英大文字小文字を同一視, and the sources
//! of the candidates, the words of the document and the highlighted keywords
//! (`crate::support::completion`).
//!
//! Also live: the external help files of the type (`F_EXTHELP1`, `F_EXTHTMLHELP` take them before
//! the ones of the common settings, `crate::support::help`).
//!
//! The kind of the input completion (`nHokanType`) lists なし and the plugins that complete
//! (`crate::plugin_complement`). The value is kept when its plugin is not there (disabled, taken
//! away): Sakura shows なし then and writes 0 on OK, MATSU Editor keeps what the file says.
//!
//! Also live: the warning about mixed line endings on saving (`CCodeChecker::OnCheckSave`,
//! `file_ops/save.rs`), the three C/C++ indent items (the smart indent, `settings/view_settings.rs`)
//! and the detection of the indentation style on loading (`CDocEditor::OnAfterLoad`,
//! `file_ops/tests/indent_style.rs`).

use matsu_i18n::{key, tr};

use super::super::ids::{
    CHK_ENTER_AT_END, DETECT_INDENT, EXT_HELP, EXT_HELP_BROWSE, EXT_HTML_HELP,
    EXT_HTML_HELP_BROWSE, HOKAN_BY_FILE, HOKAN_BY_KEYWORD, HOKAN_FILE, HOKAN_FILE_BROWSE,
    HOKAN_LO_HI_CASE, HOKAN_TYPE, HTML_HELP_SINGLE, INDENT_CPP_COMMENT, INDENT_CPP_STRING,
    INDENT_CPP_UNDO,
};
use super::super::plugin_choices::list_unusable;
use crate::common_settings::CommonSettingsDialog;
use crate::common_settings::label::Label;
use crate::common_settings::model::{Control, Item};

/// `GetHokanMethodList`: the plugins that complete are added to the list after なし
/// (`STR_SMART_INDENT_NONE`). `now` is the value the type has: if no choice has it (its plugin is
/// disabled or gone), it is listed too, so that the page shows it and OK keeps it.
pub(in crate::type_settings) fn hokan_types(cx: &gpui::App, now: i32) -> Vec<(String, i32)> {
    let mut list = vec![(tr!("types-support-hokan-type-none").to_owned(), 0)];
    list.extend(crate::plugin_complement::choices(cx));
    list_unusable(&mut list, now);
    list
}

#[cfg(test)]
pub(in crate::type_settings) use crate::support::browse::path_for_box;

/// `IDC_BUTTON_HOKANFILE_REF`: chooses the word file.
fn browse_word_file(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    crate::support::browse::browse_into(
        dialog,
        window,
        cx,
        HOKAN_FILE,
        tr!("types-support-hokan-file-title"),
    );
}

/// `IDC_BUTTON_TYPEOPENHELP1`: chooses the external help file (`*.hlp;*.chm;*.col`).
fn browse_ext_help(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    crate::support::browse::browse_into(
        dialog,
        window,
        cx,
        EXT_HELP,
        tr!("types-support-ext-help-title"),
    );
}

/// `IDC_BUTTON_TYPEOPENEXTHTMLHELP`: chooses the external HTML help file (`*.chm;*.col`).
fn browse_ext_html_help(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    crate::support::browse::browse_into(
        dialog,
        window,
        cx,
        EXT_HTML_HELP,
        tr!("types-support-ext-html-help-title"),
    );
}

pub(in crate::type_settings) fn items() -> Vec<Item> {
    vec![
        Item::group(
            key!("types-support-group-hokan"),
            vec![
                Item::Row(vec![
                    Control::text(HOKAN_FILE, key!("types-support-hokan-file"), "", "").into(),
                    Control::button(
                        HOKAN_FILE_BROWSE,
                        key!("types-support-hokan-file-browse"),
                        browse_word_file,
                    )
                    .named(key!("types-support-hokan-file-browse-name"))
                    .into(),
                    Control::dynamic_choice(HOKAN_TYPE, Label::Empty, "", 0, hokan_types)
                        .named(key!("types-support-hokan-type-name"))
                        .into(),
                ]),
                Item::Row(vec![
                    Control::check(
                        HOKAN_LO_HI_CASE,
                        key!("types-support-hokan-lo-hi-case"),
                        "",
                        false,
                    )
                    .into(),
                    Item::label(key!("types-support-hokan-sources")),
                    Control::check(HOKAN_BY_FILE, key!("types-support-hokan-by-file"), "", true)
                        .into(),
                    Control::check(
                        HOKAN_BY_KEYWORD,
                        key!("types-support-hokan-by-keyword"),
                        "",
                        false,
                    )
                    .into(),
                ]),
            ],
        ),
        Item::group(
            key!("types-support-group-ext-help"),
            vec![Item::Row(vec![
                Control::text(EXT_HELP, Label::Empty, "", "")
                    .named(key!("types-support-ext-help-name"))
                    .into(),
                Control::button(
                    EXT_HELP_BROWSE,
                    key!("types-support-ext-help-browse"),
                    browse_ext_help,
                )
                .named(key!("types-support-ext-help-browse-name"))
                .into(),
            ])],
        ),
        Item::group(
            key!("types-support-group-ext-html-help"),
            vec![
                Item::Row(vec![
                    Control::text(EXT_HTML_HELP, Label::Empty, "", "")
                        .named(key!("types-support-ext-html-help-name"))
                        .into(),
                    Control::button(
                        EXT_HTML_HELP_BROWSE,
                        key!("types-support-ext-html-help-browse"),
                        browse_ext_html_help,
                    )
                    .named(key!("types-support-ext-html-help-browse-name"))
                    .into(),
                ]),
                Control::check(
                    HTML_HELP_SINGLE,
                    key!("types-support-html-help-single"),
                    "",
                    true,
                )
                .into(),
            ],
        ),
        Control::check(
            CHK_ENTER_AT_END,
            key!("types-support-chk-enter-at-end"),
            "",
            true,
        )
        .into(),
        Item::group(
            key!("types-support-group-indent-cpp"),
            vec![
                Item::Row(vec![
                    Control::check(
                        INDENT_CPP_STRING,
                        key!("types-support-indent-cpp-string"),
                        "",
                        true,
                    )
                    .into(),
                    Control::check(
                        INDENT_CPP_COMMENT,
                        key!("types-support-indent-cpp-comment"),
                        "",
                        true,
                    )
                    .into(),
                ]),
                Control::check(
                    INDENT_CPP_UNDO,
                    key!("types-support-indent-cpp-undo"),
                    "",
                    false,
                )
                .into(),
            ],
        ),
        Control::check(DETECT_INDENT, key!("types-support-detect-indent"), "", true).into(),
    ]
}
