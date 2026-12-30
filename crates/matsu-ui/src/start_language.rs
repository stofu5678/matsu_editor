//! Which language the program starts in (ADR-0036, the user's decisions 1 and 2).
//!
//! The first of these that names a language that the user can choose ([`Language::COMPLETE`]; the environment may name
//! any language that there is, because it is also for looking at a translation that is not finished):
//!
//! 1. the environment variable `MATSU_LANGUAGE`, for tests and for looking at a translation;
//! 2. `[MATSU]` `Language` of `matsu.ini`;
//! 3. `[Common]` `szLanguageDll` of `matsu.ini`, for a file that comes from Sakura;
//! 4. Japanese, when there is a `matsu.ini`: it was written before there was a choice. A settings file that could not be
//!    copied to its place at this start (`OldSettings::left_behind`) counts too;
//! 5. the language of the OS, or English when the user could not choose that one.
//!
//! The fifth is the first start. What it finds is written into `matsu.ini` at once: the next start finds a file, and
//! would be in Japanese without the key.
//!
//! The process that shows the profile manager before a profile is chosen ([`settle_for_picker`]) does the same with the
//! list of the profiles and the default profile, and writes nothing.
//!
//! What the start does before the language is known makes no text for the display: it keeps a value, and the text is
//! made after [`settle`] (`crate::launch`).

use std::ffi::OsStr;

use matsu_config::Profile;
use matsu_config::ini_store::IniStore;
use matsu_config::location::FILE_NAME;
use matsu_config::settings::display_language;
use matsu_i18n::Language;

use crate::command_line;
use crate::profile_manager::Store;
use crate::settings::FileContent;

const LANGUAGE_ENV: &str = "MATSU_LANGUAGE";

/// The language that `MATSU_LANGUAGE` asks for.
pub(crate) fn of_environment() -> Option<Language> {
    of_variable(std::env::var_os(LANGUAGE_ENV).as_deref())
}

/// The language that the value of [`LANGUAGE_ENV`] names: none when it is not set or is empty, and (told on the
/// standard error) when MATSU Editor does not have it.
fn of_variable(value: Option<&OsStr>) -> Option<Language> {
    let value = value.filter(|value| !value.is_empty())?;
    let language = value.to_str().and_then(Language::from_tag);
    if language.is_none() {
        let value = value.display();
        eprintln!(
            "matsu: {LANGUAGE_ENV}={value}: MATSU Editor does not have this language; ignored"
        );
    }
    language
}

/// The language of the program, and where it comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    /// The environment or the settings file decides.
    Known(Language),
    /// The first start: the language of the OS decides, and the settings file does not have it yet.
    First(Language),
}

impl Start {
    fn language(self) -> Language {
        match self {
            Self::Known(language) | Self::First(language) => language,
        }
    }
}

/// Leaves out a language whose translation is not finished. In a settings file it stays as it is, so that it counts as
/// soon as the translation is finished.
fn finished(language: Language) -> Option<Language> {
    Language::COMPLETE.contains(&language).then_some(language)
}

/// The rule of the module. `left_behind`: the user has a settings file that did not come to its place. `os` gives the
/// locale of the OS, and is asked at the first start only.
fn choose(
    environment: Option<Language>,
    file: &FileContent,
    left_behind: bool,
    os: impl FnOnce() -> Option<String>,
) -> Start {
    if let Some(language) = environment {
        return Start::Known(language);
    }
    match file {
        FileContent::Read { profile, .. } => {
            let language = display_language::all_from_profile(profile).find_map(finished);
            Start::Known(language.unwrap_or(Language::Japanese))
        }
        FileContent::Unreadable { .. } => Start::Known(Language::Japanese),
        // Not a first start. Nothing may be written either: a `matsu.ini` would stop the next try to copy the file.
        FileContent::Missing if left_behind => Start::Known(Language::Japanese),
        FileContent::Missing => {
            let language = os()
                .and_then(|locale| Language::from_locale(&locale))
                .and_then(finished);
            Start::First(language.unwrap_or(Language::English))
        }
    }
}

