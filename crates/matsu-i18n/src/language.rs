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
    SimplifiedChinese,
    French,
    Spanish,
    Korean,
    Portuguese,
    German,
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
    /// Every language, in the order of the enum.
    pub const ALL: [Self; 8] = [
        Self::Japanese,
        Self::English,
        Self::SimplifiedChinese,
        Self::French,
        Self::Spanish,
        Self::Korean,
        Self::Portuguese,
        Self::German,
    ];

    /// The languages that have every text, which are the ones that the user can choose: Japanese, which the others are
    /// translated from, English, which stands in for a text that another language does not have, and each language
    /// whose translation is finished. The checks of this crate make sure that nothing is missing in them.
    ///
    /// A language goes under the line with its tag. The lines keep the places apart, so that two branches that each
    /// finish a language do not conflict.
    pub const COMPLETE: &[Self] = &[
        Self::Japanese,
        Self::English,
        Self::SimplifiedChinese,
        // fr
        Self::French,
        // es-ES
        Self::Spanish,
        // ko
        Self::Korean,
        // pt-BR
        Self::Portuguese,
        // de
        Self::German,
    ];

    /// The language at `index` of [`Self::ALL`]; the default one when there is none.
    pub(crate) fn at(index: u8) -> Self {
        Self::ALL
            .get(usize::from(index))
            .copied()
            .unwrap_or_default()
    }

    /// The language tag (BCP 47): `ja`, `en`, `zh-Hans`. It is what the settings file has.
    pub fn tag(self) -> &'static str {
        self.locale().tag
    }

    /// The name of the language in its own words, which is the same in every language of the program.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Japanese => "日本語",
            Self::English => "English",
            Self::SimplifiedChinese => "简体中文",
            Self::French => "Français",
            Self::Spanish => "Español",
            Self::Korean => "한국어",
            Self::Portuguese => "Português (Brasil)",
            Self::German => "Deutsch",
        }
    }

    pub(crate) fn locale(self) -> Locale {
        match self {
            Self::Japanese => locale!("ja"),
            Self::English => locale!("en"),
            Self::SimplifiedChinese => locale!("zh-Hans"),
            Self::French => locale!("fr"),
            Self::Spanish => locale!("es-ES"),
            Self::Korean => locale!("ko"),
            Self::Portuguese => locale!("pt-BR"),
            Self::German => locale!("de"),
        }
    }

    /// The language of a language tag (`ja`, `en`, `pt-BR`), in upper or lower case. The whole tag counts.
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language| language.tag().eq_ignore_ascii_case(tag))
    }

    /// The language of a locale (`ja-JP`, `en_US.UTF-8`), whatever its region is: a Mexican reads the Spanish of Spain
    /// more easily than English. Chinese has two scripts: the one that the locale names counts, and without one the
    /// script that is usual in the region.
    pub fn from_locale(locale: &str) -> Option<Self> {
        // what stands behind is the encoding and the variant of a POSIX locale
        let name = locale.split(['.', '@']).next()?;
        // and what stands behind a single letter (`-x-`, `-u-`) is an extension, which names no script and no region
        let mut parts = name.split(['-', '_']).take_while(|part| part.len() > 1);
        match parts.next()?.to_ascii_lowercase().as_str() {
            "ja" => Some(Self::Japanese),
            "en" => Some(Self::English),
            "zh" => Self::of_chinese(&parts.collect::<Vec<_>>()),
            "fr" => Some(Self::French),
            "es" => Some(Self::Spanish),
            "ko" => Some(Self::Korean),
            "pt" => Some(Self::Portuguese),
            "de" => Some(Self::German),
            _ => None,
        }
    }

    /// The language of a Chinese locale, from its parts after `zh`. MATSU Editor has no Traditional Chinese.
    fn of_chinese(parts: &[&str]) -> Option<Self> {
        let has = |name: &str| parts.iter().any(|part| part.eq_ignore_ascii_case(name));
        let traditional = !has("Hans") && ["Hant", "TW", "HK", "MO"].into_iter().any(has);
        (!traditional).then_some(Self::SimplifiedChinese)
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
