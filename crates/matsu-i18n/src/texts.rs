//! The texts of one language, read from its files. Only this module (and `checks.rs`) knows Project Fluent.

use std::borrow::Cow;
use std::collections::HashMap;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentError, FluentResource, FluentValue};

use crate::language::Locale;

/// The texts of a language.
pub struct Texts {
    /// The texts without values, ready to be shown: a dialog asks for all of its texts every time it is drawn. Made
    /// once from `bundle`; neither changes afterwards.
    ready: HashMap<&'static str, Box<str>>,
    /// All the texts, for the ones with values. Texts are asked for on other threads than the one of the windows
    /// too, so it is the concurrent bundle.
    bundle: FluentBundle<FluentResource>,
}

impl Texts {
    /// Reads the files of a language. A mistake in a file costs the texts that have it and no others; the checks
    /// of this crate keep such a file out of the program.
    pub(crate) fn new(locale: &Locale) -> Self {
        let tag = locale.tag.parse().expect("a language tag");
        let mut bundle = FluentBundle::new_concurrent(vec![tag]);
        // Without this, invisible characters (U+2068, U+2069) go around every value, and into what is saved or
        // compared.
        bundle.set_use_isolating(false);
        for (_, file) in locale.files {
            let resource =
                FluentResource::try_new((*file).to_owned()).unwrap_or_else(|(read, _)| read);
            let _ = bundle.add_resource(resource);
        }
        let mut texts = Self {
            ready: HashMap::new(),
            bundle,
        };
        texts.ready = locale
            .files
            .iter()
            .flat_map(|(_, file)| messages(file))
            .filter_map(|(key, _)| {
                let (text, wrong) = texts.put_together(key, &Values::default())?;
                wrong.is_empty().then(|| (key, text.into()))
            })
            .collect();
        texts
    }

    /// The text of `key`. None when the language does not have it, and for a text with values.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.ready.get(key).map(|text| &**text)
    }

    /// The text of `key` with the values in it. None when the language does not have it.
    pub(crate) fn get_with(&self, key: &str, values: &Values<'_>) -> Option<String> {
        let (text, wrong) = self.put_together(key, values)?;
        debug_assert!(wrong.is_empty(), "{key}: {wrong:?}");
        Some(text.into_owned())
    }

    /// The text of `key` with the values in it, and what is wrong with it, for example a value that was not given.
    /// None when the language does not have it.
    fn put_together(
        &self,
        key: &str,
        values: &Values<'_>,
    ) -> Option<(Cow<'_, str>, Vec<FluentError>)> {
        let pattern = self.bundle.get_message(key)?.value()?;
        let mut wrong = Vec::new();
        let text = self
            .bundle
            .format_pattern(pattern, Some(&values.0), &mut wrong);
        Some((text, wrong))
    }
}

/// The messages of a file: the key, and what is written after the `=`. A message, like a comment (`#`) and a term
/// (`-`), starts at the beginning of a line; the further lines of its text do not start with any of these there.
/// (Fluent does not tell the keys without a type of `fluent-syntax`.)
pub(crate) fn messages(file: &str) -> impl Iterator<Item = (&str, &str)> {
    let lines = std::iter::once(0).chain(file.match_indices('\n').map(|(at, _)| at + 1));
    let mut starts = lines
        .filter(|&at| {
            file[at..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '#' || c == '-')
        })
        .peekable();
    std::iter::from_fn(move || {
        let start = starts.next()?;
        let end = starts.peek().copied().unwrap_or(file.len());
        Some(&file[start..end])
    })
    .filter(|entry| entry.starts_with(|c: char| c.is_ascii_alphabetic()))
    .filter_map(|message| message.split_once('='))
    .map(|(key, text)| (key.trim_end(), text))
}

/// A value of a text: another text, or a whole number (exact up to 2^53, as Fluent keeps an `f64`). A language can
/// have several forms of a text, chosen by the number (`1 file`, `2 files`), so a number is given as a number.
pub struct Value<'a>(FluentValue<'a>);

impl<'a> From<&'a str> for Value<'a> {
    fn from(text: &'a str) -> Self {
        Self(text.into())
    }
}

impl From<String> for Value<'_> {
    fn from(text: String) -> Self {
        Self(text.into())
    }
}

macro_rules! value_from_number {
    ($($number:ty),+) => {$(
        impl From<$number> for Value<'_> {
            fn from(number: $number) -> Self {
                Self(number.into())
            }
        }
    )+};
}

value_from_number!(i32, i64, u32, u64, usize);

/// The values of a text by their names.
#[derive(Default)]
pub(crate) struct Values<'a>(FluentArgs<'a>);

impl<'a> FromIterator<(&'static str, Value<'a>)> for Values<'a> {
    fn from_iter<I: IntoIterator<Item = (&'static str, Value<'a>)>>(values: I) -> Self {
        Self(values.into_iter().map(|(name, v)| (name, v.0)).collect())
    }
}
