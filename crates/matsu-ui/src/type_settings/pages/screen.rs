//! 「スクリーン」: `IDD_PROP_SCREEN` (`sakura_core/sakura_rc.rc`), `CPropTypesScreen`
//! (`sakura_core/typeprop/CPropTypesScreen.cpp`).
//!
//! Live: the layout (the wrap, the space between characters and lines, the TAB width and mark, the
//! TSV and CSV modes, the hanging and the line breaking rules, the wrapped line indent), the
//! outline rule, the font of the type, and the indent of what
//! is typed (the Tab key that inserts spaces, auto indent with the ideographic space, smart indent,
//! the other indent chars, the trailing spaces of the line a line break leaves).

use matsu_config::settings::type_rules::outline_type;
use matsu_config::settings::types::{COLUMN_SPACE_MAX, LINE_SPACE_MAX};
use matsu_i18n::{Key, key, tr};

use super::super::ids::{
    AUTO_INDENT, AUTO_INDENT_ZENSPACE, COLUMN_SPACE, INDENT_CHARS, INDENT_LAYOUT, INS_SPACE,
    KINSOKU_HEAD, KINSOKU_HEAD_CHARS, KINSOKU_HIDE, KINSOKU_KUTO, KINSOKU_KUTO_CHARS, KINSOKU_RET,
    KINSOKU_TAIL, KINSOKU_TAIL_CHARS, LINE_SPACE, MAX_LINE_KETAS, OUTLINE, OUTLINE_MODE,
    OUTLINE_RULE_BROWSE, OUTLINE_RULE_FILE, RTRIM_PREV_LINE, SMART_INDENT, TAB_ARROW, TAB_SPACE,
    TAB_VIEW_STRING, TSV_MODE, TYPE_EXTS, TYPE_FONT, TYPE_FONT_BUTTON, TYPE_INDEX, TYPE_NAME,
    USE_TYPE_FONT, WORD_WRAP, WRAP_METHOD,
};
use super::super::plugin_choices::{list_unusable, smart_indent_plugs};
use crate::common_settings::CommonSettingsDialog;
use crate::common_settings::label::Label;
use crate::common_settings::model::{Control, Item, Value, Values};

/// `TABSPACE_MAX`, and the least TAB width of `GetData` (`t_max(1, t_min(64, ...))`).
pub(in crate::type_settings) const TAB_SPACE_RANGE: (i32, i32) = (1, 64);
/// `MINLINEKETAS` and `MAXLINEKETAS`.
pub(in crate::type_settings) const WRAP_COLUMN_RANGE: (i32, i32) = (10, 10240);

/// `WrapMethodArr`: `WRAP_NO_TEXT_WRAP`, `WRAP_SETTING_WIDTH`, `WRAP_WINDOW_WIDTH`.
pub(in crate::type_settings) const WRAP_METHODS: &[(Key, i32)] = &[
    (key!("types-screen-wrap-method-none"), 0),
    (key!("types-screen-wrap-method-column"), 1),
    (key!("types-screen-wrap-method-window"), 2),
];

/// `TabArrowArr`.
pub(in crate::type_settings) const TAB_ARROWS: &[(Key, i32)] = &[
    (key!("types-screen-tab-arrow-character"), 0),
    (key!("types-screen-tab-arrow-short"), 1),
    (key!("types-screen-tab-arrow-long"), 2),
];

/// `TsvModeArr`.
pub(in crate::type_settings) const TSV_MODES: &[(Key, i32)] = &[
    (key!("types-screen-tsv-mode-none"), 0),
    (key!("types-screen-tsv-mode-tsv"), 1),
    (key!("types-screen-tsv-mode-csv"), 2),
];

/// `SmartIndentArr`.
pub(in crate::type_settings) const SMART_INDENTS: &[(Key, i32)] = &[
    (key!("types-screen-smart-indent-none"), 0),
    (key!("types-screen-smart-indent-c-cpp"), 1),
];

/// `IndentTypeArr`.
pub(in crate::type_settings) const INDENT_LAYOUTS: &[(Key, i32)] = &[
    (key!("types-screen-indent-layout-none"), 0),
    (key!("types-screen-indent-layout-tx2x"), 1),
    (key!("types-screen-indent-layout-line-start"), 2),
];

