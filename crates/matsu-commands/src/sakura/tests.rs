//! Checks of the generated tables against what Sakura's source says.
//!
//! The counts below were taken from Sakura's files without the generator (commit 48db6c7c25e2):
//! - functions: 474 `F_` entries in `sakura_core/Funccode_x.hsrc`, minus 13 that only mark a range
//!   or are -1 (`F_INVALID`, `*_FIRST`, `*_LAST`, `F_CUSTMENU_BASE`, `F_USERMACRO_0`), plus 63
//!   `#define F_` lines in `src/main/resources/sakura_rc.h` (menu labels) = 524.
//! - key bindings: 100 rows in `KeyDataInit` of `sakura_core/func/CKeyBind.cpp`.
//! - main menu: 337 lines in `src/main/resources/MainMenu.ini`, minus the first (a flag) = 336.
//! - groups: 15 `STR_ERR_DLGFUNCLKUP04`..`18` in `sakura_core/func/Funccode.cpp`.

use std::borrow::Cow;
use std::collections::HashSet;

use matsu_i18n::Language;

use super::modifier::{CTRL, SHIFT};
use super::{
    FUNCTION_GROUPS, FUNCTIONS, Function, FunctionKind, FunctionLabel, KEY_BINDINGS,
    KEY_PARENTHESES, KeyBinding, MAIN_MENU, MenuItem, MenuKind,
};

fn function(name: &str) -> &'static Function {
    FUNCTIONS
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("no function {name}"))
}

/// The label of a function in Japanese, the language of the tests.
fn label(name: &str) -> Option<Cow<'static, str>> {
    function(name).label.map(FunctionLabel::text)
}

/// The label that a menu item shows: its own name, or the label of its function.
fn label_of(item: &MenuItem) -> Option<Cow<'static, str>> {
    let function = FUNCTIONS.iter().find(|f| f.code == item.code)?;
    let own = item.name.map(|name| Cow::Borrowed(name.text()));
    own.or_else(|| Some(function.label?.text()))
}

fn key(name: &str) -> &'static KeyBinding {
    KEY_BINDINGS
        .iter()
        .find(|k| k.key_name == name)
        .unwrap_or_else(|| panic!("no key {name}"))
}

/// Functions that only MATSU Editor has (`xtask/src/matsu_extras.rs`): `F_COPY_LF`, `F_COPY_CR`, `F_PREVIEW_TAB`, `F_SHELL_TAB`, `F_PLSQL_COMPILE_ON_DATABASE_CHOICE` and
/// the six encodings and decodings of the selection (`F_URL_ENCODE` ... `F_BASE64_DECODE_TEXT`), also in the
/// main menu, where the six have two separator lines of their own (`MATSU_MENU_SEPARATORS`). The counts in
/// the comments above are Sakura's.
const MATSU_ONLY: usize = 11;
/// The 54 functions of the one-liners (ADR-0029, 0030): `F_ONELINER_0` ... `F_ONELINER_49`, `F_ONELINER_LIST` (a
/// `MenuSpecial`), `F_ONELINER_DIALOG`, `F_ONELINER_SETTINGS` and `F_AI_LOG_SHOW`. The main menu has a submenu for them (5 rows).
const ONELINER_MENU_ITEMS: usize = 5;
const ONELINER_FUNCTIONS: usize = 54;
/// The 53 functions of sending to a generative AI (ADR-0035): `F_AI_PROMPT_0` ... `F_AI_PROMPT_49` (mode a), `F_AI_PROMPT_LIST`
/// (a `MenuSpecial`), `F_AI_ASK` and `F_AI_SETTINGS`. The main menu has a submenu for them and the log (7 rows).
const AI_PROMPT_FUNCTIONS: usize = 53;
const AI_MENU_ITEMS: usize = 7;
const MATSU_MENU_SEPARATORS: usize = 2;

#[test]
fn counts_match_sakura() {
    assert_eq!(
        FUNCTIONS.len(),
        524 + MATSU_ONLY + ONELINER_FUNCTIONS + AI_PROMPT_FUNCTIONS
    );
    assert_eq!(KEY_BINDINGS.len(), 100);
    assert_eq!(
        MAIN_MENU.len(),
        336 + MATSU_ONLY + MATSU_MENU_SEPARATORS + ONELINER_MENU_ITEMS + AI_MENU_ITEMS
    );
    assert_eq!(FUNCTION_GROUPS.len(), 15);
}

