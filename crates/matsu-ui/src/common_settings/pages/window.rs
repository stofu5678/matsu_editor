//! 「ウィンドウ」: `IDD_PROP_WIN` (`sakura_core/sakura_rc.rc`), `CPropWin`
//! (`sakura_core/prop/CPropComWin.cpp`).
//!
//! Live: the tool bar (`bDispTOOLBAR`), the function key bar (`bDispFUNCKEYWND`, its place and the
//! group size), the status bar (`bDispSTATUSBAR`) and the synchronized scrolling of the split panes
//! (`bSplitterWndVScroll`, `bSplitterWndHScroll`), the icons in menus (`bMenuIcon`) and the title
//! formats (`szWinCaptionActive`, `szWinCaptionInactive`): the title of a window is the format
//! expanded by `ExpandParameter` ([`crate::file_names::title`]), the height of the ruler and the
//! gaps under it and after the line numbers (`nRulerHeight`, `nRulerBottomSpace`,
//! `nLineNumberRightSpace`, read with the rest of the view settings). The button 位置と大きさの設定
//! opens [`crate::win_size_dialog`], which edits the seven keys of the size and position of a new
//! window ([`crate::saved_state::window`]); the page keeps them in controls that are not drawn.
//! The language is changed while the program runs ([`super::super::apply`], [`crate::display_language`]).
//! Not available yet: the dark mode and the function keys.

use gpui::{
    AnyElement, App, Context, Global, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, div,
};
use gpui_component::button::Button;
use gpui_component::h_flex;
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use matsu_config::settings::TextDefault;
use matsu_i18n::{Language, key, tr};

use super::super::Env;
use super::super::dialog::CommonSettingsDialog;
use super::super::label::{Choices, Label};
use super::super::model::{Control, Item, Values};
use crate::file_names::title::TitleFormats;
use crate::win_size_dialog::{self, WinSize};

/// `IDC_SPIN_nRulerHeight_MIN` and `_MAX` (`sakura_core/_main/global.h`).
const RULER_HEIGHT: (i32, i32) = (2, 32);

/// The control of the language. It has no key: `[MATSU] Language` is written only when the user chose another one
/// ([`super::super::apply`]), so that a file without it stays without it. Its value is the place of the language in
/// [`Language::COMPLETE`]; [`language_list`] draws it.
const LANGUAGE: &str = "language";

const NOT_IN_THE_LIST: i32 = -1;

/// The language that the list shows, or the one of the program when nothing is chosen.
pub(in crate::common_settings) fn chosen_language(values: &Values) -> Language {
    usize::try_from(values.int(LANGUAGE))
        .ok()
        .and_then(|index| Language::COMPLETE.get(index).copied())
        .unwrap_or_else(matsu_i18n::language)
}

/// The number of the language of the program in the list. A language that is not in the list, because its translation
/// is not finished, has [`NOT_IN_THE_LIST`]: nothing is chosen, and OK keeps the language.
fn language_now() -> i32 {
    let now = matsu_i18n::language();
    languages()
        .find(|(language, _)| *language == now)
        .map_or(NOT_IN_THE_LIST, |(_, number)| number)
}

/// The languages of the list and the number of each.
fn languages() -> impl Iterator<Item = (Language, i32)> {
    Language::COMPLETE.iter().copied().zip(0..)
}

/// `IDC_COMBO_LANGUAGE`: the button shows the chosen language, and the menu lists all of them, each by its own name
/// (Sakura lists the names that the language files have).
fn language_list(
    dialog: &CommonSettingsDialog,
    cx: &mut Context<CommonSettingsDialog>,
) -> AnyElement {
    let chosen = chosen_language(dialog.values());
    let weak = cx.entity().downgrade();
    let button = Button::new("window-language")
        .debug_selector(|| "window-language".into())
        .max_w_full()
        .label(chosen.name())
        .dropdown_caret(true)
        .accessibility_label(tr!(
            "settings-name-chosen",
            list = tr!("settings-window-group-language"),
            chosen = chosen.name()
        ))
        .dropdown_menu(move |menu, _, _| {
            languages().fold(menu, |menu, (language, number)| {
                let weak = weak.clone();
                menu.item(
                    PopupMenuItem::new(language.name())
                        .checked(language == chosen)
                        .on_click(move |_, _, cx| {
                            weak.update(cx, |this, cx| this.set_int(LANGUAGE, number, cx))
                                .ok();
                        }),
                )
            })
        });
    // the button is as wide as its text
    h_flex()
        .child(div().min_w_0().child(button))
        .into_any_element()
}

