//! The defaults that are another text in each language and go into `matsu.ini`: titles, formats, names of types and
//! so on (ADR-0036, the user's decision 7). Their texts are in the scope `defaults` of `matsu-i18n`; this module knows
//! which key of which section has which of them.
//!
//! A value that is not in the file is the default of the language of the program. One that is in the file stays as it
//! is, so when the language changes, [`convert_defaults`] puts the defaults of the new language in the place of the
//! ones of the old language (Sakura: `CShareData::ConvertLangValues`, `sakura_core/env/CShareData.cpp`).
//!
//! # Differences from Sakura
//!
//! * Only a value that is *equal* to the default of the old language is replaced (the user's decision). Sakura replaces
//!   the words inside a value too (`mem.Replace`): there, a title that the user has changed gets the words of the new
//!   language, and here it stays as it is.
//! * A row of the folders (`[Nickname]`) is replaced only when both its folder and its text are the ones of a default
//!   row. Sakura looks at the text only.
//! * Sakura does not convert the description of a dictionary that was not found, the file name of the backup, the names
//!   in the main menu and the types that only MATSU has. Neither converts the names `設定N` of the types.
//!
//! # What cannot be told apart
//!
//! A value that the user has written and that is the default of the old language is a default: a type that was named
//! `Text` while the program was in Japanese is `テキスト` after a change to English and back.
//!
//! The same is true of a node of the main menu that the user has called like one of the program (`生成 AI`): what is
//! in the node does not tell, because the user can change the node of the program too. The name is only shown, and
//! it comes back with the language. The description of a dictionary that was not found is always a text of the
//! program, also when the path was corrected later.
//!
//! # What reads such a text
//!
//! A file can have the defaults of another language than the one of the program: an exported type, a file that was
//! copied, a run with `MATSU_LANGUAGE`. So the code that knows a type by its name asks `is_same_type_name`.

use matsu_i18n::{Key, Language, key, tr};

use super::main_menu::{self, MAX_MAINMENU};
use super::print::{self, MAX_PRINT_SETTINGS};
use super::type_rules::{KeyHelpDict, MAX_KEYHELP_FILES};
use super::types::{TypeSettings, key_help_key, types_count};
use crate::profile::{Profile, ProfileError};

/// `[Common]`, where the [`TextDefault`]s are.
const COMMON: &str = "Common";

/// A text of `[Common]` whose default is another one in each language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextDefault {
    /// The title of the active window.
    ActiveTitle,
    /// The title of the other windows.
    InactiveTitle,
    /// The title of a tab.
    TabTitle,
    /// The format of the date, which `F_INS_DATE` inserts.
    DateFormat,
    /// The format of the time.
    TimeFormat,
}

impl TextDefault {
    pub const ALL: [Self; 5] = [
        Self::ActiveTitle,
        Self::InactiveTitle,
        Self::TabTitle,
        Self::DateFormat,
        Self::TimeFormat,
    ];

    /// The key in `[Common]`.
    pub const fn ini_key(self) -> &'static str {
        match self {
            Self::ActiveTitle => "szWinCaptionActive",
            Self::InactiveTitle => "szWinCaptionInactive",
            Self::TabTitle => "szTabWndCaption",
            Self::DateFormat => "szDateFormat",
            Self::TimeFormat => "szTimeFormat",
        }
    }

    /// The default in the language of the program.
    pub fn text(self) -> String {
        self.text_for(matsu_i18n::language())
    }

    /// The default in `language` (`CShareData::InitShareData`).
    pub fn text_for(self, language: Language) -> String {
        let word = |key: Key| key.text_for(language);
        let output = word(key!("defaults-title-output"));
        let modified = word(key!("defaults-title-modified"));
        let view_mode = word(key!("defaults-title-view-mode"));
        let read_only = word(key!("defaults-title-read-only"));
        let recording = word(key!("defaults-title-recording"));
        // The marks that every title has. In the title of a window, blanks stand between them.
        let modified = format!("${{U?{modified}$}}");
        let write_state = format!("${{R?{view_mode}$:{read_only}$}}");
        let window_marks =
            format!("{modified} - $A $V {write_state}${{M?  {recording}$}} $<profile>");
        match self {
            Self::ActiveTitle => {
                format!("${{w?$h$:{output}$:${{I?$f$n$:$N$n$}}$}}{window_marks}")
            }
            Self::InactiveTitle => format!("${{w?$h$:{output}$:$f$n$}}{window_marks}"),
            Self::TabTitle => {
                let grep = grep_mark(language);
                let output = word(key!("defaults-title-tab-output"));
                format!(
                    "${{w?{grep}$h$:{output}$:$f$n$}}{modified}{write_state}${{M?{recording}$}}"
                )
            }
            Self::DateFormat => word(key!("defaults-date-format")).to_owned(),
            Self::TimeFormat => word(key!("defaults-time-format")).to_owned(),
        }
    }
}

