//! Sakura's lookup of the functions by kind (`CFuncLookup`, `sakura_core/func/CFuncLookup.cpp`): the
//! kinds (種別) that the pages offer in a combo box, and the functions of each kind in the order of
//! the list. The pages that pick a function use it: 「ツールバー」, 「キー割り当て」 and
//! 「カスタムメニュー」.

use matsu_commands::sakura::{FUNCTION_GROUPS, FUNCTION_LISTS};
use matsu_i18n::{Key, key};

/// `F_CUSTMENU_BASE`-based codes of the kind カスタムメニュー (`CFuncLookup::Pos2FuncCode`):
/// `F_MENU_RBUTTON`, then `F_CUSTMENU_1` to `F_CUSTMENU_24`.
const CUSTOM_MENU_CODES: std::ops::RangeInclusive<u16> = 31501..=31524;
const RIGHT_CLICK_MENU: u16 = 31580;
/// `F_USERMACRO_0` + n of the kind 外部マクロ (`CFuncLookup::Pos2FuncCode` with `bGetUnavailable`, which
/// the pages use: a macro that is not registered is listed too).
const USER_MACRO_CODES: std::ops::Range<u16> = {
    use matsu_config::settings::macros::{F_USERMACRO_0, MAX_CUSTMACRO};
    F_USERMACRO_0..F_USERMACRO_0 + MAX_CUSTMACRO as u16
};
/// `F_ONELINER_0` + n, then the input dialog and the settings, of the kind ワンライナー (MATSU's own kind,
/// ADR-0029). `F_ONELINER_LIST` is a special item of the menus, not listed here. Like the macros, one that
/// is not registered is listed too.
const ONELINER_CODES: [std::ops::Range<u16>; 2] = {
    use matsu_config::settings::oneliner::{F_ONELINER_0, F_ONELINER_DIALOG, MAX_ONELINER};
    [
        F_ONELINER_0..F_ONELINER_0 + MAX_ONELINER as u16,
        F_ONELINER_DIALOG..F_ONELINER_DIALOG + 3,
    ]
};

/// `F_AI_PROMPT_0` + n, then `F_AI_ASK` and `F_AI_SETTINGS`, of the kind 生成 AI (MATSU's own kind, ADR-0035).
/// `F_AI_PROMPT_LIST` is a special item of the menus, like `F_ONELINER_LIST`, and is not listed here. A destination
/// that is not registered is listed too (named 「(未登録)」).
const AI_CODES: [std::ops::Range<u16>; 2] = {
    use matsu_config::settings::ai::{F_AI_ASK, F_AI_PROMPT_0, F_AI_SETTINGS, MAX_AI};
    [
        F_AI_PROMPT_0..F_AI_PROMPT_0 + MAX_AI as u16,
        F_AI_ASK..F_AI_SETTINGS + 1,
    ]
};

/// `STR_SPECIAL_FUNC`: the kind 特別機能, which only the pages of the menus offer (`CPropMainMenu::SetData` and
/// `CPropCustmenu::SetData` add it after the kinds of `CFuncLookup`).
pub(in crate::common_settings) const SPECIAL_KIND: i32 = 18;

/// The kinds after the 15 groups of the command list (`CFuncLookup::SetCategory2Combo`): the ones Sakura adds, then
/// MATSU's own (ワンライナー and 生成 AI, last so that the numbers of the others stay).
const ADDED_KINDS: [Key; 6] = [
    key!("command-group-external-macro"),
    key!("command-group-custom-menu"),
    key!("command-group-plugin"),
    key!("command-group-special"),
    key!("command-group-oneliner"),
    key!("command-group-ai"),
];

/// A kind of the combo box: its name, and its number (its place among all of them).
type KindOfFunctions = (&'static str, i32);

/// The kinds that the pages of the menus offer: all of them.
pub(in crate::common_settings) fn menu_kinds() -> impl Iterator<Item = KindOfFunctions> {
    let names = FUNCTION_GROUPS.iter().chain(&ADDED_KINDS);
    names.map(|name| name.text()).zip(0..)
}

/// The kinds that the other pages offer (`CFuncLookup::SetCategory2Combo`): all but 特別機能.
pub(in crate::common_settings) fn kinds() -> impl Iterator<Item = KindOfFunctions> {
    menu_kinds().filter(|&(_, kind)| kind != SPECIAL_KIND)
}

/// The name of kind `kind`.
pub(in crate::common_settings) fn kind_name(kind: i32) -> &'static str {
    menu_kinds()
        .find(|&(_, number)| number == kind)
        .map_or("", |(name, _)| name)
}

/// [`menu_kinds`] as the choices of a control.
pub(in crate::common_settings) fn menu_kind_choices(_: &gpui::App, _: i32) -> Vec<(String, i32)> {
    choices(menu_kinds())
}