/// Sets the language of the program from what the start has read. At the first start it goes into the settings file.
pub(crate) fn settle(
    environment: Option<Language>,
    file: &FileContent,
    left_behind: bool,
    store: Option<&IniStore>,
) {
    let start = choose(
        environment,
        file,
        left_behind,
        matsu_platform::locale::preferred,
    );
    matsu_i18n::set_language(start.language());
    if let (Start::First(language), Some(store)) = (start, store) {
        keep_first(store, language);
    }
}

/// Writes the language of the first start. A failure is told on the standard error and changes nothing else: the next
/// start finds no file again and asks the OS again.
fn keep_first(store: &IniStore, language: Language) {
    let written = store.update(|profile| {
        // Another start may have been faster. A language that MATSU Editor does not have stays in the file too.
        if display_language::is_in(profile) {
            return Ok(false);
        }
        display_language::store(profile, language).map_err(std::io::Error::other)?;
        Ok(true)
    });
    if let Err(error) = written {
        let path = store.path().display();
        eprintln!("matsu: {path}: the language could not be written: {error}");
    }
}

/// Sets the language of the process that shows the profile manager alone. No profile is chosen yet: after the
/// environment, the list of the profiles decides (`szDllLanguage`, which Sakura uses for this window too), and then the
/// settings file of the default profile, or of the one without a name.
pub(crate) fn settle_for_picker(environment: Option<Language>, store: &Store) {
    let start = choose_for_picker(environment, store, matsu_platform::locale::preferred);
    matsu_i18n::set_language(start.language());
}

fn choose_for_picker(
    environment: Option<Language>,
    store: &Store,
    os: impl FnOnce() -> Option<String>,
) -> Start {
    let list = store.read().unwrap_or_default();
    let language = environment
        .or_else(|| display_language::from_profile_list(&list.dll_language).and_then(finished));
    // -1, no default profile, is the one without a name too.
    let row = usize::try_from(list.default_index).unwrap_or(0);
    // The name comes from a file: the check of the launch, so that it cannot leave the folder of the profiles.
    let name = command_line::valid_profile_name(list.profile_of(row)).unwrap_or_default();
    let file = store
        .dir(name)
        .map(|dir| dir.join(FILE_NAME))
        .filter(|path| path.is_file())
        .map_or(FileContent::Missing, |path| match Profile::load(&path) {
            Ok(profile) => FileContent::Read { path, profile },
            Err(error) => FileContent::Unreadable { path, error },
        });
    choose(language, &file, false, os)
}

#[cfg(test)]
mod tests {
    use matsu_i18n::Language::{
        English, French, German, Japanese, Korean, Portuguese, SimplifiedChinese, Spanish,
    };

    use super::*;
    use crate::settings::{UserSettings, test_store};

    fn read(text: &str) -> FileContent {
        FileContent::Read {
            path: "matsu.ini".into(),
            profile: Profile::from_bytes(text.as_bytes()),
        }
    }

    fn unreadable() -> FileContent {
        FileContent::Unreadable {
            path: "matsu.ini".into(),
            error: std::io::Error::other("no"),
        }
    }

