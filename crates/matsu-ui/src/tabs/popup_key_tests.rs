//! The letters in the popup menus that MATSU opens (`menu_bar::popup_keys`), in a whole window: the
//! keystroke interceptor of the window runs them before the key bindings.
//!
//! Sakura: `CMenuDrawer::OnMenuChar` (`sakura_core/uiparts/CMenuDrawer.cpp`) for the letters of a Win32
//! menu: one item with the key runs, several are selected one after the other.

use gpui::{
    AnyWindowHandle, KeyDownEvent, Keystroke, Modifiers, MouseButton, TestAppContext,
    VisualTestContext, point, px,
};
use matsu_config::Profile;
use matsu_core::buffer::Pos;

use super::tests::{active_view, code_of, run, type_text, visual, window, workspace};
use crate::settings::UserSettings;

/// Custom menu 1: すべて選択 (A), a separator, 全体の最後 (A, the same key), 行頭 (B), and a gray
/// item with the key C (Redo with nothing to redo).
fn menu_ini() -> String {
    let select_all = code_of("F_SELECTALL");
    let file_end = code_of("F_GOFILEEND");
    let line_top = code_of("F_GOLINETOP");
    let redo = code_of("F_REDO");
    format!(
        "[CustMenu]\nnCMIN[01]=5\n\
         nCMIF[01][00]={select_all}\nnCMIK[01][00]=A\n\
         nCMIF[01][01]=0\n\
         nCMIF[01][02]={file_end}\nnCMIK[01][02]=A\n\
         nCMIF[01][03]={line_top}\nnCMIK[01][03]=B\n\
         nCMIF[01][04]={redo}\nnCMIK[01][04]=C\n"
    )
}

/// A window with the text `abc` (the caret at its end after typing, at the top after `top`).
fn opened(cx: &mut TestAppContext) -> AnyWindowHandle {
    let user = UserSettings::from_profile(Profile::from_bytes(menu_ini().as_bytes()), None);
    cx.update(|app| app.set_global(user));
    let handle = window(cx, false);
    type_text(cx, handle, "abc");
    run(cx, handle, "F_GOFILETOP");
    handle
}

fn open_menu(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    run(cx, handle, "F_CUSTMENU_1");
    assert!(is_open(cx, handle), "the menu is open");
}

fn is_open(cx: &mut TestAppContext, handle: AnyWindowHandle) -> bool {
    active_view(cx, handle).read_with(cx, |v, _| v.custom_menu.is_open())
}

