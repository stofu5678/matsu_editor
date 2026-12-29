//! 「検索」: `IDD_PROP_GREP` (`sakura_core/sakura_rc.rc`), `CPropGrep`
//! (`sakura_core/prop/CPropComGrep.cpp`).
//!
//! Live: the word at the caret as the first search string, the question about saving when a Grep
//! window is closed, the display of the result while Grep runs (`bGrepRealTime`), the tag jump by
//! the Enter key and the double click in the result of Grep (`bGTJW_RETURN`, `bGTJW_LDBLCLK`), and
//! the two modes of the tags file search (`crate::tags::TagJumpPrefs`), and taking the search
//! condition of another view (`m_bInheritKeyOtherView`, [`SearchPrefs`]). Not available: the
//! choice of the regular expression library (MATSU Editor has its own, `matsu-regex`).

use matsu_i18n::{Key, key};

use super::super::Env;
use super::super::model::{Control, Item, Values};
use crate::search::prefs::SearchPrefs;

/// `STR_TAGJUMP_0` .. `STR_TAGJUMP_3` (`nTagJumpMode`, `nTagJumpModeKeyword`). The first box has
/// no 2, the second has all four (`CPropGrep::SetData`).
const TAG_MODES: &[(Key, i32)] = &[
    (key!("settings-search-tag-jump-mode-first"), 0),
    (key!("settings-search-tag-jump-mode-hit"), 1),
    (key!("settings-search-tag-jump-mode-all"), 3),
];
const TAG_MODES_KEYWORD: &[(Key, i32)] = &[
    (key!("settings-search-tag-jump-mode-first"), 0),
    (key!("settings-search-tag-jump-mode-hit"), 1),
    (key!("settings-search-tag-jump-mode-exact"), 2),
    (key!("settings-search-tag-jump-mode-all"), 3),
];

pub(in crate::common_settings) fn items() -> Vec<Item> {
    vec![
        Item::group(
            key!("settings-search-group-search"),
            vec![
                Control::check(
                    "caret_text_for_search",
                    key!("settings-search-caret-text-for-search"),
                    "bCaretTextForSearch",
                    true,
                )
                .into(),
                Control::check(
                    "inherit_key_other_view",
                    key!("settings-search-inherit-key-other-view"),
                    "m_bInheritKeyOtherView",
                    true,
                )
                .into(),
                Control::text(
                    "regexp_lib",
                    key!("settings-search-regexp-lib"),
                    "szRegexpLib",
                    "",
                )
                .unavailable()
                .into(),
            ],
        ),
        Item::group(
            key!("settings-search-group-grep"),
            vec![
                Control::check(
                    "grep_exit_confirm",
                    key!("settings-search-grep-exit-confirm"),
                    "bGrepExitConfirm",
                    false,
                )
                .into(),
                Control::check(
                    "grep_real_time",
                    key!("settings-search-grep-real-time"),
                    "bGrepRealTime",
                    false,
                )
                .into(),
            ],
        ),
        Item::group(
            key!("settings-search-group-grep-tag-jump"),
            vec![
                Control::check(
                    "gtjw_return",
                    key!("settings-search-gtjw-return"),
                    "bGTJW_RETURN",
                    true,
                )
                .into(),
                Control::check(
                    "gtjw_ldblclk",
                    key!("settings-search-gtjw-ldblclk"),
                    "bGTJW_LDBLCLK",
                    true,
                )
                .into(),
            ],
        ),
        Item::group(
            key!("settings-search-group-tag-jump"),
            vec![
                Control::choice(
                    "tag_jump_mode",
                    key!("settings-search-tag-jump-mode"),
                    "nTagJumpMode",
                    1,
                    TAG_MODES,
                )
                .into(),
                Control::choice(
                    "tag_jump_mode_keyword",
                    key!("settings-search-tag-jump-mode-keyword"),
                    "nTagJumpModeKeyword",
                    3,
                    TAG_MODES_KEYWORD,
                )
                .into(),
            ],
        ),
    ]
}

/// What OK does to the windows: the options of the search dialogs and of the Grep window, and the
/// modes of the tags file search.
pub(in crate::common_settings) fn apply(env: &mut Env, after: &Values, _before: Option<&Values>) {
    env.cx.set_global(SearchPrefs {
        caret_text_for_search: after.bool("caret_text_for_search"),
        grep_exit_confirm: after.bool("grep_exit_confirm"),
        grep_real_time: after.bool("grep_real_time"),
        grep_enter_jumps: after.bool("gtjw_return"),
        grep_double_click_jumps: after.bool("gtjw_ldblclk"),
        inherit_key_other_view: after.bool("inherit_key_other_view"),
    });
    let mode = |id: &str| u8::try_from(after.int(id)).unwrap_or(0);
    let (direct, keyword) = (mode("tag_jump_mode"), mode("tag_jump_mode_keyword"));
    crate::tags::remember_prefs(env.cx, |prefs| {
        prefs.direct_mode = direct;
        prefs.keyword_mode = keyword;
    });
}
