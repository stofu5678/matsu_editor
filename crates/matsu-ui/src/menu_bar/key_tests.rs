//! The access keys of the menu bar, in a whole window and in a bar of its own.

use super::*;
use crate::menu_label::{MenuLabel, mark_written};
use gpui::{Menu, MenuItem, Modifiers, TestAppContext, actions, point};

/// The keys of the whole window: macOS has a native menu and none of this.
#[cfg(not(target_os = "macos"))]
mod window_keys {
    use gpui::{EntityInputHandler as _, Modifiers, MouseButton, TestAppContext, point};
    use gpui_component::Root;
    use matsu_commands::keymap::{Key, KeyMap, UserRow};
    use matsu_core::buffer::Document;
    use matsu_core::model::DocumentModel;

    use super::super::*;
    use crate::app::Workspace;
    use crate::document::SharedDocument;

    fn alt() -> Modifiers {
        Modifiers {
            alt: true,
            ..Modifiers::default()
        }
    }

    /// A window with Sakura's menus, the text `abc`, and `keymap` as the key map of the menus.
    pub(super) fn window(
        cx: &mut TestAppContext,
        keymap: KeyMap,
    ) -> (
        Entity<Workspace>,
        Entity<SharedDocument>,
        &mut gpui::VisualTestContext,
    ) {
        cx.update(|cx| {
            gpui_component::init(cx);
            crate::app::set_key_map(cx, keymap);
            crate::app::refresh_menus(cx);
        });
        let doc = Document::from_utf8(b"abc".to_vec()).unwrap();
        let shared = cx.new(|_| SharedDocument::new(DocumentModel::new(doc), None));
        let made: std::rc::Rc<std::cell::RefCell<Option<Entity<Workspace>>>> = Default::default();
        let slot = made.clone();
        let document = shared.clone();
        let (_root, cx) = cx.add_window_view(move |window, cx| {
            let workspace = cx.new(|cx| Workspace::new(document, window, cx));
            *slot.borrow_mut() = Some(workspace.clone());
            Root::new(workspace, window, cx)
        });
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let workspace = made.borrow().clone().unwrap();
        (workspace, shared, cx)
    }

    pub(super) fn bar_of(
        workspace: &Entity<Workspace>,
        cx: &gpui::VisualTestContext,
    ) -> Entity<MenuBar> {
        workspace.read_with(cx, |w, _| w.menu_bar.clone())
    }

    pub(super) fn open_menu_name(
        bar: &Entity<MenuBar>,
        cx: &gpui::VisualTestContext,
    ) -> Option<String> {
        bar.read_with(cx, |bar, cx| {
            let ix = bar.selected_index?;
            bar.menu_names(cx).get(ix).cloned()
        })
    }

    pub(super) fn armed(bar: &Entity<MenuBar>, cx: &gpui::VisualTestContext) -> Option<usize> {
        bar.read_with(cx, |bar, _| bar.armed())
    }

    pub(super) fn text(shared: &Entity<SharedDocument>, cx: &gpui::VisualTestContext) -> String {
        shared.read_with(cx, |s, _| s.doc().line(0).unwrap().unwrap().text)
    }

    pub(super) fn tap_alt(cx: &mut gpui::VisualTestContext) {
        cx.simulate_modifiers_change(alt());
        cx.simulate_modifiers_change(Modifiers::default());
    }