    #[test]
    fn the_first_that_names_a_language_decides() {
        const OWN: &str = "[MATSU]\nLanguage=en\n";
        const OWN_UNKNOWN: &str = "[MATSU]\nLanguage=xx\n";
        const SAKURA: &str = "[Common]\nszLanguageDll=sakura_lang_en_US.dll\n";
        const CHINESE: &str = "[Common]\nszLanguageDll=sakura_lang_zh_CN.dll\n";
        const OWN_CHINESE: &str = "[MATSU]\nLanguage=zh-Hans\n";
        const OLD: &str = "[Common]\nbDispTabWnd=1\n";
        let both = format!("{OWN_UNKNOWN}{SAKURA}");
        let chinese_first = format!("{OWN_CHINESE}{SAKURA}");
        let own_first = format!("[MATSU]\nLanguage=ja\n{SAKURA}");
        let known = Start::Known;
        let first = Start::First;
        let missing = || FileContent::Missing;
        for (environment, file, os, expected) in [
            // the environment comes before everything, and is not the language of a first start
            (Some(Japanese), read(OWN), "en-US", known(Japanese)),
            (Some(English), missing(), "ja-JP", known(English)),
            (None, read(OWN), "ja-JP", known(English)),
            (None, read(&own_first), "en-US", known(Japanese)),
            (None, read(SAKURA), "ja-JP", known(English)),
            (None, read(&both), "ja-JP", known(English)),
            // a file that names no language that there is
            (None, read(OWN_UNKNOWN), "en-US", known(Japanese)),
            (None, read(CHINESE), "en-US", known(SimplifiedChinese)),
            (None, read(OWN_CHINESE), "ja-JP", known(SimplifiedChinese)),
            (
                None,
                read(&chinese_first),
                "ja-JP",
                known(SimplifiedChinese),
            ),
            (
                Some(SimplifiedChinese),
                read(OWN),
                "ja-JP",
                known(SimplifiedChinese),
            ),
            (None, missing(), "zh-CN", first(SimplifiedChinese)),
            (None, missing(), "fr-CA", first(French)),
            (None, missing(), "es-MX", first(Spanish)),
            (None, missing(), "ko-KR", first(Korean)),
            (None, missing(), "pt-BR", first(Portuguese)),
            (None, missing(), "de-AT", first(German)),
            // Traditional Chinese is another language, which MATSU Editor does not have
            (None, missing(), "zh-TW", first(English)),
            (None, read(OLD), "en-US", known(Japanese)),
            (None, read(""), "en-US", known(Japanese)),
            (None, unreadable(), "en-US", known(Japanese)),
            (None, missing(), "ja-JP", first(Japanese)),
            (None, missing(), "ja", first(Japanese)),
            (None, missing(), "en-GB", first(English)),
            (None, missing(), "it-IT", first(English)),
            (None, missing(), "", first(English)),
        ] {
            let start = choose(environment, &file, false, || Some(os.to_owned()));
            assert_eq!(start, expected, "{environment:?} {file:?} {os}");
        }
        assert_eq!(choose(None, &missing(), false, || None), first(English));
    }

    #[test]
    fn the_os_is_asked_at_the_first_start_only() {
        let asked = || panic!("the OS was asked");
        let missing = FileContent::Missing;
        choose(None, &read(""), false, asked);
        choose(None, &unreadable(), false, asked);
        choose(Some(English), &missing, false, asked);
        // the settings of the user are somewhere else: nothing is written, so that they can still come
        let start = choose(None, &missing, true, asked);
        assert_eq!(start, Start::Known(Japanese));
    }

    #[test]
    fn the_variable_names_a_language_that_there_is() {
        let language = |value: &str| of_variable(Some(OsStr::new(value)));
        assert_eq!(language("en"), Some(English));
        assert_eq!(language("ja"), Some(Japanese));
        assert_eq!(language("zh-Hans"), Some(SimplifiedChinese));
        assert_eq!(language("xx"), None);
        assert_eq!(language(""), None);
        assert_eq!(of_variable(None), None);
    }

    /// Without the key, the second start would find a file and be in Japanese.
    #[test]
    fn the_second_start_has_the_language_of_the_first() {
        for &language in Language::COMPLETE {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("matsu.ini");
            let store = test_store(&path);
            keep_first(&store, language);
            let content = FileContent::Read {
                profile: store.read().unwrap(),
                path: path.clone(),
            };
            let second = choose(None, &content, false, || panic!("the OS was asked"));
            assert_eq!(second, Start::Known(language));
            // the file has nothing else, and is like no file for the settings
            assert_eq!(store.read().unwrap().entries("MATSU").count(), 1);
            let (user, none) = (UserSettings::load_from(&[path]), UserSettings::none());
            for name in [None, Some("a.txt"), Some("a.c"), Some("a.xyz")] {
                assert_eq!(user.view_settings(name), none.view_settings(name));
                assert_eq!(
                    user.new_document_defaults(name),
                    none.new_document_defaults(name)
                );
            }
            assert_eq!(user.main_menu(), none.main_menu());
            assert_eq!(user.custom_menus(), none.custom_menus());
        }
    }

