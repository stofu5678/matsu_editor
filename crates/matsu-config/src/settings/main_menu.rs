// Ported from Sakura Editor and modified for MATSU Editor (Rust rewrite, changed from the C++ original).
//
// Original files:
//   sakura_core/env/CommonSetting.h (CMainMenu, CommonSetting_MainMenu), sakura_core/env/CShareData_IO.cpp
//   (ShareData_IO_MainMenu, IO_MainMenu, GetFunctionStrToFunctionCode), sakura_core/prop/CPropComMainMenu.cpp
//   (SetData, GetData, GetDataTree, SupplementAmpersand, RemoveAmpersand),
//   sakura_core/typeprop/CImpExpManager.cpp (CImpExpMainMenu)
//
// Original copyright notices of those files:
//   Copyright (C) 2008, kobake
//   Copyright (C) 2010, Uchi
//   Copyright (C) 2018-2026, Sakura Editor Organization
//   SPDX-License-Identifier: Zlib
//
// zlib License
//
// Copyright (C) 2018-2022, Sakura Editor Organization
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
//
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
//
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.

//! The main menu (メインメニュー): the section `[MainMenu]`.
//!
//! Sakura keeps the menu as a flat list of rows in depth-first order (`m_cMainMenuTbl`): each row has a level,
//! a type (node, function, separator or special list), a function code, an access key and, for a node whose
//! name was edited, the name. [`MainMenu::read_over`] reads them the way `CShareData_IO::IO_MainMenu` does and
//! [`MainMenu::from_profile`] adds the migration of `ShareData_IO_MainMenu` (the items that newer versions
//! added to a menu an older version wrote). [`MainMenu::write_to_profile`] writes them back;
//! [`MainMenu::import_profile`] and [`MainMenu::export_profile`] are the `.ini` files of the common settings
//! (`CImpExpMainMenu`). [`MainMenu::edit_rows`] and [`MainMenu::from_edited`] are what the property page
//! does when it opens (`SetData`) and when OK is pressed (`GetData`).
//!
//! The default menu (Sakura's `MainMenu.ini`) is a table of the application, not of this crate: the readers
//! take it as an argument.
//!
//! Differences from Sakura: a row whose type is not 0 to 3 is read as a function (Sakura's menus ignore it);
//! a negative level is 0; a line that is missing is a blank row, where Sakura reuses the text of the line
//! before it; `nMainMenuNum` of 0 or less leaves the default.

use matsu_i18n::Key;

use super::ai::{F_AI_ASK, F_AI_PROMPT_LIST, F_AI_SETTINGS};
use super::custom_menu::{parse_function, unreadable_text};
use super::language_defaults::{MENU_AI, MENU_AI_PLAIN, MENU_ONELINER};
use super::oneliner::{F_AI_LOG_SHOW, F_ONELINER_DIALOG, F_ONELINER_LIST, F_ONELINER_SETTINGS};
use crate::profile::{Profile, ProfileError};
use crate::value::parse_long;

/// The section of the file.
pub const SECTION: &str = "MainMenu";
/// `MAX_MAINMENU` (`sakura_core/config/maxdata.h`): the rows.
pub const MAX_MAINMENU: usize = 500;
/// `MAX_MAINMENU_TOP`: the menus of the menu bar.
pub const MAX_MAINMENU_TOP: usize = 20;
/// `MAX_MAIN_MENU_NAME_LEN`, in UTF-16 units.
pub const MAX_MAIN_MENU_NAME_LEN: usize = 40;
/// `WSTR_MAINMENU_HEAD_V1` (`CImpExpManager.cpp`): the version an exported file names in `[Info]`.
pub const MNU_VERSION: &str = "SakuraEditorMainMenu Ver1";
const INFO_SECTION: &str = "Info";
/// `nCurrentVer` of `ShareData_IO_MainMenu`.
pub const CURRENT_VERSION: i32 = 2;
/// The key of the version of the items that only MATSU adds. Sakura has no such key and ignores it.
pub const MATSU_VERSION_KEY: &str = "nMatsuMainMenuVer";
/// The current version of MATSU's own items. A saved menu with a smaller version (or with none) gets the
/// items of the versions after it once.
pub const MATSU_CURRENT_VERSION: i32 = 6;

