//! Tests of the texts: what a key gives, with and without values, and the languages. The files themselves are
//! checked in `checks.rs`.

use crate::language::Locale;
use crate::{Language, Texts, Value, key, language, set_language, tr};

/// The texts of a language that has one file, `file`.
fn texts(tag: &'static str, file: &'static str) -> Texts {
    Texts::new(&Locale {
        tag,
        files: Box::leak(Box::new([("test", file)])),
    })
}

#[test]
fn a_text_is_looked_up_by_its_key() {
    let texts = texts(
        "en",
        "a-title = Title\n\n# A comment = no text\na-run = Run(E)\n",
    );
    assert_eq!(key!("a-title").text_in(&texts), "Title");
    assert_eq!(key!("a-run").text_in(&texts), "Run(E)");
    assert_eq!(texts.get("a-title"), Some("Title"));
    assert_eq!(texts.get("a-other"), None);
}

#[test]
fn the_program_is_in_japanese_unless_another_language_was_chosen() {
    assert_eq!(tr!("common-button-cancel"), "キャンセル(X)");
    // The language that the tests have anyway, so that no other test of the process sees a change.
    assert_eq!(set_language(Language::Japanese), Language::Japanese);
    assert_eq!(language(), Language::Japanese);
    assert_eq!(tr!("common-button-cancel"), "キャンセル(X)");
}

#[test]
fn a_text_that_the_language_does_not_have_is_english() {
    // a real key: English comes from the files of the program
    let unfinished = texts("de", "other = etwas\n");
    let key = key!("common-button-cancel");
    assert_eq!(key.text_in(&unfinished), "Cancel(X)");
    assert_eq!(key.text_with_in(&unfinished, []), "Cancel(X)");
    // and a key that no language has is shown itself
    assert_eq!(key!("no-such-key").text_in(&unfinished), "no-such-key");
}

#[test]
fn values_are_put_into_the_text_as_they_are() {
    let texts = texts("ja", "found = { $file } に { $count } 件\n");
    let found = |file: Value<'static>, count: Value<'static>| {
        key!("found").text_with_in(&texts, [("file", file), ("count", count)])
    };
    // no invisible characters around the values, no separators in the number
    assert_eq!(
        found("a.txt".into(), 1_234_567_usize.into()),
        "a.txt に 1234567 件"
    );
    assert_eq!(
        found(String::from("{$x}").into(), (-1_i32).into()),
        "{$x} に -1 件"
    );
    // it is not a text without values
    assert_eq!(texts.get("found"), None);
}

#[test]
fn a_number_chooses_the_form_of_the_language() {
    let texts = texts(
        "en",
        "hits = { $count ->\n    [one] { $count } hit\n   *[other] { $count } hits\n}\nnext = Next\n",
    );
    let hits = |count: u64| key!("hits").text_with_in(&texts, [("count", count.into())]);
    assert_eq!(hits(0), "0 hits");
    assert_eq!(hits(1), "1 hit");
    assert_eq!(hits(2), "2 hits");
    // the text after one of several lines
    assert_eq!(texts.get("next"), Some("Next"));
}

/// The rules are those of `intl_pluralrules`, which the tags of the languages have to lead to.
#[test]
fn a_number_chooses_the_form_in_each_of_the_five_languages() {
    const FILE: &str = "n = { $n ->\n    [one] one\n   *[other] other\n}\n";
    for (language, ones) in [
        (Language::French, &[0, 1][..]),
        (Language::Spanish, &[1]),
        (Language::Korean, &[]),
        (Language::Portuguese, &[0, 1]),
        (Language::German, &[1]),
    ] {
        let texts = texts(language.tag(), FILE);
        // French, Spanish and Portuguese have a form of their own for a million, `many`: without it, it is `other`
        for n in [0_u64, 1, 2, 11, 21, 101, 1_000_000] {
            let form = key!("n").text_with_in(&texts, [("n", n.into())]);
            let wanted = if ones.contains(&n) { "one" } else { "other" };
            assert_eq!(form, wanted, "{language:?}: {n}");
        }
    }
}