#[test]
fn kinds_match_sakura_ranges() {
    let count = |kind| FUNCTIONS.iter().filter(|f| f.kind == kind).count();
    assert_eq!(count(FunctionKind::Reserved), 9);
    assert_eq!(count(FunctionKind::MenuSpecial), 6 + 1 + 1);
    assert_eq!(count(FunctionKind::MenuLabel), 63);
    assert_eq!(count(FunctionKind::MacroFunction), 59);
    assert_eq!(count(FunctionKind::Internal), 3);
    assert_eq!(count(FunctionKind::MacroOnly), 23);
    assert_eq!(
        count(FunctionKind::Command),
        524 - 9 - 6 - 63 - 59 - 3 - 23 + MATSU_ONLY + ONELINER_FUNCTIONS + AI_PROMPT_FUNCTIONS - 2
    );
}

#[test]
fn codes_names_and_ids_are_unique() {
    let mut names = HashSet::new();
    let mut ids = HashSet::new();
    let mut codes = HashSet::new();
    for f in FUNCTIONS {
        assert!(names.insert(f.name), "duplicate name {}", f.name);
        assert!(ids.insert(f.id), "duplicate ID {}", f.id);
        assert!(f.name.starts_with("F_"), "{}", f.name);
        // Only the placeholders (F_0, F_DISABLE, ...) share a code.
        if f.kind != FunctionKind::Reserved {
            assert!(
                codes.insert(f.code),
                "duplicate code {} ({})",
                f.code,
                f.name
            );
        }
    }
}

#[test]
fn ids_follow_the_convention() {
    // ADR-0013 uses `delete_line` for F_DELETE_LINE.
    assert_eq!(function("F_DELETE_LINE").id, "delete_line");
    assert_eq!(function("F_WordDeleteToStart").id, "word_delete_to_start");
    assert_eq!(function("F_OPEN_HfromtoC").id, "open_hfromto_c");
    for f in FUNCTIONS {
        assert!(
            f.id.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "{}: {}",
            f.name,
            f.id
        );
    }
}

#[test]
fn function_spot_checks() {
    // Values from sakura_core/Funccode_x.hsrc.
    assert_eq!(function("F_FILESAVE").code, 30103);
    assert_eq!(function("F_FILESAVE").kind, FunctionKind::Command);
    assert_eq!(function("F_UNDO").code, 30210);
    assert_eq!(function("F_SEARCH_NEXT").kind, FunctionKind::Command);
    assert_eq!(function("F_CHGMOD_EOL").kind, FunctionKind::MacroOnly);
    assert_eq!(function("F_GETFILENAME").code, 40001);
    assert_eq!(function("F_GETFILENAME").kind, FunctionKind::MacroFunction);
    assert_eq!(function("F_ISEARCH_ADD_CHAR").code, 0xC001);
    assert_eq!(function("F_ISEARCH_ADD_CHAR").kind, FunctionKind::Internal);
    assert_eq!(function("F_SEPARATOR").code, 1);
    assert_eq!(function("F_FILE_TOPMENU").kind, FunctionKind::MenuLabel);
    // Labels from sakura_core/sakura_rc.rc.
    assert_eq!(label("F_FILESAVE").as_deref(), Some("上書き保存"));
    assert_eq!(label("F_FILE_TOPMENU").as_deref(), Some("ファイル"));
    assert_eq!(
        label("F_SAVEKEYMACRO_APPE").as_deref(),
        Some("キーマクロの記録終了&&保存")
    );
    // Groups from sakura_core/func/Funccode.cpp (the file-operation list is the first group).
    assert_eq!(function("F_FILESAVE").groups, &[0]);
    assert_eq!(FUNCTION_GROUPS[0].text(), "ファイル操作系");
    // F_JUMP_SRCHSTARTPOS is listed in both the cursor-move and the search lists.
    assert_eq!(function("F_JUMP_SRCHSTARTPOS").groups.len(), 2);
    assert!(function("F_CHGMOD_EOL").groups.is_empty());
}

