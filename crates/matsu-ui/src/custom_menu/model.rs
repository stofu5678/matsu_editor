// Ported from Sakura Editor and modified for MATSU Editor (Rust rewrite, changed from the C++ original).
//
// Original files:
//   sakura_core/view/CEditView.cpp (CreatePopUpMenuSub), sakura_core/window/CEditWnd.cpp (InitMenu_Function,
//   InitMenu_Special), sakura_core/func/CFuncLookup.cpp (Funccode2Name)
//
// Original copyright notices of those files:
//   Copyright (C) 1998-2001, Norio Nakatani
//   Copyright (C) 2000-2001, genta
//   Copyright (C) 2002, YAZAKI, genta, MIK
//   Copyright (C) 2006, fon, ryoji
//   Copyright (C) 2007, ryoji, Moca, genta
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

//! A custom menu as a model: the rows of `Entry` that the popup shows, with the same item states as the
//! main menu ([`crate::menu`]): the label with the access key, the shortcut from the key map, and whether
//! the function can run. The model knows nothing of GPUI.
//!
//! Sakura builds the popup in `CEditView::CreatePopUpMenuSub`:
//!
//! * a row with function 0 is a separator;
//! * a row that is the right-click menu or a custom menu is a submenu named after that menu (with the
//!   row's access key) when that menu's "popup" flag is set, and the menu is not already open above it
//!   (otherwise the row is a plain item that runs the function and so opens that menu);
//! * `F_ONELINER_LIST` (MATSU's own, ADR-0029) is the submenu 「ワンライナー」: the registered one-liners, a
//!   separator, 「ワンライナーを入力して実行...」 and 「ワンライナーの設定...」. The other lists are items
//!   in the place of their row, but this one is a submenu, because a custom menu nests only through another custom
//!   menu with its popup flag and the right-click menu must not use up one of the user's;
//! * `F_AI_PROMPT_LIST` (MATSU's own, ADR-0035) is the submenu 「生成 AI」, the same kind of row: the submenu 「そのまま送る」
//!   with the registered destinations, 「指示をつけて送る...」, a separator, 「AI ログを表示」 and 「生成 AI の設定...」;
//! * a row from the lists that Sakura fills in at run time (`F_SPECIAL_FIRST` to `F_SPECIAL_LAST`) is
//!   those items;
//! * any other row is an item named by `CFuncLookup::Funccode2Name`.

use matsu_commands::keymap::KeyMap;
use matsu_commands::sakura::{FUNCTIONS, FunctionKind};
use matsu_config::settings::CustomMenus;
use matsu_config::settings::ai::{AiDestinations, F_AI_ASK, F_AI_PROMPT_LIST, F_AI_SETTINGS};
use matsu_config::settings::custom_menu::INDEX_FOR_RBUTTONUP;
use matsu_config::settings::macros::RegisteredMacros;
use matsu_config::settings::oneliner::{
    F_AI_LOG_SHOW, F_ONELINER_DIALOG, F_ONELINER_LIST, F_ONELINER_SETTINGS, OneLiners,
};
use matsu_i18n::tr;

use crate::menu::{Available, Entry, Item, Lists, MenuAction};
use crate::menu_label::MenuLabel;

/// `F_MENU_RBUTTON`, the right-click menu.
pub(crate) const F_MENU_RBUTTON: u16 = 31580;
/// `F_CUSTMENU_BASE`: custom menu `n` is `F_CUSTMENU_BASE + n`.
pub(crate) const F_CUSTMENU_BASE: u16 = 31500;
/// `F_CUSTMENU_LAST` (`F_CUSTMENU_24`).
pub(crate) const F_CUSTMENU_LAST: u16 = 31524;
/// `F_CUSTMENU_LIST`, the row of the main menu that stands for the custom menus.
pub(crate) const F_CUSTMENU_LIST: u16 = 29004;

