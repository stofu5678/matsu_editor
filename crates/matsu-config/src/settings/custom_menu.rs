// Ported from Sakura Editor and modified for MATSU Editor (Rust rewrite, changed from the C++ original).
//
// Original files:
//   sakura_core/env/CommonSetting.h (CommonSetting_CustomMenu), sakura_core/env/CShareData.cpp (InitPopupMenu),
//   sakura_core/env/CShareData_IO.cpp (IO_CustMenu, GetFunctionStrToFunctionCode),
//   sakura_core/env/CDataProfile.h (TryParse), sakura_core/func/CFuncLookup.cpp (Custmenu2Name)
//
// Original copyright notices of those files:
//   Copyright (C) 2008, kobake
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

//! The custom menus (カスタムメニュー): the section `[CustMenu]`.
//!
//! Sakura keeps 25 menus in the shared data (`m_Common.m_sCustomMenu`): number 0 is the right-click menu,
//! 1 to 23 are the custom menus a key or a toolbar button opens, and 24 is the tab menu. Each has a name, a
//! flag for "shown as a submenu in other menus", and up to 48 items: a function and an access key, or a
//! separator. [`CustomMenus::from_profile`] reads them the way `CShareData_IO::IO_CustMenu` does, over the
//! defaults of `CShareData::InitPopupMenu`; [`CustomMenus::write_to_profile`] writes them back, and
//! [`CustomMenus::import_profile`] and [`CustomMenus::export_profile`] are the `.mnu` files of the
//! common settings (`CImpExpCustMenu`).

use matsu_i18n::tr;

use crate::profile::{Profile, ProfileError};
use crate::value::{parse_bool, parse_long};

/// The section of the file.
pub const SECTION: &str = "CustMenu";
/// The key of the version of the items that only MATSU adds to a saved right-click menu. Sakura has no such
/// key and ignores it.
pub const MATSU_VERSION_KEY: &str = "nMatsuCustomMenuVer";
/// The current version of MATSU's own items. A saved menu with a smaller version (or with none) gets the items
/// of the versions after it once.
pub const MATSU_CURRENT_VERSION: i32 = 4;
/// `MAX_CUSTOM_MENU` (`sakura_core/env/CommonSetting.h`).
pub const MAX_CUSTOM_MENU: usize = 25;
/// `MAX_CUSTOM_MENU_NAME_LEN`, in UTF-16 units.
pub const MAX_CUSTOM_MENU_NAME_LEN: usize = 32;
/// `MAX_CUSTOM_MENU_ITEMS`.
pub const MAX_CUSTOM_MENU_ITEMS: usize = 48;
/// `CUSTMENU_INDEX_FOR_RBUTTONUP` (`sakura_core/_main/global.h`): the right-click menu.
pub const INDEX_FOR_RBUTTONUP: usize = 0;
/// `CUSTMENU_INDEX_FOR_TABWND`: the menu of the tab bar.
pub const INDEX_FOR_TABWND: usize = 24;
/// `WSTR_CUSTMENU_HEAD_V2` (`CImpExpManager.cpp`): the version a `.mnu` file names in `[Info]`.
pub const MNU_VERSION: &str = "SakuraEditorMenu_Ver2";
const MNU_INFO_SECTION: &str = "Info";

/// One row of a custom menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomMenuItem {
    /// The Sakura function code. `0` (`F_0`) is a separator; so is a name that no function has
    /// (`F_DEFAULT`, which is also 0).
    pub function: u16,
    /// The access key (`m_nCustMenuItemKeyArr`); `None` for `'\0'`.
    pub key: Option<char>,
    /// The text of `nCMIF` that reading could not turn into a command (a plug-in command, a macro name that is
    /// not known), where `function` is 0 (`unreadable_text`). Sakura loses it on its next save; here it stays
    /// with the item, so that writing gives the same text wherever the item has moved. It counts only while
    /// `function` is 0: an item made into another command is written as that command.
    pub text: Option<String>,
}

impl CustomMenuItem {
    pub const SEPARATOR: Self = Self {
        function: 0,
        key: None,
        text: None,
    };

    /// A command of the function table, with no access key.
    pub fn command(function: u16, key: Option<char>) -> Self {
        Self {
            function,
            key,
            text: None,
        }
    }

    /// A separator: function 0 and no text that is kept. (An item that keeps a text is [`Self::is_unknown`].)
    pub fn is_separator(&self) -> bool {
        self.function == 0 && self.text.is_none()
    }

    /// An item whose text reading could not turn into a command, which is kept as it was.
    pub fn is_unknown(&self) -> bool {
        self.function == 0 && self.text.is_some()
    }

    /// The text `nCMIF` has for the item: the kept text, else the code or the name `name_of` gives.
    fn function_text(&self, name_of: Option<&dyn Fn(u16) -> Option<String>>) -> String {
        match &self.text {
            Some(text) if self.function == 0 => text.clone(),
            _ => name_of
                .and_then(|name_of| name_of(self.function))
                .unwrap_or_else(|| self.function.to_string()),
        }
    }
}

/// One custom menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomMenu {
    /// The name as set (`m_szCustMenuNameArr`); empty means the default name ([`CustomMenus::name`]).
    pub name: String,
    pub items: Vec<CustomMenuItem>,
    /// `m_bCustMenuPopupArr`: another menu that has this function shows it as a submenu.
    pub popup: bool,
}

impl CustomMenu {
    fn empty() -> Self {
        Self {
            name: String::new(),
            items: Vec::new(),
            popup: true,
        }
    }

    fn with_items(rows: &[(u16, char)]) -> Self {
        Self {
            items: rows
                .iter()
                .map(|&(function, key)| {
                    CustomMenuItem::command(function, (key != '\0').then_some(key))
                })
                .collect(),
            ..Self::empty()
        }
    }
}

/// `CShareData::InitPopupMenu`: `(function code, access key)`; code 0 is a separator. The comments name the
/// functions.
mod defaults {
    /// The two MATSU-only items of the default right-click menu, which follow `F_COPY_CRLF`.
    pub(super) const MATSU_COPIES: [(u16, char); 2] = [
        (32700, 'N'), // F_COPY_LF
        (32701, 'M'), // F_COPY_CR
    ];
    const AFTER_COPY_CRLF: u16 = 30603; // F_COPY_CRLF

    /// The six MATSU-only items that encode and decode the selection (version 2), a group of their own
    /// after 「すべて選択」. The keys are digits: Sakura's menu uses most letters.
    pub(super) const MATSU_ENCODINGS: [(u16, char); 6] = [
        (32704, '1'), // F_URL_ENCODE
        (32705, '2'), // F_URL_DECODE
        (32706, '3'), // F_HTML_ESCAPE
        (32707, '4'), // F_HTML_UNESCAPE
        (32708, '5'), // F_BASE64_ENCODE
        (32709, '6'), // F_BASE64_DECODE_TEXT
    ];
    const AFTER_SELECT_ALL: u16 = 30401; // F_SELECTALL

