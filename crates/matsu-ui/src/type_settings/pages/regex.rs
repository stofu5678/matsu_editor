//! 「正規表現キーワード」: `IDD_PROP_REGEX` (`sakura_core/sakura_rc.rc`), `CPropTypesRegex`
//! (`sakura_core/typeprop/CPropTypesRegex.cpp`).
//!
//! Live: 正規表現キーワードを使用する (`bUseRegexKeyword`) and the list of the keywords
//! (`RxKey[NNN]`) with the edit boxes and the buttons 先頭, 上へ, 下へ, 最終, 挿入, 追加, 更新, 削除
//! (the editable list of the settings, [`crate::common_settings::table`]). The coloring reads both
//! (`matsu_coloring::regex_keyword`).
//!
//! The rules of the buttons are those of the list (`CPropFileName` and `CPropTypesRegex` are the
//! same); a keyword is checked before it is put in (`CheckKeywordList`): it must be framed as
//! `/.../k` (`RegexKeyCheckSyntax`) and must not be there already. Sakura also compiles the
//! pattern (with MATSU's engine, [`matsu_coloring::keyword_compiles`]) and asks whether to register
//! a keyword that does not compile, the answer being no at first (`STR_PROPTYPEREGEX_INVALID`); the
//! coloring leaves out what does not compile. Sakura shows the message of the engine only for the
//! other callers of the check, not here.
//!
//! A row holds the color as the name of its entry (`TXT`, `RK1` ...), which is what the files hold; the list and the
//! box show the name of the entry in the language of the program ([`shown`]).
//!
//! The color is typed in an edit box here (Sakura has a drop-down list), and [`prepare`] turns the text into the
//! entry ([`read_color`]): a name that is no color a keyword may have becomes 正規表現キーワード1.
//!
//! インポート and エクスポート read and write `.rkw` files ([`super::regex_file`]).

use std::path::Path;

use matsu_config::Profile;
use matsu_config::settings::ColorSet;
use matsu_config::settings::type_rules::MAX_REGEX_KEYWORDS;
use matsu_i18n::{Key, Language, key, tr};

use super::super::ids::{REGEX_EXPORT, REGEX_IMPORT, REGEX_LIST, USE_REGEX};
use super::color::COLOR_ITEMS;
use crate::common_settings::label::Label;
use crate::common_settings::model::{Control, Item};
use crate::common_settings::table::{Column, Op, Row, Storage, TableSpec};

/// `MAX_REGEX_KEYWORDLEN - 1`: the longest keyword.
const KEYWORD_CHARS: usize = 999;

/// The column of the color.
const COLOR: usize = 1;

/// The list. The type sheet keeps the rows in the type (`values.rs`), not by `storage`.
pub(in crate::type_settings) static LIST: TableSpec = TableSpec {
    columns: &[
        Column {
            title: Label::Key(key!("types-regex-list-keyword")),
            edit_label: Label::Key(key!("types-regex-list-keyword-edit")),
            key: "",
            width: 54,
            max_chars: KEYWORD_CHARS,
        },
        Column {
            title: Label::Key(key!("types-regex-list-color")),
            edit_label: Label::Key(key!("types-regex-list-color-edit")),
            key: "",
            width: 38,
            max_chars: 255,
        },
    ],
    max_rows: MAX_REGEX_KEYWORDS,
    ops: &Op::ALL,
    defaults: Vec::new,
    storage: Storage::Custom {
        load: |_: &Profile| None,
        store: |_, _| Ok(false),
    },
    // `STR_PROPTYPEREGEX_NOREG`
    full_message: Label::Key(key!("types-regex-full")),
    prepare: Some(prepare),
    confirm: Some(confirm),
};