/// What the split panes keep in step (`m_bSplitterWndVScroll`, `m_bSplitterWndHScroll`; both on
/// by default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SplitterSync {
    pub vertical: bool,
    pub horizontal: bool,
}

impl Default for SplitterSync {
    fn default() -> Self {
        Self {
            vertical: true,
            horizontal: true,
        }
    }
}

impl Global for SplitterSync {}

/// The synchronized scrolling now.
pub(crate) fn splitter_sync(cx: &App) -> SplitterSync {
    cx.try_global::<SplitterSync>().copied().unwrap_or_default()
}

/// The controls that hold the size and the position of a new window while the page is open:
/// the id, the key of `[Common]` and Sakura's default (`CShareData::InitShareData`; a width or
/// an X that was never stored is `CW_USEDEFAULT`).
const WIN_SIZE_KEYS: [(&str, &str, i32); 7] = [
    ("win_size_mode", "bSaveWindowSize", 1),
    ("win_size_type", "nWinSizeType", 0),
    ("win_size_cx", "nWinSizeCX", i32::MIN),
    ("win_size_cy", "nWinSizeCY", 0),
    ("win_pos_mode", "nSaveWindowPos", 0),
    ("win_pos_x", "nWinPosX", i32::MIN),
    ("win_pos_y", "nWinPosY", 0),
];

/// The values of the seven controls, as the dialog 位置と大きさの設定 gets them.
fn win_size_of(values: &Values) -> WinSize {
    WinSize {
        size_mode: values.int("win_size_mode"),
        size_type: values.int("win_size_type"),
        width: values.int("win_size_cx"),
        height: values.int("win_size_cy"),
        pos_mode: values.int("win_pos_mode"),
        x: values.int("win_pos_x"),
        y: values.int("win_pos_y"),
    }
}

/// `IDC_BUTTON_WINSIZE` (`CPropWin::DispatchEvent`): the dialog starts with the values of the
/// page and gives them back when it is closed. The page takes them as they are; the file is
/// written when OK is pressed.
fn open_win_size(
    dialog: &mut CommonSettingsDialog,
    _: &mut gpui::Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let start = win_size_of(dialog.values());
    let this = cx.entity().downgrade();
    win_size_dialog::open(
        cx,
        start,
        Box::new(move |app: &mut App, now: WinSize| {
            this.update(app, |dialog, cx| {
                for (id, value) in [
                    ("win_size_mode", now.size_mode),
                    ("win_size_type", now.size_type),
                    ("win_size_cx", now.width),
                    ("win_size_cy", now.height),
                    ("win_pos_mode", now.pos_mode),
                    ("win_pos_x", now.x),
                    ("win_pos_y", now.y),
                ] {
                    dialog.set_int(id, value, cx);
                }
            })
            .ok();
        }),
    );
}

/// `values` for what OK writes: when the dialog 位置と大きさの設定 changed nothing, the size and
/// position that the windows have now (a window that was moved or resized while the sheet was
/// open, and the file written meanwhile), not the snapshot the sheet started with. A change made
/// in the dialog is kept as it is.
pub(in crate::common_settings) fn keep_current_geometry(
    cx: &App,
    before: &Values,
    after: &Values,
) -> Values {
    let mut stored = after.clone();
    if win_size_of(before) != win_size_of(after) {
        return stored;
    }
    let now = crate::saved_state::window::state(cx);
    for (id, value) in [
        ("win_size_mode", now.size_mode.code()),
        ("win_size_type", now.size_type),
        ("win_size_cx", now.width),
        ("win_size_cy", now.height),
        ("win_pos_mode", now.pos_mode.code()),
        ("win_pos_x", now.x),
        ("win_pos_y", now.y),
    ] {
        stored.set(id, super::super::model::Value::Int(value));
    }
    stored
}