    /// The submenu of the one-liners (version 3, ADR-0029): `F_ONELINER_LIST` shows as the submenu 「ワンライナー」
    /// with the registered one-liners, the input dialog and the settings. It follows the encodings and decodings,
    /// as the next kind of processing of the selection. The key is a digit, as the encodings' are.
    pub(super) const MATSU_ONELINER: (u16, char) =
        (crate::settings::oneliner::F_ONELINER_LIST, '7');
    const AFTER_BASE64_DECODE_TEXT: u16 = 32709; // F_BASE64_DECODE_TEXT

    /// The submenu of sending to a generative AI (version 4, ADR-0035): `F_AI_PROMPT_LIST` shows as the submenu
    /// 「生成 AI」 with 「そのまま送る」 (the registered destinations), 「指示をつけて送る...」, the log and the
    /// settings. It follows the one-liners. The key is the next digit.
    pub(super) const MATSU_AI: (u16, char) = (crate::settings::ai::F_AI_PROMPT_LIST, '8');
    const AFTER_ONELINER: u16 = crate::settings::oneliner::F_ONELINER_LIST;

    /// Version 1 of MATSU's own items in a saved right-click menu: each of `MATSU_COPIES` that the menu lacks
    /// goes right after 「CRLF改行でコピー」 (or after the copy before it), with its access key unless another
    /// item has it. Nothing is added when the place is not in the menu or the menu is full.
    pub(super) fn add_matsu_copies(items: &mut Vec<super::CustomMenuItem>) {
        let mut after = AFTER_COPY_CRLF;
        for (function, key) in MATSU_COPIES {
            if items.iter().any(|item| item.function == function) {
                after = function;
                continue;
            }
            let Some(at) = items.iter().position(|item| item.function == after) else {
                continue;
            };
            if items.len() >= super::MAX_CUSTOM_MENU_ITEMS {
                continue;
            }
            let taken = items.iter().any(|item| item.key == Some(key));
            items.insert(
                at + 1,
                super::CustomMenuItem::command(function, (!taken).then_some(key)),
            );
            after = function;
        }
    }

    /// Version 2 of MATSU's own items in a saved right-click menu: the `MATSU_ENCODINGS` that the menu lacks
    /// go after 「すべて選択」, behind a separator of their own (the separator that follows 「すべて選択」 in
    /// Sakura's menu then ends the group). Nothing is added when the place is not in the menu or the group
    /// does not fit in the 48 items.
    pub(super) fn add_matsu_encodings(items: &mut Vec<super::CustomMenuItem>) {
        let missing: Vec<_> = MATSU_ENCODINGS
            .iter()
            .filter(|(function, _)| !items.iter().any(|item| item.function == *function))
            .collect();
        if missing.is_empty() {
            return;
        }
        let Some(at) = items
            .iter()
            .position(|item| item.function == AFTER_SELECT_ALL)
        else {
            return;
        };
        if items.len() + missing.len() + 1 > super::MAX_CUSTOM_MENU_ITEMS {
            return;
        }
        let mut added = vec![super::CustomMenuItem::SEPARATOR];
        for &&(function, key) in &missing {
            let taken = items.iter().any(|item| item.key == Some(key));
            added.push(super::CustomMenuItem::command(
                function,
                (!taken).then_some(key),
            ));
        }
        items.splice(at + 1..at + 1, added);
    }

    /// Version 3 of MATSU's own items in a saved right-click menu: the submenu of the one-liners goes right after
    /// 「Base64デコード」, the last of the encodings, unless the menu has it already. Nothing is added when that place
    /// is not in the menu (the version 2 items were removed or never added) or the menu is full.
    pub(super) fn add_matsu_oneliner(items: &mut Vec<super::CustomMenuItem>) {
        let (function, key) = MATSU_ONELINER;
        if items.iter().any(|item| item.function == function)
            || items.len() >= super::MAX_CUSTOM_MENU_ITEMS
        {
            return;
        }
        let Some(at) = items
            .iter()
            .position(|item| item.function == AFTER_BASE64_DECODE_TEXT)
        else {
            return;
        };
        let taken = items.iter().any(|item| item.key == Some(key));
        items.insert(
            at + 1,
            super::CustomMenuItem::command(function, (!taken).then_some(key)),
        );
    }

    /// Version 4 of MATSU's own items in a saved right-click menu: the submenu of sending to an AI goes right after
    /// the submenu of the one-liners, unless the menu has it already. Nothing is added when that place is not in the
    /// menu (the one-liners were removed, or never added) or the menu is full.
    pub(super) fn add_matsu_ai(items: &mut Vec<super::CustomMenuItem>) {
        let (function, key) = MATSU_AI;
        if items.iter().any(|item| item.function == function)
            || items.len() >= super::MAX_CUSTOM_MENU_ITEMS
        {
            return;
        }
        let Some(at) = items
            .iter()
            .position(|item| item.function == AFTER_ONELINER)
        else {
            return;
        };
        let taken = items.iter().any(|item| item.key == Some(key));
        items.insert(
            at + 1,
            super::CustomMenuItem::command(function, (!taken).then_some(key)),
        );
    }

    /// Sakura's right-click menu with `MATSU_COPIES` right after 「CRLF改行でコピー」, and `MATSU_ENCODINGS`
    /// after 「すべて選択」, and the submenus of the one-liners and of sending to an AI after them. N and M are free in it, and so are the digits.
    pub(super) fn right_click_with_matsu_items() -> Vec<(u16, char)> {
        let mut items = RIGHT_CLICK.to_vec();
        let at = items
            .iter()
            .position(|&(function, _)| function == AFTER_COPY_CRLF)
            .expect("Sakura's right-click menu has F_COPY_CRLF")
            + 1;
        items.splice(at..at, MATSU_COPIES);
        let at = items
            .iter()
            .position(|&(function, _)| function == AFTER_SELECT_ALL)
            .expect("Sakura's right-click menu has F_SELECTALL")
            + 1;
        items.splice(at..at, std::iter::once((0, '\0')).chain(MATSU_ENCODINGS));
        let at = items
            .iter()
            .position(|&(function, _)| function == AFTER_BASE64_DECODE_TEXT)
            .expect("the encodings were just added")
            + 1;
        items.insert(at, MATSU_ONELINER);
        items.insert(at + 1, MATSU_AI);
        items
    }

    /// The right-click menu (custom menu 0), as Sakura has it.
    pub(super) const RIGHT_CLICK: &[(u16, char)] = &[
        (30210, 'U'),  // F_UNDO
        (30211, 'R'),  // F_REDO
        (0, '\0'),     // F_0
        (30601, 'T'),  // F_CUT
        (30602, 'C'),  // F_COPY
        (30604, 'P'),  // F_PASTE
        (30221, 'D'),  // F_DELETE
        (0, '\0'),     // F_0
        (30603, 'L'),  // F_COPY_CRLF
        (30608, 'H'),  // F_COPY_ADDCRLF
        (30605, 'X'),  // F_PASTEBOX
        (0, '\0'),     // F_0
        (30401, 'A'),  // F_SELECTALL
        (0, '\0'),     // F_0
        (30940, 'G'),  // F_TAGJUMP
        (30941, 'B'),  // F_TAGJUMPBACK
        (0, '\0'),     // F_0
        (30610, '@'),  // F_COPYLINES
        (30611, '.'),  // F_COPYLINESASPASSAGE
        (0, '\0'),     // F_0
        (30622, 'F'),  // F_COPYFNAME
        (30620, '\\'), // F_COPYPATH
        (30631, 'O'),  // F_COPYDIRPATH
        (0, '\0'),     // F_0
        (30196, 'E'),  // F_OPEN_FOLDER_IN_EXPLORER
        (30197, 'W'),  // F_OPEN_COMMAND_PROMPT
        (30198, 'w'),  // F_OPEN_COMMAND_PROMPT_AS_ADMIN
        (31456, 'P'),  // F_OPEN_POWERSHELL
        (31457, 'p'),  // F_OPEN_POWERSHELL_AS_ADMIN
        (30190, 'F'),  // F_PROPERTY_FILE
    ];