/// `OlmArr`: the standard rules of the outline, in Sakura's order.
pub(in crate::type_settings) const OUTLINES: &[(Key, i32)] = &[
    (key!("types-screen-outline-c-cpp"), outline_type::C_CPP),
    (key!("types-screen-outline-c"), outline_type::C),
    (key!("types-screen-outline-cpp"), outline_type::CPP),
    (key!("types-screen-outline-plsql"), outline_type::PLSQL),
    (key!("types-screen-outline-java"), outline_type::JAVA),
    (key!("types-screen-outline-cobol"), outline_type::COBOL),
    (key!("types-screen-outline-perl"), outline_type::PERL),
    (key!("types-screen-outline-asm"), outline_type::ASM),
    (key!("types-screen-outline-vb"), outline_type::VB),
    (key!("types-screen-outline-python"), outline_type::PYTHON),
    (key!("types-screen-outline-erlang"), outline_type::ERLANG),
    (key!("types-screen-outline-wztxt"), outline_type::WZTXT),
    (key!("types-screen-outline-html"), outline_type::HTML),
    (key!("types-screen-outline-xml"), outline_type::XML),
    (key!("types-screen-outline-tex"), outline_type::TEX),
    (key!("types-screen-outline-text"), outline_type::TEXT),
];

/// `SMART_INDENTS` and, after them, the plugs of the `SmartIndent` jack of the plugins that may run
/// (`CJackManager::RegisterPlug` adds them with `CPropTypesScreen::AddSIndentMethod`: the label of the
/// plug, and the function code of the plug as the number). `now` is the number the type has: if no
/// choice has it (its plugin is off or gone), it is listed last as 「（使えないプラグイン N）」, so that
/// the page shows it and OK keeps it (the user decided so on 2026-11-03; Sakura shows the first choice
/// and writes it).
pub(in crate::type_settings) fn smart_indent_types(cx: &gpui::App, now: i32) -> Vec<(String, i32)> {
    let mut list: Vec<(String, i32)> = SMART_INDENTS
        .iter()
        .map(|(label, value)| (label.text().to_owned(), *value))
        .collect();
    list.extend(smart_indent_plugs(cx));
    list_unusable(&mut list, now);
    list
}

/// `OUTLINES` and, after them, the outlines of the plugins that may run (`CJackManager::RegisterPlug`
/// adds them with `CPropTypesScreen::AddOutlineMethod`: the label of the plug, and the function code
/// of the plug as the number). `now` is the number the type has: if no choice has it (its plugin is off
/// or gone), it is listed last as 「（使えないプラグイン N）」, so that the page shows it and OK keeps it
/// (the user decided so on 2026-11-03; Sakura shows the first choice and writes it).
pub(in crate::type_settings) fn outline_types(_: &gpui::App, now: i32) -> Vec<(String, i32)> {
    let mut list: Vec<(String, i32)> = OUTLINES
        .iter()
        .map(|(label, value)| (label.text().to_owned(), *value))
        .collect();
    list.extend(crate::plugin_outline::choices());
    list_unusable(&mut list, now);
    list
}

/// The outline is the rule of the list (0) or a rule file (1).
pub(in crate::type_settings) const OUTLINE_STANDARD: i32 = 0;
pub(in crate::type_settings) const OUTLINE_FILE: i32 = 1;

/// The name and the extensions of the basic type cannot be changed (`m_nIdx == 0`).
fn not_basic_type(values: &Values) -> bool {
    values.int(TYPE_INDEX) != 0
}

/// `EnableWindow(IDC_EDIT_TABVIEWSTRING, m_bTabArrow == TABARROW_STRING)`.
fn tab_is_a_string(values: &Values) -> bool {
    values.int(TAB_ARROW) == 0
}

/// `IDC_COMBO_OUTLINES` is for the standard rule.
fn outline_is_standard(values: &Values) -> bool {
    values.int(OUTLINE_MODE) == OUTLINE_STANDARD
}

/// `IDC_EDIT_OUTLINERULEFILE` is for the rule file.
fn outline_is_file(values: &Values) -> bool {
    values.int(OUTLINE_MODE) == OUTLINE_FILE
}

/// `IDC_CHECK_KINSOKUHIDE` is enabled while a line end or punctuation hangs.
fn something_hangs(values: &Values) -> bool {
    values.bool(KINSOKU_RET) || values.bool(KINSOKU_KUTO)
}

/// `EnableWindow(IDC_CHECK_USETYPEFONT, m_bUseTypeFont)`: the check box can only be cleared; the
/// button of the font checks it again.
fn type_font_is_used(values: &Values) -> bool {
    values.bool(USE_TYPE_FONT)
}

/// `IDC_BUTTON_TYPEFONT` (`CPropTypesScreen::DispatchEvent`): the font dialog starts with the font of
/// the type if it is used, else the common font. The font chosen is the font of the type.
fn choose_type_font(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    let values = dialog.values();
    let initial = if values.bool(USE_TYPE_FONT) {
        values.font(TYPE_FONT)
    } else {
        crate::font_dialog::apply::common_font(cx).font
    };
    dialog.choose_font(TYPE_FONT, initial, window, cx);
}

