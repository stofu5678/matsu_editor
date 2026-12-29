//! Tests of the two lists of the type settings: the regular expression keywords (`RxKey[NNN]`)
//! and the keyword help dictionaries (`KDct[NN]`).

use std::path::PathBuf;

use gpui::TestAppContext;
use matsu_i18n::Language;

use super::super::pages::regex::{self, color_entry, is_keyword_color, read_color};
use super::*;
use crate::common_settings::label::Label;
use crate::common_settings::table::Op;

fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|t| (*t).to_owned()).collect()
}

/// The rows of the list as it shows them.
fn rows_of(cx: &mut TestAppContext, id: &'static str) -> Vec<Vec<String>> {
    with_dialog(cx, |d, _, _| {
        let controls = d.page_controls();
        let control = controls.iter().find(|c| c.id == id).unwrap();
        let shown = |row: &Vec<String>| {
            let cells = row.iter().enumerate();
            cells
                .map(|(column, value)| control.cell_text(column, value).to_owned())
                .collect()
        };
        d.values().rows(id).iter().map(shown).collect()
    })
}

fn press(cx: &mut TestAppContext, id: &'static str, op: Op) {
    with_dialog(cx, |d, window, dcx| d.table_op(id, op, window, dcx));
}

/// Types into the edit boxes of the list, one text for each column.
fn fill(cx: &mut TestAppContext, id: &'static str, texts: &[&str]) {
    with_dialog(cx, |d, window, dcx| {
        for (column, text) in texts.iter().enumerate() {
            d.set_table_input(id, column, text, window, dcx);
        }
    });
}

/// The sheet of the basic type, opened at `page`.
fn open_page(cx: &mut TestAppContext, text: &str, page: usize) -> Ini {
    let (ini, a) = setup(cx, text);
    run(cx, a, "F_OPTION_TYPE", &[]);
    with_dialog(cx, |d, _, dcx| d.select_index(page, dcx));
    ini
}

/// The folder of the settings file, where the dictionaries of a test are.
fn ini_dir(ini: &Ini) -> PathBuf {
    ini.path.parent().unwrap().to_owned()
}

// ---- 正規表現キーワード ----

#[test]
fn the_color_of_a_regex_keyword_is_one_of_the_items_with_both_colors() {
    let has = |name: &str| is_keyword_color(name);
    // `SetData`: the items that have a text color and a background.
    assert!(has("TXT") && has("CMT") && has("URL") && has("RKA"));
    assert!(!has("CAR") && !has("PGV"));
    // The entry in the row and its name in the list.
    let label = |value: &str| regex::shown(1, value).map(Label::text);
    assert_eq!(label("RK3"), Some("正規表現キーワード3"));
    assert_eq!(label("URL"), Some("URL"));
    // The keyword itself is shown as it is, also when it reads like an entry.
    assert!(regex::shown(0, "RK3").is_none());
    // Something that is no color is 正規表現キーワード1 (`GetData`).
    assert_eq!(color_entry("nothing"), "RK1");
    assert_eq!(color_entry("RK3"), "RK3");
}

#[test]
fn a_color_is_read_by_its_entry_and_by_its_name_in_every_language() {
    for (name, (label, _)) in ColorSet::all_names().zip(COLOR_ITEMS) {
        let entry = if is_keyword_color(name) { name } else { "RK1" };
        assert_eq!(read_color(name), Some(entry));
        for language in Language::ALL {
            let text = label.text_for(language);
            assert_eq!(read_color(text), Some(entry), "{text}");
        }
    }
    assert_eq!(read_color("RegEx Keyword 3"), Some("RK3"));
    assert_eq!(read_color("nothing"), None);
    // No text says two colors: not the name of one entry and what is shown for another either.
    let says = |text: &str| {
        ColorSet::all_names()
            .zip(COLOR_ITEMS)
            .filter(|(name, (label, _))| {
                *name == text || Language::ALL.iter().any(|l| label.text_for(*l) == text)
            })
            .count()
    };
    for (name, (label, _)) in ColorSet::all_names().zip(COLOR_ITEMS) {
        assert_eq!(says(name), 1, "{name}");
        for language in Language::ALL {
            let text = label.text_for(language);
            assert_eq!(says(text), 1, "{text}");
        }
    }
}