#[test]
fn key_binding_spot_checks() {
    // Rows of KeyDataInit in sakura_core/func/CKeyBind.cpp.
    let code = |name: &str| function(name).code;
    assert_eq!(key("S").key_code, u16::from(b'S'));
    assert_eq!(key("S").functions[CTRL], code("F_FILESAVE"));
    assert_eq!(
        key("S").functions[CTRL | SHIFT],
        code("F_FILESAVEAS_DIALOG")
    );
    assert_eq!(key("Z").functions[CTRL], code("F_UNDO"));
    assert_eq!(key("Y").functions[CTRL], code("F_REDO"));
    assert_eq!(key("F3").key_code, 0x72);
    assert_eq!(key("F3").functions[0], code("F_SEARCH_NEXT"));
    assert_eq!(key("F3").functions[SHIFT], code("F_SEARCH_PREV"));
    assert_eq!(key("F").functions[CTRL], code("F_SEARCH_DIALOG"));
    assert_eq!(key("E").functions[CTRL | SHIFT], code("F_DELETE_LINE"));
    assert_eq!(key("Del").functions[0], code("F_DELETE"));
    // The #define alias _SQL_RUN of CKeyBind.cpp.
    assert_eq!(key("F10").functions[0], code("F_PLSQL_COMPILE_ON_SQLPLUS"));
    // Mouse rows use Sakura's own codes (VKEX_* in CKeyBind.h).
    assert_eq!(key("ダブルクリック").key_code, 0x100);
    assert_eq!(key("ダブルクリック").functions[0], code("F_SELECTWORD"));
    assert_eq!(key("\\").key_code, 0xdc);
    // Names that come from the string table.
    assert_eq!(key("アプリキー").key_code, 0x5d);
}

#[test]
fn every_key_binding_refers_to_a_known_command() {
    let codes: HashSet<u16> = FUNCTIONS.iter().map(|f| f.code).collect();
    let mut key_codes_seen = HashSet::new();
    for k in KEY_BINDINGS {
        for &code in &k.functions {
            assert!(codes.contains(&code), "{}: unknown code {code}", k.key_name);
            let f = FUNCTIONS.iter().find(|f| f.code == code).unwrap();
            assert!(
                matches!(f.kind, FunctionKind::Reserved | FunctionKind::Command),
                "{}: {} is not a command",
                k.key_name,
                f.name
            );
        }
        // Sakura allows duplicate key codes ("the first one wins"); only the two IME variants
        // of `_` do it today, and they are different keys.
        key_codes_seen.insert(k.key_code);
    }
    assert!(key_codes_seen.len() >= KEY_BINDINGS.len() - 2);
}

#[test]
fn main_menu_refers_to_known_codes_and_is_a_tree() {
    let by_code = |code: u16| FUNCTIONS.iter().find(|f| f.code == code);
    const { assert!(KEY_PARENTHESES) };
    assert_eq!(MAIN_MENU[0].level, 0);
    let mut previous_level = 0;
    for (i, item) in MAIN_MENU.iter().enumerate() {
        let f =
            by_code(item.code).unwrap_or_else(|| panic!("item {i}: unknown code {}", item.code));
        assert!(item.level <= previous_level + 1, "item {i} skips a level");
        match item.kind {
            MenuKind::Leaf => assert_eq!(f.kind, FunctionKind::Command, "item {i}: {}", f.name),
            MenuKind::Special => assert_eq!(f.kind, FunctionKind::MenuSpecial, "item {i}"),
            MenuKind::Separator => {
                assert_eq!(item.code, 1);
                assert_eq!(item.name, None);
            }
            MenuKind::Node => {
                // A node has at least one child.
                let next = MAIN_MENU
                    .get(i + 1)
                    .unwrap_or_else(|| panic!("item {i}: empty node"));
                assert_eq!(next.level, item.level + 1, "item {i}: empty node");
            }
        }
        if item.kind != MenuKind::Separator {
            assert!(
                label_of(item).is_some(),
                "item {i}: {} has no label",
                f.name
            );
        }
        previous_level = item.level;
    }
}

#[test]
fn main_menu_spot_checks() {
    // Rows of src/main/resources/MainMenu.ini.
    let top: Vec<_> = MAIN_MENU.iter().filter(|m| m.level == 0).collect();
    assert_eq!(top.len(), 8);
    assert_eq!(label_of(top[0]).as_deref(), Some("ファイル"));
    assert_eq!(top[0].access_key, Some('F'));
    assert_eq!(label_of(top[1]).as_deref(), Some("編集"));
    assert_eq!(label_of(top[7]).as_deref(), Some("ヘルプ"));
    // File > Save ("上書き保存(S)") is the fourth item of the File menu.
    let save = &MAIN_MENU[4];
    assert_eq!(
        (save.level, save.code, save.access_key),
        (1, 30103, Some('S'))
    );
    assert_eq!(label_of(save).as_deref(), Some("上書き保存"));
}

