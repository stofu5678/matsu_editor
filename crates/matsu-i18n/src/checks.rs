//! The checks of ADR-0036, chapter 6: the `.ftl` files against the code that asks for the texts, and against each
//! other. The functions take the text of a file and give what is wrong with it, so that each check is tried on a
//! mistake too.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;

use crate::Language;
use crate::texts::messages;

/// The texts of a language as they are written in its files, by their keys.
type Written = BTreeMap<&'static str, &'static str>;

fn written(language: Language) -> Written {
    let files = language.locale().files;
    files.iter().flat_map(|(_, file)| messages(file)).collect()
}

/// What is wrong with the files of a language by themselves: a mistake in the syntax, a key that is there twice (in
/// one file or in two), an attribute, and anything but a value in the braces of a text.
fn mistakes(files: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    let mut bundle = FluentBundle::new_concurrent(Vec::new());
    for (scope, file) in files {
        let resource =
            FluentResource::try_new((*file).to_owned()).unwrap_or_else(|(read, errors)| {
                found.extend(errors.iter().map(|error| format!("{scope}.ftl: {error}")));
                read
            });
        // The program and these checks take the keys from `messages`, which must see what Fluent sees. (Fluent
        // counts a term, `-name = …`, too. No file has one.)
        let (all, seen) = (resource.entries().count(), messages(file).count());
        if all != seen {
            found.push(format!("{scope}.ftl: {seen} of {all} messages were seen"));
        }
        if let Err(errors) = bundle.add_resource(resource) {
            found.extend(errors.iter().map(|error| format!("{scope}.ftl: {error}")));
        }
        for (key, text) in messages(file) {
            // The program shows the text of a message and never an attribute (`.name = …`). Here both are `text`: a
            // value that only the attribute has would pass for one that is shown.
            let message = bundle.get_message(key);
            if message.is_some_and(|message| message.attributes().next().is_some()) {
                found.push(format!("{scope}.ftl: {key}: an attribute"));
            }
            // Fluent would tell only when it shows the text that another message or a function is not there.
            if braces(text).any(|inside| !inside.starts_with('$')) {
                found.push(format!("{scope}.ftl: {key}: not a value in the braces"));
            }
        }
    }
    found
}

/// What follows each opening brace of a text: `$count }`, or `$count -> …`. Not the strings (`{" "}`).
fn braces(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        loop {
            rest = rest.split_once('{')?.1.trim_start();
            if !rest.starts_with('"') {
                return Some(rest);
            }
            rest = after_literal(rest);
        }
    })
}

/// What follows the string (`"…"`, in Rust and in Fluent) or the character (`'"'`) that `code` starts with. Of a
/// lifetime (`'a`), only the `'` is passed. (A raw string that ends with `\` is read too far: `r"C:\"`.)
fn after_literal(code: &str) -> &str {
    let (quote, inside) = code.split_at(1);
    let is_character = inside.starts_with('\\') || inside.chars().nth(1) == Some('\'');
    if quote == "'" && !is_character {
        return inside;
    }
    let mut letters = inside.chars();
    while let Some(c) = letters.next() {
        match c {
            '\\' => _ = letters.next(),
            _ if quote.starts_with(c) => break,
            _ => {}
        }
    }
    letters.as_str()
}

/// The names of the values of a text: `count` for `{ $count }`. A `$` outside of the braces is a letter like any
/// other (`$F` in the run dialog).
fn values(text: &str) -> BTreeSet<&str> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    braces(text)
        .filter_map(|inside| inside.strip_prefix('$'))
        .map(|name| &name[..name.find(|c| !is_name(c)).unwrap_or(name.len())])
        .collect()
}

