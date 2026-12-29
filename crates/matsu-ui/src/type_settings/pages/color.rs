//! 「カラー」: `IDD_PROP_COLOR` (`sakura_core/sakura_rc.rc`), `CPropTypesColor`
//! (`sakura_core/typeprop/CPropTypesColor.cpp`).
//!
//! The list of the color items with 色分け/表示, 太字, 下線, the text color and the background
//! color of the chosen item; the comment styles, the escape of strings, and the columns of the
//! vertical lines. The controls an item does not have are greyed out
//! (`g_ColorAttributeArr`, `ColorSet::attributes`).
//!
//! The dialog keeps the five values of every item ([`item_key`](ids::item_key)); the controls
//! show those of the chosen item, and a change of a control writes it back to the item
//! ([`sync`]). OK puts the items into the type.
//!
//! The dialogs of the page: 文字色統一 and 背景色統一 (`CDlgSameColor`, in `same_color`) and the choice of
//! the keyword sets 2 to 10 (`CDlgKeywordSelect`, in `keyword_select`). The import and export of the colors
//! are in `color_file`.

use matsu_config::settings::ColorSet;
use matsu_i18n::{Key, key};

use super::super::ids::{
    BLOCK1_FROM, BLOCK1_TO, BLOCK2_FROM, BLOCK2_TO, COLOR_BACK, COLOR_BOLD, COLOR_DISP, COLOR_SEL,
    COLOR_TEXT, COLOR_UNDERLINE, COLORS_EXPORT, COLORS_IMPORT, Field, KEYWORD_EDIT, KEYWORD_SELECT,
    LINE_COMMENT, LINE_COMMENT_POS, LINE_COMMENT_POS_ON, SAME_BACK_COLOR, SAME_TEXT_COLOR,
    STRING_END_LINE, STRING_LINE_ONLY, STRING_TYPE, VERT_LINES, item_key,
};
use super::keyword_select::first_set;
use super::same_color::Which;
use crate::common_settings::label::Label;
use crate::common_settings::model::{Control, Item, Values};

/// `STR_STRINGESC_*`: how a quote inside a string is written (the list in `CPropTypesColor.cpp`).
pub(in crate::type_settings) const STRING_TYPES: &[(Key, i32)] = &[
    (key!("types-color-string-c"), 0),
    (key!("types-color-string-plsql"), 1),
    (key!("types-color-string-html"), 2),
    (key!("types-color-string-csharp"), 3),
    (key!("types-color-string-python"), 4),
];

/// `COMMENT_DELIMITER_NUM`'s column spin: 1 to 1000 (`SetUpDownRange(IDC_SPIN_LCColNum, 1, 1000)`).
/// A column typed over it is kept, as in Sakura, where the spin only limits itself.
pub(in crate::type_settings) const COMMENT_COLUMN_MAX: i32 = i32::MAX;

/// The name on the list for every color item, in the order of `ColorSet::all_names`
/// (`ColorInfo_DEFAULT`, `sakura_core/doc/CDocTypeSetting.cpp`, with the strings of
/// `sakura_rc.rc`). The key ends with the name of the entry. The number is the position in the list.
pub(in crate::type_settings) const COLOR_ITEMS: &[(Key, i32)] = &[
    (key!("types-color-item-txt"), 0),
    (key!("types-color-item-rul"), 1),
    (key!("types-color-item-car"), 2),
    (key!("types-color-item-ime"), 3),
    (key!("types-color-item-cbk"), 4),
    (key!("types-color-item-und"), 5),
    (key!("types-color-item-cvl"), 6),
    (key!("types-color-item-not"), 7),
    (key!("types-color-item-lno"), 8),
    (key!("types-color-item-mod"), 9),
    (key!("types-color-item-ebk"), 10),
    (key!("types-color-item-tab"), 11),
    (key!("types-color-item-spc"), 12),
    (key!("types-color-item-zen"), 13),
    (key!("types-color-item-ctl"), 14),
    (key!("types-color-item-eol"), 15),
    (key!("types-color-item-rap"), 16),
    (key!("types-color-item-ver"), 17),
    (key!("types-color-item-eof"), 18),
    (key!("types-color-item-num"), 19),
    (key!("types-color-item-brc"), 20),
    (key!("types-color-item-sel"), 21),
    (key!("types-color-item-fnd"), 22),
    (key!("types-color-item-fn2"), 23),
    (key!("types-color-item-fn3"), 24),
    (key!("types-color-item-fn4"), 25),
    (key!("types-color-item-fn5"), 26),
    (key!("types-color-item-cmt"), 27),
    (key!("types-color-item-sqt"), 28),
    (key!("types-color-item-wqt"), 29),
    (key!("types-color-item-hdc"), 30),
    (key!("types-color-item-url"), 31),
    (key!("types-color-item-kw1"), 32),
    (key!("types-color-item-kw2"), 33),
    (key!("types-color-item-kw3"), 34),
    (key!("types-color-item-kw4"), 35),
    (key!("types-color-item-kw5"), 36),
    (key!("types-color-item-kw6"), 37),
    (key!("types-color-item-kw7"), 38),
    (key!("types-color-item-kw8"), 39),
    (key!("types-color-item-kw9"), 40),
    (key!("types-color-item-kwa"), 41),
    (key!("types-color-item-rk1"), 42),
    (key!("types-color-item-rk2"), 43),
    (key!("types-color-item-rk3"), 44),
    (key!("types-color-item-rk4"), 45),
    (key!("types-color-item-rk5"), 46),
    (key!("types-color-item-rk6"), 47),
    (key!("types-color-item-rk7"), 48),
    (key!("types-color-item-rk8"), 49),
    (key!("types-color-item-rk9"), 50),
    (key!("types-color-item-rka"), 51),
    (key!("types-color-item-dfa"), 52),
    (key!("types-color-item-dfc"), 53),
    (key!("types-color-item-dfd"), 54),
    (key!("types-color-item-mrk"), 55),
    (key!("types-color-item-pgv"), 56),
];