fn caret(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Pos {
    active_view(cx, handle).read_with(cx, |v, _| v.cursor.caret())
}

fn selected(cx: &mut TestAppContext, handle: AnyWindowHandle) -> bool {
    active_view(cx, handle).read_with(cx, |v, _| v.cursor.selection().is_some())
}

fn keys(cx: &mut TestAppContext, handle: AnyWindowHandle, keys: &str) {
    let vcx = visual(cx, handle);
    vcx.simulate_keystrokes(keys);
    vcx.run_until_parked();
}

#[gpui::test]
fn a_letter_runs_the_item_with_that_access_key(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    // 全体の最後 and すべて選択 share A; B is 行頭 only and runs at once.
    keys(cx, handle, "b");
    assert!(!is_open(cx, handle), "the menu closes");
    assert_eq!(caret(cx, handle), Pos::new(0, 0));
    run(cx, handle, "F_GOFILEEND");
    open_menu(cx, handle);
    // Upper case works too.
    keys(cx, handle, "shift-b");
    assert!(!is_open(cx, handle));
    assert_eq!(caret(cx, handle), Pos::new(0, 0));
    // The letter did not go into the text.
    let text = workspace(cx, handle).read_with(cx, |ws, cx| {
        ws.editor()
            .read(cx)
            .document()
            .read(cx)
            .doc()
            .line(0)
            .unwrap()
            .unwrap()
            .text
    });
    assert_eq!(text, "abc");
}

#[gpui::test]
fn the_same_letter_goes_through_the_items_that_share_it(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    // The first A only selects: nothing runs and the menu stays.
    keys(cx, handle, "a");
    assert!(is_open(cx, handle));
    assert!(!selected(cx, handle));
    keys(cx, handle, "enter");
    assert!(!is_open(cx, handle));
    assert!(selected(cx, handle), "the first item with A is すべて選択");

    // A, A: the second item.
    run(cx, handle, "F_GOFILETOP");
    open_menu(cx, handle);
    keys(cx, handle, "a a enter");
    assert_eq!(caret(cx, handle), Pos::new(0, 3), "全体の最後");
    assert!(!selected(cx, handle));

    // A, A, A: round the end to the first one again.
    run(cx, handle, "F_GOFILETOP");
    open_menu(cx, handle);
    keys(cx, handle, "a a a enter");
    assert!(selected(cx, handle));
}

#[gpui::test]
fn the_letters_go_on_from_where_the_arrow_keys_left_the_selection(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    // The first A selects the first item (and the letters know where the selection is).
    keys(cx, handle, "a");
    // Down, Down: 全体の最後, then 行頭.
    keys(cx, handle, "down down");
    // The next A after 行頭 goes round to the first one (not on to 全体の最後, which it would
    // if the arrows had not been followed).
    keys(cx, handle, "a enter");
    assert!(selected(cx, handle));
}

#[gpui::test]
fn a_move_of_the_mouse_is_seen_even_when_the_pointer_comes_back(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    keys(cx, handle, "down");
    let before = cx.update(|app| crate::menu_bar::popup_keys::moves(app));
    let vcx = visual(cx, handle);
    let home = vcx.update(|window, _| window.mouse_position());
    // To an item of the popup and back to the very same point: the position says nothing, the
    // count of moves does.
    let away = point(home.x + px(40.), home.y + px(20.));
    vcx.simulate_mouse_move(away, None, Modifiers::default());
    vcx.simulate_mouse_move(home, None, Modifiers::default());
    vcx.run_until_parked();
    let after = cx.update(|app| crate::menu_bar::popup_keys::moves(app));
    assert!(after >= before + 2, "{before} -> {after}");
    // The letters start again from nothing selected: B is 行頭, whatever the pointer selected.
    keys(cx, handle, "b");
    assert!(!is_open(cx, handle));
    assert_eq!(caret(cx, handle), Pos::new(0, 0));
}

#[gpui::test]
fn the_first_letter_starts_from_nothing_selected(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    // The pointer can be over an item when the popup opens, and the popup selects it as it draws:
    // the arrows are not followed until a letter has made the position known again.
    keys(cx, handle, "down down");
    keys(cx, handle, "b");
    assert!(!is_open(cx, handle));
    assert_eq!(caret(cx, handle), Pos::new(0, 0), "行頭 ran");
}

#[gpui::test]
fn a_closed_popup_is_forgotten(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    assert_eq!(
        cx.update(|app| crate::menu_bar::popup_keys::registered(app)),
        1
    );
    // The window closes the popup itself when it is resized (no dismiss event): what the popup's
    // refill closure holds, such as a macro's answer, must not outlive it.
    let view = active_view(cx, handle);
    handle
        .update(cx, |_, window, app| {
            view.update(app, |view, cx| view.close_custom_menu(window, cx))
        })
        .unwrap();
    visual(cx, handle).run_until_parked();
    assert_eq!(
        cx.update(|app| crate::menu_bar::popup_keys::registered(app)),
        0
    );
}

#[gpui::test]
fn a_shifted_arrow_does_not_move_the_selection_the_letters_go_by(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    // The popup binds only the plain arrows.
    keys(cx, handle, "shift-down");
    keys(cx, handle, "b");
    assert!(!is_open(cx, handle));
    assert_eq!(
        caret(cx, handle),
        Pos::new(0, 0),
        "行頭 ran, not 全体の最後"
    );
}

#[gpui::test]
fn a_letter_that_no_item_has_does_nothing(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    keys(cx, handle, "z");
    assert!(is_open(cx, handle));
    assert_eq!(caret(cx, handle), Pos::new(0, 0));
    // A gray item is not run by its letter (Windows does not either).
    keys(cx, handle, "c");
    assert!(is_open(cx, handle));
}

#[gpui::test]
fn an_ime_in_progress_does_not_run_an_item(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    // `key_char` is None for a key that the IME is still composing.
    let vcx: &mut VisualTestContext = visual(cx, handle);
    vcx.simulate_event(KeyDownEvent {
        keystroke: Keystroke {
            modifiers: Modifiers::default(),
            key: "b".into(),
            key_char: None,
        },
        is_held: false,
        prefer_character_input: false,
    });
    vcx.run_until_parked();
    assert!(is_open(cx, handle), "the letter was left to the IME");
    assert_eq!(caret(cx, handle), Pos::new(0, 0));
}

#[gpui::test]
fn after_the_mouse_pointed_at_an_item_the_letters_start_again(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_menu(cx, handle);
    keys(cx, handle, "down down");
    // The mouse may select what it points at, which the keys cannot see: A selects the first item
    // with it, whatever was selected.
    visual(cx, handle).simulate_mouse_move(point(px(300.), px(300.)), None, Modifiers::default());
    keys(cx, handle, "a enter");
    assert!(!is_open(cx, handle));
    assert!(selected(cx, handle), "the first A is すべて選択");
}

#[gpui::test]
fn the_letters_work_in_the_right_click_menu(cx: &mut TestAppContext) {
    // The default right-click menu: 元に戻す(U) is the only U.
    let user = UserSettings::from_profile(Profile::from_bytes(b""), None);
    cx.update(|app| app.set_global(user));
    let handle = window(cx, false);
    type_text(cx, handle, "abc");
    let vcx = visual(cx, handle);
    let at = point(px(200.), px(200.));
    vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    vcx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    vcx.run_until_parked();
    assert!(is_open(cx, handle));
    keys(cx, handle, "u");
    assert!(!is_open(cx, handle));
    let text = workspace(cx, handle).read_with(cx, |ws, cx| {
        ws.editor()
            .read(cx)
            .document()
            .read(cx)
            .doc()
            .line(0)
            .unwrap()
            .unwrap()
            .text
    });
    // Typing is undone a character at a time.
    assert_eq!(text, "ab", "Undo ran");
}

/// A popup at the middle of the window with the entries すべて選択(A) and the submenu 枝(S) of
/// 先頭(T), 末尾(E), 行頭(e) and a gray one (the one-liner submenu of the right-click menu has
/// this shape).
fn open_submenu_popup(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    use crate::menu::{Entry, Item, MenuAction};
    use crate::menu_label::MenuLabel;
    let item = |label: &str, code: &str, enabled: bool| {
        Entry::Item(Item {
            label: MenuLabel::written(label),
            action: MenuAction::Function(code_of(code)),
            shortcut: None,
            enabled,
        })
    };
    let entries = vec![
        item("すべて選択(A)", "F_SELECTALL", true),
        Entry::Submenu {
            label: MenuLabel::written("枝(S)"),
            entries: vec![
                item("先頭(T)", "F_GOFILETOP", true),
                item("末尾(E)", "F_GOFILEEND", true),
                item("行頭(e)", "F_GOLINETOP", true),
                item("やり直し(R)", "F_REDO", false),
            ],
        },
    ];
    let view = active_view(cx, handle);
    handle
        .update(cx, |_, window, app| {
            view.update(app, |view, cx| {
                view.open_popup_menu(entries, point(px(200.), px(200.)), window, cx);
            })
        })
        .unwrap();
    visual(cx, handle).run_until_parked();
    assert!(is_open(cx, handle), "the popup is open");
}

/// The letter of a submenu selects it and sends the Right key a frame later, once the popup has drawn
/// its selection. A test window draws no frames of its own, so the Right key is pressed here.
fn enter_submenu(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    keys(cx, handle, "right");
}

#[gpui::test]
fn a_submenu_of_the_popup_takes_the_letters(cx: &mut TestAppContext) {
    let handle = opened(cx);
    run(cx, handle, "F_GOFILEEND");
    open_submenu_popup(cx, handle);
    // S opens the submenu; T is its only item with the key.
    keys(cx, handle, "s");
    assert!(is_open(cx, handle));
    enter_submenu(cx, handle);
    keys(cx, handle, "t");
    assert!(!is_open(cx, handle));
    assert_eq!(caret(cx, handle), Pos::new(0, 0), "先頭 ran");
}

#[gpui::test]
fn a_submenu_of_the_popup_goes_round_the_items_that_share_a_key(cx: &mut TestAppContext) {
    let handle = opened(cx);
    run(cx, handle, "F_GOFILEEND");
    open_submenu_popup(cx, handle);
    keys(cx, handle, "s");
    enter_submenu(cx, handle);
    // E selects 末尾 and runs nothing; E again selects 行頭, Enter runs it.
    keys(cx, handle, "e");
    assert!(is_open(cx, handle));
    assert_eq!(caret(cx, handle), Pos::new(0, 3));
    keys(cx, handle, "e");
    keys(cx, handle, "enter");
    assert!(!is_open(cx, handle));
    assert_eq!(caret(cx, handle), Pos::new(0, 0), "行頭 ran");
}

#[gpui::test]
fn a_submenu_of_the_popup_ignores_an_unknown_key_and_a_gray_item(cx: &mut TestAppContext) {
    let handle = opened(cx);
    open_submenu_popup(cx, handle);
    keys(cx, handle, "s");
    enter_submenu(cx, handle);
    keys(cx, handle, "z");
    assert!(is_open(cx, handle));
    keys(cx, handle, "r");
    assert!(is_open(cx, handle), "a gray item is not run");
    // The letters did not go into the text.
    let text = workspace(cx, handle).read_with(cx, |ws, cx| {
        ws.editor()
            .read(cx)
            .document()
            .read(cx)
            .doc()
            .line(0)
            .unwrap()
            .unwrap()
            .text
    });
    assert_eq!(text, "abc");
}

#[gpui::test]
fn a_submenu_of_the_popup_that_is_entered_again_starts_from_its_first_row(cx: &mut TestAppContext) {
    let handle = opened(cx);
    run(cx, handle, "F_GOFILEEND");
    open_submenu_popup(cx, handle);
    keys(cx, handle, "s");
    enter_submenu(cx, handle);
    // E, E: the registry saw the third row. Out and in again selects the first row.
    keys(cx, handle, "e e");
    keys(cx, handle, "left");
    enter_submenu(cx, handle);
    keys(cx, handle, "t");
    assert!(!is_open(cx, handle));
    assert_eq!(caret(cx, handle), Pos::new(0, 0), "先頭 ran");
}

/// Custom menu 1 in a file with `parentheses` for 「アクセスキーを必ず( )付で表示」: 行頭 with the key `:`, and the
/// custom menu 2, named `Lines`, with the key N.
fn with_signs(parentheses: u8) -> UserSettings {
    let line_top = code_of("F_GOLINETOP");
    let second = code_of("F_CUSTMENU_2");
    let ini = format!(
        "[MainMenu]\nnMainMenuNum=1\nMM[000]=0,0,0,F,File\nbKeyParentheses={parentheses}\n\
         [CustMenu]\nszCMN[02]=Lines\nnCMIN[01]=2\nnCMIN[02]=1\n\
         nCMIF[01][00]={line_top}\nnCMIK[01][00]=:\n\
         nCMIF[01][01]={second}\nnCMIK[01][01]=N\n\
         nCMIF[02][00]={line_top}\nnCMIK[02][00]=@\n"
    );
    UserSettings::from_profile(Profile::from_bytes(ini.as_bytes()), None)
}

#[gpui::test]
fn signs_and_keys_that_are_not_shown_in_brackets_work_in_a_custom_menu(cx: &mut TestAppContext) {
    let handle = opened(cx);
    for parentheses in [1, 0] {
        cx.update(|app| app.set_global(with_signs(parentheses)));
        for typed in [":", "n right @"] {
            run(cx, handle, "F_GOFILEEND");
            open_menu(cx, handle);
            // N opens the menu `Lines`, where `@` runs its item (Right: `enter_submenu`).
            for key in typed.split(' ') {
                keys(cx, handle, key);
            }
            assert!(!is_open(cx, handle), "{parentheses} {typed}");
            assert_eq!(caret(cx, handle), Pos::new(0, 0), "{parentheses} {typed}");
        }
    }
}