    #[gpui::test]
    fn alt_and_a_letter_open_the_menu_with_that_access_key(cx: &mut TestAppContext) {
        let (workspace, shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        let names = bar.read_with(cx, |bar, cx| bar.menu_names(cx));
        assert!(names.contains(&"ツール(T)".to_owned()), "{names:?}");
        cx.simulate_keystrokes("alt-t");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("ツール(T)"));
        // The letter did not go into the text.
        assert_eq!(text(&shared, cx), "abc");
        // Another menu opens in place of the open one.
        cx.simulate_keystrokes("alt-f");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("ファイル(F)"));
        cx.simulate_keystrokes("escape");
        assert_eq!(open_menu_name(&bar, cx), None);
    }

    /// 「アクセスキーを必ず( )付で表示」 off: the names of the default menu that have their key as a letter show
    /// no key, and the menus open and run by the keys all the same.
    #[gpui::test]
    fn the_keys_of_a_users_menu_work_with_the_setting_off(cx: &mut TestAppContext) {
        let ini = "[MainMenu]\nnMainMenuNum=4\nbKeyParentheses=0\n\
                   MM[000]=0,0,0,F,File\nMM[001]=1,1,30210,U\nMM[002]=0,0,0,@,Find\nMM[003]=1,1,30210,:\n";
        let user = crate::settings::UserSettings::from_profile(
            matsu_config::Profile::from_bytes(ini.as_bytes()),
            None,
        );
        cx.update(|cx| cx.set_global(user));
        let (workspace, shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        let names = bar.read_with(cx, |bar, cx| bar.menu_names(cx));
        assert_eq!(names, ["File", "Find(@)"]);
        cx.simulate_input("x");
        cx.simulate_keystrokes("alt-f");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("File"));
        cx.simulate_keystrokes("u");
        assert_eq!(text(&shared, cx), "abc");
        cx.simulate_input("x");
        cx.simulate_keystrokes("alt-@");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("Find(@)"));
        cx.simulate_keystrokes(":");
        assert_eq!(text(&shared, cx), "abc");
        tap_alt(cx);
        cx.simulate_keystrokes("@");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("Find(@)"));
    }

    #[gpui::test]
    pub(super) fn a_command_on_alt_and_a_letter_wins_over_the_menu(cx: &mut TestAppContext) {
        // Alt+T runs a function in this key map, as Alt+L does in Sakura's.
        let mut keymap = KeyMap::default();
        keymap.apply_user_rows(&[UserRow {
            key: Key::Letter('T'),
            functions: [0, 0, 0, 0, 30280, 0, 0, 0],
        }]);
        let (workspace, _shared, cx) = window(cx, keymap);
        let bar = bar_of(&workspace, cx);
        cx.simulate_keystrokes("alt-t");
        assert_eq!(open_menu_name(&bar, cx), None);
        // A letter that is free still opens its menu.
        cx.simulate_keystrokes("alt-e");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("編集(E)"));
    }

    #[gpui::test]
    pub(super) fn a_letter_in_the_open_menu_runs_the_item_with_that_access_key(
        cx: &mut TestAppContext,
    ) {
        let (workspace, shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        cx.simulate_input("x");
        assert_eq!(text(&shared, cx), "xabc");
        cx.simulate_keystrokes("alt-e");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("編集(E)"));
        // 元に戻す(U)
        cx.simulate_keystrokes("u");
        assert_eq!(open_menu_name(&bar, cx), None, "the menu closes");
        assert_eq!(text(&shared, cx), "abc");
        // The focus is back in the text.
        cx.simulate_input("y");
        assert_eq!(text(&shared, cx), "yabc");
        // Upper case works too. R is shared by the gray やり直し and another item: nothing runs and
        // the menu stays.
        cx.simulate_keystrokes("alt-e shift-r");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("編集(E)"));
        assert_eq!(text(&shared, cx), "yabc");
    }

    /// The dialogs of the Search menu that are drawn inside the window: the access keys of find, replace,
    /// Grep and jump.
    const SEARCH_DIALOGS: [&str; 4] = ["f", "r", "g", "j"];

    /// A dialog opened from the menu has the keyboard focus, as one opened by its key does: the
    /// next typed text goes into the dialog and the document stays as it was.
    fn assert_dialog_has_the_focus(
        shared: &Entity<SharedDocument>,
        cx: &mut gpui::VisualTestContext,
        what: &str,
    ) {
        cx.simulate_input("q");
        assert_eq!(
            text(shared, cx),
            "abc",
            "{what}: the text went into the document"
        );
    }

    #[gpui::test]
    pub(super) fn a_dialog_opened_with_an_access_key_of_the_menu_has_the_focus(
        cx: &mut TestAppContext,
    ) {
        for key in SEARCH_DIALOGS {
            let (workspace, shared, cx) = window(cx, KeyMap::default());
            let bar = bar_of(&workspace, cx);
            cx.simulate_keystrokes("alt-s");
            cx.simulate_keystrokes(key);
            assert_eq!(open_menu_name(&bar, cx), None, "{key}: the menu closes");
            assert_dialog_has_the_focus(&shared, cx, key);
        }
    }

    #[gpui::test]
    pub(super) fn a_dialog_opened_with_enter_in_the_menu_has_the_focus(cx: &mut TestAppContext) {
        // Enter (and a click) run the item through the popup menu, which announces that it is
        // dismissed after the command has moved the focus into the dialog. The items of the
        // Search menu, by the number of presses of Down (the arrows skip the gray ones): the
        // dialogs among them (find, replace, Grep, jump, ...) take what is typed next; the
        // others (10, 11 and 14 presses: the commands that open no dialog) leave it to the text.
        let mut dialogs = 0;
        for downs in 1..=14 {
            let (workspace, shared, cx) = window(cx, KeyMap::default());
            let bar = bar_of(&workspace, cx);
            cx.simulate_keystrokes("alt-s");
            for _ in 0..downs {
                cx.simulate_keystrokes("down");
            }
            cx.simulate_keystrokes("enter");
            if open_menu_name(&bar, cx).is_some() {
                continue; // a submenu opened
            }
            if matches!(downs, 10 | 11 | 14) {
                continue;
            }
            dialogs += 1;
            assert_dialog_has_the_focus(&shared, cx, &format!("{downs} presses of Down"));
        }
        assert_eq!(dialogs, 9);
    }

    #[gpui::test]
    pub(super) fn escape_gives_the_focus_back_to_the_text(cx: &mut TestAppContext) {
        let (workspace, shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        cx.simulate_keystrokes("alt-s escape");
        assert_eq!(open_menu_name(&bar, cx), None);
        cx.simulate_input("q");
        assert_eq!(text(&shared, cx), "qabc");
    }

    #[gpui::test]
    pub(super) fn a_letter_that_no_item_has_does_nothing(cx: &mut TestAppContext) {
        let (workspace, shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        cx.simulate_keystrokes("alt-e 9");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("編集(E)"));
        assert_eq!(text(&shared, cx), "abc");
    }

    #[gpui::test]
    pub(super) fn a_tap_of_alt_marks_the_bar_and_the_arrows_move_the_mark(cx: &mut TestAppContext) {
        let (workspace, shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        cx.simulate_modifiers_change(alt());
        assert_eq!(armed(&bar, cx), None, "not before Alt is released");
        cx.simulate_modifiers_change(Modifiers::default());
        assert_eq!(armed(&bar, cx), Some(0));
        assert_eq!(open_menu_name(&bar, cx), None, "marked, not open");
        cx.simulate_keystrokes("right");
        assert_eq!(armed(&bar, cx), Some(1));
        cx.simulate_keystrokes("left left");
        let count = bar.read_with(cx, |b, _| b.menus.len());
        assert_eq!(armed(&bar, cx), Some(count - 1));
        // The keys did not go to the text.
        assert_eq!(text(&shared, cx), "abc");
    }

    #[gpui::test]
    pub(super) fn down_opens_the_marked_menu_and_a_letter_opens_another(cx: &mut TestAppContext) {
        let (workspace, _shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        tap_alt(cx);
        cx.simulate_keystrokes("right down");
        assert_eq!(armed(&bar, cx), None);
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("編集(E)"));
        cx.simulate_keystrokes("escape");
        assert_eq!(open_menu_name(&bar, cx), None);
        tap_alt(cx);
        cx.simulate_keystrokes("t");
        assert_eq!(open_menu_name(&bar, cx).as_deref(), Some("ツール(T)"));
    }

    #[gpui::test]
    pub(super) fn escape_another_alt_or_another_key_ends_the_mark(cx: &mut TestAppContext) {
        let (workspace, shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        tap_alt(cx);
        cx.simulate_keystrokes("escape");
        assert_eq!(armed(&bar, cx), None);
        tap_alt(cx);
        tap_alt(cx);
        assert_eq!(armed(&bar, cx), None, "Alt again");
        // Another key ends the mark and goes to the text.
        tap_alt(cx);
        cx.simulate_input("z");
        assert_eq!(armed(&bar, cx), None);
        assert_eq!(text(&shared, cx), "zabc");
    }

    #[gpui::test]
    pub(super) fn alt_used_with_a_key_or_the_mouse_does_not_mark_the_bar(cx: &mut TestAppContext) {
        let (workspace, _shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        // Alt+key (Alt+digits of a key map, Alt+Tab of the system).
        cx.simulate_modifiers_change(alt());
        cx.simulate_keystrokes("alt-5");
        cx.simulate_modifiers_change(Modifiers::default());
        assert_eq!(armed(&bar, cx), None);
        // Alt+drag.
        cx.simulate_modifiers_change(alt());
        cx.simulate_mouse_down(
            point(gpui::px(300.), gpui::px(300.)),
            MouseButton::Left,
            alt(),
        );
        cx.simulate_modifiers_change(Modifiers::default());
        assert_eq!(armed(&bar, cx), None);
        // Alt with Shift (the layout switch).
        cx.simulate_modifiers_change(alt());
        cx.simulate_modifiers_change(Modifiers {
            alt: true,
            shift: true,
            ..Modifiers::default()
        });
        cx.simulate_modifiers_change(Modifiers::default());
        assert_eq!(armed(&bar, cx), None);
    }

    #[gpui::test]
    pub(super) fn nothing_happens_while_the_ime_composes(cx: &mut TestAppContext) {
        let (workspace, _shared, cx) = window(cx, KeyMap::default());
        let bar = bar_of(&workspace, cx);
        let editor = workspace.read_with(cx, |w, _| w.editor().clone());
        editor.update_in(cx, |view, window, cx| {
            view.replace_and_mark_text_in_range(None, "か", None, window, cx);
        });
        cx.simulate_keystrokes("alt-t");
        assert_eq!(open_menu_name(&bar, cx), None);
        tap_alt(cx);
        assert_eq!(armed(&bar, cx), None);
    }
}

// ---- a bar of its own, with items that share an access key ----

actions!(access_key_tests, [First, Second, Third, Inner]);

struct Probe {
    menu_bar: Entity<MenuBar>,
    focus: FocusHandle,
    ran: Vec<&'static str>,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(
                div()
                    .id("first")
                    .track_focus(&self.focus)
                    .on_action(cx.listener(|this, _: &First, _, _| this.ran.push("first")))
                    .on_action(cx.listener(|this, _: &Second, _, _| this.ran.push("second")))
                    .on_action(cx.listener(|this, _: &Third, _, _| this.ran.push("third")))
                    .on_action(cx.listener(|this, _: &Inner, _, _| this.ran.push("inner"))),
            )
            .child(div().h(px(30.)).child(self.menu_bar.clone()))
    }
}

/// A window whose bar has one open menu: A, a separator, B and another A.
fn probe(cx: &mut TestAppContext) -> (Entity<Probe>, &mut gpui::VisualTestContext) {
    probe_with(
        cx,
        Menu::new("メニュー(M)").items([
            MenuItem::action("一つ目(A)", First),
            MenuItem::separator(),
            MenuItem::action("二つ目(B)", Second),
            MenuItem::action("三つ目(a)", Third),
        ]),
    )
}

/// A window whose bar has `menu`, open. The key of an item is in brackets at the end of its name.
fn probe_with(
    cx: &mut TestAppContext,
    menu: Menu,
) -> (Entity<Probe>, &mut gpui::VisualTestContext) {
    probe_with_marked(cx, mark_written(menu))
}

/// A window whose bar has `menu`, open. The names have the marks of the keys (`menu_label`).
fn probe_with_marked(
    cx: &mut TestAppContext,
    menu: Menu,
) -> (Entity<Probe>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        GlobalState::global_mut(cx).set_app_menus(vec![menu.owned()]);
    });
    // As the workspace does: the letters of the popups reach `popup_keys::key` before the bindings.
    cx.update(|cx| {
        cx.intercept_keystrokes(|event, window, cx| {
            if popup_keys::key(&event.keystroke, window, cx) {
                cx.stop_propagation();
            }
        })
        .detach();
    });
    let (probe, cx) = cx.add_window_view(|window, cx| {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Probe {
            menu_bar: MenuBar::new(cx),
            focus,
            ran: Vec::new(),
        }
    });
    let bar = probe.read_with(cx, |p, _| p.menu_bar.clone());
    bar.update_in(cx, |bar, window, cx| {
        bar.set_selected_index(Some(0), window, cx);
    });
    cx.run_until_parked();
    (probe, cx)
}