/// `F_NODE`: a node whose name is the name of the row.
pub const F_NODE: u16 = 0;
/// `F_SEPARATOR`.
pub const F_SEPARATOR: u16 = 1;
/// `F_SPECIAL_FIRST` (`F_WINDOW_LIST`) and `F_SPECIAL_LAST` (`F_PLUGIN_LIST`): the lists filled in at run time.
pub const F_SPECIAL_FIRST: u16 = 29001;
pub const F_SPECIAL_LAST: u16 = 29006;

/// A list that is filled in at run time: `F_SPECIAL_FIRST..=F_SPECIAL_LAST`, and MATSU's `F_ONELINER_LIST` and
/// `F_AI_PROMPT_LIST`.
pub fn is_special_function(function: u16) -> bool {
    (F_SPECIAL_FIRST..=F_SPECIAL_LAST).contains(&function)
        || function == F_ONELINER_LIST
        || function == F_AI_PROMPT_LIST
}
/// `F_OPTION`: 共通設定, which the menu must keep.
pub const F_OPTION: u16 = 31112;

/// `EMainMenuType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    /// `T_NODE`: a submenu.
    Node,
    /// `T_LEAF`: a function.
    Leaf,
    /// `T_SEPARATOR`.
    Separator,
    /// `T_SPECIAL`: a list filled in at run time.
    Special,
}

impl RowKind {
    /// The number the file holds.
    pub fn number(self) -> i32 {
        match self {
            RowKind::Node => 0,
            RowKind::Leaf => 1,
            RowKind::Separator => 2,
            RowKind::Special => 3,
        }
    }

    /// The type of a number in the file; anything else is read as a function.
    pub fn from_number(number: i32) -> Self {
        match number {
            0 => RowKind::Node,
            2 => RowKind::Separator,
            3 => RowKind::Special,
            _ => RowKind::Leaf,
        }
    }
}

/// One row of the menu (`CMainMenu`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuRow {
    /// 0 is a menu of the menu bar.
    pub level: usize,
    pub kind: RowKind,
    /// The Sakura function code. A node with a code other than [`F_NODE`] takes its name from the function's
    /// label when its own name is empty.
    pub function: u16,
    /// The access key (`m_sKey`); `None` for none.
    pub key: Option<char>,
    /// The name as the file holds it, where `&&` is a literal `&` (`m_sName`). Only a node uses it.
    pub name: String,
    /// The function text of a function row that reading could not turn into a command (a plug-in command, a
    /// macro name that is not known): the row has [`F_NODE`] as its function (`F_DEFAULT`), and this is what
    /// the file had. Sakura loses it on its next save; here it stays with the row, so that writing gives the
    /// same text wherever the row has moved ([`MenuRow::is_unknown`]).
    pub text: Option<String>,
}

impl MenuRow {
    /// The row `IO_MainMenu` starts from when it reads a line.
    fn blank() -> Self {
        Self {
            level: 0,
            kind: RowKind::Node,
            function: F_NODE,
            key: None,
            name: String::new(),
            text: None,
        }
    }

    /// Whether the row is a function row whose text reading could not turn into a command.
    pub fn is_unknown(&self) -> bool {
        self.kind == RowKind::Leaf && self.function == F_NODE && self.text.is_some()
    }

    /// A function row with no access key.
    pub fn leaf(level: usize, function: u16) -> Self {
        Self {
            level,
            kind: RowKind::Leaf,
            function,
            ..Self::blank()
        }
    }

    /// A separator.
    pub fn separator(level: usize) -> Self {
        Self {
            level,
            kind: RowKind::Separator,
            function: F_SEPARATOR,
            ..Self::blank()
        }
    }
}

/// `CommonSetting_MainMenu`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct MainMenu {
    pub rows: Vec<MenuRow>,
    /// `m_bMainMenuKeyParentheses`: the access key is shown in parentheses after the name (`File(F)`).
    pub key_parentheses: bool,
}

/// Cuts `name` to `MAX_MAIN_MENU_NAME_LEN` UTF-16 units (the size of the buffer).
fn cut_name(name: &str) -> String {
    let mut units = 0;
    name.chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= MAX_MAIN_MENU_NAME_LEN
        })
        .collect()
}

/// The part of `text` before the first comma, and the part after it.
fn split_comma(text: &str) -> (&str, Option<&str>) {
    match text.split_once(',') {
        Some((head, rest)) => (head, Some(rest)),
        None => (text, None),
    }
}

