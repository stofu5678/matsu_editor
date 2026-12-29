//! The language of the display in the settings files (ADR-0036, the user's decision 1).
//!
//! `[MATSU]` `Language` of `matsu.ini` has the tag of the language (`ja`, `en`, `zh-Hans`). Without it, the language that Sakura
//! wrote counts, `[Common]` `szLanguageDll` (`sakura_lang_en_US.dll`, the name of the file with its texts;
//! `sakura_core/env/CShareData_IO.cpp`). That key is only read. A language that MATSU Editor does not have is as if the
//! key were not there, and stays in the file.

use matsu_i18n::Language;

use crate::profile::{Profile, ProfileError};

/// The section of the items that Sakura does not have.
const SECTION: &str = "MATSU";
const KEY: &str = "Language";

/// The section and the key of Sakura.
const SAKURA_SECTION: &str = "Common";
const SAKURA_KEY: &str = "szLanguageDll";

/// What the names of Sakura's language files start with (`sakura_core/CSelectLang.cpp`).
const SAKURA_PREFIX: &str = "sakura_lang_";

/// The language that `matsu.ini` asks for.
pub fn from_profile(profile: &Profile) -> Option<Language> {
    all_from_profile(profile).next()
}

/// The languages that the two keys of `matsu.ini` name, the own key first. For a caller that cannot take every language.
pub fn all_from_profile(profile: &Profile) -> impl Iterator<Item = Language> {
    let own = profile.get(SECTION, KEY).and_then(Language::from_tag);
    let sakura = profile
        .get(SAKURA_SECTION, SAKURA_KEY)
        .and_then(from_sakura_file);
    own.into_iter().chain(sakura)
}

/// Whether `matsu.ini` has one of the keys, also with a language that MATSU Editor does not have.
pub fn is_in(profile: &Profile) -> bool {
    [(SECTION, KEY), (SAKURA_SECTION, SAKURA_KEY)]
        .into_iter()
        .any(|(section, key)| profile.get(section, key).is_some())
}

/// The language that `szDllLanguage` of the list of the profiles asks for: a tag, or the name of Sakura's file.
pub fn from_profile_list(value: &str) -> Option<Language> {
    Language::from_tag(value).or_else(|| from_sakura_file(value))
}

/// The language of one of Sakura's language files, by its name.
fn from_sakura_file(name: &str) -> Option<Language> {
    let (prefix, rest) = name.split_at_checked(SAKURA_PREFIX.len())?;
    if !prefix.eq_ignore_ascii_case(SAKURA_PREFIX) {
        return None;
    }
    let locale = rest.split('.').next()?;
    Language::from_locale(locale)
}

/// Writes the language into `matsu.ini`.
pub fn store(profile: &mut Profile, language: Language) -> Result<(), ProfileError> {
    profile.set(SECTION, KEY, language.tag())
}

#[cfg(test)]
mod tests {
    use matsu_i18n::Language::{English, Japanese, SimplifiedChinese};

    use super::*;

    fn read(text: &str) -> Option<Language> {
        from_profile(&Profile::from_bytes(format!("\u{feff}{text}").as_bytes()))
    }

    #[test]
    fn the_own_key_comes_before_the_one_of_sakura() {
        let sakura = "[Common]\nszLanguageDll=sakura_lang_en_US.dll\n";
        for (text, language) in [
            ("", None),
            ("[MATSU]\nLanguage=en\n", Some(English)),
            ("[MATSU]\nLanguage=JA\n", Some(Japanese)),
            ("[MATSU]\nLanguage=\n", None),
            ("[MATSU]\nLanguage=xx\n", None),
            (sakura, Some(English)),
            (
                "[Common]\nszLanguageDll=SAKURA_LANG_EN_US.DLL\n",
                Some(English),
            ),
            ("[Common]\nszLanguageDll=\n", None),
            ("[Common]\nszLanguageDll=en_US\n", None),
            ("[Common]\nszLanguageDll=日本語の名前.dll\n", None),
            (
                "[Common]\nszLanguageDll=sakura_lang_zh_CN.dll\n",
                Some(SimplifiedChinese),
            ),
            ("[MATSU]\nLanguage=zh-Hans\n", Some(SimplifiedChinese)),
            // no language of MATSU Editor
            ("[Common]\nszLanguageDll=sakura_lang_zh_TW.dll\n", None),
        ] {
            assert_eq!(read(text), language, "{text}");
        }
        assert_eq!(
            read(&format!("[MATSU]\nLanguage=ja\n{sakura}")),
            Some(Japanese)
        );
        assert_eq!(
            read(&format!("[MATSU]\nLanguage=xx\n{sakura}")),
            Some(English)
        );
    }

    #[test]
    fn the_list_of_the_profiles_has_a_tag_or_the_name_of_sakuras_file() {
        assert_eq!(from_profile_list("en"), Some(English));
        assert_eq!(from_profile_list("sakura_lang_en_US.dll"), Some(English));
        assert_eq!(
            from_profile_list("sakura_lang_zh_CN.dll"),
            Some(SimplifiedChinese)
        );
        assert_eq!(from_profile_list(""), None);
        assert_eq!(from_profile_list("other.dll"), None);
    }

    #[test]
    fn what_is_written_is_read_again() {
        for language in Language::ALL {
            let mut profile = Profile::new();
            store(&mut profile, language).unwrap();
            assert_eq!(from_profile(&profile), Some(language));
        }
    }
}