#[test]
fn matsu_only_functions_do_not_use_sakuras_codes() {
    // Sakura's highest command code is 32018 (F_OPTION_MAINMENU).
    for name in ["F_COPY_LF", "F_COPY_CR"] {
        let f = function(name);
        assert_eq!(f.kind, FunctionKind::Command);
        assert!((32700..=32767).contains(&f.code), "{name}: {}", f.code);
        assert_eq!(f.groups, &[5]);
    }
    assert_eq!(label("F_COPY_LF").as_deref(), Some("LF改行でコピー"));
    assert_eq!(label("F_COPY_CR").as_deref(), Some("CR改行でコピー"));
}

#[test]
fn the_database_functions_are_worded_as_database_functions_and_keep_sakuras_names() {
    // ADR-0018 type F: the labels say "database", not SQL*Plus. The names, codes and macro names
    // stay Sakura's, so keys, macros and the menus saved by code keep working.
    let run = function("F_PLSQL_COMPILE_ON_SQLPLUS");
    let show = function("F_ACTIVATE_SQLPLUS");
    assert_eq!(
        (run.code, label(run.name).as_deref()),
        (30171, Some("データベースで実行"))
    );
    assert_eq!(
        (show.code, label(show.name).as_deref()),
        (30170, Some("データベースの出力を表示"))
    );
    for f in FUNCTIONS {
        assert!(
            !label(f.name).is_some_and(|l| l.contains("SQL*Plus")),
            "{} still says SQL*Plus",
            f.name
        );
    }
    for item in MAIN_MENU {
        assert!(!label_of(item).is_some_and(|l| l.contains("SQL*Plus")));
    }
}

#[test]
fn the_choice_command_follows_the_two_database_items_in_the_tools_menu() {
    let position = |code| MAIN_MENU.iter().position(|i| i.code == code).unwrap();
    let show = position(30170);
    let run = position(30171);
    let choice = function("F_PLSQL_COMPILE_ON_DATABASE_CHOICE");
    assert_eq!(run, show + 1);
    assert_eq!(MAIN_MENU[run + 1].code, choice.code);
    assert_eq!(MAIN_MENU[run + 1].level, MAIN_MENU[run].level);
    assert!((32700..=32767).contains(&choice.code));
    assert_eq!(
        label(choice.name).as_deref(),
        Some("接続を選んでデータベースで実行...")
    );
    // the macro that calls it, recorded by a key macro
    let row = crate::sakura::macro_functions::MACRO_COMMANDS
        .iter()
        .find(|m| m.name == "ExecDatabaseChoice")
        .unwrap();
    assert_eq!((row.function, row.key_macro), (choice.name, true));
}

#[test]
fn the_edit_menu_has_the_matsu_only_copies_after_copy_crlf() {
    let position = |code| MAIN_MENU.iter().position(|i| i.code == code).unwrap();
    let crlf = position(function("F_COPY_CRLF").code);
    assert_eq!(MAIN_MENU[crlf + 1].code, function("F_COPY_LF").code);
    assert_eq!(MAIN_MENU[crlf + 2].code, function("F_COPY_CR").code);
    assert_eq!(MAIN_MENU[crlf + 1].level, MAIN_MENU[crlf].level);
    assert_eq!(MAIN_MENU[crlf + 3].code, function("F_COPY_ADDCRLF").code);
}

const ENCODINGS: [(&str, u16, &str, &str); 6] = [
    ("F_URL_ENCODE", 32704, "url_encode", "URLエンコード"),
    ("F_URL_DECODE", 32705, "url_decode", "URLデコード"),
    ("F_HTML_ESCAPE", 32706, "html_escape", "HTMLエスケープ"),
    (
        "F_HTML_UNESCAPE",
        32707,
        "html_unescape",
        "HTMLエスケープを戻す",
    ),
    (
        "F_BASE64_ENCODE",
        32708,
        "base64_encode",
        "Base64エンコード",
    ),
    (
        "F_BASE64_DECODE_TEXT",
        32709,
        "base64_decode_text",
        "Base64デコード",
    ),
];