/// The access keys of a label: `E` for `実行(E)`, and also for the ways that the settings dialogs write one,
/// `実行(&E)` and `&Exec`. What the readers of the labels in `matsu-ui` take counts: a letter or a digit in the
/// brackets (`split_key_hint`), and after the first `&` any character (`parse_label`: `&...` has the key `.`),
/// but `&&` is an ampersand and marks nothing.
fn access_keys(text: &str) -> BTreeSet<char> {
    // a blank in its place, so that `(&&K)` does not become `(K)`
    let letters: Vec<char> = text.replace("&&", " ").chars().collect();
    let in_brackets = letters
        .windows(3)
        .filter(|three| three[0] == '(' && three[2] == ')')
        .map(|three| three[1])
        .filter(char::is_ascii_alphanumeric);
    let marked = letters
        .windows(2)
        .find(|two| two[0] == '&')
        .map(|two| two[1]);
    in_brackets
        .chain(marked)
        .map(|key| key.to_uppercase().next().unwrap_or(key))
        .collect()
}

/// What is different in the texts of another language that must be the same as in Japanese.
fn differences(japanese: &Written, other: &Written) -> Vec<String> {
    let mut found = Vec::new();
    for (key, text) in other {
        let Some(original) = japanese.get(key) else {
            found.push(format!("{key}: Japanese does not have it"));
            continue;
        };
        if values(original) != values(text) {
            found.push(format!("{key}: other values than in Japanese"));
        }
        if access_keys(original) != access_keys(text) {
            found.push(format!("{key}: another access key than in Japanese"));
        }
    }
    found
}

/// What is wrong with the form of the English texts (docs/translation.md): the punctuation of Japanese, a blank before
/// a colon or the end of a sentence, and two blanks between words.
fn wrong_form(english: &Written) -> Vec<String> {
    let japanese = |c: char| "「」『』、。（）：？！".contains(c);
    let ends_a_word = |c: char| c.is_alphanumeric() || ")]}\"'".contains(c);
    let ends_a_sentence = |c: char| ".,:;?!".contains(c);
    let mut found = Vec::new();
    for (key, text) in english {
        if text.contains(japanese) {
            found.push(format!("{key}: the punctuation of Japanese"));
        }
        // The signs that a text is about: the table of the backup page, and the character that is saved for others.
        let text = ["$x :", "{\"*\"} :", "%d :", "with ?)"]
            .iter()
            .fold((*text).to_owned(), |text, sign| text.replace(sign, ""));
        let (mut blank_before, mut two_blanks) = (false, false);
        for (at, _) in text.match_indices(' ') {
            let Some(before) = text[..at].chars().next_back().filter(|c| *c != ' ') else {
                continue;
            };
            let rest = text[at..].trim_start_matches(' ');
            let blanks = text.len() - at - rest.len();
            let Some(after) = rest.chars().next() else {
                continue;
            };
            blank_before |= ends_a_word(before) && ":;?!".contains(after);
            two_blanks |= blanks > 1
                && (before.is_alphanumeric() && after.is_alphanumeric()
                    || ends_a_sentence(before) && (after.is_alphanumeric() || after == '"'));
        }
        if blank_before {
            found.push(format!("{key}: a blank before a punctuation mark"));
        }
        if two_blanks {
            found.push(format!("{key}: two blanks"));
        }
    }
    found
}

/// A text that the code asks for.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Use<'a> {
    key: &'a str,
    /// The names of the values: `count` for `tr!("key", count = n)`.
    values: BTreeSet<&'a str>,
}

/// The texts that a Rust file asks for with `tr!("…")` and `key!("…")`, outside of line comments. It looks at each
/// line by itself and not at the syntax of the file. (A call in a block comment counts.)
fn uses(code: &str) -> BTreeSet<Use<'_>> {
    let mut found = BTreeSet::new();
    for name in ["tr!", "key!"] {
        for (at, _) in code.match_indices(name) {
            let before = &code[code[..at].rfind('\n').map_or(0, |end| end + 1)..at];
            // `include_str!("…")` ends with `tr!("…")`.
            let longer_name = before.ends_with(|c: char| c.is_alphanumeric() || c == '_');
            if longer_name || in_comment(before) {
                continue;
            }
            // A macro can be called with each of the three brackets.
            let after = code[at + name.len()..].trim_start();
            let Some(rest) = after.strip_prefix(['(', '[', '{']) else {
                continue;
            };
            let rest = rest.trim_start();
            let written_out = rest.strip_prefix('"').and_then(|key| key.split_once('"'));
            // A key that is not (a raw string, the argument of a macro around the call) cannot be looked up here:
            // the line goes on as a key that no file has.
            let (key, rest) =
                written_out.unwrap_or_else(|| (rest.lines().next().unwrap_or_default(), ""));
            let values = names_of_arguments(rest);
            found.insert(Use { key, values });
        }
    }
    found
}