const REGEX_FILE: &str = "[Types(0)]\r\nbUseRegexKeyword=0\r\nRxKey[000]=URL,/a+/k\r\n\
                          RxKey[001]=RK2,m#b/c#ki\r\n";

#[gpui::test]
fn the_regex_list_shows_the_keywords_of_the_file_with_their_colors(cx: &mut TestAppContext) {
    let _ini = open_page(cx, REGEX_FILE, 4);
    assert_eq!(value(cx, USE_REGEX), Value::Bool(false));
    assert_eq!(
        rows_of(cx, REGEX_LIST),
        [
            strings(&["/a+/k", "URL"]),
            strings(&["m#b/c#ki", "正規表現キーワード2"]),
        ]
    );
    // The rows hold the names of the entries, whatever the list shows.
    let held = with_dialog(cx, |d, _, _| d.values().rows(REGEX_LIST).to_vec());
    assert_eq!(
        held,
        [strings(&["/a+/k", "URL"]), strings(&["m#b/c#ki", "RK2"])]
    );
    // The boxes show the name too.
    with_dialog(cx, |d, window, dcx| {
        d.select_row(REGEX_LIST, 1, window, dcx);
        assert_eq!(
            d.table_input_text(REGEX_LIST, 1, dcx).as_deref(),
            Some("正規表現キーワード2")
        );
        d.select_row(REGEX_LIST, 0, window, dcx);
    });
    // The first row is selected and shown in the edit boxes (`SetData`).
    let first = with_dialog(cx, |d, _, dcx| {
        (
            d.selected_row(REGEX_LIST),
            d.table_input_text(REGEX_LIST, 0, dcx),
            d.table_input_text(REGEX_LIST, 1, dcx),
        )
    });
    assert_eq!(
        first,
        (Some(0), Some("/a+/k".to_owned()), Some("URL".to_owned()))
    );
    for id in [USE_REGEX, REGEX_LIST, REGEX_IMPORT, REGEX_EXPORT] {
        assert!(usable(cx, id), "{id}");
    }
}

#[gpui::test]
fn the_regex_buttons_edit_the_list_and_ok_writes_the_keywords(cx: &mut TestAppContext) {
    let ini = open_page(cx, REGEX_FILE, 4);
    check(cx, USE_REGEX, true);
    // 追加 puts the keyword at the end, with a color of the list.
    fill(cx, REGEX_LIST, &["/\\d+/k", "半角数値"]);
    press(cx, REGEX_LIST, Op::Add);
    // 挿入 puts it before the selected row (the one just added), with a color that is not in
    // the list.
    fill(cx, REGEX_LIST, &["m/x/ki", "nothing"]);
    press(cx, REGEX_LIST, Op::Insert);
    let shown: Vec<(String, String)> = rows_of(cx, REGEX_LIST)
        .into_iter()
        .map(|r| (r[0].clone(), r[1].clone()))
        .collect();
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(
        shown,
        [
            pair("/a+/k", "URL"),
            pair("m#b/c#ki", "正規表現キーワード2"),
            pair("m/x/ki", "正規表現キーワード1"),
            pair("/\\d+/k", "半角数値"),
        ]
    );
    // 先頭 moves the selected row to the top, 削除 removes it.
    press(cx, REGEX_LIST, Op::Top);
    press(cx, REGEX_LIST, Op::Delete);
    assert_eq!(rows_of(cx, REGEX_LIST).len(), 3);
    ok(cx);
    assert_eq!(
        ini.get("Types(0)", "bUseRegexKeyword").as_deref(),
        Some("1")
    );
    assert_eq!(
        ini.get("Types(0)", "RxKey[000]").as_deref(),
        Some("URL,/a+/k")
    );
    assert_eq!(
        ini.get("Types(0)", "RxKey[001]").as_deref(),
        Some("RK2,m#b/c#ki")
    );
    assert_eq!(
        ini.get("Types(0)", "RxKey[002]").as_deref(),
        Some("NUM,/\\d+/k")
    );
    assert_eq!(ini.get("Types(0)", "RxKey[003]"), None);
    // The windows have the new keywords.
    let keywords = cx.update(|app| {
        crate::doc_types::with_user(app, |user| {
            let t = user.document_types().get(0).unwrap();
            (t.use_regex_keyword, t.regex_keywords.len())
        })
    });
    assert_eq!(keywords, (true, 3));
}