/// A font chosen is used (`m_bUseTypeFont = true`).
fn type_font_chosen(values: &mut Values, _: &'static str) {
    values.set(USE_TYPE_FONT, Value::Bool(true));
}

/// `IDC_STATIC_TYPEFONT`: the face and the size of the font of the type, empty while it is not used
/// (`SetFontLabel`).
fn type_font_label(
    dialog: &CommonSettingsDialog,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) -> gpui::AnyElement {
    let values = dialog.values();
    let font = values.bool(USE_TYPE_FONT).then(|| values.font(TYPE_FONT));
    crate::common_settings::model::font_label(font.as_ref(), cx)
}

/// `IDC_BUTTON_RULEFILE_REF`: chooses the rule file of the outline (`*.rul;*.rule;*.txt`); a file
/// under the folder of the settings file is given relative to it (`CDlgOpenFile::SelectFile`).
fn browse_rule_file(
    dialog: &mut CommonSettingsDialog,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CommonSettingsDialog>,
) {
    crate::support::browse::browse_into(
        dialog,
        window,
        cx,
        OUTLINE_RULE_FILE,
        tr!("types-screen-outline-rule-title"),
    );
}

/// Choosing the standard rule selects the first of the list (`IDC_RADIO_OUTLINEDEFAULT`).
fn outline_mode_changed(values: &mut Values, id: &'static str) {
    if id == OUTLINE_MODE && values.int(OUTLINE_MODE) == OUTLINE_STANDARD {
        values.set(
            OUTLINE,
            crate::common_settings::model::Value::Int(OUTLINES[0].1),
        );
    }
}