/// Whether a comment starts in the part of a line `before` a place in it. The `//` of a string ("https://…") does
/// not start one.
fn in_comment(before: &str) -> bool {
    let mut rest = before;
    while let Some(at) = rest.find(['"', '\'', '/']) {
        rest = &rest[at..];
        if rest.starts_with("//") {
            return true;
        }
        rest = rest
            .strip_prefix('/')
            .unwrap_or_else(|| after_literal(rest));
    }
    false
}

/// The names in the rest of a call after the key: `count` and `file` for `, count = n, file = name(a, b))`.
fn names_of_arguments(call: &str) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    let (mut depth, mut argument, mut rest) = (0, call, call);
    while let Some(at) = rest.find(['"', '\'', '(', '[', '{', ')', ']', '}', ',']) {
        let here = &rest[at..];
        rest = &here[1..];
        match &here[..1] {
            "\"" | "'" => rest = after_literal(here),
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" if depth > 0 => depth -= 1,
            "," if depth > 0 => {}
            end => {
                let argument_text = &argument[..argument.len() - here.len()];
                let name = argument_text
                    .split_once('=')
                    .map_or("", |(name, _)| name.trim());
                if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    names.insert(name);
                }
                if end != "," {
                    break;
                }
                argument = rest;
            }
        }
    }
    names
}

/// What is wrong between the texts that the code asks for and the ones that Japanese has.
fn wrong_uses(uses: &BTreeSet<Use<'_>>, japanese: &Written) -> Vec<String> {
    let mut found = Vec::new();
    for one in uses {
        let (key, given) = (one.key, &one.values);
        match japanese.get(key).map(|text| values(text)) {
            None => found.push(format!("{key}: in the code, but not in Japanese")),
            Some(wanted) if wanted != *given => {
                found.push(format!(
                    "{key}: the text has the values {wanted:?}, the code gives {given:?}"
                ));
            }
            Some(_) => {}
        }
    }
    let used: BTreeSet<&str> = uses.iter().map(|one| one.key).collect();
    for key in japanese.keys().filter(|key| !used.contains(*key)) {
        found.push(format!("{key}: in Japanese, but not in the code"));
    }
    found
}

/// The Rust files under `folder`.
fn rust_files(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

/// The Rust files of the crates of the workspace. Not of this one: it shows nothing, and its tests have keys that
/// are in no file.
fn code_of_the_workspace() -> Vec<String> {
    let this = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for entry in fs::read_dir(this.parent().unwrap()).unwrap() {
        let source = entry.unwrap().path().join("src");
        if source.is_dir() && !source.starts_with(this) {
            rust_files(&source, &mut files);
        }
    }
    files
        .iter()
        .map(|file| fs::read_to_string(file).unwrap())
        .collect()
}

const NOTHING: [&str; 0] = [];

#[test]
fn every_file_can_be_read_and_has_a_text_for_each_key_once() {
    for language in Language::ALL {
        assert_eq!(mistakes(language.locale().files), NOTHING, "{language:?}");
    }
}

#[test]
fn every_file_of_the_folder_is_built_into_the_program() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let names = |folder: &Path| -> BTreeSet<String> {
        fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| !name.starts_with('.')) // .DS_Store
            .collect()
    };
    let locales = Language::ALL.map(Language::locale);
    let tags = locales.iter().map(|locale| locale.tag.to_owned());
    assert_eq!(names(&folder), tags.collect());
    for locale in locales {
        let files = locale.files.iter().map(|(scope, _)| format!("{scope}.ftl"));
        assert_eq!(names(&folder.join(locale.tag)), files.collect());
    }
}