/// [`kinds`] as the choices of a control.
pub(in crate::common_settings) fn kind_choices(_: &gpui::App, _: i32) -> Vec<(String, i32)> {
    choices(kinds())
}

fn choices(kinds: impl Iterator<Item = KindOfFunctions>) -> Vec<(String, i32)> {
    kinds.map(|(name, kind)| (name.to_owned(), kind)).collect()
}

/// The function codes of kind `kind` in the order of the list (`CFuncLookup::Pos2FuncCode`).
pub(in crate::common_settings) fn codes_of_kind(kind: i32) -> Vec<u16> {
    let Ok(kind) = usize::try_from(kind) else {
        return Vec::new();
    };
    if let Some(codes) = FUNCTION_LISTS.get(kind) {
        return codes.iter().copied().filter(|&c| c != 0).collect();
    }
    match kind - FUNCTION_LISTS.len() {
        0 => USER_MACRO_CODES.collect(),
        1 => std::iter::once(RIGHT_CLICK_MENU)
            .chain(CUSTOM_MENU_CODES)
            .collect(),
        // The commands of the plugins that are enabled (`CJackManager::GetCommandCode`).
        2 => matsu_commands::plugin_commands::commands()
            .iter()
            .map(|c| c.code)
            .collect(),
        // 3 is the kind 特別機能 of the menu pages, which they list themselves.
        4 => ONELINER_CODES.into_iter().flatten().collect(),
        5 => AI_CODES.into_iter().flatten().collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kinds_are_the_groups_of_the_command_list_and_the_three_added_ones() {
        let names: Vec<&str> = kinds().map(|(n, _)| n).collect();
        let groups: Vec<&str> = FUNCTION_GROUPS.iter().map(|name| name.text()).collect();
        assert_eq!(names[..15], groups);
        assert_eq!(
            names[15..],
            [
                "外部マクロ",
                "カスタムメニュー",
                "プラグイン",
                "ワンライナー",
                "生成 AI"
            ]
        );
        // The values are the positions, but the one-liners' (19) and the AI's (20): 18 is 特別機能 on the menu pages.
        let numbers: Vec<i32> = kinds().map(|(_, v)| v).collect();
        assert_eq!(numbers[..18], (0..18).collect::<Vec<_>>());
        assert_eq!(numbers[18..], [19, 20]);
        // The pages of the menus have it in its place.
        assert_eq!(menu_kinds().nth(18), Some(("特別機能", SPECIAL_KIND)));
        assert_eq!(menu_kinds().count(), 21);
        assert_eq!((kind_name(20), kind_name(21)), ("生成 AI", ""));
    }

    #[test]
    fn the_kind_custom_menu_lists_the_right_click_menu_then_the_24_menus() {
        let codes = codes_of_kind(16);
        assert_eq!(codes.len(), 25);
        assert_eq!(codes[0], RIGHT_CLICK_MENU);
        assert_eq!(codes[1..], CUSTOM_MENU_CODES.collect::<Vec<_>>()[..]);
        assert!(codes_of_kind(17).is_empty() || codes_of_kind(17).iter().all(|&c| c >= 20000));
        assert!(codes_of_kind(-1).is_empty() && codes_of_kind(21).is_empty());
    }

    #[test]
    fn the_kind_oneliner_lists_the_50_one_liners_the_dialog_and_the_settings() {
        use matsu_config::settings::oneliner::{
            F_AI_LOG_SHOW, F_ONELINER_DIALOG, F_ONELINER_SETTINGS,
        };
        let codes = codes_of_kind(19);
        assert_eq!(codes.len(), 53);
        assert!(codes_of_kind(18).is_empty());
        assert_eq!((codes[0], codes[49]), (32711, 32760));
        assert!(codes[..50].windows(2).all(|w| w[1] == w[0] + 1));
        assert_eq!(
            codes[50..],
            [F_ONELINER_DIALOG, F_ONELINER_SETTINGS, F_AI_LOG_SHOW]
        );
    }

    #[test]
    fn the_kind_ai_lists_the_50_destinations_the_ask_and_the_settings() {
        use matsu_config::settings::ai::{F_AI_ASK, F_AI_PROMPT_0, F_AI_SETTINGS};
        let codes = codes_of_kind(20);
        assert_eq!(codes.len(), 52);
        assert_eq!((codes[0], codes[49]), (F_AI_PROMPT_0, 32649));
        assert!(codes[..50].windows(2).all(|w| w[1] == w[0] + 1));
        assert_eq!(codes[50..], [F_AI_ASK, F_AI_SETTINGS]);
        assert!(codes_of_kind(21).is_empty());
    }

    #[test]
    fn the_kind_external_macro_lists_the_50_registered_macros() {
        let codes = codes_of_kind(15);
        assert_eq!(codes.len(), 50);
        assert_eq!((codes[0], codes[49]), (31600, 31649));
        assert!(codes.windows(2).all(|w| w[1] == w[0] + 1));
    }
}