#[test]
fn the_encodings_of_the_selection_are_matsu_only_conversions() {
    for (name, code, id, text) in ENCODINGS {
        let f = function(name);
        assert_eq!((f.code, f.id), (code, id));
        assert_eq!(label(name).as_deref(), Some(text));
        assert_eq!(f.kind, FunctionKind::Command);
        // Group 7 is 変換, where F_TOUPPER is.
        assert_eq!(f.groups, function("F_TOUPPER").groups, "{name}");
    }
    // Sakura's 「Base64デコードして保存」 is another function and keeps its name.
    assert_eq!(
        label("F_BASE64DECODE").as_deref(),
        Some("Base64デコードして保存")
    );
}

#[test]
fn the_convert_menu_has_the_encodings_as_a_group_of_their_own_after_space_to_tab() {
    let position = |code| MAIN_MENU.iter().position(|i| i.code == code).unwrap();
    let at = position(function("F_SPACETOTAB").code);
    assert_eq!(MAIN_MENU[at + 1].kind, MenuKind::Separator);
    for (i, (_, code, _, text)) in ENCODINGS.iter().enumerate() {
        let item = &MAIN_MENU[at + 2 + i];
        assert_eq!(
            (item.code, label_of(item).as_deref(), item.level),
            (*code, Some(*text), 1)
        );
    }
    assert_eq!(MAIN_MENU[at + 8].kind, MenuKind::Separator);
    // The submenu of the character code conversions follows.
    assert_eq!(MAIN_MENU[at + 9].kind, MenuKind::Node);
    // The access keys are all different within the group and in the whole 変換 menu.
    let convert = position(34054);
    let end = (convert + 1..MAIN_MENU.len())
        .find(|&i| MAIN_MENU[i].level == 0)
        .unwrap();
    let mut keys = HashSet::new();
    for item in MAIN_MENU[convert + 1..end].iter().filter(|i| i.level == 1) {
        if let Some(key) = item.access_key {
            assert!(keys.insert(key), "{} has the key {key} twice", item.code);
        }
    }
}

#[test]
fn the_encodings_have_macro_names_that_are_not_sakuras() {
    for (name, name_code, macro_name) in [
        ("F_URL_ENCODE", 32704, "EncodeUrl"),
        ("F_URL_DECODE", 32705, "DecodeUrl"),
        ("F_HTML_ESCAPE", 32706, "EscapeHtml"),
        ("F_HTML_UNESCAPE", 32707, "UnescapeHtml"),
        ("F_BASE64_ENCODE", 32708, "EncodeBase64"),
        ("F_BASE64_DECODE_TEXT", 32709, "DecodeBase64"),
    ] {
        let row = crate::sakura::macro_functions::MACRO_COMMANDS
            .iter()
            .find(|m| m.name == macro_name)
            .unwrap_or_else(|| panic!("no macro {macro_name}"));
        assert_eq!(
            (row.function, row.code, row.key_macro),
            (name, name_code, true)
        );
    }
    // Sakura's `Base64Decode` is the save command.
    let save = crate::sakura::macro_functions::MACRO_COMMANDS
        .iter()
        .find(|m| m.name == "Base64Decode")
        .unwrap();
    assert_eq!(save.function, "F_BASE64DECODE");
}

