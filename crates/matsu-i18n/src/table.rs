//! The texts of one language, made from its locale files.

use std::collections::HashMap;
use std::sync::LazyLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};

use crate::{Arg, Key, Language};

/// The name and the text of each locale file of a language. The tests check that every file of the
/// folder is here.
macro_rules! files {
    ($language:literal) => {
        &[
            (
                "common.ftl",
                include_str!(concat!("../locales/", $language, "/common.ftl")),
            ),
            (
                "exec.ftl",
                include_str!(concat!("../locales/", $language, "/exec.ftl")),
            ),
        ]
    };
}

pub(crate) const fn sources(language: Language) -> &'static [(&'static str, &'static str)] {
    match language {
        Language::Japanese => files!("ja"),
        Language::English => files!("en"),
    }
}

/// The tables, in the order of [`Language::ALL`]. Each is made when its language is first used.
static TABLES: [LazyLock<Table>; 2] = [
    LazyLock::new(|| Table::new(Language::Japanese, sources(Language::Japanese))),
    LazyLock::new(|| Table::new(Language::English, sources(Language::English))),
];

pub(crate) struct Table {
    bundle: FluentBundle<FluentResource>,
    /// The messages that need no values, already put together.
    texts: HashMap<String, String>,
}

impl Table {
    pub(crate) fn of(language: Language) -> &'static Table {
        &TABLES[language as usize]
    }

    /// Reads `files`. What is wrong in them (a syntax error, a key that is there twice) is left
    /// out; the tests of this crate fail on it.
    pub(crate) fn new(language: Language, files: &[(&str, &str)]) -> Table {
        let id = language.tag().parse().unwrap_or_default();
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        // Otherwise invisible marks (U+2068, U+2069) surround each value that is put in, which
        // would get into saved text and comparisons.
        bundle.set_use_isolating(false);
        let mut names = Vec::new();
        for (_, text) in files {
            // a checkout can have turned the line ends into CR LF
            let text = text.replace("\r\n", "\n");
            names.extend(message_names(&text).map(str::to_owned));
            let resource = FluentResource::try_new(text).unwrap_or_else(|(partial, _)| partial);
            let _ = bundle.add_resource(resource);
        }
        let mut texts = HashMap::new();
        for name in names {
            if let Some(pattern) = bundle.get_message(&name).and_then(|m| m.value()) {
                let mut errors = Vec::new();
                let text = bundle.format_pattern(pattern, None, &mut errors);
                // errors: the message wants values, so it is put together at each call
                if errors.is_empty() {
                    let text = text.into_owned();
                    texts.insert(name, text);
                }
            }
        }
        Table { bundle, texts }
    }
}

/// The names of the messages of a locale file: the lines that start with a name and `=`. The tests
/// use this too, rather than a second parser of Fluent.
pub(crate) fn message_names(file: &str) -> impl Iterator<Item = &str> {
    file.lines()
        .filter(|line| line.starts_with(|c: char| c.is_ascii_alphabetic()))
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim_end()))
}

pub(crate) fn text<'t>(chosen: &'t Table, english: &'t Table, key: Key) -> &'t str {
    let found = chosen
        .texts
        .get(key.name())
        .or_else(|| english.texts.get(key.name()));
    debug_assert!(found.is_some(), "no text without values for {key:?}");
    found.map_or(key.name(), String::as_str)
}

pub(crate) fn format(
    chosen: &Table,
    english: &Table,
    key: Key,
    args: &[(&str, Arg<'_>)],
) -> String {
    let Some((table, pattern)) = [chosen, english].into_iter().find_map(|table| {
        let pattern = table.bundle.get_message(key.name())?.value()?;
        Some((table, pattern))
    }) else {
        debug_assert!(false, "no message for {key:?}");
        return key.name().to_owned();
    };
    let mut values = FluentArgs::new();
    for (name, value) in args {
        let value = match value {
            Arg::Text(text) => FluentValue::from(text.as_ref()),
            Arg::Number(number) => FluentValue::from(*number),
        };
        values.set(*name, value);
    }
    let mut errors = Vec::new();
    let text = table
        .bundle
        .format_pattern(pattern, Some(&values), &mut errors);
    debug_assert!(errors.is_empty(), "{key:?}: {errors:?}");
    text.into_owned()
}