    /// Custom menu 1.
    pub(super) const MENU_1: &[(u16, char)] = &[
        (30102, 'O'), // F_FILEOPEN
        (30103, 'S'), // F_FILESAVE
        (31340, 'N'), // F_NEXTWINDOW
        (30800, 'L'), // F_TOLOWER
        (30801, 'U'), // F_TOUPPER
        (0, '\0'),    // F_0
        (31320, 'C'), // F_WINCLOSE
    ];

    /// The tab menu (custom menu 24).
    pub(super) const TAB: &[(u16, char)] = &[
        (30103, 'S'),  // F_FILESAVE
        (30104, 'A'),  // F_FILESAVEAS_DIALOG
        (30105, 'R'),  // F_FILECLOSE
        (30107, 'L'),  // F_FILECLOSE_OPEN
        (31320, 'C'),  // F_WINCLOSE
        (30119, 'W'),  // F_FILE_REOPEN
        (0, '\0'),     // F_0
        (30622, 'F'),  // F_COPYFNAME
        (30620, '\0'), // F_COPYPATH
        (30631, '\0'), // F_COPYDIRPATH
        (0, '\0'),     // F_0
        (30196, 'F'),  // F_OPEN_FOLDER_IN_EXPLORER
        (30197, 'W'),  // F_OPEN_COMMAND_PROMPT
        (30198, 'w'),  // F_OPEN_COMMAND_PROMPT_AS_ADMIN
        (31456, 'P'),  // F_OPEN_POWERSHELL
        (31457, 'p'),  // F_OPEN_POWERSHELL_AS_ADMIN
        (0, '\0'),     // F_0
        (31380, 'G'),  // F_GROUPCLOSE
        (31388, 'O'),  // F_TAB_CLOSEOTHER
        (31389, 'H'),  // F_TAB_CLOSELEFT
        (31390, 'M'),  // F_TAB_CLOSERIGHT
        (0, '\0'),     // F_0
        (31383, '0'),  // F_TAB_MOVERIGHT
        (31384, '1'),  // F_TAB_MOVELEFT
        (31385, 'E'),  // F_TAB_SEPARATE
        (31386, 'X'),  // F_TAB_JOINTNEXT
        (31387, 'V'),  // F_TAB_JOINTPREV
    ];
}

/// The 25 custom menus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomMenus {
    menus: Vec<CustomMenu>,
}

impl Default for CustomMenus {
    /// Sakura's defaults (`CShareData::Init` and `InitPopupMenu`): the right-click menu, custom menu 1 and
    /// the tab menu have items; the others are empty. The one difference is in the right-click menu: the
    /// MATSU-only copies with LF and with CR (`F_COPY_LF`, `F_COPY_CR`) follow 「CRLF改行でコピー」, and the six
    /// encodings and decodings of the selection follow 「すべて選択」 (`defaults::right_click_with_matsu_items`).
    fn default() -> Self {
        let mut menus = vec![CustomMenu::empty(); MAX_CUSTOM_MENU];
        menus[INDEX_FOR_RBUTTONUP] =
            CustomMenu::with_items(&defaults::right_click_with_matsu_items());
        menus[1] = CustomMenu::with_items(defaults::MENU_1);
        menus[INDEX_FOR_TABWND] = CustomMenu::with_items(defaults::TAB);
        Self { menus }
    }
}

/// `TryParse<KEYCODE>`: the first character, which must be ASCII; an empty value is "no key".
fn parse_key(value: &str) -> Option<Option<char>> {
    match value.chars().next() {
        None => Some(None),
        Some(c) if c.is_ascii() => Some((c != '\0').then_some(c)),
        Some(_) => None,
    }
}

/// `GetFunctionStrToFunctionCode` (`CShareData_IO.cpp`): a number of one or two digits is the code itself;
/// a name with a `/` is a plug-in command and anything else is a macro name, which `by_name` turns into a
/// code (it knows the plug-in commands that are loaded). A name that is unknown gives 0 (`F_DEFAULT`), a
/// separator.
pub(super) fn parse_function(value: &str, by_name: &dyn Fn(&str) -> Option<u16>) -> u16 {
    let bytes = value.as_bytes();
    let is_digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    if value.contains('/') {
        by_name(value).unwrap_or(0)
    } else if is_digit(0) && (bytes.len() == 1 || is_digit(1)) {
        // `_wtol`
        parse_long(value)
            .and_then(|n| u16::try_from(n).ok())
            .unwrap_or(0)
    } else {
        by_name(value).unwrap_or(0)
    }
}

/// The text of a function that [`parse_function`] gave 0 for although it is not the number 0 (a plug-in
/// command, a macro name that `by_name` does not know): the text itself, which the menu keeps. `None` for a
/// text that is read as the code it names (a number is, even `0`) and for an empty one.
pub(super) fn unreadable_text(
    value: &str,
    by_name: &dyn Fn(&str) -> Option<u16>,
) -> Option<String> {
    let bytes = value.as_bytes();
    let is_digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let is_number = !value.contains('/') && is_digit(0) && (bytes.len() == 1 || is_digit(1));
    (!value.is_empty() && !is_number && parse_function(value, by_name) == 0)
        .then(|| value.to_owned())
}

/// Cuts `name` to `MAX_CUSTOM_MENU_NAME_LEN` UTF-16 units (the size of the buffer).
fn cut_name(name: &str) -> String {
    let mut units = 0;
    name.chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= MAX_CUSTOM_MENU_NAME_LEN
        })
        .collect()
}

impl CustomMenus {
    /// Reads `[CustMenu]` over the defaults (`CShareData_IO::IO_CustMenu` in reading mode). `by_name` gives the
    /// code of a macro name (`nCMIF` may hold a name such as `Undo` instead of a number); `matsu-config` does not
    /// know the function table.
    ///
    /// An entry that is missing keeps its default. A function that is not a number or a known name is 0 (a
    /// separator), as `F_DEFAULT` is in Sakura. The number of items is cut to 0..=48. A key that is not ASCII
    /// is ignored.
    ///
    /// A saved right-click menu whose MATSU version ([`MATSU_VERSION_KEY`]) is older than the current one
    /// (or has none) gets MATSU's own items that it lacks, once ([`CustomMenus::read_raw`] does not).
    pub fn from_profile(profile: &Profile, by_name: &dyn Fn(&str) -> Option<u16>) -> Self {
        let mut all = Self::read_raw(profile, by_name);
        let version = profile.get_i32(SECTION, MATSU_VERSION_KEY).unwrap_or(0);
        let right_click = &mut all.menus[INDEX_FOR_RBUTTONUP].items;
        if version < 1 {
            defaults::add_matsu_copies(right_click);
        }
        if version < 2 {
            defaults::add_matsu_encodings(right_click);
        }
        if version < 3 {
            defaults::add_matsu_oneliner(right_click);
        }
        if version < 4 {
            defaults::add_matsu_ai(right_click);
        }
        all
    }

