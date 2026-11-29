//! The association check boxes of the type list, with a fake in place of the registry (the real
//! one is Windows only). Nothing here touches the registry or the file system's paths.

use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use gpui::{Entity, TestAppContext, VisualTestContext};
use matsu_platform::file_association::{Change, TypeState};

use super::list::TypeList;
use super::list_assoc::Backend;
use super::list_tests::{open_list, select, setup};
use super::tests::view_of;

/// What the fake registry holds, and what was written to it.
#[derive(Default)]
struct Registry {
    menu: bool,
    default: bool,
    writes: Vec<(String, Change)>,
    fail_read: bool,
}

struct Fake(Rc<RefCell<Registry>>);

impl Backend for Fake {
    fn supported(&self) -> bool {
        true
    }

    fn read(&self, exts: &str) -> io::Result<TypeState> {
        let r = self.0.borrow();
        if r.fail_read {
            return Err(io::Error::other("no program path"));
        }
        Ok(TypeState {
            available: !exts.is_empty(),
            menu: r.menu,
            default: r.default,
            ..TypeState::default()
        })
    }

    fn write(&self, exts: &str, change: Change) -> io::Result<()> {
        let mut r = self.0.borrow_mut();
        r.writes.push((exts.to_owned(), change));
        match change {
            Change::Menu(on) => {
                r.menu = on;
                r.default = on;
            }
            Change::Default(on) => r.default = on,
        }
        Ok(())
    }
}

/// A list with the fake registry, the type `index` selected.
fn list_with_fake(
    cx: &mut VisualTestContext,
    index: usize,
) -> (Entity<TypeList>, Rc<RefCell<Registry>>) {
    let view = view_of(cx);
    let list = open_list(&view, cx);
    let registry = Rc::new(RefCell::new(Registry::default()));
    select(&list, cx, index);
    list.update(cx, |l, lcx| {
        l.backend = Box::new(Fake(registry.clone()));
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    (list, registry)
}

fn focus_menu(list: &Entity<TypeList>, cx: &mut VisualTestContext) {
    list.update_in(cx, |l, window, lcx| window.focus(&l.menu_focus, lcx));
}

fn focus_default(list: &Entity<TypeList>, cx: &mut VisualTestContext) {
    list.update_in(cx, |l, window, lcx| window.focus(&l.default_focus, lcx));
}

#[gpui::test]
fn space_on_the_check_boxes_changes_the_association_and_asks_once(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    // テキスト (type 1) has extensions.
    let (list, registry) = list_with_fake(cx, 1);
    focus_menu(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    // The warning comes first, and nothing is written before the answer.
    assert!(cx.has_pending_prompt());
    assert!(registry.borrow().writes.is_empty());
    cx.simulate_prompt_answer("はい(Y)");
    cx.run_until_parked();
    let exts = "txt,log,1st,err,ps";
    assert_eq!(
        registry.borrow().writes,
        [(exts.to_owned(), Change::Menu(true))]
    );
    // The double click is now a tab stop; Space turns it off, without asking again.
    focus_default(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(
        registry.borrow().writes[1],
        (exts.to_owned(), Change::Default(false))
    );
    assert!(registry.borrow().menu);
}

#[gpui::test]
fn a_click_reads_the_registry_again_instead_of_trusting_what_was_drawn(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    // Drawn as "not associated" ...
    focus_menu(&list, cx);
    // ... but another type (or program) associated the extensions meanwhile.
    {
        let mut r = registry.borrow_mut();
        r.menu = true;
        r.default = true;
    }
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    cx.simulate_prompt_answer("はい(Y)");
    cx.run_until_parked();
    // The click removes it; it does not "add" a second time.
    assert_eq!(
        registry.borrow().writes.last().unwrap().1,
        Change::Menu(false)
    );
    assert!(!registry.borrow().menu);
}

#[gpui::test]
fn a_type_without_extensions_has_grey_check_boxes_that_do_nothing(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    // 基本 (type 0) has none.
    let (list, registry) = list_with_fake(cx, 0);
    focus_menu(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert!(registry.borrow().writes.is_empty());
}

#[gpui::test]
fn a_check_box_that_turns_grey_does_not_take_the_keys_of_the_dialog(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    registry.borrow_mut().menu = true;
    list.update(cx, |l, lcx| {
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    focus_default(&list, cx);
    // The selection moves to 基本, which has no extensions: both boxes turn grey.
    select(&list, cx, 0);
    list.update(cx, |l, lcx| {
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    // Esc still reaches the dialog and closes it.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let view = view_of(cx);
    assert!(view.read_with(cx, |v, _| v.doc_type.list.is_none()));
}

#[gpui::test]
fn the_double_click_is_grey_until_the_menu_item_is_on(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    focus_default(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert!(registry.borrow().writes.is_empty());
}

#[gpui::test]
fn a_failure_to_read_is_not_taken_for_not_associated(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    registry.borrow_mut().fail_read = true;
    list.update(cx, |l, lcx| {
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    focus_menu(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    // Nothing is written; the user is told (a box), not asked.
    assert!(registry.borrow().writes.is_empty());
}

/// Linux: the menu check box cannot be changed, and the double click works without it.
struct Declared(Rc<RefCell<Registry>>);

impl Backend for Declared {
    fn supported(&self) -> bool {
        true
    }

    fn read(&self, exts: &str) -> io::Result<TypeState> {
        let r = self.0.borrow();
        Ok(TypeState {
            available: !exts.is_empty(),
            menu: false,
            default: r.default,
            ..TypeState::default()
        })
    }

    fn write(&self, exts: &str, change: Change) -> io::Result<()> {
        let mut r = self.0.borrow_mut();
        r.writes.push((exts.to_owned(), change));
        if let Change::Default(on) = change {
            r.default = on;
        }
        Ok(())
    }

    fn menu_editable(&self) -> bool {
        false
    }

    fn alert(&self) -> &'static str {
        "linux alert"
    }
}

#[gpui::test]
fn where_the_menu_item_cannot_be_changed_the_double_click_still_works(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let view = view_of(cx);
    let list = open_list(&view, cx);
    let registry = Rc::new(RefCell::new(Registry::default()));
    select(&list, cx, 1);
    list.update(cx, |l, lcx| {
        l.backend = Box::new(Declared(registry.clone()));
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    // The menu check box does nothing.
    focus_menu(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert!(registry.borrow().writes.is_empty());
    // The double click asks (with the question of this backend), then writes.
    focus_default(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("はい(Y)");
    cx.run_until_parked();
    assert_eq!(
        registry.borrow().writes,
        [("txt,log,1st,err,ps".to_owned(), Change::Default(true))]
    );
    assert!(registry.borrow().default);
}
