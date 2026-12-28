//! The checks of ADR-0036 section 6, and of the lookup.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;

use super::table::{self, message_names, sources};
use super::*;

/// The workspace folder.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The messages of a language: the name and the lines that belong to it.
fn messages(language: Language) -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    for (_, file) in sources(language) {
        let mut current: Option<String> = None;
        for line in file.lines() {
            if let Some(name) = message_names(line).next() {
                current = Some(name.to_owned());
                let value = line.split_once('=').map_or("", |(_, value)| value.trim());
                all.insert(name.to_owned(), value.to_owned());
            } else if line.starts_with('#') {
                current = None;
            } else if let Some(value) = current.as_ref().and_then(|name| all.get_mut(name)) {
                value.push('\n');
                value.push_str(line.trim());
            }
        }
    }
    for value in all.values_mut() {
        *value = value.trim().to_owned();
    }
    all
}

/// The names of the values that `{ $name }` puts into a message.
fn placeholders(value: &str) -> BTreeSet<&str> {
    value
        .split('{')
        .skip(1)
        .filter_map(|after| after.trim_start().strip_prefix('$'))
        .map(|name| {
            let end = name
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                .unwrap_or(name.len());
            &name[..end]
        })
        .collect()
}

/// The access key that a text writes after itself: `E` for `実行(E)` and `開く(E)...`.
fn access_key(value: &str) -> Option<char> {
    let value = value.strip_suffix("...").unwrap_or(value);
    let mut end = value.strip_suffix(')')?.chars().rev();
    let key = end.next()?;
    (end.next() == Some('(') && key.is_ascii_alphanumeric()).then(|| key.to_ascii_uppercase())
}

/// Every `.rs` file under `dir`.
fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// The keys of the literals in `tr!(..)` and `key!(..)` of `source`. Comment lines do not count.
fn keys_in(source: &str) -> Vec<String> {
    let code: String = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| [line, "\n"])
        .collect();
    let mut keys = Vec::new();
    for macro_start in ["tr!(", "key!("] {
        for (at, _) in code.match_indices(macro_start) {
            let inside_name = code[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
            let rest = code[at + macro_start.len()..].trim_start();
            if let Some(literal) = rest.strip_prefix('"')
                && !inside_name
                && let Some((name, _)) = literal.split_once('"')
            {
                keys.push(name.to_owned());
            }
        }
    }
    keys
}

/// The keys that the code of the other crates uses, with a file that uses each.
fn used_keys() -> BTreeMap<String, PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(root().join("crates")).unwrap() {
        let krate = entry.unwrap().path();
        if krate.file_name().is_some_and(|name| name == "matsu-i18n") {
            continue;
        }
        for folder in ["src", "tests", "benches", "examples"] {
            rust_files(&krate.join(folder), &mut files);
        }
    }
    rust_files(&root().join("xtask/src"), &mut files);
    let mut used = BTreeMap::new();
    for file in files {
        let source = std::fs::read_to_string(&file).unwrap();
        assert!(
            !source.contains("Key::__new"),
            "{}: make keys with key!, so that they are found",
            file.display()
        );
        for key in keys_in(&source) {
            used.insert(key, file.clone());
        }
    }
    used
}

#[test]
fn the_scan_finds_the_keys_of_the_macros() {
    let source = "let a = tr!(\"a-b\");\nlet b = matsu_i18n::tr!(\n    \"c\",\n    n = 1\n);\n\
                  // tr!(\"in-a-comment\")\nconst K: Key = key!(\"d\");\nlet e = tr!(K);\n\
                  str!(\"not-ours\"); monkey!(\"nor-this\");";
    let mut found = keys_in(source);
    found.sort();
    assert_eq!(found, ["a-b", "c", "d"]);
}