/// One line `MM[nnn]` (`IO_MainMenu` in reading mode): `level,type,function,key,name`. A line that stops early
/// leaves the rest as a blank row has it.
fn parse_row(line: &str, by_name: &dyn Fn(&str) -> Option<u16>) -> MenuRow {
    let mut row = MenuRow::blank();
    let (level, rest) = split_comma(line);
    row.level = parse_long(level).map_or(0, |n| usize::try_from(n).unwrap_or(0));
    let Some(rest) = rest else { return row };
    let (kind, rest) = split_comma(rest);
    row.kind = RowKind::from_number(parse_long(kind).unwrap_or(0));
    let Some(rest) = rest else { return row };
    let (function, rest) = split_comma(rest);
    row.function = parse_function(function, by_name);
    if row.kind == RowKind::Leaf {
        row.text = unreadable_text(function, by_name);
    }
    let Some(rest) = rest else { return row };
    // The access key: a `,` is "no key" unless another `,` follows (then it is the key `,`).
    let after_key = match rest.chars().next() {
        None => return row,
        Some(',') if rest[1..].starts_with(',') => {
            row.key = Some(',');
            &rest[1..]
        }
        Some(',') => rest,
        Some(key) => {
            row.key = Some(key);
            &rest[key.len_utf8()..]
        }
    };
    // The character after the key (the comma) is skipped, and the rest is the name.
    let mut after = after_key.chars();
    if after.next().is_some() {
        row.name = cut_name(after.as_str());
    }
    row
}

/// The line `MM[nnn]` with the name that `rename` gives for its name. `None` when the row is not a node with a name of
/// its own ([`F_NODE`]), when the line is not as [`MainMenu::write_to_profile`] writes it, or when `rename` gives none.
pub(super) fn rename_node(
    line: &str,
    rename: impl FnOnce(&str) -> Option<&'static str>,
) -> Option<String> {
    let mut row = parse_row(line, &|_| None);
    if row.kind != RowKind::Node || row.function != F_NODE || row_text(&row, None) != line {
        return None;
    }
    row.name = rename(&row.name)?.to_owned();
    Some(row_text(&row, None))
}

/// The line of a row: `level,type,function,key,name` (the name only for a node that has its own).
fn row_text(row: &MenuRow, name_of: Option<&dyn Fn(u16) -> Option<String>>) -> String {
    let function = match &row.text {
        Some(text) if row.is_unknown() => text.clone(),
        _ => name_of
            .filter(|_| row.function > F_SEPARATOR)
            .and_then(|name_of| name_of(row.function))
            .unwrap_or_else(|| row.function.to_string()),
    };
    let name = if row.function == F_NODE {
        row.name.as_str()
    } else {
        ""
    };
    let key = row.key.map(String::from).unwrap_or_default();
    format!(
        "{},{},{},{},{}",
        row.level,
        row.kind.number(),
        function,
        key,
        name
    )
}

/// The key of the row `index`.
pub(super) fn row_key(index: usize) -> String {
    format!("MM[{index:03}]")
}

/// One item that a newer version added (`SMainMenuAddItemInfo`).
struct Addition {
    version: i32,
    function: u16,
    after: u16,
    separator_before: bool,
    /// A separator after the new row (the end of a group of its own). MATSU's additions only.
    separator_after: bool,
    /// The access key of the new row, used only when no sibling has it. Sakura's additions have none.
    key: Option<char>,
    /// A group of rows put in instead of the one row (a submenu): `function` is then the row that tells whether the
    /// menu has the group already, and `separator_before`, `separator_after` and `key` are not used.
    block: &'static [BlockRow],
    /// `after` is a row inside a submenu, and the new rows go after that whole submenu (not into it), as its
    /// siblings. Only for an addition with a block.
    after_submenu: bool,
}

/// One row of the group that an [`Addition`] with a block puts in.
struct BlockRow {
    /// How much deeper than the row it follows.
    depth: usize,
    kind: RowKind,
    function: u16,
    key: Option<char>,
    /// The name of a node (`F_NODE`), which is put in in the language of the program.
    name: Option<Key>,
}

impl Addition {
    const fn new(version: i32, function: u16, after: u16, separator_before: bool) -> Self {
        Self {
            version,
            function,
            after,
            separator_before,
            separator_after: false,
            key: None,
            block: &[],
            after_submenu: false,
        }
    }