fn ran(probe: &Entity<Probe>, cx: &gpui::VisualTestContext) -> Vec<&'static str> {
    probe.read_with(cx, |p, _| p.ran.clone())
}

#[gpui::test]
fn a_key_that_one_item_has_runs_it(cx: &mut TestAppContext) {
    let (probe, cx) = probe(cx);
    cx.simulate_keystrokes("b");
    assert_eq!(ran(&probe, cx), ["second"]);
    let bar = probe.read_with(cx, |p, _| p.menu_bar.clone());
    assert_eq!(bar.read_with(cx, |b, _| b.selected_index), None);
}

#[gpui::test]
fn a_key_that_several_items_have_selects_the_first_and_does_not_run_it(cx: &mut TestAppContext) {
    let (probe, cx) = probe(cx);
    cx.simulate_keystrokes("a");
    assert!(ran(&probe, cx).is_empty());
    cx.simulate_keystrokes("enter");
    assert_eq!(ran(&probe, cx), ["first"]);
}

#[gpui::test]
fn the_same_key_again_selects_the_next_item_and_goes_round(cx: &mut TestAppContext) {
    let (probe, cx) = probe(cx);
    cx.simulate_keystrokes("a a");
    assert!(ran(&probe, cx).is_empty());
    cx.simulate_keystrokes("enter");
    assert_eq!(ran(&probe, cx), ["third"]);

    let (probe, cx) = self::probe(cx);
    cx.simulate_keystrokes("shift-a a shift-a enter");
    assert_eq!(ran(&probe, cx), ["first"]);
}

