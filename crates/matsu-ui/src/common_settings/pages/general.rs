//! 「全般」: `IDD_PROP_GENERAL` (`sakura_core/sakura_rc.rc`), `CPropGeneral`
//! (`sakura_core/prop/CPropComGeneral.cpp`).
//!
//! Live: the two "stop at both ends" options of the cursor, the number of files and folders in the
//! history (and the buttons that clear them), the two confirmations before windows close
//! ([`CloseConfirm`]), and the scrolling ([`ScrollOptions`]): the rows a held up or down key
//! moves, and the keys and buttons that turn the wheel into a page or a sideways scroll
//! (`crate::view::paging`), the free cursor (`matsu_commands::context`'s `free_cursor`) and the
//! shape of the caret (`crate::view::caret_shape`), and the click that activates the window, which
//! does not move the caret when asked ([`no_caret_move_by_activation`]). Not available yet: the
//! task tray (MATSU Editor is one process, ADR-0016), "少し滑らかにする" (it only
//! redraws between the steps, which GPUI cannot do inside a command; the result of the move is
//! the same) and the screen cache (GPUI draws the window itself; there is no device context to
//! keep).

use gpui::{App, Context, Global, Window};
use matsu_commands::edit_options;
use matsu_i18n::{Key, key};

use super::super::Env;
use super::super::dialog::CommonSettingsDialog;
use super::super::label::Label;
use super::super::model::{Control, Item, Values};

/// `SpecialScrollModeArr` (`CPropComGeneral.cpp`): the combinations of the wheel, with the
/// numbers Sakura writes (`MOUSEFUNCTION_*`, `VK_CONTROL`, `VK_SHIFT`).
const WHEEL_COMBINATIONS: &[(Key, i32)] = &[
    (key!("settings-general-wheel-none"), 0),
    (
        key!("settings-general-wheel-middle-button"),
        WHEEL_MIDDLE_BUTTON,
    ),
    (
        key!("settings-general-wheel-side-button-1"),
        WHEEL_SIDE_BUTTON_1,
    ),
    (
        key!("settings-general-wheel-side-button-2"),
        WHEEL_SIDE_BUTTON_2,
    ),
    (
        key!("settings-general-wheel-control-key"),
        WHEEL_CONTROL_KEY,
    ),
    (key!("settings-general-wheel-shift-key"), WHEEL_SHIFT_KEY),
];

/// The most files and folders the history keeps (`MAX_MRU`, `MAX_OPENFOLDER`).
const MAX_HISTORY: i32 = matsu_config::history::MAX_MRU as i32;

/// The questions before several windows are closed: `m_bCloseAllConfirm` and `m_bExitConfirm`
/// (both off by default, `CShareData::InitShareData`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CloseConfirm {
    /// Closing several windows at once asks first (`CAppNodeGroupHandle::RequestCloseEditor`,
    /// `STR_ERR_CSHAREDATA19`).
    pub close_all: bool,
    /// 全終了 asks first (`CControlTray::TerminateApplication`, `STR_TRAY_EXITALL`).
    pub exit: bool,
}

impl Global for CloseConfirm {}

/// The questions now.
pub(crate) fn close_confirm(cx: &App) -> CloseConfirm {
    cx.try_global::<CloseConfirm>().copied().unwrap_or_default()
}

/// The scrolling options (`CommonSetting::m_sGeneral`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ScrollOptions {
    /// `m_nRepeatedScrollLineNum`: the rows that a held up or down key moves (3 by default).
    pub repeated_lines: usize,
    /// `m_nRepeatedMoveCaretNum`: the columns that a held left or right key moves (2 by default).
    /// The key is in the file only: the page has no control for it (Sakura has none either).
    pub repeated_columns: usize,
    /// `m_nPageScrollByWheel`: the key or button that makes the wheel scroll by pages
    /// ([`WHEEL_COMBINATIONS`]; 0 for none).
    pub page_by_wheel: i32,
    /// `m_nHorizontalScrollByWheel`: the same for scrolling sideways.
    pub hscroll_by_wheel: i32,
}

impl Default for ScrollOptions {
    fn default() -> Self {
        Self {
            repeated_lines: 3,
            repeated_columns: 2,
            page_by_wheel: 0,
            hscroll_by_wheel: 0,
        }
    }
}

impl Global for ScrollOptions {}

/// The most columns that a held left or right key moves at a time: a larger value from the file
/// would make one key repeat run for as long as a hang.
const MAX_REPEATED_COLUMNS: i32 = 1000;

/// `nRepeatedMoveCaretNum` as a count. Sakura runs the move that many times, so 0 or less moves
/// nothing and a held left or right key does nothing (`Command_LEFT`: `for nRepCount < nRepeat`);
/// MATSU moves at least once, as it does for `nRepeatedScrollLineNum`.
fn repeated_columns(value: i32) -> usize {
    value.clamp(1, MAX_REPEATED_COLUMNS) as usize
}