    const fn with_block(self, block: &'static [BlockRow]) -> Self {
        Self { block, ..self }
    }

    const fn after_its_submenu(self) -> Self {
        Self {
            after_submenu: true,
            ..self
        }
    }

    const fn with_separator_after(self) -> Self {
        Self {
            separator_after: true,
            ..self
        }
    }

    const fn with_key(self, key: char) -> Self {
        Self {
            key: Some(key),
            ..self
        }
    }
}

/// `addInfos` of `ShareData_IO_MainMenu`. The access keys it names are not used: the rows are added with none.
const ADDITIONS: [Addition; 21] = [
    Addition::new(1, 30110, 30101, false), // F_FILENEW_NEWWINDOW after F_FILENEW
    Addition::new(1, 31010, 31431, false), // F_CHG_CHARSET after F_TOGGLE_KEY_SEARCH
    Addition::new(1, 31010, 30185, false), // F_CHG_CHARSET after F_VIEWMODE
    Addition::new(1, 30122, 30113, false), // F_FILE_REOPEN_LATIN1 after F_FILE_REOPEN_EUC
    Addition::new(1, 30122, 30119, false), // F_FILE_REOPEN_LATIN1 after F_FILE_REOPEN
    Addition::new(1, 30613, 30612, false), // F_COPY_COLOR_HTML after F_COPYLINESWITHLINENUMBER
    Addition::new(1, 30614, 30613, false), // F_COPY_COLOR_HTML_LINENUMBER after F_COPY_COLOR_HTML
    Addition::new(1, 30912, 30910, false), // F_GREP_REPLACE_DLG after F_GREP_DIALOG
    Addition::new(1, 30990, 30930, false), // F_FILETREE after F_OUTLINE
    Addition::new(1, 30990, 30931, false), // F_FILETREE after F_OUTLINE_TOGGLE
    Addition::new(1, 31104, 31102, false), // F_SHOWMINIMAP after F_SHOWSTATUSBAR
    Addition::new(1, 31104, 31103, false), // F_SHOWMINIMAP after F_SHOWTAB
    Addition::new(1, 31104, 31101, false), // F_SHOWMINIMAP after F_SHOWFUNCKEY
    Addition::new(1, 31104, 31100, false), // F_SHOWMINIMAP after F_SHOWTOOLBAR
    Addition::new(1, 30988, 30372, true),  // F_FUNCLIST_NEXT after F_JUMPHIST_SET, with a separator
    Addition::new(1, 30989, 30988, false), // F_FUNCLIST_PREV after F_FUNCLIST_NEXT
    Addition::new(1, 30393, 30989, false), // F_MODIFYLINE_NEXT after F_FUNCLIST_PREV
    Addition::new(1, 30394, 30393, false), // F_MODIFYLINE_PREV after F_MODIFYLINE_NEXT
    Addition::new(1, 30484, 30451, true), // F_MODIFYLINE_NEXT_SEL after F_GOFILEEND_SEL, with a separator
    Addition::new(1, 30485, 30484, false), // F_MODIFYLINE_PREV_SEL after F_MODIFYLINE_NEXT_SEL
    Addition::new(2, 31337, 31370, false), // F_DLGWINLIST after F_WIN_OUTPUT
];