/// OK of the sheet while the dialog 位置と大きさの設定 is open: the dialog closes with the sheet
/// and what it holds is taken, as if 閉じる had been pressed first.
pub(in crate::common_settings) fn absorb_win_size_dialog(
    dialog: &mut CommonSettingsDialog,
    cx: &mut Context<CommonSettingsDialog>,
) {
    if let Some(now) = win_size_dialog::take_open(cx) {
        for (id, value) in [
            ("win_size_mode", now.size_mode),
            ("win_size_type", now.size_type),
            ("win_size_cx", now.width),
            ("win_size_cy", now.height),
            ("win_pos_mode", now.pos_mode),
            ("win_pos_x", now.x),
            ("win_pos_y", now.y),
        ] {
            dialog.set_int(id, value, cx);
        }
    }
}

fn funckey_bar_is_shown(values: &Values) -> bool {
    values.bool("disp_funckey_wnd")
}

pub(in crate::common_settings) fn items() -> Vec<Item> {
    let (ruler_min, ruler_max) = RULER_HEIGHT;
    vec![
        Item::group(
            key!("settings-window-group-basic"),
            vec![Item::Columns(vec![
                vec![
                    Control::check(
                        "disp_toolbar",
                        key!("settings-window-disp-toolbar"),
                        "bDispTOOLBAR",
                        true,
                    )
                    .into(),
                    Control::check(
                        "disp_funckey_wnd",
                        key!("settings-window-disp-funckey-wnd"),
                        "bDispFUNCKEYWND",
                        false,
                    )
                    .into(),
                    Control::check(
                        "disp_status_bar",
                        key!("settings-window-disp-status-bar"),
                        "bDispSTATUSBAR",
                        true,
                    )
                    .into(),
                ],
                vec![
                    Control::check(
                        "scroll_bar_horz",
                        key!("settings-window-scroll-bar-horz"),
                        "bScrollBarHorz",
                        true,
                    )
                    .into(),
                    Control::check(
                        "dark_mode",
                        key!("settings-window-dark-mode"),
                        "bDarkMode",
                        false,
                    )
                    .unavailable()
                    .into(),
                    Item::label(key!("settings-window-tab-bar-note")),
                ],
                vec![
                    Control::check(
                        "menu_icon",
                        key!("settings-window-menu-icon"),
                        "bMenuIcon",
                        true,
                    )
                    .into(),
                    Control::button("win_size", key!("settings-window-win-size"), open_win_size)
                        .into(),
                ],
            ])],
        ),
        Item::Columns(vec![
            vec![
                Item::group(
                    key!("settings-window-group-ruler"),
                    vec![
                        Control::number(
                            "ruler_height",
                            key!("settings-window-ruler-height"),
                            "nRulerHeight",
                            13,
                            ruler_min,
                            ruler_max,
                        )
                        .spin()
                        .into(),
                        Control::number(
                            "ruler_bottom_space",
                            key!("settings-window-ruler-bottom-space"),
                            "nRulerBottomSpace",
                            0,
                            0,
                            32,
                        )
                        .spin()
                        .into(),
                        Control::number(
                            "line_number_right_space",
                            key!("settings-window-line-number-right-space"),
                            "nLineNumberRightSpace",
                            0,
                            0,
                            32,
                        )
                        .spin()
                        .into(),
                    ],
                ),
                Item::group(
                    key!("settings-window-group-splitter"),
                    vec![
                        Control::check(
                            "splitter_v_scroll",
                            key!("settings-window-splitter-v-scroll"),
                            "bSplitterWndVScroll",
                            true,
                        )
                        .into(),
                        Control::check(
                            "splitter_h_scroll",
                            key!("settings-window-splitter-h-scroll"),
                            "bSplitterWndHScroll",
                            true,
                        )
                        .into(),
                    ],
                ),
            ],
            vec![
                Item::group(
                    key!("settings-window-group-funckey"),
                    vec![
                        Item::Row(vec![
                            Control::radio(
                                "funckey_place",
                                key!("settings-window-funckey-place-top"),
                                "nFUNCKEYWND_Place",
                                0,
                                1,
                            )
                            .when(funckey_bar_is_shown)
                            .into(),
                            Control::radio(
                                "funckey_place",
                                key!("settings-window-funckey-place-bottom"),
                                "nFUNCKEYWND_Place",
                                1,
                                1,
                            )
                            .when(funckey_bar_is_shown)
                            .into(),
                        ]),
                        Control::number(
                            "funckey_group_num",
                            key!("settings-window-funckey-group-num"),
                            "nFUNCKEYWND_GroupNum",
                            4,
                            1,
                            12,
                        )
                        .spin()
                        .when(funckey_bar_is_shown)
                        .into(),
                    ],
                ),
                Item::group(
                    key!("settings-window-group-language"),
                    vec![
                        Item::Custom(language_list),
                        Item::Hidden(vec![Control::choice(
                            LANGUAGE,
                            Label::Empty,
                            "",
                            language_now(),
                            Choices::NONE,
                        )]),
                    ],
                ),
            ],
        ]),
        // The size and the position of a new window, which the button 位置と大きさの設定 edits. A
        // choice with no entries holds a number the dialog does not clamp.
        Item::Hidden(
            WIN_SIZE_KEYS
                .into_iter()
                .map(|(id, key, default)| {
                    Control::choice(id, Label::Empty, key, default, Choices::NONE)
                })
                .collect(),
        ),
        Item::group(
            key!("settings-window-group-title-bar"),
            vec![
                Control::text(
                    "win_caption_active",
                    key!("settings-window-win-caption-active"),
                    TextDefault::ActiveTitle.ini_key(),
                    TextDefault::ActiveTitle,
                )
                .into(),
                Control::text(
                    "win_caption_inactive",
                    key!("settings-window-win-caption-inactive"),
                    TextDefault::InactiveTitle.ini_key(),
                    TextDefault::InactiveTitle,
                )
                .into(),
            ],
        ),
    ]
}