/// The scrolling options now.
pub(crate) fn scroll_options(cx: &App) -> ScrollOptions {
    cx.try_global::<ScrollOptions>()
        .copied()
        .unwrap_or_default()
}

/// `m_bNoCaretMoveByActivation` (`NoCaretMoveByActivation`; off by default): the click that
/// activates a background window only activates it (`CEditView::DispatchEvent`,
/// `WM_MOUSEACTIVATE`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NoCaretMoveByActivation(pub bool);

impl Global for NoCaretMoveByActivation {}

/// Whether the click that activates the window leaves the caret where it is.
pub(crate) fn no_caret_move_by_activation(cx: &App) -> bool {
    cx.try_global::<NoCaretMoveByActivation>()
        .is_some_and(|flag| flag.0)
}

/// `MOUSEFUNCTION_CENTER`, `MOUSEFUNCTION_LEFTSIDE`, `MOUSEFUNCTION_RIGHTSIDE` and the virtual
/// keys of `WHEEL_COMBINATIONS` (`CEditView::IsSpecialScrollMode`).
pub(crate) const WHEEL_MIDDLE_BUTTON: i32 = 2;
pub(crate) const WHEEL_SIDE_BUTTON_1: i32 = 3;
pub(crate) const WHEEL_SIDE_BUTTON_2: i32 = 4;
pub(crate) const WHEEL_SHIFT_KEY: i32 = 16;
pub(crate) const WHEEL_CONTROL_KEY: i32 = 17;

fn tray_is_used(values: &Values) -> bool {
    values.bool("use_tray_icon")
}

pub(in crate::common_settings) fn items() -> Vec<Item> {
    vec![Item::Columns(vec![
        vec![
            Item::group(
                key!("settings-general-group-cursor"),
                vec![
                    Control::check(
                        "free_caret",
                        key!("settings-general-free-caret"),
                        "bIsFreeCursorMode",
                        false,
                    )
                    .into(),
                    Control::check(
                        "stops_both_ends_word",
                        key!("settings-general-stops-both-ends-word"),
                        "bStopsBothEndsWhenSearchWord",
                        false,
                    )
                    .into(),
                    Control::check(
                        "stops_both_ends_paragraph",
                        key!("settings-general-stops-both-ends-paragraph"),
                        "bStopsBothEndsWhenSearchParagraph",
                        false,
                    )
                    .into(),
                    Control::check(
                        "no_move_activate_by_mouse",
                        key!("settings-general-no-move-activate-by-mouse"),
                        "NoCaretMoveByActivation",
                        false,
                    )
                    .into(),
                ],
            ),
            Item::group(
                key!("settings-general-group-caret-type"),
                vec![Item::Row(vec![
                    Control::radio(
                        "caret_type",
                        key!("settings-general-caret-type-windows"),
                        "nCaretType",
                        0,
                        0,
                    )
                    .into(),
                    Control::radio(
                        "caret_type",
                        key!("settings-general-caret-type-dos"),
                        "nCaretType",
                        1,
                        0,
                    )
                    .into(),
                ])],
            ),
            Item::group(
                key!("settings-general-group-tray"),
                vec![
                    Control::check(
                        "use_tray_icon",
                        key!("settings-general-use-tray-icon"),
                        "bTaskTrayUse",
                        true,
                    )
                    .unavailable()
                    .into(),
                    Control::check(
                        "stay_task_tray",
                        key!("settings-general-stay-task-tray"),
                        "bTaskTrayStay",
                        false,
                    )
                    .unavailable()
                    .when(tray_is_used)
                    .into(),
                    Control::text(
                        "tray_menu_hot_key",
                        key!("settings-general-tray-menu-hot-key"),
                        "",
                        "Ctrl+Alt+Z",
                    )
                    .unavailable()
                    .into(),
                    Control::check(
                        "close_all_confirm",
                        key!("settings-general-close-all-confirm"),
                        "bCloseAllConfirm",
                        false,
                    )
                    .into(),
                    Control::check(
                        "exit_confirm",
                        key!("settings-general-exit-confirm"),
                        "bExitConfirm",
                        false,
                    )
                    .into(),
                ],
            ),
        ],
        vec![
            // `nRepeatedMoveCaretNum`: in the file only (it has no control in Sakura). The page holds
            // it so that it is read when the settings are applied and stays in the file on OK.
            Item::Hidden(vec![Control::number(
                "repeated_move_caret",
                Label::Empty,
                "nRepeatedMoveCaretNum",
                2,
                i32::MIN,
                i32::MAX,
            )]),
            Item::group(
                key!("settings-general-group-scroll"),
                vec![
                    Control::number(
                        "repeated_scroll_lines",
                        key!("settings-general-repeated-scroll-lines"),
                        "nRepeatedScrollLineNum",
                        3,
                        1,
                        10,
                    )
                    .spin()
                    .into(),
                    Control::check(
                        "repeated_scroll_smooth",
                        key!("settings-general-repeated-scroll-smooth"),
                        "nRepeatedScroll_Smooth",
                        false,
                    )
                    .unavailable()
                    .into(),
                    Control::choice(
                        "wheel_page_scroll",
                        key!("settings-general-wheel-page-scroll"),
                        "nPageScrollByWheel",
                        0,
                        WHEEL_COMBINATIONS,
                    )
                    .into(),
                    Control::choice(
                        "wheel_hscroll",
                        key!("settings-general-wheel-hscroll"),
                        "nHorizontalScrollByWheel",
                        0,
                        WHEEL_COMBINATIONS,
                    )
                    .into(),
                    Control::check(
                        "mem_dc",
                        key!("settings-general-mem-dc"),
                        "bUseCompotibleBMP",
                        true,
                    )
                    .unavailable()
                    .into(),
                ],
            ),
            Item::group(
                key!("settings-general-group-history"),
                vec![
                    Control::number(
                        "max_mru_file",
                        key!("settings-general-max-mru-file"),
                        "nMRUArrNum_MAX",
                        15,
                        0,
                        MAX_HISTORY,
                    )
                    .spin()
                    .into(),
                    Control::button(
                        "clear_mru_file",
                        key!("settings-general-clear-mru-file"),
                        clear_files,
                    )
                    .into(),
                    Control::number(
                        "max_mru_folder",
                        key!("settings-general-max-mru-folder"),
                        "nOPENFOLDERArrNum_MAX",
                        15,
                        0,
                        MAX_HISTORY,
                    )
                    .spin()
                    .into(),
                    Control::button(
                        "clear_mru_folder",
                        key!("settings-general-clear-mru-folder"),
                        clear_folders,
                    )
                    .into(),
                ],
            ),
        ],
    ])]
}