const NOT_COMPILED: &str =
    "書式が正しくないか、正規表現ライブラリが見つかりません。\n\n登録しますか？";

#[test]
fn a_regex_keyword_that_does_not_compile_is_found() {
    use matsu_coloring::keyword_compiles;
    assert!(keyword_compiles("/a+/k"));
    assert!(keyword_compiles("m#b/c#ki"));
    assert!(!keyword_compiles("/(/k"));
    assert!(!keyword_compiles("/[a/k"));
    // Not framed: the frame check comes first.
    assert!(!keyword_compiles("a+"));
}

#[gpui::test]
fn a_regex_keyword_that_does_not_compile_is_put_in_only_when_the_user_says_yes(
    cx: &mut TestAppContext,
) {
    let _ini = open_page(cx, REGEX_FILE, 4);
    fill(cx, REGEX_LIST, &["/(/k", "テキスト"]);
    press(cx, REGEX_LIST, Op::Add);
    // The box asks, and nothing is put in yet.
    assert!(cx.has_pending_prompt());
    assert_eq!(cx.pending_prompt().unwrap().0, NOT_COMPILED);
    assert_eq!(rows_of(cx, REGEX_LIST).len(), 2);
    // いいえ: the list stays.
    cx.simulate_prompt_answer("いいえ(&N)");
    cx.run_until_parked();
    assert_eq!(rows_of(cx, REGEX_LIST).len(), 2);
    // はい: the keyword is registered.
    press(cx, REGEX_LIST, Op::Add);
    cx.simulate_prompt_answer("はい(&Y)");
    cx.run_until_parked();
    let rows = rows_of(cx, REGEX_LIST);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2][0], "/(/k");
    // 更新 asks too, and a keyword that compiles does not ask.
    fill(cx, REGEX_LIST, &["/[/k", "テキスト"]);
    press(cx, REGEX_LIST, Op::Update);
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("いいえ(&N)");
    cx.run_until_parked();
    assert_eq!(rows_of(cx, REGEX_LIST)[2][0], "/(/k");
    fill(cx, REGEX_LIST, &["/ok/k", "テキスト"]);
    press(cx, REGEX_LIST, Op::Update);
    assert!(!cx.has_pending_prompt());
    assert_eq!(rows_of(cx, REGEX_LIST)[2][0], "/ok/k");
}

#[gpui::test]
fn a_regex_keyword_without_the_frame_is_refused_before_the_compile_is_tried(
    cx: &mut TestAppContext,
) {
    let _ini = open_page(cx, REGEX_FILE, 4);
    fill(cx, REGEX_LIST, &["(", "テキスト"]);
    press(cx, REGEX_LIST, Op::Add);
    let (message, _) = cx.pending_prompt().unwrap();
    assert!(message.starts_with("正規表現キーワードを / と /k で囲ってください。"));
    assert_eq!(rows_of(cx, REGEX_LIST).len(), 2);
}

#[gpui::test]
fn a_deleted_keyword_is_gone_from_the_file_and_from_the_windows(cx: &mut TestAppContext) {
    let ini = open_page(cx, REGEX_FILE, 4);
    press(cx, REGEX_LIST, Op::Delete);
    ok(cx);
    assert_eq!(
        ini.get("Types(0)", "RxKey[000]").as_deref(),
        Some("RK2,m#b/c#ki")
    );
    // The first key that is gone is blank: it ends the list.
    assert_eq!(ini.get("Types(0)", "RxKey[001]").as_deref(), Some(""));
    assert_eq!(ini.get("Types(0)", "RxKey[002]"), None);
    let count = cx.update(|app| {
        crate::doc_types::with_user(app, |user| {
            user.document_types().get(0).unwrap().regex_keywords.len()
        })
    });
    assert_eq!(count, 1);
}