/// What OK does to the windows: every window takes the status bar, the toolbar and the function
/// key bar of the check boxes (`CEditWnd::OnChangeSetting`), and the panes take the synchronized
/// scrolling.
pub(in crate::common_settings) fn apply(env: &mut Env, after: &Values, before: Option<&Values>) {
    env.cx.set_global(TitleFormats {
        active: after.text("win_caption_active").to_owned(),
        inactive: after.text("win_caption_inactive").to_owned(),
    });
    env.cx.set_global(SplitterSync {
        vertical: after.bool("splitter_v_scroll"),
        horizontal: after.bool("splitter_h_scroll"),
    });
    // The menus that open from now on show the icons or not (`m_bMenuIcon`).
    crate::menu_icons::set(env.cx, after.bool("menu_icon"));
    // The native menu of macOS is made once and keeps its pictures: make it again.
    if cfg!(target_os = "macos") {
        crate::app::refresh_menus(env.cx);
    }
    // At startup the bars take the file as it is (`crate::bars::install`); OK takes the dialog.
    if before.is_some() {
        crate::bars::set(
            env.cx,
            crate::bars::BarSettings {
                toolbar: after.bool("disp_toolbar"),
                funckeys: after.bool("disp_funckey_wnd"),
                funckey_place: if after.int("funckey_place") == 1 {
                    crate::bars::FuncKeyPlace::Bottom
                } else {
                    crate::bars::FuncKeyPlace::Top
                },
                funckey_group_num: after.int("funckey_group_num").clamp(1, 12) as usize,
            },
        );
    }
    // The windows that open from now on take the new size and position; those that are open keep
    // what they have. Nothing is touched when nothing here changed, so what a window moved to
    // while the dialog was open is not overwritten.
    if before.is_some_and(|b| win_size_of(b) != win_size_of(after)) {
        use crate::saved_state::window::SaveMode;
        let new = win_size_of(after);
        let mut state = crate::saved_state::window::state(env.cx);
        state.size_mode = SaveMode::from_code(new.size_mode);
        state.size_type = new.size_type;
        state.width = new.width;
        state.height = new.height;
        state.pos_mode = SaveMode::from_code(new.pos_mode);
        state.x = new.x;
        state.y = new.y;
        env.cx.set_global(state);
    }
    // The views of every window have the horizontal scroll bar or not (`bScrollBarHorz`;
    // `CEditWnd::OnChangeSetting` makes the bars again). At startup the views read the file, so
    // the global is set here from the values too.
    let bar = after.bool("scroll_bar_horz");
    if before.is_none_or(|b| b.bool("scroll_bar_horz") != bar) {
        super::super::windows::set_h_scrollbar(env.cx, bar);
    }
    let shown = after.bool("disp_status_bar");
    if before.is_some_and(|b| b.bool("disp_status_bar") != shown) {
        super::super::windows::set_status_bar(env.cx, shown);
    }
}