/// `IDC_BUTTON_CLEAR_MRU_FILE`: asks, clears the history of files, says so (`STR_PROPCOMGEN_FILE1`,
/// `STR_PROPCOMGEN_FILE2`). It acts at once, not when OK is pressed.
fn clear_files(
    dialog: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    dialog.confirm_then(
        key!("settings-general-clear-mru-file-question"),
        key!("settings-general-clear-mru-file-done"),
        window,
        cx,
        |cx| {
            crate::history::update(cx, |h| h.files.clear());
        },
    );
}

/// `IDC_BUTTON_CLEAR_MRU_FOLDER` (`STR_PROPCOMGEN_DIR1`, `STR_PROPCOMGEN_DIR2`).
fn clear_folders(
    dialog: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    dialog.confirm_then(
        key!("settings-general-clear-mru-folder-question"),
        key!("settings-general-clear-mru-folder-done"),
        window,
        cx,
        |cx| {
            crate::history::update(cx, |h| h.folders.clear());
        },
    );
}

/// The options of the commands that this page sets, on top of `options`.
pub(in crate::common_settings) fn general_options(
    mut options: edit_options::EditOptions,
    after: &Values,
) -> edit_options::EditOptions {
    options.stops_both_ends_word = after.bool("stops_both_ends_word");
    options.stops_both_ends_paragraph = after.bool("stops_both_ends_paragraph");
    options.free_cursor = after.bool("free_caret");
    // `GetCaretType()`: the low 4 bits of `nCaretType`; 1 is the MS-DOS style, anything else the
    // Windows style (`ShowEditCaret` tests for 0 and 1 only).
    options.dos_caret = after.int("caret_type") & 0xf == 1;
    options
}

/// What OK does to the windows: the options of the commands, and the lists of the menus (the
/// history reads its size from the file).
pub(in crate::common_settings) fn apply(env: &mut Env, after: &Values, before: Option<&Values>) {
    edit_options::set(general_options(edit_options::get(), after));
    env.cx.set_global(ScrollOptions {
        repeated_lines: after.int("repeated_scroll_lines").clamp(1, 10) as usize,
        repeated_columns: repeated_columns(after.int("repeated_move_caret")),
        page_by_wheel: after.int("wheel_page_scroll"),
        hscroll_by_wheel: after.int("wheel_hscroll"),
    });
    env.cx.set_global(NoCaretMoveByActivation(
        after.bool("no_move_activate_by_mouse"),
    ));
    env.cx.set_global(CloseConfirm {
        close_all: after.bool("close_all_confirm"),
        exit: after.bool("exit_confirm"),
    });
    let history_changed = before.is_none_or(|b| {
        b.int("max_mru_file") != after.int("max_mru_file")
            || b.int("max_mru_folder") != after.int("max_mru_folder")
    });
    if history_changed {
        crate::app::refresh_menus(env.cx);
    }
}