/// The number of the color item that is chosen.
fn chosen(values: &Values) -> usize {
    usize::try_from(values.int(COLOR_SEL)).unwrap_or(0)
}

/// What the chosen item lacks (`LBN_SELCHANGE` greys out the controls it does not have).
fn attributes(values: &Values) -> matsu_config::settings::ColorAttributes {
    ColorSet::all_names()
        .nth(chosen(values))
        .and_then(ColorSet::attributes)
        .unwrap_or_default()
}

fn can_switch_disp(values: &Values) -> bool {
    !attributes(values).force_disp
}

fn can_be_bold(values: &Values) -> bool {
    !attributes(values).no_bold
}

fn can_be_underlined(values: &Values) -> bool {
    !attributes(values).no_underline
}

fn has_text_color(values: &Values) -> bool {
    !attributes(values).no_text
}

fn has_back_color(values: &Values) -> bool {
    !attributes(values).no_back
}

/// The column of a line comment is for the delimiters whose box 桁 is checked
/// (`EnableTypesPropInput`).
const COLUMN_ENABLED: [fn(&Values) -> bool; 3] = [
    |v| v.bool(LINE_COMMENT_POS_ON[0]),
    |v| v.bool(LINE_COMMENT_POS_ON[1]),
    |v| v.bool(LINE_COMMENT_POS_ON[2]),
];

/// `IDC_CHECK_STRINGENDLINE` is for a string that ends at the end of the line.
fn string_ends_at_line_end(values: &Values) -> bool {
    values.bool(STRING_LINE_ONLY)
}

/// Shows the five values of the chosen item in the controls, or keeps a change of a control in
/// its item.
pub(in crate::type_settings) fn sync(values: &mut Values, changed: &'static str) {
    let item = chosen(values);
    match changed {
        COLOR_SEL => {
            for (field, id) in [
                (Field::Disp, COLOR_DISP),
                (Field::Bold, COLOR_BOLD),
                (Field::Underline, COLOR_UNDERLINE),
                (Field::Text, COLOR_TEXT),
                (Field::Back, COLOR_BACK),
            ] {
                if let Some(value) = values.get(item_key(item, field)).cloned() {
                    values.set(id, value);
                }
            }
        }
        COLOR_DISP | COLOR_BOLD | COLOR_UNDERLINE | COLOR_TEXT | COLOR_BACK => {
            let field = match changed {
                COLOR_DISP => Field::Disp,
                COLOR_BOLD => Field::Bold,
                COLOR_UNDERLINE => Field::Underline,
                COLOR_TEXT => Field::Text,
                _ => Field::Back,
            };
            if let Some(value) = values.get(changed).cloned() {
                values.set(item_key(item, field), value);
            }
        }
        _ => {}
    }
}

