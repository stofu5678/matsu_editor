//! The texts MATSU Editor shows, in the language of the program (ADR-0036).
//!
//! Every text has a key, such as `exec-dialog-title` (scope, thing, part), and every language has a file of texts
//! for each scope, `locales/<language>/<scope>.ftl`, which is built into the program. What more than one dialog has,
//! such as the button キャンセル(X), is in the scope `common`. The code names the key:
//!
//! * `tr!("exec-dialog-title")` is the text, a `&'static str`.
//! * `tr!("grep-hits", count = n)` is a text with values, a `String`: `{ $count }` in the file is `n`.
//! * `const RUN: Key = key!("exec-dialog-run");` is for a table, or for a label that is needed in two places. It
//!   keeps the key and not the text; [`Key::text`] gives the text when it is shown.
//!
//! Ask for a text when it is drawn and do not keep it: the language can change while the program runs
//! ([`set_language`]), and asking costs one look into a map.
//!
//! To add a text, write it in the file of `ja` and in the file of `en`, and use its key. The tests of this crate
//! (`checks.rs`) compare the keys in the code with the files, and the files with each other. To see it in English,
//! start the program with `MATSU_LANGUAGE=en` and `--separate-process` (`launch` in `matsu-ui`).
//!
//! The files are in the format of Project Fluent (<https://projectfluent.org/fluent/guide/>). Blanks and line
//! breaks at the ends of a text are dropped (write `{" "}`), and a brace is `{"{"}`. Of what Fluent can have in the
//! braces, a text has only values and forms chosen by a value, no other message and no function.

#[cfg(test)]
mod checks;
mod language;
#[cfg(feature = "test-util")]
pub mod long_texts;
#[cfg(test)]
mod tests;
mod texts;

use std::sync::atomic::{AtomicU8, Ordering};

pub use language::{Language, PerLanguage};
pub use texts::{Texts, Value};

/// The language of the program, as its place in [`Language::ALL`]. `Relaxed` is enough: nothing else goes with the
/// number, and the texts of a language never change.
static LANGUAGE: AtomicU8 = AtomicU8::new(Language::Japanese as u8);

/// Makes `language` the language of the program, and returns the one it was before. The texts that are asked for from
/// now on are in it; what keeps a text has to ask again.
///
/// Not for tests: it would change the language of all the tests of the process. They run in Japanese, and look into
/// another language with [`Language::texts`].
pub fn set_language(language: Language) -> Language {
    Language::at(LANGUAGE.swap(language as u8, Ordering::Relaxed))
}

/// The language of the program: Japanese when none was chosen.
pub fn language() -> Language {
    Language::at(LANGUAGE.load(Ordering::Relaxed))
}

/// The key of a text, made with [`key!`]. A type of its own, so that a key is not drawn in place of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key(&'static str);

impl Key {
    /// For [`key!`] only: the checks find the keys of the code by the name of the macro.
    #[doc(hidden)]
    pub const fn new(key: &'static str) -> Self {
        Self(key)
    }

    /// The text, in the language of the program.
    pub fn text(self) -> &'static str {
        self.text_for(language())
    }

    /// The text in another language than the one of the program, for what stays in one language (a file) and for
    /// tests.
    pub fn text_for(self, language: Language) -> &'static str {
        let text = self.text_in(language.texts());
        #[cfg(feature = "test-util")]
        let text = long_texts::text(self.0, text);
        text
    }

    /// The text with `values` in it. Written as `tr!("key", name = value)`, and with `; language` at the end for
    /// another language than the one of the program.
    #[doc(hidden)]
    pub fn text_with_for<'a>(
        self,
        language: Language,
        values: impl IntoIterator<Item = (&'static str, Value<'a>)>,
    ) -> String {
        let text = self.text_with_in(language.texts(), values);
        #[cfg(feature = "test-util")]
        let text = long_texts::text_with(self.0, text);
        text
    }

    /// The text in `texts`; if they do not have it, in English (ADR-0036, the user's decision 4). The checks make
    /// sure that English has it: the key itself is never shown.
    fn text_in(self, texts: &Texts) -> &str {
        texts
            .get(self.0)
            .or_else(|| Language::English.texts().get(self.0))
            .unwrap_or(self.0)
    }

    /// As [`Self::text_in`], for a text with values.
    fn text_with_in<'a>(
        self,
        texts: &Texts,
        values: impl IntoIterator<Item = (&'static str, Value<'a>)>,
    ) -> String {
        let values = values.into_iter().collect();
        texts
            .get_with(self.0, &values)
            .or_else(|| Language::English.texts().get_with(self.0, &values))
            .unwrap_or_else(|| self.0.to_owned())
    }
}

/// The [`Key`] of a text: `key!("exec-dialog-run")`. Can be used in a `const`.
#[macro_export]
macro_rules! key {
    ($key:literal) => {
        $crate::Key::new($key)
    };
}

/// The text of a key, in the language of the program: `tr!("exec-dialog-title")` is a `&'static str`, and
/// `tr!("grep-hits", count = n)`, which puts `n` where the text has `{ $count }`, is a `String`.
/// `tr!("grep-hits", count = n; language)` is that text in the [`Language`] `language`.
#[macro_export]
macro_rules! tr {
    ($key:literal) => {
        $crate::key!($key).text()
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::tr!($key, $($name = $value),+; $crate::language())
    };
    ($key:literal, $($name:ident = $value:expr),+; $language:expr) => {
        $crate::key!($key)
            .text_with_for($language, [$((stringify!($name), $crate::Value::from($value))),+])
    };
}