#[gpui::test]
fn the_keywords_a_built_in_type_starts_with_can_be_deleted(cx: &mut TestAppContext) {
    // テキスト (Types(1)) has regular expression keywords of its own that the file does not.
    let (ini, _a) = setup(cx, "");
    cx.update(|app| open(app, 1, Some(4), None)).unwrap();
    let started = rows_of(cx, REGEX_LIST).len();
    assert!(started >= 2, "{started}");
    // Delete the last one: the others stay.
    press(cx, REGEX_LIST, Op::Last);
    press(cx, REGEX_LIST, Op::Delete);
    ok(cx);
    let count = |cx: &mut TestAppContext| {
        cx.update(|app| {
            crate::doc_types::with_user(app, |user| {
                user.document_types().get(1).unwrap().regex_keywords.len()
            })
        })
    };
    assert_eq!(count(cx), started - 1);
    // Delete them all: none comes back.
    cx.update(|app| open(app, 1, Some(4), None)).unwrap();
    for _ in 0..started {
        press(cx, REGEX_LIST, Op::Delete);
    }
    assert!(rows_of(cx, REGEX_LIST).is_empty());
    ok(cx);
    assert_eq!(count(cx), 0);
    assert_eq!(ini.get("Types(1)", "RxKey[000]").as_deref(), Some(""));
    // and the same when the file is read again
    let again = matsu_config::settings::DocumentTypes::from_profile(&ini.profile());
    assert!(again.get(1).unwrap().regex_keywords.is_empty());
}

#[gpui::test]
fn a_keyword_that_is_not_framed_or_is_there_already_is_refused(cx: &mut TestAppContext) {
    let _ini = open_page(cx, REGEX_FILE, 4);
    let before = rows_of(cx, REGEX_LIST);
    // `RegexKeyCheckSyntax`: it needs / and /k.
    fill(cx, REGEX_LIST, &["abc", "URL"]);
    press(cx, REGEX_LIST, Op::Add);
    fill(cx, REGEX_LIST, &["/abc/", "URL"]);
    press(cx, REGEX_LIST, Op::Add);
    // `CheckKeywordList`: the same keyword twice.
    fill(cx, REGEX_LIST, &["/a+/k", "コメント"]);
    press(cx, REGEX_LIST, Op::Add);
    assert_eq!(rows_of(cx, REGEX_LIST), before);
    // 更新 may keep the keyword of its own row and change the color,
    with_dialog(cx, |d, window, dcx| {
        d.select_row(REGEX_LIST, 0, window, dcx)
    });
    fill(cx, REGEX_LIST, &["/a+/k", "コメント"]);
    press(cx, REGEX_LIST, Op::Update);
    assert_eq!(rows_of(cx, REGEX_LIST)[0], strings(&["/a+/k", "コメント"]));
    // but not take the keyword of another row.
    fill(cx, REGEX_LIST, &["m#b/c#ki", "コメント"]);
    press(cx, REGEX_LIST, Op::Update);
    assert_eq!(rows_of(cx, REGEX_LIST)[0][0], "/a+/k");
    cancel(cx);
}

#[gpui::test]
fn a_color_typed_in_english_is_the_same_entry(cx: &mut TestAppContext) {
    let ini = open_page(cx, REGEX_FILE, 4);
    with_dialog(cx, |d, window, dcx| {
        d.select_row(REGEX_LIST, 0, window, dcx)
    });
    fill(cx, REGEX_LIST, &["/a+/k", "RegEx Keyword 3"]);
    press(cx, REGEX_LIST, Op::Update);
    assert_eq!(
        rows_of(cx, REGEX_LIST)[0],
        strings(&["/a+/k", "正規表現キーワード3"])
    );
    ok(cx);
    assert_eq!(
        ini.get("Types(0)", "RxKey[000]").as_deref(),
        Some("RK3,/a+/k")
    );
}

#[gpui::test]
fn the_regex_list_stops_at_a_hundred_keywords(cx: &mut TestAppContext) {
    let _ini = open_page(cx, "", 4);
    for i in 0..100 {
        fill(cx, REGEX_LIST, &[&format!("/w{i}/k"), "URL"]);
        press(cx, REGEX_LIST, Op::Add);
    }
    assert_eq!(rows_of(cx, REGEX_LIST).len(), 100);
    fill(cx, REGEX_LIST, &["/more/k", "URL"]);
    press(cx, REGEX_LIST, Op::Add);
    assert_eq!(rows_of(cx, REGEX_LIST).len(), 100);
    cancel(cx);
}

#[gpui::test]
fn the_regex_keywords_stay_when_another_page_changes(cx: &mut TestAppContext) {
    let ini = open_page(cx, REGEX_FILE, 4);
    with_dialog(cx, |d, _, dcx| d.select_index(0, dcx));
    type_in(cx, TAB_SPACE, "8");
    ok(cx);
    assert_eq!(
        ini.get("Types(0)", "RxKey[000]").as_deref(),
        Some("URL,/a+/k")
    );
    assert_eq!(
        ini.get("Types(0)", "RxKey[001]").as_deref(),
        Some("RK2,m#b/c#ki")
    );
}