pub(in crate::type_settings) fn items() -> Vec<Item> {
    vec![Item::Columns(vec![
        vec![Item::group(
            key!("types-color-group-colors"),
            vec![
                Control::list(COLOR_SEL, Label::Empty, "", 0, COLOR_ITEMS)
                    .named(key!("types-color-sel-name"))
                    .on_change(sync)
                    .into(),
                Item::Row(vec![
                    Control::check(COLOR_DISP, key!("types-color-disp"), "", true)
                        .when(can_switch_disp)
                        .on_change(sync)
                        .into(),
                    Control::check(COLOR_BOLD, key!("types-color-bold"), "", false)
                        .when(can_be_bold)
                        .on_change(sync)
                        .into(),
                    Control::check(COLOR_UNDERLINE, key!("types-color-underline"), "", false)
                        .when(can_be_underlined)
                        .on_change(sync)
                        .into(),
                ]),
                Item::Row(vec![
                    Control::color(COLOR_TEXT, key!("types-color-text"), "", 0)
                        .when(has_text_color)
                        .on_change(sync)
                        .into(),
                    Control::button(
                        SAME_TEXT_COLOR,
                        key!("types-color-same-text"),
                        |d, _, cx| {
                            d.same_color(Which::Text, cx);
                        },
                    )
                    .when(has_text_color)
                    .into(),
                ]),
                Item::Row(vec![
                    Control::color(COLOR_BACK, key!("types-color-back"), "", 0)
                        .when(has_back_color)
                        .on_change(sync)
                        .into(),
                    Control::button(
                        SAME_BACK_COLOR,
                        key!("types-color-same-back"),
                        |d, _, cx| {
                            d.same_color(Which::Back, cx);
                        },
                    )
                    .when(has_back_color)
                    .into(),
                ]),
                Item::Row(vec![
                    Control::button(
                        COLORS_IMPORT,
                        key!("types-color-import"),
                        |d, window, cx| d.colors_import(window, cx),
                    )
                    .into(),
                    Control::button(
                        COLORS_EXPORT,
                        key!("types-color-export"),
                        |d, window, cx| d.colors_export(window, cx),
                    )
                    .into(),
                ]),
            ],
        )],
        vec![
            Item::group(
                key!("types-color-group-keywords"),
                vec![
                    Item::Custom(first_set),
                    Item::Row(vec![
                        Control::button(
                            KEYWORD_SELECT,
                            key!("types-color-keyword-select"),
                            |d, _, cx| {
                                d.keyword_select(cx);
                            },
                        )
                        .into(),
                        Control::button(
                            KEYWORD_EDIT,
                            key!("types-color-keyword-edit"),
                            |d, _, cx| {
                                d.keyword_edit(cx);
                            },
                        )
                        .into(),
                    ]),
                ],
            ),
            Item::group(
                key!("types-color-group-comments"),
                vec![
                    Item::Row(vec![
                        Control::text(BLOCK1_FROM, key!("types-color-block1-from"), "", "").into(),
                        Control::text(BLOCK1_TO, key!("types-color-block1-to"), "", "").into(),
                    ]),
                    Item::Row(vec![
                        Control::text(BLOCK2_FROM, key!("types-color-block2-from"), "", "").into(),
                        Control::text(BLOCK2_TO, key!("types-color-block2-to"), "", "").into(),
                    ]),
                    line_comment_row(
                        0,
                        key!("types-color-line-comment1"),
                        key!("types-color-line-comment1-pos-on"),
                    ),
                    line_comment_row(
                        1,
                        key!("types-color-line-comment2"),
                        key!("types-color-line-comment2-pos-on"),
                    ),
                    line_comment_row(
                        2,
                        key!("types-color-line-comment3"),
                        key!("types-color-line-comment3-pos-on"),
                    ),
                ],
            ),
            Item::group(
                key!("types-color-group-strings"),
                vec![
                    Control::choice(STRING_TYPE, Label::Empty, "", 0, STRING_TYPES)
                        .named(key!("types-color-string-type-name"))
                        .into(),
                    Control::check(
                        STRING_LINE_ONLY,
                        key!("types-color-string-line-only"),
                        "",
                        false,
                    )
                    .into(),
                    Control::check(
                        STRING_END_LINE,
                        key!("types-color-string-end-line"),
                        "",
                        false,
                    )
                    .when(string_ends_at_line_end)
                    .into(),
                ],
            ),
            Control::text(VERT_LINES, key!("types-color-vert-lines"), "", "").into(),
            Item::label(key!("types-color-vert-lines-note")),
        ],
    ])]
}

/// The names of the column boxes of the three line comments (`line_comment_row`).
const LINE_COMMENT_POS_NAMES: [Key; 3] = [
    key!("types-color-line-comment1-pos-name"),
    key!("types-color-line-comment2-pos-name"),
    key!("types-color-line-comment3-pos-name"),
];

/// A line comment: the delimiter, the box 桁 and the column.
fn line_comment_row(n: usize, label: Key, column_label: Key) -> Item {
    Item::Row(vec![
        Control::text(LINE_COMMENT[n], label, "", "").into(),
        Control::check(LINE_COMMENT_POS_ON[n], column_label, "", false).into(),
        Control::number(
            LINE_COMMENT_POS[n],
            Label::Empty,
            "",
            1,
            0,
            COMMENT_COLUMN_MAX,
        )
        .spin_range(1, 1000)
        .named(LINE_COMMENT_POS_NAMES[n])
        .when(COLUMN_ENABLED[n])
        .into(),
    ])
}