    /// The menus as the file holds them, without the items that MATSU added after the file was saved.
    pub fn read_raw(profile: &Profile, by_name: &dyn Fn(&str) -> Option<u16>) -> Self {
        let mut all = Self::default();
        // A file that has the right-click menu (`nCMIN[00]`) was written by Sakura or by MATSU before the
        // copies were added to the default: items it does not list are Sakura's own, not shifted by the two
        // new ones. A file without it gets MATSU's default.
        if profile
            .get_i32(SECTION, &format!("nCMIN[{INDEX_FOR_RBUTTONUP:02}]"))
            .is_some()
        {
            all.menus[INDEX_FOR_RBUTTONUP] = CustomMenu::with_items(defaults::RIGHT_CLICK);
        }
        all.read_over(profile, by_name);
        all
    }

    /// `IO_CustMenu` in reading mode: what `profile` has replaces what `self` has; the rest stays.
    fn read_over(&mut self, profile: &Profile, by_name: &dyn Fn(&str) -> Option<u16>) {
        for (i, menu) in self.menus.iter_mut().enumerate() {
            if let Some(name) = profile.get_string(SECTION, &format!("szCMN[{i:02}]")) {
                menu.name = cut_name(&name);
            }
            if let Some(popup) = profile
                .get(SECTION, &format!("bCMPOP[{i:02}]"))
                .and_then(parse_bool)
            {
                menu.popup = popup;
            }
            let count =
                profile
                    .get_i32(SECTION, &format!("nCMIN[{i:02}]"))
                    .map_or(menu.items.len(), |n| {
                        usize::try_from(n.max(0))
                            .unwrap_or(0)
                            .min(MAX_CUSTOM_MENU_ITEMS)
                    });
            menu.items.resize(count, CustomMenuItem::SEPARATOR);
            for (j, item) in menu.items.iter_mut().enumerate() {
                if let Some(value) = profile.get(SECTION, &format!("nCMIF[{i:02}][{j:02}]")) {
                    item.function = parse_function(value, by_name);
                    item.text = unreadable_text(value, by_name);
                }
                if let Some(key) = profile
                    .get(SECTION, &format!("nCMIK[{i:02}][{j:02}]"))
                    .and_then(parse_key)
                {
                    item.key = key;
                }
            }
        }
    }

    /// The menus as the common settings edit them: `menus` are menus 0 and up; missing ones are empty menus with the
    /// default name, extra ones are dropped. A name is cut to its limit and a menu to its 48 items, as reading does.
    pub fn from_menus(menus: impl IntoIterator<Item = CustomMenu>) -> Self {
        let mut menus: Vec<CustomMenu> = menus.into_iter().take(MAX_CUSTOM_MENU).collect();
        menus.resize(MAX_CUSTOM_MENU, CustomMenu::empty());
        for menu in &mut menus {
            menu.name = cut_name(&menu.name);
            menu.items.truncate(MAX_CUSTOM_MENU_ITEMS);
        }
        Self { menus }
    }

    /// All 25 menus in order.
    pub fn menus(&self) -> &[CustomMenu] {
        &self.menus
    }

    /// `IO_CustMenu` in writing mode: every name, flag and item of the 25 menus, over what `profile` has. The
    /// rest of the file stays. An item is written as its code, or as the name `name_of` gives for it
    /// (`bOutCmdName`, which the `.mnu` files use); keys of items that are gone are removed.
    ///
    /// `previous` is what reading the file gave before: a menu equal to its previous one is not written, and an
    /// item equal to the previous item at its place keeps the text the file has. That text may be one that reading
    /// turns into a separator (a plug-in command, a macro name MATSU does not know), which writing the item
    /// would lose.
    pub fn write_to_profile(
        &self,
        profile: &mut Profile,
        name_of: Option<&dyn Fn(u16) -> Option<String>>,
        previous: Option<&CustomMenus>,
    ) -> Result<(), ProfileError> {
        for (i, menu) in self.menus.iter().enumerate() {
            let before = previous.and_then(|p| p.menus.get(i));
            if before == Some(menu) {
                continue;
            }
            // Reading takes MATSU's default for the right-click menu while the file has no `nCMIN[00]`, and
            // Sakura's once it has: writing the count must therefore write every item the file does not list,
            // or the items left out would change their meaning on the next read. Items the file lists and that
            // did not change keep their text.
            let materialize = i == INDEX_FOR_RBUTTONUP
                && profile
                    .get_i32(SECTION, &format!("nCMIN[{i:02}]"))
                    .is_none();
            profile.set(SECTION, &format!("szCMN[{i:02}]"), &menu.name)?;
            profile.set(
                SECTION,
                &format!("bCMPOP[{i:02}]"),
                if menu.popup { "1" } else { "0" },
            )?;
            profile.set(
                SECTION,
                &format!("nCMIN[{i:02}]"),
                &menu.items.len().to_string(),
            )?;
            for (j, item) in menu.items.iter().enumerate() {
                let function_key = format!("nCMIF[{i:02}][{j:02}]");
                let access_key = format!("nCMIK[{i:02}][{j:02}]");
                let changed = before.and_then(|b| b.items.get(j)) != Some(item);
                // An unchanged item keeps what the file has, except the parts it does not have when the
                // count is being added (see `materialize`).
                if changed || (materialize && profile.get(SECTION, &function_key).is_none()) {
                    profile.set(SECTION, &function_key, &item.function_text(name_of))?;
                }
                if changed
                    || (materialize
                        && profile
                            .get(SECTION, &access_key)
                            .and_then(parse_key)
                            .is_none())
                {
                    let key = item.key.map(String::from).unwrap_or_default();
                    profile.set(SECTION, &access_key, &key)?;
                }
            }
            for j in menu.items.len()..MAX_CUSTOM_MENU_ITEMS {
                profile.remove(SECTION, &format!("nCMIF[{i:02}][{j:02}]"));
                profile.remove(SECTION, &format!("nCMIK[{i:02}][{j:02}]"));
            }
        }
        Ok(())
    }

    /// Writes the current MATSU version ([`MATSU_VERSION_KEY`]): the menus written to the file are the ones the
    /// user saw with MATSU's own items, so they are not added again. Call it after
    /// [`CustomMenus::write_to_profile`] writes the menus of the file's settings (not for a `.mnu` file).
    pub fn write_matsu_version(profile: &mut Profile) -> Result<(), ProfileError> {
        profile.set_i32(SECTION, MATSU_VERSION_KEY, MATSU_CURRENT_VERSION)
    }

    /// `CImpExpCustMenu::Export`: the contents of a `.mnu` file, a profile with the version in `[Info]`.
    pub fn export_profile(
        &self,
        name_of: &dyn Fn(u16) -> Option<String>,
    ) -> Result<Profile, ProfileError> {
        let mut profile = Profile::new();
        profile.set(MNU_INFO_SECTION, "MENU_VERSION", MNU_VERSION)?;
        profile.set(
            MNU_INFO_SECTION,
            "MAX_CUSTOM_MENU",
            &MAX_CUSTOM_MENU.to_string(),
        )?;
        self.write_to_profile(&mut profile, Some(name_of), None)?;
        Ok(profile)
    }

