//! The texts that MATSU Editor shows, in the display language (ADR-0036).
//!
//! The texts are in `locales/<language>/<area>.ftl` (Project Fluent) and are built into the
//! program. Code asks for one by its key: [`tr!`] gives the text in the current language,
//! `tr!("key")` for a text without values and `tr!("key", name = value)` for one with values. A
//! key that a `const` table holds is made with [`key!`]; the tests of this crate find every key of
//! the workspace through these two macros.
//!
//! The current language is one for the process. It is Japanese unless the program sets another
//! ([`init_from_env`]; tests never do, so their texts are Japanese whatever the machine's
//! language is). A key that the current language does not have is looked up in English.
//!
//! The texts without values of a language are made once, when the language is first used, and
//! live as long as the process: looking one up is one look into a map and allocates nothing.
//! A text with values is put together at every call.

use std::borrow::Cow;
use std::sync::atomic::{AtomicU8, Ordering};

mod table;
#[cfg(test)]
mod tests;

use table::Table;

/// The environment variable that chooses the language for testing, until the settings have one
/// (ADR-0036 stage 3): `ja` or `en`.
pub const LANGUAGE_VARIABLE: &str = "MATSU_LANGUAGE";

/// A display language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Japanese,
    English,
}

impl Language {
    /// Every language, in the order of the declaration (its index in the tables).
    pub const ALL: [Language; 2] = [Language::Japanese, Language::English];

    /// The language of a tag (`ja`, `en`), without case.
    pub fn from_tag(tag: &str) -> Option<Language> {
        Language::ALL
            .into_iter()
            .find(|language| language.tag().eq_ignore_ascii_case(tag))
    }

    /// The tag of the language, which is the name of its folder under `locales/`.
    pub fn tag(self) -> &'static str {
        match self {
            Language::Japanese => "ja",
            Language::English => "en",
        }
    }
}

/// The current language of the process, as its index in [`Language::ALL`].
static CURRENT: AtomicU8 = AtomicU8::new(Language::Japanese as u8);

/// The language the texts are given in.
pub fn language() -> Language {
    Language::ALL[usize::from(CURRENT.load(Ordering::Relaxed))]
}

/// Changes the language of the process. Texts that were handed out before stay as they were.
pub fn set_language(language: Language) {
    CURRENT.store(language as u8, Ordering::Relaxed);
}

/// Takes the language from [`LANGUAGE_VARIABLE`], if it names one. For the start of the program.
pub fn init_from_env() {
    if let Some(language) = std::env::var(LANGUAGE_VARIABLE)
        .ok()
        .and_then(|tag| Language::from_tag(&tag))
    {
        set_language(language);
    }
}

/// The name of a text. Made with [`key!`] (or by [`tr!`] from a literal), so that the tests can
/// find every key in the sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key(&'static str);

impl Key {
    /// Only for [`key!`].
    #[doc(hidden)]
    pub const fn __new(name: &'static str) -> Self {
        Key(name)
    }

    /// The name as it is written in the locale files.
    pub fn name(self) -> &'static str {
        self.0
    }
}

/// The [`Key`] of a literal, for `const`s and tables; [`tr!`] takes the result.
#[macro_export]
macro_rules! key {
    ($name:literal) => {
        $crate::Key::__new($name)
    };
}

/// The text of a key in the current language: `tr!("key")` or `tr!(KEY)` gives a `&'static str`,
/// `tr!("key", name = value, ...)` a `String` with the values put in.
#[macro_export]
macro_rules! tr {
    ($name:literal) => {
        $crate::text($crate::key!($name))
    };
    ($name:literal, $($arg:ident = $value:expr),+ $(,)?) => {
        $crate::format($crate::key!($name), &[$((stringify!($arg), $crate::Arg::from($value))),+])
    };
    ($key:expr) => {
        $crate::text($key)
    };
    ($key:expr, $($arg:ident = $value:expr),+ $(,)?) => {
        $crate::format($key, &[$((stringify!($arg), $crate::Arg::from($value))),+])
    };
}

/// A value that is put into a text.
#[derive(Clone, Debug)]
pub enum Arg<'a> {
    Text(Cow<'a, str>),
    Number(i64),
}

impl<'a> From<&'a str> for Arg<'a> {
    fn from(text: &'a str) -> Self {
        Arg::Text(Cow::Borrowed(text))
    }
}

impl<'a> From<&'a String> for Arg<'a> {
    fn from(text: &'a String) -> Self {
        Arg::Text(Cow::Borrowed(text))
    }
}

impl From<i64> for Arg<'_> {
    fn from(number: i64) -> Self {
        Arg::Number(number)
    }
}

/// The text of `key` in the current language (see [`tr!`]).
pub fn text(key: Key) -> &'static str {
    text_in(language(), key)
}

/// The text of `key` in `language`, or else in English. A key that neither has (the tests of this
/// crate rule that out) gives its own name.
pub fn text_in(language: Language, key: Key) -> &'static str {
    table::text(Table::of(language), Table::of(Language::English), key)
}

/// The text of `key` in the current language with `args` put in (see [`tr!`]).
pub fn format(key: Key, args: &[(&str, Arg<'_>)]) -> String {
    format_in(language(), key, args)
}

/// [`format()`] in `language`.
pub fn format_in(language: Language, key: Key, args: &[(&str, Arg<'_>)]) -> String {
    table::format(Table::of(language), Table::of(Language::English), key, args)
}