pub(in crate::type_settings) fn items() -> Vec<Item> {
    let (wrap_min, wrap_max) = WRAP_COLUMN_RANGE;
    let (tab_min, tab_max) = TAB_SPACE_RANGE;
    vec![
        Item::Row(vec![
            Control::text(TYPE_NAME, key!("types-screen-type-name"), "", "")
                .when(not_basic_type)
                .into(),
            Control::text(TYPE_EXTS, key!("types-screen-type-exts"), "", "")
                .when(not_basic_type)
                .into(),
        ]),
        Item::Columns(vec![
            vec![
                Item::group(
                    key!("types-screen-group-layout"),
                    vec![
                        Control::choice(
                            WRAP_METHOD,
                            key!("types-screen-wrap-method"),
                            "",
                            0,
                            WRAP_METHODS,
                        )
                        .into(),
                        Control::number(
                            MAX_LINE_KETAS,
                            key!("types-screen-max-line-ketas"),
                            "",
                            wrap_max,
                            wrap_min,
                            wrap_max,
                        )
                        .spin()
                        .into(),
                        Item::Row(vec![
                            Control::number(
                                COLUMN_SPACE,
                                key!("types-screen-column-space"),
                                "",
                                0,
                                0,
                                COLUMN_SPACE_MAX,
                            )
                            .spin()
                            .into(),
                            Item::label(key!("types-screen-column-space-after")),
                        ]),
                        Item::Row(vec![
                            Control::number(
                                LINE_SPACE,
                                key!("types-screen-line-space"),
                                "",
                                1,
                                -LINE_SPACE_MAX,
                                LINE_SPACE_MAX,
                            )
                            .spin()
                            .into(),
                            Item::label(key!("types-screen-line-space-after")),
                        ]),
                        Control::number(
                            TAB_SPACE,
                            key!("types-screen-tab-space"),
                            "",
                            4,
                            tab_min,
                            tab_max,
                        )
                        .spin()
                        .into(),
                        Item::Row(vec![
                            Control::choice(
                                TAB_ARROW,
                                key!("types-screen-tab-arrow"),
                                "",
                                0,
                                TAB_ARROWS,
                            )
                            .into(),
                            Control::text(TAB_VIEW_STRING, Label::Empty, "", "^       ")
                                .named(key!("types-screen-tab-view-string-name"))
                                .when(tab_is_a_string)
                                .into(),
                        ]),
                        Control::check(INS_SPACE, key!("types-screen-ins-space"), "", false).into(),
                        Control::choice(TSV_MODE, Label::Empty, "", 0, TSV_MODES)
                            .named(key!("types-screen-tsv-mode-name"))
                            .into(),
                    ],
                ),
                Item::group(
                    key!("types-screen-group-indent"),
                    vec![
                        Item::Row(vec![
                            Control::check(AUTO_INDENT, key!("types-screen-auto-indent"), "", true)
                                .into(),
                            Control::check(
                                AUTO_INDENT_ZENSPACE,
                                key!("types-screen-auto-indent-zenspace"),
                                "",
                                true,
                            )
                            .into(),
                        ]),
                        Control::dynamic_choice(
                            SMART_INDENT,
                            key!("types-screen-smart-indent"),
                            "",
                            0,
                            smart_indent_types,
                        )
                        .into(),
                        Control::text(INDENT_CHARS, key!("types-screen-indent-chars"), "", "")
                            .into(),
                        Control::choice(
                            INDENT_LAYOUT,
                            key!("types-screen-indent-layout"),
                            "",
                            0,
                            INDENT_LAYOUTS,
                        )
                        .into(),
                        Control::check(
                            RTRIM_PREV_LINE,
                            key!("types-screen-rtrim-prev-line"),
                            "",
                            false,
                        )
                        .into(),
                    ],
                ),
            ],
            vec![
                Item::group(
                    key!("types-screen-group-outline"),
                    vec![
                        Control::radio(
                            OUTLINE_MODE,
                            key!("types-screen-outline-standard"),
                            "",
                            OUTLINE_STANDARD,
                            OUTLINE_STANDARD,
                        )
                        .on_change(outline_mode_changed)
                        .into(),
                        Control::dynamic_choice(
                            OUTLINE,
                            Label::Empty,
                            "",
                            OUTLINES[0].1,
                            outline_types,
                        )
                        .named(key!("types-screen-outline-name"))
                        .when(outline_is_standard)
                        .into(),
                        Control::radio(
                            OUTLINE_MODE,
                            key!("types-screen-outline-file"),
                            "",
                            OUTLINE_FILE,
                            OUTLINE_STANDARD,
                        )
                        .on_change(outline_mode_changed)
                        .into(),
                        Item::Row(vec![
                            Control::text(OUTLINE_RULE_FILE, Label::Empty, "", "")
                                .named(key!("types-screen-outline-rule-file-name"))
                                .when(outline_is_file)
                                .into(),
                            Control::button(
                                OUTLINE_RULE_BROWSE,
                                key!("types-screen-outline-rule-browse"),
                                browse_rule_file,
                            )
                            .named(key!("types-screen-outline-rule-browse-name"))
                            .when(outline_is_file)
                            .into(),
                        ]),
                    ],
                ),
                Item::group(
                    key!("types-screen-group-font"),
                    vec![
                        Item::Row(vec![
                            Control::check(
                                USE_TYPE_FONT,
                                key!("types-screen-use-type-font"),
                                "",
                                false,
                            )
                            .when(type_font_is_used)
                            .into(),
                            Control::button(
                                TYPE_FONT_BUTTON,
                                key!("types-screen-type-font-button"),
                                choose_type_font,
                            )
                            .into(),
                            Item::Custom(type_font_label),
                        ]),
                        Item::Hidden(vec![
                            Control::font(TYPE_FONT, "", None, None).on_change(type_font_chosen),
                        ]),
                    ],
                ),
                Item::group(
                    key!("types-screen-group-kinsoku"),
                    vec![
                        Control::check(WORD_WRAP, key!("types-screen-word-wrap"), "", false).into(),
                        Control::check(KINSOKU_RET, key!("types-screen-kinsoku-ret"), "", false)
                            .into(),
                        Control::check(KINSOKU_HIDE, key!("types-screen-kinsoku-hide"), "", false)
                            .when(something_hangs)
                            .into(),
                        Item::Row(vec![
                            Control::check(
                                KINSOKU_KUTO,
                                key!("types-screen-kinsoku-kuto"),
                                "",
                                false,
                            )
                            .into(),
                            Control::text(KINSOKU_KUTO_CHARS, Label::Empty, "", "、。，．､｡,.")
                                .named(key!("types-screen-kinsoku-kuto-chars-name"))
                                .into(),
                        ]),
                        Item::Row(vec![
                            Control::check(
                                KINSOKU_HEAD,
                                key!("types-screen-kinsoku-head"),
                                "",
                                false,
                            )
                            .into(),
                            Control::text(KINSOKU_HEAD_CHARS, Label::Empty, "", "")
                                .named(key!("types-screen-kinsoku-head-chars-name"))
                                .into(),
                        ]),
                        Item::Row(vec![
                            Control::check(
                                KINSOKU_TAIL,
                                key!("types-screen-kinsoku-tail"),
                                "",
                                false,
                            )
                            .into(),
                            Control::text(KINSOKU_TAIL_CHARS, Label::Empty, "", "")
                                .named(key!("types-screen-kinsoku-tail-chars-name"))
                                .into(),
                        ]),
                    ],
                ),
            ],
        ]),
    ]
}
