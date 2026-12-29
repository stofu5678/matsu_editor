//! The association check boxes of the type list, with a fake in place of the registry (the real
//! one is Windows only). Nothing here touches the registry or the file system's paths.

use std::io;
use std::sync::{Arc, Mutex};

use gpui::{Entity, TestAppContext, VisualTestContext};
use matsu_platform::file_association::{Applied, CancelFlag, Change, TypeOutcome, TypeState};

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
    /// The extensions of the type that has the note of several lines.
    overridden: Option<String>,
}

struct Fake(Arc<Mutex<Registry>>);

impl Backend for Fake {
    fn supported(&self) -> bool {
        true
    }

    fn read(&self, exts: &str) -> io::Result<TypeState> {
        let r = self.0.lock().unwrap();
        if r.fail_read {
            return Err(io::Error::other("no program path"));
        }
        Ok(TypeState {
            available: !exts.is_empty(),
            menu: r.menu,
            default: r.default,
            overridden: r
                .overridden
                .iter()
                .filter(|o| *o == exts)
                .cloned()
                .collect(),
            ..TypeState::default()
        })
    }

    fn write(&self, exts: &str, change: Change, _cancel: &CancelFlag) -> io::Result<Applied> {
        let mut r = self.0.lock().unwrap();
        r.writes.push((exts.to_owned(), change));
        match change {
            Change::Menu(on) => {
                r.menu = on;
                r.default = on;
            }
            Change::Default(on) => r.default = on,
        }
        Ok(Applied::default())
    }
}