#[gpui::test]
fn the_keys_move_on_from_where_the_arrows_left_the_selection(cx: &mut TestAppContext) {
    let (probe, cx) = probe(cx);
    // Down selects the first item, which has the key already: the next one is the other A.
    cx.simulate_keystrokes("down a enter");
    assert_eq!(ran(&probe, cx), ["third"]);
}

/// Points the mouse at the first item of the open menu.
fn hover_first_item(cx: &mut gpui::VisualTestContext) {
    let popup = cx
        .debug_bounds(POPUP_SELECTOR)
        .expect("the open menu is painted");
    let at = point(popup.left() + px(30.), popup.top() + px(16.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_move(at + point(px(1.), px(0.)), None, Modifiers::default());
    cx.run_until_parked();
}

#[gpui::test]
fn after_the_mouse_pointed_at_an_item_the_keys_do_not_run_a_wrong_one(cx: &mut TestAppContext) {
    let (probe, cx) = probe(cx);
    hover_first_item(cx);
    // The mouse selected the first A; the keys start again from a known place, and the selected
    // item is one with the key, not B.
    cx.simulate_keystrokes("a");
    cx.simulate_keystrokes("enter");
    let ran = ran(&probe, cx);
    assert!(ran == ["first"] || ran == ["third"], "{ran:?}");
}

#[gpui::test]
fn a_submenu_key_opens_the_submenu(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with(
        cx,
        Menu::new("メニュー(M)").items([
            MenuItem::action("一つ目(A)", First),
            MenuItem::submenu(Menu::new("枝(S)").items([MenuItem::action("中(I)", Inner)])),
        ]),
    );
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("enter");
    assert_eq!(ran(&probe, cx), ["inner"]);
}

/// In a window too narrow for the submenu at the right of the menu, the popup opens it to the
/// left, where the Left key goes in.
#[gpui::test]
fn a_submenu_key_opens_a_submenu_that_is_placed_to_the_left(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with(
        cx,
        Menu::new("メニュー(M)").items([
            MenuItem::action("一つ目(A)", First),
            MenuItem::submenu(Menu::new("枝(S)").items([MenuItem::action("中(I)", Inner)])),
        ]),
    );
    cx.simulate_resize(gpui::size(px(260.), px(400.)));
    cx.run_until_parked();
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("enter");
    assert_eq!(ran(&probe, cx), ["inner"]);
}

#[gpui::test]
fn after_the_mouse_pointed_at_an_item_a_submenu_key_opens_that_submenu(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with(
        cx,
        Menu::new("メニュー(M)").items([
            MenuItem::action("一つ目(A)", First),
            MenuItem::submenu(Menu::new("枝(S)").items([MenuItem::action("中(I)", Inner)])),
            MenuItem::action("二つ目(B)", Second),
        ]),
    );
    hover_first_item(cx);
    cx.simulate_keystrokes("s");
    // The focus is in the submenu now: Enter runs its first item.
    cx.simulate_keystrokes("enter");
    assert_eq!(ran(&probe, cx), ["inner"]);
}

/// A bar whose menu has the submenu 枝(S) with: 中(I), 次(J), another I, a gray 灰(G), and 三(K).
fn probe_with_submenu(cx: &mut TestAppContext) -> (Entity<Probe>, &mut gpui::VisualTestContext) {
    probe_with(
        cx,
        Menu::new("メニュー(M)").items([
            MenuItem::action("一つ目(A)", First),
            MenuItem::submenu(Menu::new("枝(S)").items([
                MenuItem::action("中(I)", Inner),
                MenuItem::action("次(J)", Second),
                MenuItem::action("別の中(i)", Third),
                MenuItem::action("灰(G)", First).disabled(true),
                MenuItem::action("三(K)", Third),
            ])),
        ]),
    )
}

// `CMenuDrawer::OnMenuChar` answers `WM_MENUCHAR` for whichever menu has the focus, so the
// submenus take the letters as the first level does.
#[gpui::test]
fn in_a_submenu_a_key_that_one_item_has_runs_it(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("j");
    assert_eq!(ran(&probe, cx), ["second"]);
    let bar = probe.read_with(cx, |p, _| p.menu_bar.clone());
    assert_eq!(bar.read_with(cx, |b, _| b.selected_index), None);
}

#[gpui::test]
fn in_a_submenu_the_key_case_does_not_matter(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("shift-k");
    assert_eq!(ran(&probe, cx), ["third"]);
}

#[gpui::test]
fn in_a_submenu_a_key_that_several_items_have_goes_round_them(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    // The first I selects the first item with it, and nothing runs.
    cx.simulate_keystrokes("i");
    assert!(ran(&probe, cx).is_empty());
    cx.simulate_keystrokes("enter");
    assert_eq!(ran(&probe, cx), ["inner"]);

    let (probe, cx) = self::probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("i i enter");
    assert_eq!(ran(&probe, cx), ["third"]);

    let (probe, cx) = self::probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("i i i enter");
    assert_eq!(ran(&probe, cx), ["inner"], "round the end to the first");
}

#[gpui::test]
fn in_a_submenu_a_gray_item_is_passed_over_and_a_gray_key_runs_nothing(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("g");
    assert!(ran(&probe, cx).is_empty());
    let bar = probe.read_with(cx, |p, _| p.menu_bar.clone());
    assert_eq!(
        bar.read_with(cx, |b, _| b.selected_index),
        Some(0),
        "still open"
    );
    // K is after the gray item: the selection passes over it.
    cx.simulate_keystrokes("k");
    assert_eq!(ran(&probe, cx), ["third"]);
}

#[gpui::test]
fn in_a_submenu_a_key_that_no_item_has_does_nothing(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("z");
    assert!(ran(&probe, cx).is_empty());
    let bar = probe.read_with(cx, |p, _| p.menu_bar.clone());
    assert_eq!(
        bar.read_with(cx, |b, _| b.selected_index),
        Some(0),
        "still open"
    );
    // The submenu still has the focus: Enter runs the item it had selected.
    cx.simulate_keystrokes("enter");
    assert_eq!(ran(&probe, cx), ["inner"]);
}

#[gpui::test]
fn in_a_submenu_the_keys_go_on_from_where_the_arrows_left_the_selection(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    // I selects the first one; Down moves to 次; the next I after it is the other one.
    cx.simulate_keystrokes("i");
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("i");
    cx.simulate_keystrokes("enter");
    assert_eq!(ran(&probe, cx), ["third"]);
}

#[gpui::test]
fn in_a_submenu_the_first_level_keys_stay_with_the_submenu(cx: &mut TestAppContext) {
    // A is the first level's key; in the submenu it is nobody's.
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("a");
    assert!(ran(&probe, cx).is_empty());
}

#[gpui::test]
fn a_submenu_takes_its_keys_again_after_the_menu_was_closed_and_opened(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with_submenu(cx);
    let bar = probe.read_with(cx, |p, _| p.menu_bar.clone());
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("escape");
    bar.update_in(cx, |bar, window, cx| {
        bar.set_selected_index(None, window, cx)
    });
    bar.update_in(cx, |bar, window, cx| {
        bar.set_selected_index(Some(0), window, cx)
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("j");
    assert_eq!(ran(&probe, cx), ["second"]);
}

/// The window list submenu: its items are `1 name`, `2 name` and the digits are their keys.
#[gpui::test]
fn the_digits_of_the_window_list_submenu_run_its_items(cx: &mut TestAppContext) {
    let list = || {
        let name = |name: &str| MenuLabel::starting_with_key(name).marked();
        let key_w = |name: &str| MenuLabel::written(name).marked();
        Menu::new(key_w("ウィンドウ(W)")).items([MenuItem::submenu(
            Menu::new(key_w("ウィンドウ一覧(W)")).items([
                MenuItem::action(name("1 一つ目 *"), First),
                MenuItem::action(name("2 二つ目"), Second),
                MenuItem::action(name("A 十一番目"), Third),
            ]),
        )])
    };
    let (probe, cx) = probe_with_marked(cx, list());
    cx.simulate_keystrokes("w");
    cx.simulate_keystrokes("2");
    assert_eq!(ran(&probe, cx), ["second"]);
    let (probe, cx) = self::probe_with_marked(cx, list());
    cx.simulate_keystrokes("w");
    cx.simulate_keystrokes("a");
    assert_eq!(ran(&probe, cx), ["third"]);
}

#[gpui::test]
fn a_submenu_that_is_left_and_entered_again_starts_from_its_first_row(cx: &mut TestAppContext) {
    // `s i i`: the registry saw the selection reach the third row. Left and Right go out and in
    // again, where gpui-component selects the first row; K must still run 三(K), not the item
    // one Down after the first row.
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("i i left right k");
    assert_eq!(ran(&probe, cx), ["third"]);
}

#[gpui::test]
fn a_submenu_that_is_entered_again_after_the_arrows_moved_in_it_is_not_followed_wrongly(
    cx: &mut TestAppContext,
) {
    let (probe, cx) = probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    // I selects the first row, Down the second, Left/Right out and in: the keys start again from
    // nothing selected, so I, I is the first row and then the third (a stale position, the
    // second row, would make the first I the third and the next one the first).
    cx.simulate_keystrokes("i down left right i i enter");
    assert_eq!(ran(&probe, cx), ["third"]);
    let (probe, cx) = self::probe_with_submenu(cx);
    cx.simulate_keystrokes("s");
    cx.simulate_keystrokes("i down down left right j");
    assert_eq!(ran(&probe, cx), ["second"]);
}

/// A label as `[MainMenu]` makes it from the name and the key of a row.
fn label(name: &str, key: char, parentheses: bool) -> String {
    MenuLabel::with_key(name, Some(key), parentheses).marked()
}

/// A menu with the setting 「アクセスキーを必ず( )付で表示」 off: `Save` shows no key, and so does the submenu
/// `More`.
fn menu_without_brackets() -> Menu {
    Menu::new(label("File", 'F', false)).items([
        MenuItem::action(label("Open", 'O', false), First),
        MenuItem::action(label("Save", 'A', false), Second),
        MenuItem::submenu(Menu::new(label("More", 'M', false)).items([
            MenuItem::action(label("Print", 'P', false), Third),
            MenuItem::action(label("Find", 'N', false), Inner),
        ])),
    ])
}

#[gpui::test]
fn a_key_that_the_label_does_not_show_in_brackets_works(cx: &mut TestAppContext) {
    let (probe, cx) = probe_with_marked(cx, menu_without_brackets());
    let bar = probe.read_with(cx, |p, _| p.menu_bar.clone());
    assert_eq!(bar.read_with(cx, |b, cx| b.menu_names(cx)), ["File"]);
    cx.simulate_keystrokes("a");
    assert_eq!(ran(&probe, cx), ["second"]);
    // The menu itself opens by its key.
    assert!(bar.update_in(cx, |bar, window, cx| bar.open_by_key('F', window, cx)));
    cx.run_until_parked();
    cx.simulate_keystrokes("m");
    cx.simulate_keystrokes("n");
    assert_eq!(ran(&probe, cx), ["second", "inner"]);
}

/// A key press with Shift that types `typed`, as the systems tell it: the key is named by the character and
/// Shift is not among the modifiers.
fn press_sign(cx: &mut gpui::VisualTestContext, typed: &str) {
    let keystroke = gpui::Keystroke {
        modifiers: Modifiers::default(),
        key: typed.to_owned(),
        key_char: Some(typed.to_owned()),
    };
    cx.update(|window, cx| window.dispatch_keystroke(keystroke, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn a_key_that_is_no_letter_works_in_a_menu_and_in_a_submenu(cx: &mut TestAppContext) {
    let menu = || {
        Menu::new(label("検索", 'S', true)).items([
            MenuItem::action(label("前", '-', true), First),
            MenuItem::action(label("後", ':', true), Second),
            MenuItem::submenu(Menu::new(label("枝", '@', true)).items([
                MenuItem::action(label("中", '[', true), Inner),
                MenuItem::action(label("外", '^', true), Third),
            ])),
        ])
    };
    let (probe, cx) = probe_with_marked(cx, menu());
    press_sign(cx, ";");
    assert!(ran(&probe, cx).is_empty(), "the key of `:` types `;` here");
    press_sign(cx, ":");
    assert_eq!(ran(&probe, cx), ["second"]);

    let (probe, cx) = self::probe_with_marked(cx, menu());
    press_sign(cx, "@");
    press_sign(cx, "^");
    assert_eq!(ran(&probe, cx), ["third"]);
}

#[gpui::test]
fn a_file_name_shows_as_it_is_and_gives_no_key(cx: &mut TestAppContext) {
    let name = "1 R&D (F).txt";
    let file = MenuLabel::starting_with_key(name).marked();
    let menu = |file: String| Menu::new("m").items([MenuItem::action(file, First)]);
    let (probe, cx) = probe_with_marked(cx, menu(file.clone()));
    let items = menu(file).owned().items;
    let drawn = cx.update(|window, _| {
        let mode = IconMode {
            enabled: false,
            scale: 1.0,
        };
        fit_width(items, window, Place::at(window, px(0.)), mode).0
    });
    assert!(matches!(&drawn[0], OwnedMenuItem::Action { name: drawn, .. } if drawn == name));
    cx.simulate_keystrokes("d f");
    assert!(ran(&probe, cx).is_empty());
    cx.simulate_keystrokes("1");
    assert_eq!(ran(&probe, cx), ["first"]);
}