/// The items that only MATSU has, which the menus saved before them lack (version 1: the copies with LF and
/// with CR, and the preview in another tab; version 2: the chooser of the connection to run the database
/// function on; version 3: the six encodings and decodings of the selection, a group of its own in the 変換 menu
/// after 「空白→TAB」; version 4: the shell tab after the preview tab; version 5: the submenu 「ワンライナー」 after 「外部コマンド実行」; version 6: the submenu 「生成 AI」 after 「ワンライナー」; see `crates/matsu-commands/src/sakura/main_menu.rs`). Like
/// Sakura's, they are added after the item they follow, with the access key of the default menu unless a
/// sibling in the same submenu already has it.
const MATSU_ADDITIONS: [Addition; 13] = [
    Addition::new(1, 32700, 30603, false).with_key('N'), // F_COPY_LF after F_COPY_CRLF
    Addition::new(1, 32701, 32700, false).with_key('M'), // F_COPY_CR after F_COPY_LF
    Addition::new(1, 32702, 31370, false).with_key('G'), // the preview in another tab after F_WIN_OUTPUT
    Addition::new(2, 32703, 30171, false).with_key('C'), // the chooser of the connection after F_PLSQL_COMPILE_ON_SQLPLUS
    Addition::new(3, 32704, 30831, true).with_key('E'), // F_URL_ENCODE after F_SPACETOTAB, with a separator
    Addition::new(3, 32705, 32704, false).with_key('D'), // F_URL_DECODE
    Addition::new(3, 32706, 32705, false).with_key('P'), // F_HTML_ESCAPE
    Addition::new(3, 32707, 32706, false).with_key('R'), // F_HTML_UNESCAPE
    Addition::new(3, 32708, 32707, false).with_key('B'), // F_BASE64_ENCODE
    Addition::new(3, 32709, 32708, false)
        .with_key('Y')
        .with_separator_after(), // F_BASE64_DECODE_TEXT, then a separator
    Addition::new(4, 32710, 32702, false).with_key('L'), // the shell tab after the preview tab
    // The submenu of the one-liners after 「外部コマンド実行」 (ADR-0029), found by its list.
    Addition::new(5, F_ONELINER_LIST, 31270, false).with_block(ONELINER_SUBMENU),
    // The submenu of sending to an AI after the submenu of the one-liners (ADR-0035), found by the list in it.
    Addition::new(6, F_AI_PROMPT_LIST, F_ONELINER_LIST, false)
        .with_block(AI_SUBMENU)
        .after_its_submenu(),
];

/// The submenu 「ワンライナー」 (version 5): the registered one-liners, a separator, the input dialog and the
/// settings.
const ONELINER_SUBMENU: &[BlockRow] = &[
    BlockRow {
        depth: 0,
        kind: RowKind::Node,
        function: F_NODE,
        key: Some('O'),
        name: Some(MENU_ONELINER),
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Special,
        function: F_ONELINER_LIST,
        key: None,
        name: None,
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Separator,
        function: F_SEPARATOR,
        key: None,
        name: None,
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Leaf,
        function: F_ONELINER_DIALOG,
        key: Some('I'),
        name: None,
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Leaf,
        function: F_ONELINER_SETTINGS,
        key: Some('S'),
        name: None,
    },
];

/// The submenu 「生成 AI」 (version 6, ADR-0035): the submenu 「そのまま送る」 with the registered destinations,
/// 「指示をつけて送る...」, a separator, the log and the settings.
const AI_SUBMENU: &[BlockRow] = &[
    BlockRow {
        depth: 0,
        kind: RowKind::Node,
        function: F_NODE,
        key: Some('G'),
        name: Some(MENU_AI),
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Node,
        function: F_NODE,
        key: Some('P'),
        name: Some(MENU_AI_PLAIN),
    },
    BlockRow {
        depth: 2,
        kind: RowKind::Special,
        function: F_AI_PROMPT_LIST,
        key: None,
        name: None,
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Leaf,
        function: F_AI_ASK,
        key: Some('I'),
        name: None,
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Separator,
        function: F_SEPARATOR,
        key: None,
        name: None,
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Leaf,
        function: F_AI_LOG_SHOW,
        key: Some('L'),
        name: None,
    },
    BlockRow {
        depth: 1,
        kind: RowKind::Leaf,
        function: F_AI_SETTINGS,
        key: Some('S'),
        name: None,
    },
];

impl MainMenu {
    /// What the file gives over `default` (Sakura's menu): the section as `IO_MainMenu` reads it, and the
    /// items that newer versions added, as `ShareData_IO_MainMenu` puts them in. Without a menu in the file the
    /// result is `default`. `by_name` gives the code of a macro name.
    pub fn from_profile(
        profile: &Profile,
        by_name: &dyn Fn(&str) -> Option<u16>,
        default: &MainMenu,
    ) -> Self {
        let mut menu = default.clone();
        menu.read_over(profile, by_name);
        // The version of the menu in the file: a file that has the menu but no version is version 0.
        let version = profile.get_i32(SECTION, "nMainMenuVer").unwrap_or_else(|| {
            if profile.get_i32(SECTION, "nMainMenuNum").is_some() {
                0
            } else {
                CURRENT_VERSION
            }
        });
        if version < CURRENT_VERSION {
            menu.add_newer_items(&ADDITIONS, version);
        }
        // MATSU's own version follows the same rule with its own key: a file that has the menu but no MATSU
        // version is version 0; a file with no menu has the default, which has the items.
        let matsu_version = profile
            .get_i32(SECTION, MATSU_VERSION_KEY)
            .unwrap_or_else(|| {
                if profile.get_i32(SECTION, "nMainMenuNum").is_some() {
                    0
                } else {
                    MATSU_CURRENT_VERSION
                }
            });
        if matsu_version < MATSU_CURRENT_VERSION {
            menu.add_newer_items(&MATSU_ADDITIONS, matsu_version);
        }
        menu
    }