// ---- キーワードヘルプ ----

/// A dictionary in UTF-8 with the BOM.
const DICT: &[u8] = b"\xEF\xBB\xBF\xE8\xBE\x9E\xE6\x9B\xB8, one\r\nword /// meaning\r\n";

#[gpui::test]
fn the_keyword_help_page_shows_the_file_and_writes_what_is_changed(cx: &mut TestAppContext) {
    let ini = open_page(
        cx,
        "[Types(0)]\r\nbUseKeyWordHelp=1\r\nbUseKeyHelpAllSearch=1\r\nnKeyHelpRMenuShowType=2\r\n\
         KDct[00]=1,Memo,dict.txt\r\nKDct[01]=0,,other.txt\r\n",
        5,
    );
    assert_eq!(value(cx, USE_KEYHELP), Value::Bool(true));
    assert_eq!(value(cx, KEYHELP_ALL_SEARCH), Value::Bool(true));
    assert_eq!(value(cx, KEYHELP_KEY_DISP), Value::Bool(false));
    assert_eq!(value(cx, KEYHELP_RMENU), Value::Int(2));
    assert_eq!(
        rows_of(cx, KEYHELP_LIST),
        [
            strings(&["dict.txt", "Memo", "○"]),
            strings(&["other.txt", "", "×"]),
        ]
    );
    // The feature is on: everything on the page can be used.
    for id in [
        USE_KEYHELP,
        KEYHELP_LIST,
        KEYHELP_ALL_SEARCH,
        KEYHELP_KEY_DISP,
        KEYHELP_PREFIX,
        KEYHELP_RMENU,
        KEYHELP_IMPORT,
        KEYHELP_EXPORT,
    ] {
        assert!(usable(cx, id), "{id}");
    }
    with_dialog(cx, |d, _, dcx| {
        d.set_bool(KEYHELP_KEY_DISP, true, dcx);
        d.set_bool(KEYHELP_PREFIX, true, dcx);
        d.set_bool(KEYHELP_ALL_SEARCH, false, dcx);
        d.set_int(KEYHELP_RMENU, 0, dcx);
    });
    ok(cx);
    let get = |key: &str| ini.get("Types(0)", key).unwrap_or_default();
    assert_eq!(get("bUseKeyWordHelp"), "1");
    assert_eq!(get("bUseKeyHelpAllSearch"), "0");
    assert_eq!(get("bUseKeyHelpKeyDisp"), "1");
    assert_eq!(get("bUseKeyHelpPrefix"), "1");
    assert_eq!(get("nKeyHelpRMenuShowType"), "0");
    assert_eq!(get("KDct[00]"), "1,Memo,dict.txt");
    assert_eq!(get("KDct[01]"), "0,,other.txt");
}

#[gpui::test]
fn everything_on_the_keyword_help_page_is_grey_while_the_feature_is_off(cx: &mut TestAppContext) {
    // `IDC_CHECK_KEYHELP`, `BN_CLICKED`: the list, its buttons and the options are disabled
    let _ini = open_page(cx, "[Types(0)]\r\nKDct[00]=1,Memo,dict.txt\r\n", 5);
    assert_eq!(value(cx, USE_KEYHELP), Value::Bool(false));
    assert!(usable(cx, USE_KEYHELP));
    for id in [
        KEYHELP_LIST,
        KEYHELP_ALL_SEARCH,
        KEYHELP_KEY_DISP,
        KEYHELP_PREFIX,
        KEYHELP_RMENU,
        KEYHELP_IMPORT,
        KEYHELP_EXPORT,
    ] {
        assert!(!usable(cx, id), "{id}");
    }
    with_dialog(cx, |d, _, dcx| d.set_bool(USE_KEYHELP, true, dcx));
    assert!(usable(cx, KEYHELP_LIST) && usable(cx, KEYHELP_RMENU));
}