/// What the title of the tab of a Grep window starts with: `【Grep】`.
pub fn grep_mark(language: Language) -> &'static str {
    key!("defaults-title-tab-grep").text_for(language)
}

/// The section of 「ファイル名表示」.
pub const FILE_NAME_SECTION: &str = "Nickname";
/// The key of the number of its rows.
pub const FILE_NAME_COUNT: &str = "ArrNum";
/// `MAX_TRANSFORM_FILENAME` (`sakura_core/config/maxdata.h`): the most rows.
pub const FILE_NAME_MAX_ROWS: usize = 16;
/// The digits of the number in `From00` and `To00`.
pub const FILE_NAME_DIGITS: usize = 2;

/// The rows of 「ファイル名表示」 (`[Nickname]`): the folder and what is shown for it (`CShareData::InitShareData`).
const FILE_NAME_ROWS: [(&str, Key); 7] = [
    ("%DeskTop%\\", key!("defaults-folder-desktop")),
    ("%Personal%\\", key!("defaults-folder-documents")),
    ("%Cache%\\Content.IE5\\", key!("defaults-folder-cache")),
    ("%TEMP%\\", key!("defaults-folder-temp")),
    ("%Common DeskTop%\\", key!("defaults-folder-shared-desktop")),
    (
        "%Common Documents%\\",
        key!("defaults-folder-shared-documents"),
    ),
    ("%AppData%\\", key!("defaults-folder-app-data")),
];

/// The default rows of 「ファイル名表示」 in the language of the program: `From` and `To`.
pub fn file_name_rows() -> impl Iterator<Item = (&'static str, &'static str)> {
    FILE_NAME_ROWS.iter().map(|(from, to)| (*from, to.text()))
}

pub(super) const TYPE_BASIC: Key = key!("defaults-type-basic");
pub(super) const TYPE_TEXT: Key = key!("defaults-type-text");
pub(super) const TYPE_ASSEMBLER: Key = key!("defaults-type-assembler");
pub(super) const TYPE_BATCH: Key = key!("defaults-type-batch");
pub(super) const TYPE_RICH_TEXT: Key = key!("defaults-type-rich-text");
pub(super) const TYPE_INI: Key = key!("defaults-type-ini");
pub(super) const TYPE_SHELL: Key = key!("defaults-type-shell");

/// The names of the types that are another one in each language. The others (`C/C++`) are the same in all.
const TYPE_NAMES: [Key; 7] = [
    TYPE_BASIC,
    TYPE_TEXT,
    TYPE_ASSEMBLER,
    TYPE_BATCH,
    TYPE_RICH_TEXT,
    TYPE_INI,
    TYPE_SHELL,
];

/// `STR_TRAY_TYPE_NAME` (`設定%d`): the name of a type that has a number only.
pub(super) fn numbered_type_name(number: i32, language: Language) -> String {
    tr!("defaults-type-numbered", number = number; language)
}

