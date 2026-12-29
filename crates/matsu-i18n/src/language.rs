//! The languages and their files.

use std::sync::OnceLock;

use crate::texts::Texts;

/// A language that MATSU Editor has texts in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// The language of the texts that the others are translated from.
    #[default]
    Japanese,
    /// Shown also for a text that the chosen language does not have yet.
    English,
}

/// What is built into the program for a language.
pub(crate) struct Locale {
    /// The language as a language tag (BCP 47), which is the name of its folder too.
    pub tag: &'static str,
    /// The files: the scope, which is the name of the file, and the content.
    pub files: &'static [(&'static str, &'static str)],
}

/// The [`Locale`] of a tag. The list of the scopes is here, once for every language, with a line for each.
macro_rules! locale {
    ($tag:literal) => {
        locale!($tag:
            "bars",
            "commands",
            "common",
            "defaults",
            "exec",
            "files",
            "keys",
            "macros",
            "menus",
            "search",
            "settings",
            "settings-edit",
            "settings-tools",
            "settings-view",
            "system",
            "tools",
            "types",
            "types-color",
            "views",
            "windows",
        )
    };
    ($tag:literal: $($scope:literal,)+) => {
        Locale {
            tag: $tag,
            files: &[$((
                $scope,
                include_str!(concat!("../locales/", $tag, "/", $scope, ".ftl")),
            )),+],
        }
    };
}

impl Language {
    /// Every language.
    pub const ALL: [Self; 2] = [Self::Japanese, Self::English];

    pub(crate) fn locale(self) -> Locale {
        match self {
            Self::Japanese => locale!("ja"),
            Self::English => locale!("en"),
        }
    }

    /// The language of a language tag (`ja`, `en`), in upper or lower case.
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language| language.locale().tag.eq_ignore_ascii_case(tag))
    }

    /// The texts of the language. They are read when they are first asked for and stay until the program ends, so
    /// that a text is a `&'static str`.
    pub fn texts(self) -> &'static Texts {
        static TEXTS: PerLanguage<Texts> = PerLanguage::new();
        TEXTS.get_or_init(self, || Texts::new(&self.locale()))
    }
}

/// For a `static` that has texts in it: one value for each language, made when it is first asked for. The value of a
/// language never gets out of date, also when the language of the program changes.
pub struct PerLanguage<T>([OnceLock<T>; Language::ALL.len()]);

impl<T> PerLanguage<T> {
    #[expect(
        clippy::new_without_default,
        reason = "it is for a `static`, which needs a `const fn`"
    )]
    pub const fn new() -> Self {
        Self([const { OnceLock::new() }; Language::ALL.len()])
    }

    /// The value of `language`, which `make` makes at the first call for it.
    pub fn get_or_init(&self, language: Language, make: impl FnOnce() -> T) -> &T {
        self.0[language as usize].get_or_init(make)
    }
}