/// `CPropTypesRegex::CheckKeywordList`: the keyword is framed, and no other row has it. The color comes as it was
/// typed and leaves as the name of its entry.
fn prepare(
    row: &mut Row,
    rows: &[Row],
    updating: Option<usize>,
    _base: Option<&Path>,
) -> Result<(), String> {
    if !matsu_coloring::has_keyword_form(&row[0]) {
        // `STR_PROPTYPEREGEX_KAKOMI`
        return Err(tr!("types-regex-not-framed").to_owned());
    }
    let repeated = rows
        .iter()
        .enumerate()
        .any(|(i, other)| Some(i) != updating && other[0] == row[0]);
    if repeated {
        // `STR_PROPTYPEREGEX_ALREADY`
        return Err(tr!("types-regex-already").to_owned());
    }
    // The drop-down list of Sakura has only these colors.
    row[COLOR] = read_color(&row[COLOR]).unwrap_or(DEFAULT_COLOR).to_owned();
    Ok(())
}

/// `CheckKeywordList`: a keyword that does not compile is put in only when the user says so
/// (`STR_PROPTYPEREGEX_INVALID`).
fn confirm(row: &Row) -> Option<Label> {
    (!matsu_coloring::keyword_compiles(&row[0]))
        .then_some(Label::Key(key!("types-regex-not-compiled")))
}

/// 正規表現キーワード1: the color of a keyword whose own is not found (`GetData`: `COLORIDX_REGEX1`).
const DEFAULT_COLOR: &str = "RK1";

/// The entries of the colors, each with its name on the list.
fn entries() -> impl Iterator<Item = (&'static str, Key)> {
    ColorSet::all_names()
        .zip(COLOR_ITEMS)
        .map(|(name, (label, _))| (name, *label))
}

/// Whether a keyword may have the color entry `name`: the items that have both a text color and a background
/// (`SetData`: not `COLOR_ATTRIB_NO_TEXT` and not `COLOR_ATTRIB_NO_BACK`).
pub(in crate::type_settings) fn is_keyword_color(name: &str) -> bool {
    ColorSet::attributes(name).is_some_and(|a| !a.no_text && !a.no_back)
}

/// The color entry `name` as a row holds it; 正規表現キーワード1 for a name that is none.
pub(in crate::type_settings) fn color_entry(name: &str) -> &'static str {
    ColorSet::all_names()
        .find(|n| *n == name)
        .unwrap_or(DEFAULT_COLOR)
}

/// The color entry that `text` says, for a keyword: the name of the entry (`GetColorIndexByName`) or its name on the
/// list (`m_szName`). The name may be in any language, not only in the one of the program: a file may come from
/// another program, and the box may still show what it was filled with before the language changed. A color that a
/// keyword may not have is 正規表現キーワード1, as in `GetData`; `None` for a text that is no color.
pub(in crate::type_settings) fn read_color(text: &str) -> Option<&'static str> {
    let is_shown = |label: Key| {
        Language::ALL
            .into_iter()
            .any(|language| label.text_for(language) == text)
    };
    let (name, _) = entries().find(|(name, label)| *name == text || is_shown(*label))?;
    Some(if is_keyword_color(name) {
        name
    } else {
        DEFAULT_COLOR
    })
}

/// What the list and the box under it show for a cell: the name of the color for its entry.
pub(in crate::type_settings) fn shown(column: usize, value: &str) -> Option<Label> {
    let (_, label) = entries().find(|(name, _)| column == COLOR && *name == value)?;
    Some(label.into())
}

pub(in crate::type_settings) fn items() -> Vec<Item> {
    vec![
        Item::Row(vec![
            Control::check(USE_REGEX, key!("types-regex-use"), "", false).into(),
            Item::label(key!("types-regex-engine")),
        ]),
        Control::table(REGEX_LIST, key!("types-regex-list"), &LIST)
            .showing(shown)
            .into(),
        Item::Row(vec![
            Item::label(key!("types-regex-url-note")),
            Control::button(REGEX_IMPORT, key!("types-regex-import"), |d, window, cx| {
                d.regex_import(window, cx)
            })
            .into(),
            Control::button(REGEX_EXPORT, key!("types-regex-export"), |d, window, cx| {
                d.regex_export(window, cx)
            })
            .into(),
        ]),
    ]
}