/// `印刷設定 N`, for the print setting `index` (from 0).
pub(super) fn print_setting_name(index: usize, language: Language) -> String {
    tr!("defaults-print-setting", number = index.saturating_add(1); language)
}

/// The names in the main menu: the submenus that MATSU adds, and what a new node is called.
pub(super) const MENU_ONELINER: Key = key!("defaults-menu-oneliner");
pub(super) const MENU_AI: Key = key!("defaults-menu-ai");
pub(super) const MENU_AI_PLAIN: Key = key!("defaults-menu-ai-plain");
/// `STR_PROPCOMMAINMENU_EDIT`: the name of a new node (「編集してください」).
pub const MENU_NEW_NODE: Key = key!("defaults-menu-new-node");

const MENU_NAMES: [Key; 4] = [MENU_ONELINER, MENU_AI, MENU_AI_PLAIN, MENU_NEW_NODE];

/// `STR_PROPCOMBK_DUSTBOX`: what stands for the recycle bin in the file name of the backup.
pub const BACKUP_RECYCLE_BIN: Key = key!("defaults-backup-recycle-bin");

/// `STR_IMPEXP_DIC_NOTFOUND`: the description of a dictionary of the keyword help that was not found.
pub const DICTIONARY_NOT_FOUND: Key = key!("defaults-dictionary-not-found");

/// The text in `to` of the one of `keys` that is `text` in `from`.
fn convert_one_of(keys: &[Key], text: &str, from: Language, to: Language) -> Option<&'static str> {
    let key = keys.iter().find(|key| key.text_for(from) == text)?;
    Some(key.text_for(to))
}

/// Whether `a` and `b` are the same name of a type: the same text, or the same default in two languages (`基本` and
/// `Default`). The names `設定N` are not among them.
pub(super) fn is_same_type_name(a: &str, b: &str) -> bool {
    let is = |key: Key, name: &str| {
        Language::ALL
            .into_iter()
            .any(|language| key.text_for(language) == name)
    };
    a == b || TYPE_NAMES.into_iter().any(|key| is(key, a) && is(key, b))
}

/// The value of `key` (`ToNN`) of `[Nickname]` in `to`, if it and the folder in `FromNN` are one of the default rows in
/// `from`. A folder of the user can have the text of a default row.
fn convert_file_name(
    profile: &Profile,
    key: &str,
    value: &str,
    from: Language,
    to: Language,
) -> Option<String> {
    let row_key = |column: &str, row: usize| format!("{column}{row:0FILE_NAME_DIGITS$}");
    let count = rows(
        profile,
        FILE_NAME_SECTION,
        FILE_NAME_COUNT,
        FILE_NAME_ROWS.len(),
        FILE_NAME_MAX_ROWS,
    );
    let row = index_of_key(key, count, |row| row_key("To", row))?;
    let folder = profile.get(FILE_NAME_SECTION, &row_key("From", row))?;
    let (_, text) = FILE_NAME_ROWS
        .iter()
        .find(|(default, text)| *default == folder && text.text_for(from) == value)?;
    Some(text.text_for(to).to_owned())
}

/// Puts the defaults of the language `to` in the place of the ones of `from`, in what was read from `matsu.ini`. Every
/// other value stays, and so does a key that is not in the file: what is not there is the default of the language of the
/// program. What is changed is only what a reader reads (the spelling of the key, the number of rows) and what the
/// program can have written. Returns whether something changed.
pub fn convert_defaults(
    profile: &mut Profile,
    from: Language,
    to: Language,
) -> Result<bool, ProfileError> {
    let mut changes: Vec<(String, String, String)> = Vec::new();
    let menu_rows = rows(profile, main_menu::SECTION, "nMainMenuNum", 0, MAX_MAINMENU);
    for section in profile.section_names() {
        for (key, value) in profile.entries(section) {
            let converted = match section {
                COMMON => convert_common(profile, key, value, from, to),
                FILE_NAME_SECTION => convert_file_name(profile, key, value, from, to),
                print::SECTION => {
                    index_of_key(key, MAX_PRINT_SETTINGS, |i| print::key(i, "szSName"))
                        .filter(|&index| print_setting_name(index, from) == value)
                        .map(|index| print_setting_name(index, to))
                }
                main_menu::SECTION => {
                    index_of_key(key, menu_rows, main_menu::row_key).and_then(|_| {
                        main_menu::rename_node(value, |name| {
                            convert_one_of(&MENU_NAMES, name, from, to)
                        })
                    })
                }
                _ => convert_type(profile, section, key, value, from, to),
            };
            // Of a key that is there twice, the first one counts, and is the one that `set` changes.
            if let Some(converted) = converted
                && converted != value
                && profile.get(section, key) == Some(value)
            {
                changes.push((section.to_owned(), key.to_owned(), converted));
            }
        }
    }
    for (section, key, value) in &changes {
        profile.set(section, key, value)?;
    }
    Ok(!changes.is_empty())
}