    /// The menu as the file holds it, without the items of newer versions; `None` if the file has no menu.
    pub fn read_raw(profile: &Profile, by_name: &dyn Fn(&str) -> Option<u16>) -> Option<Self> {
        let mut menu = Self::default();
        menu.read_over(profile, by_name).then_some(menu)
    }

    /// `IO_MainMenu` in reading mode: replaces the rows (and the access key setting, if the file has it) with
    /// the file's. Returns `false`, and changes nothing, when the file has no menu (`nMainMenuNum` is missing or
    /// not positive).
    pub fn read_over(&mut self, profile: &Profile, by_name: &dyn Fn(&str) -> Option<u16>) -> bool {
        let count = profile
            .get_i32(SECTION, "nMainMenuNum")
            .and_then(|n| usize::try_from(n).ok())
            .filter(|&n| n > 0);
        let Some(count) = count else { return false };
        let count = count.min(MAX_MAINMENU);
        if let Some(on) = profile.get_bool(SECTION, "bKeyParentheses") {
            self.key_parentheses = on;
        }
        self.rows = (0..count)
            .map(|i| match profile.get(SECTION, &row_key(i)) {
                Some(line) => parse_row(line, by_name),
                None => MenuRow::blank(),
            })
            .collect();
        true
    }

    /// `ShareData_IO_MainMenu`: puts the items that versions after `version` added into the menu, each after
    /// the item it follows (the first row of that function deeper than the menu bar), unless the menu already
    /// has the function anywhere. `additions` is Sakura's table or MATSU's.
    fn add_newer_items(&mut self, additions: &[Addition], version: i32) {
        for add in additions.iter().filter(|a| a.version > version) {
            let extra = usize::from(add.separator_before) + usize::from(add.separator_after);
            if self.rows.iter().any(|r| r.function == add.function)
                || self.rows.len() + extra >= MAX_MAINMENU
            {
                continue;
            }
            let Some(at) = self
                .rows
                .iter()
                .position(|r| r.function == add.after && r.level > 0)
            else {
                continue;
            };
            // The row the new rows are siblings of, and the row they follow. Usually both are the row found;
            // with `after_submenu` they are the submenu that holds it and the last row of that submenu.
            let (anchor, end) = if add.after_submenu {
                self.submenu_of(at)
            } else {
                (at, at)
            };
            let (at, level) = (anchor, self.rows[anchor].level);
            if !add.block.is_empty() {
                let mut rows: Vec<MenuRow> = add
                    .block
                    .iter()
                    .map(|b| MenuRow {
                        level: level + b.depth,
                        kind: b.kind,
                        function: b.function,
                        key: b.key,
                        name: b
                            .name
                            .map_or_else(String::new, |name| name.text().to_owned()),
                        text: None,
                    })
                    .collect();
                // the access key of the node is left out when a sibling has it, as for a row
                if rows[0].key.is_some_and(|key| self.sibling_has_key(at, key)) {
                    rows[0].key = None;
                }
                if self.rows.len() + rows.len() <= MAX_MAINMENU {
                    self.rows.splice(end + 1..end + 1, rows);
                }
                continue;
            }
            let mut added = Vec::new();
            if add.separator_before {
                added.push(MenuRow::separator(level));
            }
            let mut row = MenuRow::leaf(level, add.function);
            row.key = add.key.filter(|&key| !self.sibling_has_key(at, key));
            added.push(row);
            if add.separator_after {
                added.push(MenuRow::separator(level));
            }
            self.rows.splice(end + 1..end + 1, added);
        }
    }