/// The custom menu that function `code` opens: 0 for `F_MENU_RBUTTON`, `n` for `F_CUSTMENU_n`.
pub(crate) fn menu_index(code: u16) -> Option<usize> {
    match code {
        F_MENU_RBUTTON => Some(INDEX_FOR_RBUTTONUP),
        F_CUSTMENU_BASE..=F_CUSTMENU_LAST if code > F_CUSTMENU_BASE => {
            Some(usize::from(code - F_CUSTMENU_BASE))
        }
        _ => None,
    }
}

/// The function that opens custom menu `index`.
pub(crate) fn menu_code(index: usize) -> u16 {
    match u16::try_from(index) {
        Ok(0) | Err(_) => F_MENU_RBUTTON,
        Ok(n) => F_CUSTMENU_BASE + n,
    }
}

fn is_special(code: u16) -> bool {
    FUNCTIONS
        .iter()
        .any(|f| f.code == code && f.kind == FunctionKind::MenuSpecial)
}

/// Everything the model needs besides the menu itself.
pub(crate) struct Context<'a> {
    pub menus: &'a CustomMenus,
    pub macros: &'a RegisteredMacros,
    /// The registered one-liners, which name `F_ONELINER_0` and on.
    pub oneliners: &'a OneLiners,
    /// The registered destinations of sending to a generative AI, which name `F_AI_PROMPT_0` and on.
    pub destinations: &'a AiDestinations,
    pub keymap: &'a KeyMap,
    pub available: &'a dyn Available,
    pub lists: &'a dyn Lists,
    /// 「アクセスキーを必ず( )付で表示」 (`bKeyParentheses`), which `CKeyBind::MakeMenuLabel` applies to
    /// every menu.
    pub parentheses: bool,
}

impl Context<'_> {
    /// `CFuncLookup::Funccode2Name`, for the codes a custom menu can hold.
    fn function_name(&self, code: u16) -> String {
        crate::func_name::funccode_to_name_with(
            code,
            self.menus,
            self.macros,
            self.oneliners,
            self.destinations,
        )
    }

    /// Whether the function can run: a function without a command is grayed out, and so is a row that
    /// opens a menu with no items (`InitMenu_Function`).
    fn is_enabled(&self, code: u16) -> bool {
        if let Some(index) = menu_index(code)
            && self.menus.get(index).is_none_or(|m| m.items.is_empty())
        {
            return false;
        }
        self.available.is_available(code)
    }

    fn item(&self, code: u16, key: Option<char>) -> Item {
        Item {
            // A plugin command that is not loaded: `InitMenu_Function` says so (the key list says `-- 不明 --`).
            label: MenuLabel::with_key(
                &crate::menu::plugin_command_label(code)
                    .unwrap_or_else(|| self.function_name(code)),
                key,
                self.parentheses,
            ),
            action: MenuAction::Function(code),
            shortcut: self.keymap.shortcut_for(code),
            enabled: self.is_enabled(code),
        }
    }
}

/// The rows of custom menu `index` (0 is the right-click menu). Empty for a number out of range or a menu
/// with no items.
pub(crate) fn entries(index: usize, cx: &Context<'_>) -> Vec<Entry> {
    fill(index, &mut Vec::new(), cx)
}