#[test]
fn the_code_and_the_japanese_files_have_the_same_keys() {
    let code = code_of_the_workspace();
    let uses = code.iter().flat_map(|file| uses(file)).collect();
    assert_eq!(wrong_uses(&uses, &written(Language::Japanese)), NOTHING);
}

#[test]
fn every_language_agrees_with_japanese() {
    let japanese = written(Language::Japanese);
    for language in Language::ALL {
        let found = differences(&japanese, &written(language));
        assert_eq!(found, NOTHING, "{language:?}");
    }
}

#[test]
fn the_english_texts_have_the_form_of_english() {
    assert_eq!(wrong_form(&written(Language::English)), NOTHING);
}

#[test]
fn a_complete_language_has_every_text() {
    let japanese = written(Language::Japanese);
    for language in Language::COMPLETE {
        let texts = written(*language);
        let keys = japanese.keys().copied();
        let missing: Vec<&str> = keys.filter(|key| !texts.contains_key(key)).collect();
        assert_eq!(missing, NOTHING, "{language:?}");
    }
}

// ---- the checks see the mistakes ----

#[test]
fn a_mistake_in_a_file_is_found() {
    let good = "a = x{\" \"}{\"\\\"{y}\"}\nb = { $n ->\n    [one] { $x }\n   *[other] z\n}\n";
    assert_eq!(mistakes(&[("one", good), ("two", "c = x\n")]), NOTHING);
    // a brace that is not closed
    assert!(!mistakes(&[("one", "a = { $n\n")]).is_empty());
    // the same key twice, in one file and in two
    assert_eq!(mistakes(&[("one", "a = x\na = y\n")]).len(), 1);
    assert_eq!(mistakes(&[("one", good), ("two", "b = x\n")]).len(), 1);
    // an attribute, beside a text and in place of one
    let hidden = "found = Found\n    .detail = { $count }\n";
    assert_eq!(mistakes(&[("one", hidden)]).len(), 1);
    assert_eq!(mistakes(&[("one", "a =\n    .b = x\n")]).len(), 1);
    // another message, a function, and one in a form that is rarely shown
    assert_eq!(mistakes(&[("one", "a = x\nb = { a }\n")]).len(), 1);
    assert_eq!(mistakes(&[("one", "a = { NUMBER($n) }\n")]).len(), 1);
    let rare = "a = { $n ->\n    [0] { b }\n   *[other] z\n}\n";
    assert_eq!(mistakes(&[("one", rare)]).len(), 1);
}

#[test]
fn a_text_that_differs_from_the_japanese_one_is_found() {
    let japanese = Written::from([
        ("found", "{ $count } 件"),
        ("run", "実行(E)"),
        ("note", "$F はファイル名"),
        ("browse", "&..."),
    ]);
    let differences = |key, text| differences(&japanese, &Written::from([(key, text)])).len();
    assert_eq!(
        differences("found", "{ $count -> [one] 1 *[other] { $count } }"),
        0
    );
    assert_eq!(differences("found", "{ $n } found"), 1);
    assert_eq!(differences("found", "found"), 1);
    assert_eq!(differences("run", "Exec(E)"), 0);
    assert_eq!(differences("run", "Exec(X)"), 1);
    assert_eq!(differences("run", "Exec"), 1);
    assert_eq!(differences("note", "$F is the file name"), 0);
    // a plural written in brackets would be an access key
    assert_eq!(differences("note", "$F are the file(s)"), 1);
    // a key that is not a letter
    assert_eq!(differences("browse", "&..."), 0);
    assert_eq!(differences("browse", "..."), 1);
    assert_eq!(differences("other", "Other"), 1);
}

#[test]
fn a_wrong_form_is_found() {
    let wrong = |text| wrong_form(&Written::from([("key", text)])).len();
    for good in [
        "Find: { $text }",
        "The characters \\ / : * ? are not allowed.",
        "File Name  { $path }",
        "a\n    b",
        "Is this OK?  [No(N)] stops.",
    ] {
        assert_eq!(wrong(good), 0, "{good}");
    }
    for bad in [
        "Use 「{ $new }」",
        "Lines :",
        "Delete { $name } ?",
        "Failed.  Continue?",
        "Don't Use  it",
        "Delete   it",
        "Failed.  \"Retry\" is there.",
    ] {
        assert_eq!(wrong(bad), 1, "{bad}");
    }
}