#[test]
fn the_ai_prompt_functions_are_in_a_row_have_no_group_or_menu_item_and_leave_room() {
    // ADR-0035: MATSU-only codes between Sakura's highest (32018) and `FIRST_CODE` (32700)
    for n in 0..50u16 {
        let f = function(&format!("F_AI_PROMPT_{n}"));
        assert_eq!(f.code, 32600 + n);
        assert_eq!(f.id, format!("ai_prompt_{n}"));
        assert_eq!(f.kind, FunctionKind::Command);
        assert_eq!(label(f.name), Some(format!("生成 AI に送る {n}").into()));
        assert!(f.groups.is_empty());
        assert!(MAIN_MENU.iter().all(|m| m.code != f.code));
    }
    assert!(FUNCTIONS.iter().all(|f| f.name != "F_AI_PROMPT_50"));
    // the list, the modal of mode b and the settings follow the fifty
    let list = function("F_AI_PROMPT_LIST");
    assert_eq!((list.code, list.kind), (32650, FunctionKind::MenuSpecial));
    assert!(list.groups.is_empty());
    let ask = function("F_AI_ASK");
    assert_eq!(
        (ask.code, ask.kind, label(ask.name).as_deref()),
        (32651, FunctionKind::Command, Some("指示をつけて送る..."))
    );
    let settings = function("F_AI_SETTINGS");
    assert_eq!(
        (
            settings.code,
            settings.kind,
            label(settings.name).as_deref()
        ),
        (32652, FunctionKind::Command, Some("生成 AI の設定..."))
    );
    // `matsu_config::settings::ai` has the same codes (a test of matsu-ui checks it)
    for code in [32650, 32651, 32652] {
        assert!(MAIN_MENU.iter().any(|m| m.code == code), "{code}");
    }
    // the codes after them are free
    assert!(FUNCTIONS.iter().all(|f| !(32653..32700).contains(&f.code)));
}

#[test]
fn the_main_menu_has_the_ai_submenu_after_the_oneliners_in_the_tool_menu() {
    let at = MAIN_MENU.iter().position(|m| m.code == 32650).unwrap();
    // the rows of the submenu 「生成 AI」, which the node of 「そのまま送る」 holds the list of
    let rows: Vec<_> = MAIN_MENU[at - 2..at + 5]
        .iter()
        .map(|m| (m.level, m.code, m.access_key))
        .collect();
    assert_eq!(
        rows,
        [
            (1, 0, Some('G')),
            (2, 0, Some('P')),
            (3, 32650, None),
            (2, 32651, Some('I')),
            (2, 1, None),
            (2, 32764, Some('L')),
            (2, 32652, Some('S')),
        ]
    );
    // it follows the submenu of the one-liners
    assert_eq!(MAIN_MENU[at - 3].code, 32763);
    assert_eq!(
        MAIN_MENU[at - 2].name.map(matsu_i18n::Key::text),
        Some("生成 AI")
    );
    // G is free among the rows of the tool menu that it sits in
    let tool = MAIN_MENU[..at - 2]
        .iter()
        .rposition(|m| m.level == 0)
        .unwrap();
    let siblings = MAIN_MENU[tool + 1..]
        .iter()
        .take_while(|m| m.level > 0)
        .filter(|m| m.level == 1 && m.access_key == Some('G'))
        .count();
    assert_eq!(siblings, 1, "only the new submenu has G");
}

#[test]
fn the_oneliner_functions_are_in_a_row_and_have_no_group_or_menu_item() {
    // `matsu_config::settings::oneliner` has the same codes (a test of matsu-ui checks it).
    for n in 0..50u16 {
        let f = function(&format!("F_ONELINER_{n}"));
        assert_eq!(f.code, 32711 + n);
        assert_eq!(f.id, format!("oneliner_{n}"));
        assert_eq!(f.kind, FunctionKind::Command);
        assert!(f.groups.is_empty());
        assert!(MAIN_MENU.iter().all(|m| m.code != f.code));
    }
    let list = function("F_ONELINER_LIST");
    assert_eq!((list.code, list.kind), (32761, FunctionKind::MenuSpecial));
    let dialog = function("F_ONELINER_DIALOG");
    assert_eq!(
        (dialog.code, label(dialog.name).as_deref()),
        (32762, Some("ワンライナーを入力して実行..."))
    );
    let settings = function("F_ONELINER_SETTINGS");
    assert_eq!(
        (settings.code, label(settings.name).as_deref()),
        (32763, Some("ワンライナーの設定..."))
    );
}

#[test]
fn a_numbered_label_is_one_text_with_the_number_in_it() {
    let texts = |name: &str| {
        let label = function(name).label.unwrap();
        [Language::Japanese, Language::English].map(|language| label.text_for(language))
    };
    assert_eq!(
        texts("F_CUSTMENU_3"),
        ["カスタムメニュー3", "Custom Menu 3"]
    );
    assert_eq!(texts("F_ONELINER_49"), ["ワンライナー 49", "One-liner 49"]);
    assert_eq!(texts("F_FILESAVE"), ["上書き保存", "Save"]);
    // the last custom menu has a label of its own
    assert_eq!(texts("F_CUSTMENU_24"), ["タブメニュー", "Tab Menu"]);
}