#[gpui::test]
fn the_list_is_exported_and_imported_as_a_text_file(cx: &mut TestAppContext) {
    let ini = open_page(
        cx,
        "[Types(0)]\r\nbUseKeyWordHelp=1\r\nKDct[00]=1,Memo,dict.txt\r\nKDct[01]=0,,other.txt\r\n",
        5,
    );
    std::fs::write(ini_dir(&ini).join("dict.txt"), DICT).unwrap();
    let file = ini_dir(&ini).join("list.txt");
    with_dialog(cx, |d, window, dcx| {
        super::super::pages::keyhelp::export_file(d, &file, window, dcx)
    });
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(&bytes[..3], [0xEF, 0xBB, 0xBF]);
    assert_eq!(
        String::from_utf8(bytes[3..].to_vec()).unwrap(),
        "// キーワード辞書設定 Ver1\nKDct[00]=1,Memo,dict.txt\nKDct[01]=0,,other.txt\n"
    );
    // Import replaces the list; a dictionary that is not there is kept, off, with a note.
    std::fs::write(
        &file,
        "// head\nKDct[00]=1,Jp,dict.txt\nKDct[01]=1,Lost,gone.txt\nbad line\n",
    )
    .unwrap();
    with_dialog(cx, |d, window, dcx| {
        super::super::pages::keyhelp::import_file(d, &file, window, dcx)
    });
    assert_eq!(
        rows_of(cx, KEYHELP_LIST),
        [
            strings(&["dict.txt", "Jp", "○"]),
            strings(&["gone.txt", "【辞書ファイルが見つかりません】", "×"]),
        ]
    );
    ok(cx);
    assert_eq!(
        ini.get("Types(0)", "KDct[00]").as_deref(),
        Some("1,Jp,dict.txt")
    );
    assert_eq!(ini.get("Types(0)", "KDct[02]"), None);
}

#[gpui::test]
fn a_dictionary_is_checked_and_described_when_it_is_put_in_the_list(cx: &mut TestAppContext) {
    let (ini, a) = setup(cx, "");
    std::fs::write(ini_dir(&ini).join("jp.txt"), DICT).unwrap();
    // Shift_JIS without a BOM: "あ,い" and a second line
    std::fs::write(
        ini_dir(&ini).join("sj.txt"),
        b"\x82\xA0,\x82\xA2\r\nx /// y\r\n",
    )
    .unwrap();
    run(cx, a, "F_OPTION_TYPE", &[]);
    with_dialog(cx, |d, _, dcx| d.select_index(5, dcx));
    with_dialog(cx, |d, _, dcx| d.set_bool(USE_KEYHELP, true, dcx));
    assert!(rows_of(cx, KEYHELP_LIST).is_empty());
    // 挿入: a relative path starts at the folder of the settings file; the description is the
    // first line with the commas turned into dots, and the dictionary is used.
    fill(cx, KEYHELP_LIST, &["jp.txt", "", ""]);
    press(cx, KEYHELP_LIST, Op::Insert);
    assert_eq!(
        rows_of(cx, KEYHELP_LIST),
        [strings(&["jp.txt", "辞書. one", "○"])]
    );
    // A × typed in the box keeps the new dictionary off; it goes before the selected row.
    fill(cx, KEYHELP_LIST, &["sj.txt", "", "×"]);
    press(cx, KEYHELP_LIST, Op::Insert);
    assert_eq!(
        rows_of(cx, KEYHELP_LIST),
        [
            strings(&["sj.txt", "あ.い", "×"]),
            strings(&["jp.txt", "辞書. one", "○"]),
        ]
    );
    // A file that does not open, and a dictionary that is there already, are refused.
    let before = rows_of(cx, KEYHELP_LIST);
    fill(cx, KEYHELP_LIST, &["missing.txt", "", ""]);
    press(cx, KEYHELP_LIST, Op::Insert);
    fill(cx, KEYHELP_LIST, &["jp.txt", "", ""]);
    press(cx, KEYHELP_LIST, Op::Insert);
    assert_eq!(rows_of(cx, KEYHELP_LIST), before);
    ok(cx);
    assert_eq!(
        ini.get("Types(0)", "KDct[00]").as_deref(),
        Some("0,あ.い,sj.txt")
    );
    assert_eq!(
        ini.get("Types(0)", "KDct[01]").as_deref(),
        Some("1,辞書. one,jp.txt")
    );
    assert_eq!(ini.get("Types(0)", "KDct[02]"), None);
}