#[test]
fn every_key_of_the_code_is_in_japanese_and_english() {
    let used = used_keys();
    assert!(!used.is_empty());
    for language in Language::ALL {
        let have = messages(language);
        for (key, file) in &used {
            assert!(
                have.contains_key(key),
                "{key} (used in {}) is not in locales/{}",
                file.display(),
                language.tag()
            );
        }
    }
}

#[test]
fn every_japanese_key_is_used() {
    let used = used_keys();
    for key in messages(Language::Japanese).keys() {
        assert!(
            used.contains_key(key),
            "{key} is in locales/ja and nothing uses it"
        );
    }
}

#[test]
fn every_locale_file_is_built_in() {
    for language in Language::ALL {
        let folder = root()
            .join("crates/matsu-i18n/locales")
            .join(language.tag());
        let mut on_disk: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        on_disk.sort();
        let mut built_in: Vec<&str> = sources(language).iter().map(|(name, _)| *name).collect();
        built_in.sort_unstable();
        assert_eq!(on_disk, built_in, "{}", language.tag());
    }
}

#[test]
fn every_file_parses_and_no_key_is_there_twice() {
    for language in Language::ALL {
        let mut bundle = FluentBundle::new_concurrent(Vec::new());
        let mut names = BTreeSet::new();
        for (file, text) in sources(language) {
            let resource = FluentResource::try_new(text.replace("\r\n", "\n"))
                .unwrap_or_else(|(_, errors)| panic!("{}/{file}: {errors:?}", language.tag()));
            bundle
                .add_resource(resource)
                .unwrap_or_else(|errors| panic!("{}/{file}: {errors:?}", language.tag()));
            // Fluent refuses a key that another file has, but lets one file have it twice
            for name in message_names(text) {
                assert!(
                    names.insert(name),
                    "{}/{file}: {name} is there twice",
                    language.tag()
                );
                assert!(
                    bundle.has_message(name),
                    "{}/{file}: {name}",
                    language.tag()
                );
            }
        }
    }
}

#[test]
fn the_languages_have_the_same_keys_values_and_access_keys() {
    let japanese = messages(Language::Japanese);
    for language in Language::ALL {
        let other = messages(language);
        // both languages are complete: nothing missing, nothing extra
        assert_eq!(
            japanese.keys().collect::<Vec<_>>(),
            other.keys().collect::<Vec<_>>(),
            "{}",
            language.tag()
        );
        for (key, value) in &japanese {
            let value_there = &other[key];
            assert_eq!(
                placeholders(value),
                placeholders(value_there),
                "{key} in {}",
                language.tag()
            );
            assert_eq!(
                access_key(value),
                access_key(value_there),
                "{key} in {}",
                language.tag()
            );
        }
    }
}