#[test]
fn the_macro_with_values_gives_the_text_of_the_program() {
    // The pilot has no text with values yet: the values are not used.
    let file = "x";
    assert_eq!(tr!("exec-dialog-run", file = file, n = 1_i32), "実行(E)");
}

#[test]
fn a_language_is_found_by_its_tag() {
    for language in Language::ALL {
        assert_eq!(Language::from_tag(language.tag()), Some(language));
        // the number of a language is its place in the list
        assert_eq!(Language::at(language as u8), language);
    }
    assert_eq!(Language::at(200), Language::default());
    assert_eq!(Language::from_tag("EN"), Some(Language::English));
    assert_eq!(Language::from_tag("pt-br"), Some(Language::Portuguese));
    assert_eq!(Language::from_tag("pt"), None);
    assert_eq!(Language::from_tag("english"), None);
    assert_eq!(Language::from_tag(""), None);
}

#[test]
fn a_locale_gives_its_language_whatever_the_region_is() {
    for (locale, language) in [
        ("ja", Some(Language::Japanese)),
        ("ja-JP", Some(Language::Japanese)),
        ("ja_JP", Some(Language::Japanese)),
        ("en-Latn-GB", Some(Language::English)),
        ("en_US", Some(Language::English)),
        // Jamaican Creole
        ("jam-JM", None),
        ("fr-FR", Some(Language::French)),
        ("fr_CA.UTF-8", Some(Language::French)),
        ("fr-Latn-CH", Some(Language::French)),
        ("fr_FR@euro", Some(Language::French)),
        // Friulian and Filipino
        ("fur-IT", None),
        ("fil-PH", None),
        ("es", Some(Language::Spanish)),
        ("es-ES", Some(Language::Spanish)),
        // Windows has two ways of sorting for Spain
        ("es-ES_tradnl", Some(Language::Spanish)),
        ("es_MX.UTF-8", Some(Language::Spanish)),
        ("es-419", Some(Language::Spanish)),
        ("ko-KR", Some(Language::Korean)),
        ("ko_KR.UTF-8", Some(Language::Korean)),
        ("ko-Kore-KR", Some(Language::Korean)),
        // Konkani
        ("kok-IN", None),
        ("pt", Some(Language::Portuguese)),
        ("pt-BR", Some(Language::Portuguese)),
        ("pt_PT.UTF-8", Some(Language::Portuguese)),
        ("de-AT", Some(Language::German)),
        ("de_CH.UTF-8", Some(Language::German)),
        ("DE", Some(Language::German)),
        ("it-IT", None),
        ("ja_JP.UTF-8", Some(Language::Japanese)),
        ("zh", Some(Language::SimplifiedChinese)),
        ("zh-CN", Some(Language::SimplifiedChinese)),
        ("zh_CN", Some(Language::SimplifiedChinese)),
        ("zh_CN.UTF-8", Some(Language::SimplifiedChinese)),
        ("zh-SG", Some(Language::SimplifiedChinese)),
        ("ZH-hans", Some(Language::SimplifiedChinese)),
        ("zh-Hans-CN", Some(Language::SimplifiedChinese)),
        // the script comes before the region
        ("zh-Hans-HK", Some(Language::SimplifiedChinese)),
        ("zh-Hant-CN", None),
        ("zh-Hant", None),
        ("zh-Hant-TW", None),
        ("zh-TW", None),
        ("zh_TW.UTF-8", None),
        ("zh-HK", None),
        ("zh-MO", None),
        ("zh_HK@stroke", None),
        ("zh-CN-x-tw", Some(Language::SimplifiedChinese)),
        ("zh-TW-x-hans", None),
        ("C", None),
        ("", None),
    ] {
        assert_eq!(Language::from_locale(locale), language, "{locale}");
    }
}
