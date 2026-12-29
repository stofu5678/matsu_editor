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
//! * Sakura does not convert the names in the main menu and the types that only MATSU has.
//!
//! Neither converts the names `設定N` of the types, the description of a dictionary that was not found and the file name
//! of the backup.
//!
//! # What cannot be told apart
//!
//! A value that the user has written and that is the default of the old language is a default: a type that was named
//! `Text` while the program was in Japanese is `テキスト` after a change to English and back.
//!
//! The same is true of a node of the main menu that the user has called like one of the program (`生成 AI`): what is
//! in the node does not tell, because the user can change the node of the program too. The name is only shown, and
//! it comes back with the language.
//!
//! # What reads such a text
//!
//! A file can have the defaults of another language than the one of the program: an exported type, a file that was
//! copied, a run with `MATSU_LANGUAGE`. So the code that knows a type by its name asks `is_same_type_name`.

use matsu_i18n::{Key, Language, key, tr};

use super::main_menu::{self, MAX_MAINMENU};
use super::print::{self, MAX_PRINT_SETTINGS};
use super::types::{TypeSettings, types_count};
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
/// The columns: the folder, and what is shown for it.
pub const FILE_NAME_FROM: &str = "From";
pub const FILE_NAME_TO: &str = "To";

/// `From%02d` and `To%02d`: the key of a column in a row.
pub fn file_name_key(column: &str, row: usize) -> String {
    format!("{column}{row:02}")
}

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

/// The default name of a type in `to` that is `name` in `from`; `None` for a name that is no default.
pub fn convert_type_name(name: &str, from: Language, to: Language) -> Option<&'static str> {
    convert_one_of(&TYPE_NAMES, name, from, to)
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

/// Puts the defaults of the language `to` in the place of the ones of `from`, in what was read from `matsu.ini`. Every
/// other value stays, and so does a key that is not in the file: what is not there is the default of the language of the
/// program. Returns whether something changed.
///
/// It walks the keys that the readers read, so nothing else in the file is touched. [`Profile::get`] searches from the
/// start each time, as it does for the readers; the keys are few: 5, 8 print settings, and at most
/// [`FILE_NAME_MAX_ROWS`] folders, `MAX_TYPES` types and [`MAX_MAINMENU`] rows of the menu.
pub fn convert_defaults(
    profile: &mut Profile,
    from: Language,
    to: Language,
) -> Result<bool, ProfileError> {
    let mut changes: Vec<(String, String, String)> = Vec::new();
    let mut convert = |section: &str, key: String, new: &dyn Fn(&str) -> Option<String>| {
        if let Some(value) = profile.get(section, &key)
            && let Some(new) = new(value)
            && new != value
        {
            changes.push((section.to_owned(), key, new));
        }
    };
    for default in TextDefault::ALL {
        convert(COMMON, default.ini_key().to_owned(), &|value| {
            (default.text_for(from) == value).then(|| default.text_for(to))
        });
    }
    let count = rows(profile, FILE_NAME_SECTION, FILE_NAME_COUNT)
        .map_or(FILE_NAME_ROWS.len(), |count| count.min(FILE_NAME_MAX_ROWS));
    for row in 0..count {
        // A folder of the user can have the text of a default row, so the two must be of the same one.
        let folder = profile.get(FILE_NAME_SECTION, &file_name_key(FILE_NAME_FROM, row));
        convert(
            FILE_NAME_SECTION,
            file_name_key(FILE_NAME_TO, row),
            &|value| {
                let (_, text) = FILE_NAME_ROWS.iter().find(|(default, text)| {
                    Some(*default) == folder && text.text_for(from) == value
                })?;
                Some(text.text_for(to).to_owned())
            },
        );
    }
    for index in 0..MAX_PRINT_SETTINGS {
        convert(print::SECTION, print::key(index, "szSName"), &|value| {
            (print_setting_name(index, from) == value).then(|| print_setting_name(index, to))
        });
    }
    for index in 0..types_count(profile) {
        let section = TypeSettings::section_name(index);
        convert(&section, "szTypeName".to_owned(), &|value| {
            convert_type_name(value, from, to).map(str::to_owned)
        });
    }
    let count = rows(profile, main_menu::SECTION, "nMainMenuNum").unwrap_or(0);
    for row in 0..count.min(MAX_MAINMENU) {
        convert(main_menu::SECTION, main_menu::row_key(row), &|line| {
            main_menu::rename_node(line, |name| convert_one_of(&MENU_NAMES, name, from, to))
        });
    }
    for (section, key, value) in &changes {
        profile.set(section, key, value)?;
    }
    Ok(!changes.is_empty())
}

/// The number of the rows of a list in the file, if it has the key.
fn rows(profile: &Profile, section: &str, key: &str) -> Option<usize> {
    let count = profile.get_i32(section, key)?;
    Some(usize::try_from(count).unwrap_or(0))
}

#[cfg(test)]
mod tests;