/// The texts of the run dialog before they moved to the locale files.
#[test]
fn the_japanese_texts_of_the_run_dialog_are_as_before() {
    let before = [
        (key!("exec-dialog-title"), "ファイル名を指定して実行"),
        (key!("exec-dialog-name"), "名前(N)"),
        (key!("exec-dialog-command-placeholder"), "コマンド"),
        (key!("exec-dialog-history"), "履歴"),
        (key!("exec-dialog-command-history"), "コマンドの履歴"),
        (
            key!("exec-dialog-cur-dir-history"),
            "カレントディレクトリの履歴",
        ),
        (key!("exec-dialog-no-history"), "(履歴なし)"),
        (key!("exec-dialog-browse-command"), "コマンドを参照"),
        (
            key!("exec-dialog-browse-cur-dir"),
            "カレントディレクトリを参照",
        ),
        (
            key!("exec-dialog-note"),
            "[Note] $Fで編集中ファイル名, $$で$",
        ),
        (key!("exec-dialog-get-stdout"), "標準出力を得る(S)"),
        (key!("exec-dialog-redirect"), "標準出力リダイレクト先"),
        (key!("exec-dialog-to-output"), "アウトプットウィンドウ(O)"),
        (key!("exec-dialog-to-window"), "編集中のウィンドウ(C)"),
        (key!("exec-dialog-send-stdin"), "標準入力に送る(I)"),
        (key!("exec-dialog-cur-dir"), "カレントディレクトリ(R)"),
        (
            key!("exec-dialog-cur-dir-placeholder"),
            "カレントディレクトリ",
        ),
        (key!("exec-button-run"), "実行(E)"),
        (key!("exec-button-cancel"), "キャンセル(X)"),
        (key!("common-button-help"), "ヘルプ(H)"),
        (key!("exec-running-name"), "コマンド実行中"),
        (key!("exec-running-title"), "コマンド実行中・・・"),
        (key!("exec-running-stopping"), "中断しています…"),
        (
            key!("exec-error-busy"),
            "別のコマンドを実行中です。終了してから実行してください。",
        ),
    ];
    for (key, old) in before {
        assert_eq!(text_in(Language::Japanese, key), old, "{key:?}");
    }
    let command = "a {b} $F".to_owned();
    assert_eq!(
        format_in(
            Language::Japanese,
            key!("exec-error-start"),
            &[
                ("command", Arg::from(&command)),
                ("error", Arg::from("no such file"))
            ]
        ),
        "コマンド実行は失敗しました。\n\na {b} $F\n\nno such file"
    );
    // the list above has every text of the dialog
    let mut listed: BTreeSet<&str> = before.iter().map(|(key, _)| key.name()).collect();
    listed.insert("exec-error-start");
    let have = messages(Language::Japanese);
    assert_eq!(listed, have.keys().map(String::as_str).collect());
}

#[test]
fn a_key_that_a_language_does_not_have_is_taken_from_english() {
    let chosen = table::Table::new(Language::Japanese, &[("a.ftl", "both = 両方")]);
    let english = table::Table::new(
        Language::English,
        &[(
            "a.ftl",
            "both = Both\r\nonly-english = Only { \"{\" }English{ \"}\" }\r\n",
        )],
    );
    let with_values = table::Table::new(
        Language::English,
        &[("a.ftl", "both = Both\r\nhits = { $count } of { $name }\r\n")],
    );
    assert_eq!(table::text(&chosen, &english, key!("both")), "両方");
    assert_eq!(
        table::text(&chosen, &english, key!("only-english")),
        "Only {English}"
    );
    assert_eq!(
        table::format(
            &chosen,
            &with_values,
            key!("hits"),
            &[("count", Arg::from(3)), ("name", Arg::from("x"))]
        ),
        // no invisible isolation marks around the values
        "3 of x"
    );
}

#[test]
fn a_language_is_named_by_its_tag() {
    assert_eq!(Language::from_tag("en"), Some(Language::English));
    assert_eq!(Language::from_tag("JA"), Some(Language::Japanese));
    assert_eq!(Language::from_tag("de"), None);
    assert_eq!(Language::from_tag(""), None);
    for (index, language) in Language::ALL.into_iter().enumerate() {
        assert_eq!(language as usize, index);
    }
}

/// Not a check: what one lookup costs (`cargo test --release -p matsu-i18n -- --ignored
/// --nocapture`).
#[test]
#[ignore = "a measurement, not a check"]
fn the_cost_of_a_lookup() {
    const TIMES: u32 = 1_000_000;
    for language in Language::ALL {
        let begun = std::time::Instant::now();
        for _ in 0..TIMES {
            std::hint::black_box(text_in(
                std::hint::black_box(language),
                key!("exec-dialog-title"),
            ));
        }
        let plain = begun.elapsed() / TIMES;
        let begun = std::time::Instant::now();
        for _ in 0..TIMES {
            std::hint::black_box(format_in(
                std::hint::black_box(language),
                key!("exec-error-start"),
                &[("command", Arg::from("c")), ("error", Arg::from("e"))],
            ));
        }
        let with_values = begun.elapsed() / TIMES;
        println!("{language:?}: without values {plain:?}, with two values {with_values:?}");
    }
}