/// A list with the fake registry, the type `index` selected.
fn list_with_fake(
    cx: &mut VisualTestContext,
    index: usize,
) -> (Entity<TypeList>, Arc<Mutex<Registry>>) {
    let view = view_of(cx);
    let list = open_list(&view, cx);
    let registry = Arc::new(Mutex::new(Registry::default()));
    select(&list, cx, index);
    list.update(cx, |l, lcx| {
        l.backend = Arc::new(Fake(registry.clone()));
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
    assert!(registry.lock().unwrap().writes.is_empty());
    cx.simulate_prompt_answer("はい(Y)");
    cx.run_until_parked();
    let exts = "txt,log,1st,err,ps";
    assert_eq!(
        registry.lock().unwrap().writes,
        [(exts.to_owned(), Change::Menu(true))]
    );
    // The double click is now a tab stop; Space turns it off, without asking again.
    focus_default(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(
        registry.lock().unwrap().writes[1],
        (exts.to_owned(), Change::Default(false))
    );
    assert!(registry.lock().unwrap().menu);
}

#[gpui::test]
fn a_click_asks_for_the_state_the_box_shows_and_reads_the_registry_after_the_question(
    cx: &mut TestAppContext,
) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    // Drawn as "not associated": the click wants "associated" ...
    focus_menu(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    // ... but another program did it while the question was open: nothing is written, and the
    // box is drawn again from the registry. (A toggle of the state read later would have turned it
    // off.)
    {
        let mut r = registry.lock().unwrap();
        r.menu = true;
        r.default = true;
    }
    cx.simulate_prompt_answer("はい(Y)");
    cx.run_until_parked();
    assert!(registry.lock().unwrap().writes.is_empty());
    assert!(registry.lock().unwrap().menu);
    let drawn = list.read_with(cx, |l, _| l.association.as_ref().map(|s| s.menu));
    assert_eq!(drawn, Some(true));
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
    assert!(registry.lock().unwrap().writes.is_empty());
}

#[gpui::test]
fn a_check_box_that_turns_grey_does_not_take_the_keys_of_the_dialog(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    registry.lock().unwrap().menu = true;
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
    assert!(registry.lock().unwrap().writes.is_empty());
}

#[gpui::test]
fn a_failure_to_read_is_not_taken_for_not_associated(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    registry.lock().unwrap().fail_read = true;
    list.update(cx, |l, lcx| {
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    focus_menu(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    // Nothing is written; the user is told (a box), not asked.
    assert!(registry.lock().unwrap().writes.is_empty());
}

/// Linux: the menu check box cannot be changed, and the double click works without it.
struct Declared(Arc<Mutex<Registry>>);

impl Backend for Declared {
    fn supported(&self) -> bool {
        true
    }

    fn read(&self, exts: &str) -> io::Result<TypeState> {
        let r = self.0.lock().unwrap();
        Ok(TypeState {
            available: !exts.is_empty(),
            menu: false,
            default: r.default,
            ..TypeState::default()
        })
    }

    fn write(&self, exts: &str, change: Change, _cancel: &CancelFlag) -> io::Result<Applied> {
        let mut r = self.0.lock().unwrap();
        r.writes.push((exts.to_owned(), change));
        if let Change::Default(on) = change {
            r.default = on;
        }
        Ok(Applied::default())
    }

    fn menu_editable(&self) -> bool {
        false
    }

    fn alert(&self) -> matsu_i18n::Key {
        matsu_i18n::key!("windows-assoc-ask-linux")
    }
}

#[gpui::test]
fn where_the_menu_item_cannot_be_changed_the_double_click_still_works(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let view = view_of(cx);
    let list = open_list(&view, cx);
    let registry = Arc::new(Mutex::new(Registry::default()));
    select(&list, cx, 1);
    list.update(cx, |l, lcx| {
        l.backend = Arc::new(Declared(registry.clone()));
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    // The menu check box does nothing.
    focus_menu(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert!(registry.lock().unwrap().writes.is_empty());
    // The double click asks (with the question of this backend), then writes.
    focus_default(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("はい(Y)");
    cx.run_until_parked();
    assert_eq!(
        registry.lock().unwrap().writes,
        [("txt,log,1st,err,ps".to_owned(), Change::Default(true))]
    );
    assert!(registry.lock().unwrap().default);
}

/// Linux where the desktop answers another application after the write.
struct OtherDefault(Arc<Mutex<Registry>>);

impl Backend for OtherDefault {
    fn supported(&self) -> bool {
        true
    }

    fn read(&self, exts: &str) -> io::Result<TypeState> {
        let r = self.0.lock().unwrap();
        Ok(TypeState {
            available: !exts.is_empty(),
            menu: true,
            default: r.default,
            ..TypeState::default()
        })
    }

    fn write(&self, _exts: &str, change: Change, _cancel: &CancelFlag) -> io::Result<Applied> {
        let mut r = self.0.lock().unwrap();
        if let Change::Default(on) = change {
            r.default = on;
        }
        Ok(Applied {
            other_default: vec![("text/plain".to_owned(), "other.desktop".to_owned())],
            ..Applied::default()
        })
    }

    fn menu_editable(&self) -> bool {
        false
    }
}

#[gpui::test]
fn a_write_that_the_desktop_does_not_follow_is_told_with_its_answer(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let view = view_of(cx);
    let list = open_list(&view, cx);
    let registry = Arc::new(Mutex::new(Registry::default()));
    select(&list, cx, 1);
    list.update(cx, |l, lcx| {
        l.backend = Arc::new(OtherDefault(registry.clone()));
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    focus_default(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    cx.simulate_prompt_answer("はい(Y)");
    cx.run_until_parked();
    // The write was made, and the user is told (a box) what the desktop answers.
    assert!(registry.lock().unwrap().default);
    assert!(cx.has_pending_prompt());
}

#[gpui::test]
fn two_questions_answered_in_turn_make_one_write(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    focus_menu(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    // A second click while the first question is open.
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    cx.simulate_prompt_answer("はい(Y)");
    // Whether the second question was opened (it is, when the first one does not block the keys):
    // answer it too, before the first write has had its turn.
    if cx.has_pending_prompt() {
        cx.simulate_prompt_answer("はい(Y)");
    }
    cx.run_until_parked();
    assert_eq!(registry.lock().unwrap().writes.len(), 1);
    assert!(list.read_with(cx, |l, _| l.write_task.is_none()));
}

/// macOS: the double click can be turned on, but there is no way to turn it off again.
struct NoRemoval(Arc<Mutex<Registry>>);

impl Backend for NoRemoval {
    fn supported(&self) -> bool {
        true
    }

    fn read(&self, exts: &str) -> io::Result<TypeState> {
        let r = self.0.lock().unwrap();
        Ok(TypeState {
            available: !exts.is_empty(),
            menu: true,
            default: r.default,
            ..TypeState::default()
        })
    }

    fn write(&self, exts: &str, change: Change, _cancel: &CancelFlag) -> io::Result<Applied> {
        let mut r = self.0.lock().unwrap();
        r.writes.push((exts.to_owned(), change));
        if let Change::Default(on) = change {
            r.default = on;
        }
        Ok(Applied {
            outcomes: vec![
                TypeOutcome {
                    name: "public.plain-text".to_owned(),
                    error: None,
                },
                TypeOutcome {
                    name: "public.log".to_owned(),
                    error: Some("The user declined the change".to_owned()),
                },
            ],
            ..Applied::default()
        })
    }

    fn menu_editable(&self) -> bool {
        false
    }

    fn can_turn_off(&self) -> bool {
        false
    }
}

#[gpui::test]
fn where_the_default_cannot_be_taken_away_the_box_says_how_and_writes_nothing(
    cx: &mut TestAppContext,
) {
    let (_ini, handle) = setup(cx, "");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let view = view_of(cx);
    let list = open_list(&view, cx);
    let registry = Arc::new(Mutex::new(Registry::default()));
    select(&list, cx, 1);
    list.update(cx, |l, lcx| {
        l.backend = Arc::new(NoRemoval(registry.clone()));
        l.read_association(lcx);
        lcx.notify();
    });
    cx.run_until_parked();
    // Turning it on asks once, writes, and tells what happened to each type in one box.
    focus_default(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("はい(Y)");
    cx.run_until_parked();
    assert_eq!(
        registry.lock().unwrap().writes,
        [("txt,log,1st,err,ps".to_owned(), Change::Default(true))]
    );
    // The result box is open (one box for the whole action); close it.
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("OK");
    cx.run_until_parked();
    // The box is on now; pressing it again explains and writes nothing (and does not ask).
    focus_default(&list, cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("OK");
    cx.run_until_parked();
    assert_eq!(registry.lock().unwrap().writes.len(), 1);
    assert!(registry.lock().unwrap().default);
}

#[gpui::test]
fn the_list_gives_way_to_the_rows_below_it(cx: &mut TestAppContext) {
    // more types than the window has room for
    let mut types = "[Other]\r\nnTypesCount=60\r\n".to_owned();
    for i in 17..60 {
        types.push_str(&format!("[Types({i})]\r\nszTypeName=T{i}\r\n"));
    }
    let (_ini, handle) = setup(cx, &types);
    let cx = &mut VisualTestContext::from_window(handle, cx);
    let (list, registry) = list_with_fake(cx, 1);
    let mut heights = Vec::new();
    // a note under the check boxes takes its room from the list too
    for fail_read in [false, true] {
        registry.lock().unwrap().fail_read = fail_read;
        list.update(cx, |l, lcx| {
            l.read_association(lcx);
            lcx.notify();
        });
        for height in [1000., 700., 640.] {
            cx.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(height)));
            cx.run_until_parked();
            let mut bounds = |name| cx.debug_bounds(name).expect(name);
            let area = bounds("type-list-overlay");
            let (middle, side) = (bounds("type-list-middle"), bounds("type-list-side"));
            let below = bounds("type-list-association");
            // the margin of the area, and the border and the padding of the panel
            let bottom = area.bottom() - gpui::px(16. + 1. + 16.);
            assert!(below.bottom() <= bottom, "{height}: {below:?} {area:?}");
            assert!(below.top() >= middle.bottom(), "{height}: {below:?}");
            assert!(side.bottom() <= middle.bottom(), "{height}: {side:?}");
            heights.push(middle.size.height);
        }
    }
    assert!(
        heights[0] > heights[1] && heights[1] > heights[2],
        "{heights:?}"
    );
    assert!(heights[4] < heights[1], "{heights:?}");
}

/// The type `selected` is selected, and once its frames have come its row is in view: in the list, which hides the rest,
/// and in the panel, which has a margin of 16 px in the area.
fn assert_selected_in_view(
    list: &Entity<TypeList>,
    cx: &mut VisualTestContext,
    what: &str,
    selected: usize,
) {
    cx.run_until_parked();
    crate::scroll_row::let_frames_pass(cx);
    assert_eq!(list.read_with(cx, |l, _| l.selected), selected, "{what}");
    let area = cx.debug_bounds("type-list-overlay").expect("the area");
    let (row, part) = list.read_with(cx, |l, _| {
        let mut row = l.scroll.bounds_for_item(selected).expect("the row");
        row.origin.y += l.scroll.offset().y;
        (row, l.scroll.bounds())
    });
    let border = gpui::px(1.);
    for (top, bottom) in [
        (part.top(), part.bottom()),
        (
            area.top() + gpui::px(16.) + border,
            area.bottom() - gpui::px(16.) - border,
        ),
    ] {
        let near = gpui::px(0.5);
        assert!(
            row.top() >= top - near && row.bottom() <= bottom + near,
            "{what}: {row:?} in {top:?}..{bottom:?}"
        );
    }
}

#[gpui::test]
fn the_keys_bring_the_selected_row_into_view_in_a_low_window(cx: &mut TestAppContext) {
    let mut types = "[Other]\r\nnTypesCount=60\r\n".to_owned();
    for i in 17..60 {
        types.push_str(&format!("[Types({i})]\r\nszTypeName=T{i}\r\n"));
    }
    let (_ini, handle) = setup(cx, &types);
    let cx = &mut VisualTestContext::from_window(handle, cx);
    cx.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(300.)));
    let (list, _registry) = list_with_fake(cx, 1);
    let last = list.read_with(cx, |l, _| l.labels.len() - 1);
    // the row that is selected when the list opens
    select(&list, cx, last);
    assert_selected_in_view(&list, cx, "opened", last);
    for height in [420., 300., 200.] {
        cx.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(height)));
        cx.run_until_parked();
        for (key, selected) in [
            ("home", 0),
            ("end", last),
            ("up", last - 1),
            ("pageup", last - 11),
            ("home", 0),
            ("pagedown", 10),
            ("down", 11),
            ("end", last),
        ] {
            cx.simulate_keystrokes(key);
            assert_selected_in_view(&list, cx, &format!("{height}, {key}"), selected);
        }
        // the panel was scrolled to its bottom by hand
        list.update(cx, |l, cx| {
            l.panel_scroll
                .set_offset(gpui::point(gpui::px(0.), gpui::px(-10000.)));
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("home");
        assert_selected_in_view(&list, cx, &format!("{height}, home from the bottom"), 0);
    }
}

#[gpui::test]
fn a_type_that_was_just_made_is_in_view_in_a_low_window(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "[Other]\r\nnTypesCount=40\r\n");
    let cx = &mut VisualTestContext::from_window(handle, cx);
    cx.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(300.)));
    let (list, _registry) = list_with_fake(cx, 1);
    // both are put at the end of the list, far from the row that is in view
    for (what, count) in [("add", 41), ("copy", 42)] {
        cx.simulate_keystrokes("home down");
        assert_selected_in_view(&list, cx, "the second type", 1);
        list.update_in(cx, |l, window, lcx| match what {
            "add" => l.add(window, lcx),
            _ => l.copy(window, lcx),
        });
        cx.run_until_parked();
        assert_eq!(list.read_with(cx, |l, _| l.labels.len()), count);
        let made = list.read_with(cx, |l, _| l.selected);
        assert!(made != 1, "{what}");
        assert_selected_in_view(&list, cx, what, made);
    }
}

#[gpui::test]
fn the_selected_row_stays_in_view_when_its_note_makes_the_list_shorter(cx: &mut TestAppContext) {
    let types = "[Other]\r\nnTypesCount=60\r\n[Types(45)]\r\nszTypeName=T45\r\nszTypeExts=x45\r\n";
    let (_ini, handle) = setup(cx, types);
    let cx = &mut VisualTestContext::from_window(handle, cx);
    cx.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(700.)));
    let (list, registry) = list_with_fake(cx, 1);
    registry.lock().unwrap().overridden = Some("x45".to_owned());
    // from above: the row before is the lowest in view
    cx.simulate_keystrokes("home");
    assert_selected_in_view(&list, cx, "home", 0);
    for selected in 1..45 {
        cx.simulate_keystrokes("down");
        assert_selected_in_view(&list, cx, "down", selected);
    }
    let before = cx.debug_bounds("type-list-middle").unwrap().size.height;
    cx.simulate_keystrokes("down");
    assert_selected_in_view(&list, cx, "the type with the note", 45);
    let after = cx.debug_bounds("type-list-middle").unwrap().size.height;
    assert!(after < before - gpui::px(22.), "{after:?} {before:?}");
}

/// The list as Windows shows it, with the check boxes of the association.
pub(crate) fn open_with_association(cx: &mut TestAppContext, window: gpui::AnyWindowHandle) {
    list_with_fake(&mut VisualTestContext::from_window(window, cx), 1);
}