    /// The submenu that holds the row at `at`: `(its row, the last row under it)`. A row that is directly in a menu
    /// of the menu bar has no submenu around it; then it is both.
    fn submenu_of(&self, at: usize) -> (usize, usize) {
        let level = self.rows[at].level;
        let Some(parent) = self.rows[..at]
            .iter()
            .rposition(|r| r.level < level)
            .filter(|&p| self.rows[p].level > 0)
        else {
            return (at, at);
        };
        let parent_level = self.rows[parent].level;
        let end = self.rows[parent + 1..]
            .iter()
            .position(|r| r.level <= parent_level)
            .map_or(self.rows.len() - 1, |i| parent + i);
        (parent, end)
    }

    /// Whether a row in the same submenu as the row at `at` (same level, under the same parent) has `key`,
    /// ignoring case as the menu does.
    fn sibling_has_key(&self, at: usize, key: char) -> bool {
        let level = self.rows[at].level;
        let start = self.rows[..at]
            .iter()
            .rposition(|r| r.level < level)
            .map_or(0, |parent| parent + 1);
        let end = self.rows[at..]
            .iter()
            .position(|r| r.level < level)
            .map_or(self.rows.len(), |i| at + i);
        self.rows[start..end].iter().any(|r| {
            r.level == level
                && r.key
                    .is_some_and(|k| k.to_lowercase().eq(key.to_lowercase()))
        })
    }

    /// `IO_MainMenu` in writing mode: `nMainMenuNum`, `bKeyParentheses` and a line for each row, over what
    /// `profile` has; lines past the last row are removed, and the rest of the file stays. With `version`,
    /// `nMainMenuVer` is written too, and so is MATSU's own version ([`MATSU_VERSION_KEY`]). A function is written as its code, or as the name `name_of` gives for it
    /// (`bOutCmdName`, which the exported files use).
    ///
    /// `previous` is what [`MainMenu::read_raw`] gave before: a row equal to the row it has at its place keeps
    /// the text the file has. That text may be one that reading turns into something else (a plug-in command, a
    /// macro name MATSU does not know), which writing the row would lose.
    pub fn write_to_profile(
        &self,
        profile: &mut Profile,
        name_of: Option<&dyn Fn(u16) -> Option<String>>,
        previous: Option<&MainMenu>,
        version: Option<i32>,
    ) -> Result<(), ProfileError> {
        if let Some(version) = version {
            profile.set_i32(SECTION, "nMainMenuVer", version)?;
            profile.set_i32(SECTION, MATSU_VERSION_KEY, MATSU_CURRENT_VERSION)?;
        }
        profile.set_i32(SECTION, "nMainMenuNum", self.rows.len() as i32)?;
        profile.set_i32(SECTION, "bKeyParentheses", i32::from(self.key_parentheses))?;
        for (i, row) in self.rows.iter().enumerate() {
            let key = row_key(i);
            let kept = previous.and_then(|p| p.rows.get(i)) == Some(row)
                && profile.get(SECTION, &key).is_some();
            if !kept {
                profile.set(SECTION, &key, &row_text(row, name_of))?;
            }
        }
        let stale: Vec<String> = profile
            .entries(SECTION)
            .filter_map(|(key, _)| {
                let index = key.strip_prefix("MM[")?.strip_suffix(']')?;
                (index.parse::<usize>().ok()? >= self.rows.len()).then(|| key.to_owned())
            })
            .collect();
        for key in stale {
            profile.remove(SECTION, &key);
        }
        Ok(())
    }

    /// `CImpExpMainMenu::Export`: the contents of the file, a profile with the version in `[Info]`.
    pub fn export_profile(
        &self,
        name_of: &dyn Fn(u16) -> Option<String>,
    ) -> Result<Profile, ProfileError> {
        let mut profile = Profile::new();
        profile.set(INFO_SECTION, "MENU_VERSION", MNU_VERSION)?;
        self.write_to_profile(&mut profile, Some(name_of), None, None)?;
        Ok(profile)
    }

    /// `CImpExpMainMenu::Import`: reads an exported file over this menu. Returns `false`, and changes nothing,
    /// when the file is not a main menu file of this version. A file with no menu in it is accepted and leaves
    /// the menu as it is (`IO_MainMenu` returns early).
    pub fn import_profile(
        &mut self,
        profile: &Profile,
        by_name: &dyn Fn(&str) -> Option<u16>,
    ) -> bool {
        if profile.get(INFO_SECTION, "MENU_VERSION") != Some(MNU_VERSION) {
            return false;
        }
        self.read_over(profile, by_name);
        true
    }