    /// `CImpExpCustMenu::Import`: reads a `.mnu` file over these menus (what the file does not have stays).
    /// Returns `false`, and changes nothing, when the file is not a menu file of this version.
    pub fn import_profile(
        &mut self,
        profile: &Profile,
        by_name: &dyn Fn(&str) -> Option<u16>,
    ) -> bool {
        if profile.get(MNU_INFO_SECTION, "MENU_VERSION") != Some(MNU_VERSION) {
            return false;
        }
        self.read_over(profile, by_name);
        true
    }

    /// The menu `index` (0 to 24), or `None` out of range.
    pub fn get(&self, index: usize) -> Option<&CustomMenu> {
        self.menus.get(index)
    }

    /// The name of menu `index` as the menus show it (`CFuncLookup::Custmenu2Name`): the name that is set,
    /// else the default of the string table (`STR_CUSTMENU_RIGHT_CLICK`, `STR_CUSTMENU_CUSTOM`,
    /// `STR_CUSTMENU_TAB`). `None` out of range.
    pub fn name(&self, index: usize) -> Option<String> {
        let menu = self.menus.get(index)?;
        if !menu.name.is_empty() {
            return Some(menu.name.clone());
        }
        Some(match index {
            INDEX_FOR_RBUTTONUP => tr!("menus-custom-right-click").to_owned(),
            INDEX_FOR_TABWND => tr!("menus-custom-tab").to_owned(),
            _ => tr!("menus-custom-numbered", number = index),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(name: &str) -> Option<u16> {
        match name {
            "Undo" => Some(30210),
            "FileOpen" => Some(30102),
            _ => None,
        }
    }

    fn read(text: &str) -> CustomMenus {
        CustomMenus::from_profile(&Profile::from_bytes(text.as_bytes()), &names)
    }

    #[test]
    fn the_defaults_are_sakuras() {
        let menus = CustomMenus::default();
        let counts: Vec<_> = (0..MAX_CUSTOM_MENU)
            .map(|i| menus.get(i).unwrap().items.len())
            .collect();
        // InitPopupMenu: 30 items in the right-click menu, 7 in custom menu 1, 27 in the tab menu.
        // MATSU's right-click menu has the two copies and the submenus of the one-liners and the AI on top of Sakura's 30 (see
        // `the_default_right_click_menu_is_sakuras_with_the_two_copies`).
        assert_eq!((counts[0], counts[1], counts[24]), (30 + 2 + 7 + 2, 7, 27));
        assert!(counts[2..24].iter().all(|&n| n == 0));
        let right = menus.get(0).unwrap();
        assert_eq!(right.items[0], CustomMenuItem::command(30210, Some('U')));
        assert!(right.items[2].is_separator());
        assert!(
            (0..MAX_CUSTOM_MENU).all(|i| menus.get(i).unwrap().popup),
            "bCMPOP defaults to true"
        );
        assert!(menus.get(25).is_none());
    }

    /// The one difference of MATSU's default menus from Sakura's: LF and CR copies after the CRLF copy.
    #[test]
    fn the_default_right_click_menu_is_sakuras_with_the_two_copies() {
        let item = |(function, key): (u16, char)| {
            CustomMenuItem::command(function, (key != '\0').then_some(key))
        };
        let mut expected: Vec<_> = defaults::RIGHT_CLICK.iter().copied().map(item).collect();
        let crlf = expected.iter().position(|i| i.function == 30603).unwrap();
        assert_eq!(
            expected[crlf + 1].function,
            30608,
            "Sakura: ADDCRLF follows"
        );
        expected.insert(crlf + 1, CustomMenuItem::command(32700, Some('N')));
        expected.insert(crlf + 2, CustomMenuItem::command(32701, Some('M')));
        // The encodings and decodings: a separator and the six items after 「すべて選択」.
        let select_all = expected.iter().position(|i| i.function == 30401).unwrap();
        assert!(
            expected[select_all + 1].is_separator(),
            "Sakura: a separator follows"
        );
        let encodings = std::iter::once(CustomMenuItem::SEPARATOR).chain(
            [32704, 32705, 32706, 32707, 32708, 32709]
                .into_iter()
                .zip('1'..='6')
                .map(|(function, key)| CustomMenuItem::command(function, Some(key))),
        );
        expected.splice(select_all + 1..select_all + 1, encodings);
        // and the submenus of the one-liners (version 3) and of the AI (version 4) after the last of them
        let last = expected.iter().position(|i| i.function == 32709).unwrap();
        expected.insert(last + 1, CustomMenuItem::command(32761, Some('7')));
        expected.insert(last + 2, CustomMenuItem::command(32650, Some('8')));
        assert_eq!(CustomMenus::default().get(0).unwrap().items, expected);
        // Sakura's menu has no other N or M, and no digits.
        let keys: Vec<_> = defaults::RIGHT_CLICK.iter().map(|&(_, k)| k).collect();
        assert!(!keys.contains(&'N') && !keys.contains(&'M'));
        assert!(!keys.iter().any(char::is_ascii_digit));
        // The other default menus are Sakura's.
        let menus = CustomMenus::default();
        assert_eq!(menus.get(1).unwrap().items.len(), defaults::MENU_1.len());
        assert_eq!(menus.get(24).unwrap().items.len(), defaults::TAB.len());
    }

    #[test]
    fn a_file_with_the_right_click_menu_keeps_sakuras_items_where_it_lists_none() {
        // 30 items counted, one listed: the rest are Sakura's own defaults, not shifted by the two new ones.
        let menus = read("[CustMenu]\nnMatsuCustomMenuVer=2\nnCMIN[00]=30\nnCMIF[00][00]=30102\n");
        let sakura: Vec<_> = defaults::RIGHT_CLICK.iter().map(|&(f, _)| f).collect();
        let got: Vec<_> = menus
            .get(0)
            .unwrap()
            .items
            .iter()
            .map(|i| i.function)
            .collect();
        assert_eq!(got[0], 30102);
        assert_eq!(got[1..], sakura[1..]);
        // A file with other menus only gets MATSU's default.
        let menus = read("[CustMenu]\nnCMIN[02]=1\n");
        assert_eq!(menus.get(0), CustomMenus::default().get(0));
        assert_eq!(menus.get(0).unwrap().items.len(), 33 + 8);
    }

    #[test]
    fn changing_the_right_click_menu_in_a_file_without_it_writes_every_item() {
        // Rename the right-click menu only: the count is written, so the items must be written too.
        let mut profile = Profile::from_bytes(b"");
        let before = CustomMenus::from_profile(&profile, &names);
        let mut menus = before.menus().to_vec();
        menus[0].name = "Mine".to_owned();
        let after = CustomMenus::from_menus(menus);
        after
            .write_to_profile(&mut profile, None, Some(&before))
            .unwrap();
        let reread = CustomMenus::from_profile(&profile, &names);
        assert_eq!(reread, after);
        assert_eq!(reread.get(0).unwrap().items.len(), 33 + 8);
        // Writing again over the file that now has the menu writes no more than what changed.
        let mut third = reread.menus().to_vec();
        third[0].popup = false;
        let third = CustomMenus::from_menus(third);
        third
            .write_to_profile(&mut profile, None, Some(&reread))
            .unwrap();
        assert_eq!(CustomMenus::from_profile(&profile, &names), third);
        // An item the file lists, here one that reading cannot name, stays as it is.
        let mut sparse = Profile::from_bytes(b"[CustMenu]\nnCMIF[00][01]=SomePlugin\n");
        let before = CustomMenus::from_profile(&sparse, &names);
        let mut menus = before.menus().to_vec();
        menus[0].name = "Mine".to_owned();
        CustomMenus::from_menus(menus)
            .write_to_profile(&mut sparse, None, Some(&before))
            .unwrap();
        assert_eq!(sparse.get(SECTION, "nCMIF[00][01]"), Some("SomePlugin"));
        // A function without its access key gets the key it read as the default.
        let mut keyless = Profile::from_bytes(b"[CustMenu]\nnCMIF[00][09]=32700\n");
        let before = CustomMenus::from_profile(&keyless, &names);
        let mut menus = before.menus().to_vec();
        menus[0].name = "Mine".to_owned();
        let after = CustomMenus::from_menus(menus);
        after
            .write_to_profile(&mut keyless, None, Some(&before))
            .unwrap();
        assert_eq!(CustomMenus::from_profile(&keyless, &names), after);
        // The same for a key that reading ignores (not ASCII).
        let mut bad =
            Profile::from_bytes("[CustMenu]\nnCMIF[00][09]=32700\nnCMIK[00][09]=あ\n".as_bytes());
        let before = CustomMenus::from_profile(&bad, &names);
        let mut menus = before.menus().to_vec();
        menus[0].name = "Mine".to_owned();
        let after = CustomMenus::from_menus(menus);
        after
            .write_to_profile(&mut bad, None, Some(&before))
            .unwrap();
        assert_eq!(CustomMenus::from_profile(&bad, &names), after);
        assert_eq!(sparse.get_i32(SECTION, "nCMIN[00]"), Some(33 + 8));
    }

    #[test]
    fn default_names_follow_the_string_table() {
        let menus = CustomMenus::default();
        assert_eq!(menus.name(0).unwrap(), "右クリックメニュー");
        assert_eq!(menus.name(3).unwrap(), "メニュー3");
        assert_eq!(menus.name(24).unwrap(), "タブメニュー");
        assert!(menus.name(25).is_none());
    }

    #[test]
    fn no_section_means_the_defaults() {
        assert_eq!(read(""), CustomMenus::default());
    }

    #[test]
    fn a_section_replaces_what_it_names() {
        let menus = read(
            "[CustMenu]\nszCMN[02]=My menu\nbCMPOP[02]=0\nnCMIN[02]=3\nnCMIF[02][00]=30102\n\
             nCMIK[02][00]=O\nnCMIF[02][01]=Undo\nnCMIK[02][01]=\nnCMIF[02][02]=0\n",
        );
        let menu = menus.get(2).unwrap();
        assert_eq!(menu.name, "My menu");
        assert_eq!(menus.name(2).unwrap(), "My menu");
        assert!(!menu.popup);
        assert_eq!(
            menu.items,
            vec![
                CustomMenuItem::command(30102, Some('O')),
                CustomMenuItem::command(30210, None),
                CustomMenuItem::SEPARATOR,
            ]
        );
        // The others keep their defaults.
        assert_eq!(menus.get(0), CustomMenus::default().get(0));
    }

    #[test]
    fn a_shorter_count_cuts_the_default_items() {
        let menus = read("[CustMenu]\nnCMIN[00]=2\n");
        let right = menus.get(0).unwrap();
        assert_eq!(right.items.len(), 2);
        assert_eq!(right.items[1].function, 30211);
        let none = read("[CustMenu]\nnCMIN[00]=0\n");
        assert!(none.get(0).unwrap().items.is_empty());
        let negative = read("[CustMenu]\nnCMIN[00]=-5\n");
        assert!(negative.get(0).unwrap().items.is_empty());
    }

    #[test]
    fn the_count_is_limited_to_48() {
        let menus = read("[CustMenu]\nnCMIN[05]=500\nnCMIF[05][47]=30210\n");
        let menu = menus.get(5).unwrap();
        assert_eq!(menu.items.len(), MAX_CUSTOM_MENU_ITEMS);
        assert_eq!(menu.items[47].function, 30210);
    }

    #[test]
    fn a_function_is_a_number_a_known_name_or_a_separator() {
        assert_eq!(parse_function("30210", &names), 30210);
        assert_eq!(parse_function("7", &names), 7);
        assert_eq!(parse_function("Undo", &names), 30210);
        assert_eq!(parse_function("NoSuchMacro", &names), 0);
        assert_eq!(parse_function("vendor/plugin", &names), 0);
        assert_eq!(parse_function("", &names), 0);
        // Out of the range of a function code.
        assert_eq!(parse_function("99999999", &names), 0);
    }

    #[test]
    fn a_key_is_one_ascii_character() {
        assert_eq!(parse_key(""), Some(None));
        assert_eq!(parse_key("U"), Some(Some('U')));
        assert_eq!(parse_key("\\"), Some(Some('\\')));
        assert_eq!(parse_key("あ"), None);
        let menus = read("[CustMenu]\nnCMIK[00][00]=あ\nnCMIK[00][01]=\n");
        let right = menus.get(0).unwrap();
        assert_eq!(
            right.items[0].key,
            Some('U'),
            "a non-ASCII key keeps the default"
        );
        assert_eq!(right.items[1].key, None, "an empty key is none");
    }

    #[test]
    fn a_name_is_cut_to_32_units() {
        let long = "あ".repeat(40);
        let menus = read(&format!("[CustMenu]\nszCMN[03]={long}\n"));
        assert_eq!(menus.get(3).unwrap().name.chars().count(), 32);
        // An empty name is the default name.
        let menus = read("[CustMenu]\nszCMN[03]=\n");
        assert_eq!(menus.name(3).unwrap(), "メニュー3");
    }

    #[test]
    fn the_reading_leaves_the_file_as_it_is() {
        let text = "[CustMenu]\nszCMN[01]=Mine\n";
        let profile = Profile::from_bytes(text.as_bytes());
        let _ = CustomMenus::from_profile(&profile, &names);
        assert_eq!(profile.to_bytes(), text.as_bytes());
    }

    fn name_of(code: u16) -> Option<String> {
        (code == 30210).then(|| "Undo".to_owned())
    }

    #[test]
    fn written_menus_read_back_and_the_rest_of_the_file_stays() {
        let mut menus = CustomMenus::default().menus().to_vec();
        menus[2] = CustomMenu {
            name: "あ名前".to_owned(),
            items: vec![
                CustomMenuItem::command(30210, Some('U')),
                CustomMenuItem::SEPARATOR,
            ],
            popup: false,
        };
        let menus = CustomMenus::from_menus(menus);
        let mut profile = Profile::from_bytes(
            b"[Other]\nx=1\n[CustMenu]\nnCMIN[02]=5\nnCMIF[02][04]=7\nnCMIK[02][04]=Z\n",
        );
        menus.write_to_profile(&mut profile, None, None).unwrap();
        assert_eq!(profile.get("Other", "x"), Some("1"));
        assert_eq!(profile.get(SECTION, "nCMIN[02]"), Some("2"));
        assert_eq!(profile.get(SECTION, "nCMIF[02][00]"), Some("30210"));
        assert_eq!(profile.get(SECTION, "nCMIK[02][01]"), Some(""));
        assert_eq!(profile.get(SECTION, "nCMIF[02][04]"), None, "left over");
        assert_eq!(profile.get(SECTION, "bCMPOP[02]"), Some("0"));
        assert_eq!(CustomMenus::from_profile(&profile, &names), menus);
    }

    #[test]
    fn from_menus_pads_cuts_and_limits() {
        let long = CustomMenu {
            name: "あ".repeat(40),
            items: vec![CustomMenuItem::SEPARATOR; 60],
            popup: true,
        };
        let menus = CustomMenus::from_menus(vec![long]);
        assert_eq!(menus.menus().len(), MAX_CUSTOM_MENU);
        assert_eq!(menus.get(0).unwrap().name.chars().count(), 32);
        assert_eq!(menus.get(0).unwrap().items.len(), MAX_CUSTOM_MENU_ITEMS);
        assert!(menus.get(1).unwrap().items.is_empty());
        assert_eq!(menus.name(1).unwrap(), "メニュー1");
    }

    #[test]
    fn a_mnu_file_has_the_version_and_names_for_the_functions() {
        let menus = CustomMenus::default();
        let file = menus.export_profile(&name_of).unwrap();
        assert_eq!(file.get("Info", "MENU_VERSION"), Some(MNU_VERSION));
        assert_eq!(file.get("Info", "MAX_CUSTOM_MENU"), Some("25"));
        // The right-click menu starts with F_UNDO, which has a name here; F_REDO does not.
        assert_eq!(file.get(SECTION, "nCMIF[00][00]"), Some("Undo"));
        assert_eq!(file.get(SECTION, "nCMIF[00][01]"), Some("30211"));
        let mut other = CustomMenus::from_menus(vec![]);
        assert!(other.import_profile(&file, &names));
        assert_eq!(other.get(0).unwrap().items, menus.get(0).unwrap().items);
    }

    #[test]
    fn an_import_keeps_what_the_file_lacks_and_refuses_another_version() {
        let mut menus = CustomMenus::default();
        let file = Profile::from_bytes(
            b"[Info]\nMENU_VERSION=SakuraEditorMenu_Ver2\n[CustMenu]\nszCMN[01]=Imported\n",
        );
        assert!(menus.import_profile(&file, &names));
        assert_eq!(menus.name(1).unwrap(), "Imported");
        assert_eq!(menus.get(1).unwrap().items.len(), 7, "items stay");
        let before = menus.clone();
        let wrong = Profile::from_bytes(b"[Info]\nMENU_VERSION=Other\n[CustMenu]\nszCMN[01]=X\n");
        assert!(!menus.import_profile(&wrong, &names));
        assert!(!menus.import_profile(&Profile::from_bytes(b"[CustMenu]\nszCMN[01]=X\n"), &names));
        assert_eq!(menus, before);
    }

    fn right_click_functions(menus: &CustomMenus) -> Vec<u16> {
        menus
            .get(0)
            .unwrap()
            .items
            .iter()
            .map(|i| i.function)
            .collect()
    }

    /// The right-click menu as Sakura and MATSU 0.5.2 or before saved it: all the items of Sakura's, no MATSU
    /// version.
    fn old_right_click_file() -> String {
        let mut text = String::from("[CustMenu]\nnCMIN[00]=30\n");
        for (j, (function, key)) in defaults::RIGHT_CLICK.iter().enumerate() {
            text += &format!("nCMIF[00][{j:02}]={function}\nnCMIK[00][{j:02}]={key}\n");
        }
        text
    }

    #[test]
    fn a_right_click_menu_saved_before_the_copies_gets_them_once_after_the_crlf_copy() {
        let menus = read(&old_right_click_file());
        let mut expected: Vec<_> = defaults::RIGHT_CLICK.iter().map(|&(f, _)| f).collect();
        let at = expected.iter().position(|&f| f == 30603).unwrap() + 1;
        expected.splice(at..at, [32700, 32701]);
        // Version 2's items come too: the file has no MATSU version at all.
        let select_all = expected.iter().position(|&f| f == 30401).unwrap() + 1;
        expected.splice(
            select_all..select_all,
            [0, 32704, 32705, 32706, 32707, 32708, 32709, 32761, 32650],
        );
        assert_eq!(right_click_functions(&menus), expected);
        let items = &menus.get(0).unwrap().items;
        assert_eq!(items[at].key, Some('N'));
        assert_eq!(items[at + 1].key, Some('M'));
    }

    /// The right-click menu of MATSU 0.9.2 or before: Sakura's items and the two copies, MATSU version 1.
    fn version_1_right_click_file() -> String {
        let mut text = String::from("[CustMenu]\nnMatsuCustomMenuVer=1\nnCMIN[00]=32\n");
        let mut items = defaults::RIGHT_CLICK.to_vec();
        let at = items.iter().position(|&(f, _)| f == 30603).unwrap() + 1;
        items.splice(at..at, defaults::MATSU_COPIES);
        for (j, (function, key)) in items.iter().enumerate() {
            text += &format!("nCMIF[00][{j:02}]={function}\nnCMIK[00][{j:02}]={key}\n");
        }
        text
    }

    #[test]
    fn a_right_click_menu_of_matsu_version_1_gets_the_encodings_once_after_select_all() {
        let menus = read(&version_1_right_click_file());
        let functions = right_click_functions(&menus);
        let select_all = functions.iter().position(|&f| f == 30401).unwrap();
        assert_eq!(
            functions[select_all..select_all + 11],
            [
                30401, 0, 32704, 32705, 32706, 32707, 32708, 32709, 32761, 32650, 0
            ],
            "a group of its own, ended by the separator that Sakura has after the selection"
        );
        assert_eq!(functions.len(), 33 + 8);
        let items = &menus.get(0).unwrap().items;
        let keys: Vec<_> = items[select_all + 2..select_all + 8]
            .iter()
            .map(|i| i.key)
            .collect();
        assert_eq!(keys, "123456".chars().map(Some).collect::<Vec<_>>());
        // The copies were not added again.
        assert_eq!(functions.iter().filter(|&&f| f == 32700).count(), 1);
        // What was written has the version, and reading it gives the same menus.
        let mut file = Profile::from_bytes(version_1_right_click_file().as_bytes());
        let before = CustomMenus::read_raw(&file, &names);
        menus
            .write_to_profile(&mut file, None, Some(&before))
            .unwrap();
        CustomMenus::write_matsu_version(&mut file).unwrap();
        assert_eq!(CustomMenus::from_profile(&file, &names), menus);
    }

    #[test]
    fn a_right_click_menu_of_matsu_version_2_is_not_given_the_encodings_back() {
        let text =
            version_1_right_click_file().replace("nMatsuCustomMenuVer=1", "nMatsuCustomMenuVer=2");
        let functions = right_click_functions(&read(&text));
        assert_eq!(functions.len(), 32);
        assert!(!functions.contains(&32704));
    }

    #[test]
    fn the_encodings_a_right_click_menu_already_has_are_not_doubled_and_keys_taken_are_left() {
        let text = "[CustMenu]\nnMatsuCustomMenuVer=1\nnCMIN[00]=3\nnCMIF[00][00]=30401\n\
             nCMIF[00][01]=32706\nnCMIF[00][02]=30604\nnCMIK[00][02]=2\n";
        let menus = read(text);
        assert_eq!(
            right_click_functions(&menus),
            [
                30401, 0, 32704, 32705, 32707, 32708, 32709, 32761, 32650, 32706, 30604
            ]
        );
        let items = &menus.get(0).unwrap().items;
        assert_eq!(items[3].key, None, "2 belongs to another item");
        assert_eq!(items[2].key, Some('1'));
    }

    #[test]
    fn a_right_click_menu_without_select_all_or_room_is_left_alone_by_version_2() {
        let menus = read("[CustMenu]\nnMatsuCustomMenuVer=1\nnCMIN[00]=1\nnCMIF[00][00]=30604\n");
        assert_eq!(right_click_functions(&menus), [30604]);
        // 48 items: 41 would be needed with the group, and 7 more do not fit.
        let mut text =
            String::from("[CustMenu]\nnMatsuCustomMenuVer=1\nnCMIN[00]=48\nnCMIF[00][00]=30401\n");
        for j in 1..48 {
            text += &format!("nCMIF[00][{j:02}]=30604\n");
        }
        assert_eq!(right_click_functions(&read(&text)).len(), 48);
    }

    #[test]
    fn a_right_click_menu_saved_with_the_matsu_version_is_not_given_the_copies_back() {
        let text = format!("{}nMatsuCustomMenuVer=2\n", old_right_click_file());
        let sakura: Vec<_> = defaults::RIGHT_CLICK.iter().map(|&(f, _)| f).collect();
        assert_eq!(right_click_functions(&read(&text)), sakura);
    }

    #[test]
    fn the_copies_a_right_click_menu_already_has_are_not_doubled() {
        let text = "[CustMenu]\nnCMIN[00]=3\nnCMIF[00][00]=32701\nnCMIF[00][01]=30603\nnCMIF[00][02]=30604\n";
        let once = read(text);
        // 32701 is there; 32700 follows 30603 (the item it follows is there).
        assert_eq!(right_click_functions(&once), [32701, 30603, 32700, 30604]);
        // Reading what was written gives the same menus.
        let mut file = Profile::from_bytes(text.as_bytes());
        let before = CustomMenus::read_raw(&file, &names);
        once.write_to_profile(&mut file, None, Some(&before))
            .unwrap();
        CustomMenus::write_matsu_version(&mut file).unwrap();
        assert_eq!(CustomMenus::from_profile(&file, &names), once);
        assert_eq!(file.get(SECTION, MATSU_VERSION_KEY), Some("4"));
    }

    #[test]
    fn a_right_click_menu_without_the_place_of_the_copies_is_left_alone() {
        let menus = read("[CustMenu]\nnCMIN[00]=1\nnCMIF[00][00]=30604\n");
        assert_eq!(right_click_functions(&menus), [30604]);
    }

    /// The right-click menu of MATSU 0.16 or before: everything of version 3, no submenu of sending to an AI.
    fn version_3_right_click_file(keep: impl Fn(u16) -> bool) -> String {
        let mut items = defaults::right_click_with_matsu_items();
        items.retain(|&(function, _)| function != defaults::MATSU_AI.0 && keep(function));
        let mut text = format!(
            "[CustMenu]\nnMatsuCustomMenuVer=3\nnCMIN[00]={}\n",
            items.len()
        );
        for (j, (function, key)) in items.iter().enumerate() {
            text += &format!("nCMIF[00][{j:02}]={function}\nnCMIK[00][{j:02}]={key}\n");
        }
        text
    }

    #[test]
    fn a_right_click_menu_of_matsu_version_3_gets_the_ai_submenu_once_after_the_oneliners() {
        let menus = read(&version_3_right_click_file(|_| true));
        let functions = right_click_functions(&menus);
        let at = functions.iter().position(|&f| f == 32761).unwrap();
        assert_eq!(functions[at..at + 3], [32761, 32650, 0]);
        assert_eq!(functions.iter().filter(|&&f| f == 32650).count(), 1);
        assert_eq!(menus.get(0).unwrap().items[at + 1].key, Some('8'));
        assert_eq!(functions.len(), 33 + 8);
        // What was written has the version, and reading it gives the same menus.
        let mut file = Profile::from_bytes(version_3_right_click_file(|_| true).as_bytes());
        let before = CustomMenus::read_raw(&file, &names);
        menus
            .write_to_profile(&mut file, None, Some(&before))
            .unwrap();
        CustomMenus::write_matsu_version(&mut file).unwrap();
        assert_eq!(file.get(SECTION, MATSU_VERSION_KEY), Some("4"));
        assert_eq!(CustomMenus::from_profile(&file, &names), menus);
    }

    #[test]
    fn the_ai_submenu_is_not_given_back_after_the_user_removed_it() {
        // saved with version 4 and without the submenu: the user took it out
        let text = version_3_right_click_file(|_| true).replace("Ver=3", "Ver=4");
        let functions = right_click_functions(&read(&text));
        assert!(!functions.contains(&32650));
        assert!(functions.contains(&32761));
    }

    #[test]
    fn a_menu_without_the_oneliners_or_room_or_with_the_key_taken_is_handled_by_version_4() {
        // the one-liners were removed: the place is gone, nothing is added
        let none = read(&version_3_right_click_file(|f| f != 32761));
        assert!(!right_click_functions(&none).contains(&32650));
        // 48 items: no room
        let mut text =
            String::from("[CustMenu]\nnMatsuCustomMenuVer=3\nnCMIN[00]=48\nnCMIF[00][00]=32761\n");
        for j in 1..48 {
            text += &format!("nCMIF[00][{j:02}]=30604\n");
        }
        assert!(!right_click_functions(&read(&text)).contains(&32650));
        // the access key 8 belongs to another item: the submenu comes without a key
        let text = "[CustMenu]\nnMatsuCustomMenuVer=3\nnCMIN[00]=2\nnCMIF[00][00]=32761\n\
                    nCMIF[00][01]=30604\nnCMIK[00][01]=8\n";
        let menus = read(text);
        assert_eq!(right_click_functions(&menus), [32761, 32650, 30604]);
        assert_eq!(menus.get(0).unwrap().items[1].key, None);
        // a menu that has the submenu already is not given a second one
        let text = "[CustMenu]\nnMatsuCustomMenuVer=3\nnCMIN[00]=2\nnCMIF[00][00]=32650\n\
                    nCMIF[00][01]=32761\n";
        assert_eq!(right_click_functions(&read(text)), [32650, 32761]);
    }

    #[test]
    fn a_file_without_the_right_click_menu_has_the_default_with_the_ai_submenu() {
        let menus = read("[CustMenu]\nnCMIN[02]=1\n");
        let functions = right_click_functions(&menus);
        assert_eq!(functions.iter().filter(|&&f| f == 32650).count(), 1);
        assert_eq!(MATSU_CURRENT_VERSION, 4);
    }
}