/// How many rows of a list are read: the number in `key`, up to `max`, or `missing` for a file without the key.
fn rows(profile: &Profile, section: &str, key: &str, missing: usize, max: usize) -> usize {
    profile.get_i32(section, key).map_or(missing, |count| {
        usize::try_from(count).unwrap_or(0).min(max)
    })
}

/// The index below `count` whose key is `key`. `key_of` is the function that the reader makes the key with, so another
/// spelling (`MM[1]` for `MM[001]`), which nobody reads, is none.
fn index_of_key(key: &str, count: usize, key_of: impl Fn(usize) -> String) -> Option<usize> {
    let digits = key.trim_start_matches(|c: char| !c.is_ascii_digit());
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    let index = digits[..end].parse().ok()?;
    (index < count && key_of(index) == key).then_some(index)
}

fn convert_common(
    profile: &Profile,
    key: &str,
    value: &str,
    from: Language,
    to: Language,
) -> Option<String> {
    if key == "szBackUpPathAdvanced" {
        // While 「詳細設定する」 is off, the program makes the whole value (the page バックアップ), and nobody else
        // writes it. While it is on, the value is the user's. The program writes the label and a `\`, then the form
        // of the name. The forms are in the page (`preview` in `matsu-ui`), which this crate does not know: they are
        // not compared.
        if profile
            .get_bool(COMMON, "bBackUpPathAdvanced")
            .unwrap_or(false)
        {
            return None;
        }
        let rest = value
            .strip_prefix(BACKUP_RECYCLE_BIN.text_for(from))
            .filter(|rest| rest.starts_with('\\'))?;
        return Some(format!("{}{rest}", BACKUP_RECYCLE_BIN.text_for(to)));
    }
    let default = TextDefault::ALL
        .into_iter()
        .find(|default| default.ini_key() == key)?;
    (default.text_for(from) == value).then(|| default.text_for(to))
}

/// A value of a section `Types(N)`: the name of the type, and the descriptions of its dictionaries.
fn convert_type(
    profile: &Profile,
    section: &str,
    key: &str,
    value: &str,
    from: Language,
    to: Language,
) -> Option<String> {
    let count = usize::try_from(types_count(profile)).ok()?;
    index_of_key(section, count, |index| {
        TypeSettings::section_name(i32::try_from(index).unwrap_or(i32::MAX))
    })?;
    if key == "szTypeName" {
        return convert_one_of(&TYPE_NAMES, value, from, to).map(str::to_owned);
    }
    index_of_key(key, MAX_KEYHELP_FILES, key_help_key)?;
    // the row must be as the program writes it
    let mut dictionary = KeyHelpDict::parse(value)
        .filter(|dictionary| !dictionary.path.is_empty() && dictionary.format() == value)?;
    if dictionary.about != DICTIONARY_NOT_FOUND.text_for(from) {
        return None;
    }
    dictionary.about = DICTIONARY_NOT_FOUND.text_for(to).to_owned();
    Some(dictionary.format())
}

#[cfg(test)]
mod tests;