    #[test]
    fn a_start_that_was_faster_keeps_its_language() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("matsu.ini"));
        keep_first(&store, English);
        keep_first(&store, Japanese);
        let profile = store.read().unwrap();
        assert_eq!(display_language::from_profile(&profile), Some(English));
    }

    #[test]
    fn a_key_that_is_there_already_is_not_overruled() {
        for text in [
            "[MATSU]\nLanguage=xx\n",
            "[MATSU]\nLanguage=zh-Hans\n",
            "[Common]\nszLanguageDll=sakura_lang_zh_CN.dll\n",
            "[Common]\nszLanguageDll=sakura_lang_en_US.dll\n",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("matsu.ini");
            std::fs::write(&path, text).unwrap();
            keep_first(&test_store(&path), Japanese);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        }
    }

    #[test]
    fn a_name_that_leaves_the_folder_of_the_profiles_is_not_read() {
        let dir = tempfile::tempdir().unwrap();
        let (base, other) = (dir.path().join("base"), dir.path().join("other"));
        for (folder, language) in [(&base, "ja"), (&other, "en")] {
            std::fs::create_dir_all(folder).unwrap();
            let text = format!("[MATSU]\nLanguage={language}\n");
            std::fs::write(folder.join("matsu.ini"), text).unwrap();
        }
        let store = Store::in_folder(&base);
        let absolute = other.display().to_string();
        for name in ["../other", "..\\other", absolute.as_str()] {
            let list = format!("[Profile]\nnCount=1\nP[1]={name}\nnDefaultIndex=1\n");
            std::fs::write(base.join("matsu_prof.ini"), list).unwrap();
            // the file of the profile without a name
            let start = choose_for_picker(None, &store, || Some("en-US".to_owned()));
            assert_eq!(start, Start::Known(Japanese), "{name}");
        }
    }

    #[test]
    fn the_window_of_the_profiles_asks_the_list_and_then_the_default_profile() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::in_folder(dir.path());
        let start =
            |environment, os: &str| choose_for_picker(environment, &store, || Some(os.to_owned()));
        let write = |name: &str, text: &str| {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        // nothing is there: the OS, and nothing is written
        assert_eq!(start(None, "ja-JP"), Start::First(Japanese));
        assert_eq!(start(None, "en-US"), Start::First(English));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        // the profile without a name
        write("matsu.ini", "[MATSU]\nLanguage=en\n");
        assert_eq!(start(None, "ja-JP"), Start::Known(English));
        // the default profile
        write("work/matsu.ini", "[MATSU]\nLanguage=ja\n");
        let list = "[Profile]\nnCount=1\nP[1]=work\nnDefaultIndex=";
        write("matsu_prof.ini", &format!("{list}1\n"));
        assert_eq!(start(None, "en-US"), Start::Known(Japanese));
        write("matsu_prof.ini", &format!("{list}-1\n"));
        assert_eq!(start(None, "ja-JP"), Start::Known(English));
        // the list itself, in the words of Sakura or of MATSU
        for (value, language) in [
            ("sakura_lang_en_US.dll", English),
            ("ja", Japanese),
            ("sakura_lang_zh_CN.dll", SimplifiedChinese),
            // no language that there is: the default profile decides
            ("xx", Japanese),
        ] {
            write(
                "matsu_prof.ini",
                &format!("{list}1\nszDllLanguage={value}\n"),
            );
            assert_eq!(start(None, "fr-FR"), Start::Known(language));
        }
        assert_eq!(start(Some(English), "ja-JP"), Start::Known(English));
    }
}