/// `CreatePopUpMenuSub`. `open` is the chain of the menus above this one (`pParentMenus`), as function
/// codes, so that a menu is not shown inside itself.
fn fill(index: usize, open: &mut Vec<u16>, cx: &Context<'_>) -> Vec<Entry> {
    let Some(menu) = cx.menus.get(index) else {
        return Vec::new();
    };
    open.push(menu_code(index));
    let mut out = Vec::new();
    for row in &menu.items {
        if row.is_separator() {
            out.push(Entry::Separator);
            continue;
        }
        let code = row.function;
        if let Some(target) = menu_index(code)
            && cx.menus.get(target).is_some_and(|m| m.popup)
            && !open.contains(&code)
        {
            let label = MenuLabel::with_key(&cx.function_name(code), row.key, cx.parentheses);
            let entries = fill(target, open, cx);
            // Sakura makes the submenu of a menu with no items too, which opens nothing; a grayed item
            // says the same.
            out.push(if entries.is_empty() {
                Entry::Item(Item {
                    label,
                    action: MenuAction::Placeholder,
                    shortcut: None,
                    enabled: false,
                })
            } else {
                Entry::Submenu { label, entries }
            });
        } else if code == F_ONELINER_LIST {
            out.push(Entry::Submenu {
                label: MenuLabel::with_key(
                    crate::oneliner::SUBMENU_NAME.text(),
                    row.key,
                    cx.parentheses,
                ),
                entries: oneliner_submenu(cx),
            });
        } else if code == F_AI_PROMPT_LIST {
            out.push(Entry::Submenu {
                label: MenuLabel::with_key(
                    crate::ai_send::list::SUBMENU_NAME.text(),
                    row.key,
                    cx.parentheses,
                ),
                entries: ai_submenu(cx),
            });
        } else if is_special(code) {
            // `InitMenu_Special`: the items of the list, or "(なし)" when it is empty.
            let items = cx.lists.entries(code);
            if items.is_empty() {
                out.push(Entry::Item(Item {
                    label: MenuLabel::plain(tr!("menus-list-empty")),
                    action: MenuAction::Placeholder,
                    shortcut: None,
                    enabled: false,
                }));
            } else {
                out.extend(items);
            }
        } else {
            out.push(Entry::Item(cx.item(code, row.key)));
        }
    }
    open.pop();
    out
}

/// The entries of the submenu 「ワンライナー」: the items of `F_ONELINER_LIST` (「(なし)」 when none is
/// registered), a separator, the input dialog and the settings.
fn oneliner_submenu(cx: &Context<'_>) -> Vec<Entry> {
    let mut entries = cx.lists.entries(F_ONELINER_LIST);
    if entries.is_empty() {
        entries.push(Entry::Item(Item {
            label: MenuLabel::plain(tr!("menus-list-empty")),
            action: MenuAction::Placeholder,
            shortcut: None,
            enabled: false,
        }));
    }
    entries.push(Entry::Separator);
    entries.push(Entry::Item(cx.item(F_ONELINER_DIALOG, Some('I'))));
    entries.push(Entry::Item(cx.item(F_ONELINER_SETTINGS, Some('S'))));
    entries
}

/// The entries of the submenu 「生成 AI」 (ADR-0035, 1): the submenu 「そのまま送る」 with the items of
/// `F_AI_PROMPT_LIST` (「(なし)」 when no destination is registered), 「指示をつけて送る...」, a separator, the log and the
/// settings.
fn ai_submenu(cx: &Context<'_>) -> Vec<Entry> {
    let mut plain = cx.lists.entries(F_AI_PROMPT_LIST);
    if plain.is_empty() {
        plain.push(Entry::Item(Item {
            label: MenuLabel::plain(tr!("menus-list-empty")),
            action: MenuAction::Placeholder,
            shortcut: None,
            enabled: false,
        }));
    }
    vec![
        Entry::Submenu {
            label: MenuLabel::with_key(
                crate::ai_send::list::PLAIN_SUBMENU_NAME.text(),
                Some('P'),
                cx.parentheses,
            ),
            entries: plain,
        },
        Entry::Item(cx.item(F_AI_ASK, Some('I'))),
        Entry::Separator,
        Entry::Item(cx.item(F_AI_LOG_SHOW, Some('L'))),
        Entry::Item(cx.item(F_AI_SETTINGS, Some('S'))),
    ]
}

/// The items of the main menu's row for the custom menus (`F_CUSTMENU_LIST`): every menu that has items, the
/// right-click menu first (`CEditWnd::InitMenu_Special`).
pub(crate) struct CustomMenuList<'a>(pub &'a CustomMenus);

impl Lists for CustomMenuList<'_> {
    fn items(&self, code: u16) -> Vec<Item> {
        if code != F_CUSTMENU_LIST {
            return Vec::new();
        }
        (0..matsu_config::settings::custom_menu::MAX_CUSTOM_MENU)
            .filter(|&i| self.0.get(i).is_some_and(|m| !m.items.is_empty()))
            .map(|i| Item {
                label: MenuLabel::plain(self.0.name(i).unwrap_or_default()),
                action: MenuAction::Function(menu_code(i)),
                shortcut: None,
                enabled: true,
            })
            .collect()
    }
}