#[test]
fn the_values_of_a_text_are_seen() {
    let names = |text| values(text).into_iter().collect::<Vec<_>>();
    assert_eq!(names("{ $b } と {$a-1}、$F"), ["a-1", "b"]);
    assert_eq!(
        names("{ $n ->\n [one] \"{ $file }\" $x\n *[other] x\n} $y"),
        ["file", "n"]
    );
    assert_eq!(names("{\"{\"} $x { \"}\" } $y"), NOTHING);
    assert_eq!(names("{\"\\\"{ $x }\"} $y"), NOTHING);
}

#[test]
fn the_access_keys_of_every_way_to_write_them_are_seen() {
    let keys = |label| access_keys(label).into_iter().collect::<String>();
    assert_eq!(keys("実行(E)"), "E");
    assert_eq!(keys("登録...(t)"), "T");
    assert_eq!(keys("開く(&O)..."), "O");
    assert_eq!(keys("クリックで&URLを選択する"), "U");
    assert_eq!(keys("ドラッグ && ドロップ"), "");
    assert_eq!(keys("&&Save"), "");
    assert_eq!(keys("(&&K)"), "");
    assert_eq!(keys("&&&Save"), "S");
    assert_eq!(keys("&..."), ".");
    assert_eq!(keys("&Save &As"), "S");
    assert_eq!(keys("Save&"), "");
    assert_eq!(keys("設定(あ)"), "");
    assert_eq!(keys("(履歴なし)"), "");
}

#[test]
fn a_use_in_the_code_is_seen_and_a_comment_is_not() {
    let code = r#"
        //! `tr!("in-a-comment")`
        const RUN: Key = key!("run");
        const FILE: &str = include_str!("not-a-key");
        let title = matsu_i18n::tr!("title"); // was tr!("old")
        let quote = "\""; // tr!("older")
        let link = link("https://example.com", tr!("link"));
        let other_brackets = (tr!["square"], key! { "curly" });
        fn quoted<'a>(text: &'a str) -> &'a str { text.split(['"', '\'']).next().unwrap_or(tr!("quoted")) }
        let found = tr!(
            "found",
            count = text.matches('(').count(),
            file = name(")\"", |a, b| a == b),
            list = [1, 2],
        );
    "#;
    let use_of = |key, values: &[&'static str]| Use {
        key,
        values: values.iter().copied().collect(),
    };
    assert_eq!(
        uses(code),
        BTreeSet::from([
            use_of("curly", &[]),
            use_of("found", &["count", "file", "list"]),
            use_of("link", &[]),
            use_of("quoted", &[]),
            use_of("run", &[]),
            use_of("square", &[]),
            use_of("title", &[]),
        ])
    );
    // a key that is not written out
    let hidden = "tr!(r\"raw\");\ntr!($key);\n";
    let keys: Vec<&str> = uses(hidden).iter().map(|one| one.key).collect();
    assert_eq!(keys, ["$key);", "r\"raw\");"]);
}

#[test]
fn a_text_that_the_code_does_not_use_as_it_is_written_is_found() {
    let code = r#"key!("run"); tr!("found", count = n)"#;
    let uses = uses(code);
    let wrong = |texts: &[(&'static str, &'static str)]| {
        wrong_uses(&uses, &texts.iter().copied().collect()).len()
    };
    let found = ("found", "{ $count }");
    assert_eq!(wrong(&[found, ("run", "x")]), 0);
    // missing, not used
    assert_eq!(wrong(&[found]), 1);
    assert_eq!(wrong(&[found, ("run", "x"), ("other", "y")]), 1);
    // a value that is not given, given under another name, given and not used
    assert_eq!(wrong(&[found, ("run", "{ $file }")]), 1);
    assert_eq!(wrong(&[("found", "{ $n }"), ("run", "x")]), 1);
    assert_eq!(wrong(&[("found", "all"), ("run", "x")]), 1);
}