    /// `CPropMainMenu::SetData`: the rows as the page shows them, in a tree whose levels are the depth. A row
    /// deeper than one level below the row before it becomes its child (a function row cannot have children, so
    /// it becomes a sibling). The name of a node whose name is its own has its `&&` turned into `&`
    /// (`RemoveAmpersand`); the other rows have no name (a node that takes its name from its function shows the
    /// function's label).
    pub fn edit_rows(&self) -> Vec<MenuRow> {
        let mut out: Vec<MenuRow> = Vec::with_capacity(self.rows.len());
        let mut depth = 0;
        for row in &self.rows {
            let level = match out.last() {
                None => 0,
                Some(previous) if row.level > depth && previous.kind == RowKind::Node => depth + 1,
                Some(_) => row.level.min(depth),
            };
            depth = level;
            let name = if row.kind == RowKind::Node && row.function == F_NODE {
                remove_ampersand(&row.name)
            } else {
                String::new()
            };
            out.push(MenuRow {
                level,
                name,
                ..row.clone()
            });
        }
        out
    }

    /// `CPropMainMenu::GetData` and `GetDataTree`: the menu the page's rows make. The type of a row follows its
    /// function; only the first [`MAX_MAINMENU_TOP`] menus of the menu bar and [`MAX_MAINMENU`] rows are kept
    /// (the rows past the limit are dropped); a function row cannot have children, so the rows under it are
    /// dropped. When there is no 共通設定 ([`F_OPTION`]) in the menu, it is added: at the end of a new menu
    /// named `auto_add`, or, if the menu bar is full, at the end of the menu.
    pub fn from_edited(rows: &[MenuRow], key_parentheses: bool) -> Self {
        let mut out: Vec<MenuRow> = Vec::new();
        let mut tops = 0;
        let mut option = false;
        let mut full = false;
        // The kind of each open ancestor: only a node can have children, and a row that was left out has no
        // children either.
        let mut open: Vec<RowKind> = Vec::new();
        for row in rows {
            open.truncate(row.level);
            if open.len() != row.level || open.last().is_some_and(|kind| *kind != RowKind::Node) {
                continue;
            }
            if out.len() >= MAX_MAINMENU {
                full = true;
                break;
            }
            if row.level == 0 {
                if tops >= MAX_MAINMENU_TOP {
                    continue;
                }
                tops += 1;
            }
            let (kind, name) = match row.function {
                // A row of a command that is not known stays a function row with its text.
                F_NODE if row.is_unknown() => (RowKind::Leaf, String::new()),
                F_NODE => (RowKind::Node, cut_name(&supplement_ampersand(&row.name))),
                F_SEPARATOR => (RowKind::Separator, String::new()),
                _ if row.kind == RowKind::Node => (RowKind::Node, String::new()),
                function if is_special_function(function) => (RowKind::Special, String::new()),
                _ => {
                    option |= row.function == F_OPTION;
                    (RowKind::Leaf, String::new())
                }
            };
            open.push(kind);
            out.push(MenuRow {
                level: row.level,
                kind,
                function: row.function,
                key: row.key,
                name,
                text: row.text.clone().filter(|_| kind == RowKind::Leaf),
            });
        }
        if !full && !option {
            if tops < MAX_MAINMENU_TOP && out.len() + 1 < MAX_MAINMENU {
                out.push(MenuRow {
                    name: "auto_add".to_owned(),
                    ..MenuRow::blank()
                });
            }
            if out.len() < MAX_MAINMENU {
                out.push(MenuRow::leaf(1, F_OPTION));
            }
        }
        Self {
            rows: out,
            key_parentheses,
        }
    }
}

/// `SupplementAmpersand`: a `&` that is not part of `&&` becomes `&&`.
pub fn supplement_ampersand(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    let mut chars = label.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '&' {
            if chars.peek() == Some(&'&') {
                chars.next();
            }
            out.push('&');
        }
    }
    out
}

/// `RemoveAmpersand`: `&&` becomes `&`.
pub fn remove_ampersand(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    let mut chars = label.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '&' && chars.peek() == Some(&'&') {
            chars.next();
        }
    }
    out
}

#[cfg(test)]
mod tests;