#[gpui::test]
fn updating_a_dictionary_reads_its_first_line_again(cx: &mut TestAppContext) {
    let (ini, a) = setup(cx, "[Types(0)]\r\nKDct[00]=0,Old,d.txt\r\n");
    std::fs::write(ini_dir(&ini).join("d.txt"), DICT).unwrap();
    run(cx, a, "F_OPTION_TYPE", &[]);
    with_dialog(cx, |d, _, dcx| d.select_index(5, dcx));
    with_dialog(cx, |d, _, dcx| d.set_bool(USE_KEYHELP, true, dcx));
    // The dictionary keeps its own path (that is not a repeat) and is used again (`UPD`).
    fill(cx, KEYHELP_LIST, &["d.txt", "", ""]);
    press(cx, KEYHELP_LIST, Op::Update);
    assert_eq!(
        rows_of(cx, KEYHELP_LIST),
        [strings(&["d.txt", "辞書. one", "○"])]
    );
    ok(cx);
    assert_eq!(
        ini.get("Types(0)", "KDct[00]").as_deref(),
        Some("1,辞書. one,d.txt")
    );
}

#[gpui::test]
fn the_keyword_help_list_has_no_add_button_and_stops_at_twenty(cx: &mut TestAppContext) {
    let (ini, a) = setup(cx, "");
    std::fs::write(ini_dir(&ini).join("d.txt"), DICT).unwrap();
    run(cx, a, "F_OPTION_TYPE", &[]);
    with_dialog(cx, |d, _, dcx| d.select_index(5, dcx));
    with_dialog(cx, |d, _, dcx| d.set_bool(USE_KEYHELP, true, dcx));
    // `IDD_PROP_KEYHELP` has 挿入 but no 追加.
    fill(cx, KEYHELP_LIST, &["d.txt", "", ""]);
    press(cx, KEYHELP_LIST, Op::Add);
    assert!(rows_of(cx, KEYHELP_LIST).is_empty());
    for i in 0..20 {
        std::fs::write(ini_dir(&ini).join(format!("d{i}.txt")), DICT).unwrap();
        fill(cx, KEYHELP_LIST, &[&format!("d{i}.txt"), "", ""]);
        press(cx, KEYHELP_LIST, Op::Insert);
    }
    assert_eq!(rows_of(cx, KEYHELP_LIST).len(), 20);
    fill(cx, KEYHELP_LIST, &["d.txt", "", ""]);
    press(cx, KEYHELP_LIST, Op::Insert);
    assert_eq!(rows_of(cx, KEYHELP_LIST).len(), 20);
    cancel(cx);
}

#[gpui::test]
fn the_keyword_help_page_has_sakuras_defaults(cx: &mut TestAppContext) {
    let _ini = open_page(cx, "", 5);
    assert_eq!(value(cx, USE_KEYHELP), Value::Bool(false));
    // `KEYHELP_RMENU_TOP`
    assert_eq!(value(cx, KEYHELP_RMENU), Value::Int(1));
    assert!(rows_of(cx, KEYHELP_LIST).is_empty());
    cancel(cx);
}

// The access key of the list of colors (`色指定(&L)`, the group box of `IDD_PROP_COLOR`).
#[gpui::test]
fn the_access_key_of_the_group_of_the_color_list_moves_the_focus_to_it_and_keeps_the_item(
    cx: &mut TestAppContext,
) {
    let _ini = open_page(cx, "", 1);
    let window = cx.update(|app| dialog_window(app)).unwrap();
    choose(cx, COLOR_SEL, 5);
    assert!(!with_dialog(cx, |d, w, _| d.list_has_focus(COLOR_SEL, w)));
    // Win32 moves the focus to the next control of the group box, the list; it does not go to the
    // next item (it did here)
    cx.simulate_keystrokes(window, "alt-l");
    assert!(with_dialog(cx, |d, w, _| d.list_has_focus(COLOR_SEL, w)));
    assert_eq!(value(cx, COLOR_SEL), Value::Int(5));
    cx.simulate_keystrokes(window, "alt-l");
    assert_eq!(value(cx, COLOR_SEL), Value::Int(5));
    // and then the arrow keys of the list move the item
    cx.simulate_keystrokes(window, "down");
    assert_eq!(value(cx, COLOR_SEL), Value::Int(6));
    cancel(cx);
}
