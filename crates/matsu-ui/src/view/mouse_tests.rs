//! Tests of the mouse in the editor view, in GPUI's headless test window (see `tests.rs`): the
//! clicks and drags of Sakura (`CEditView_Mouse.cpp`) with the keys held. The selections
//! themselves are tested without a window in `matsu_commands::context::mouse` and `mouse_drop`;
//! here the events are turned into them.

use std::sync::Mutex;

use gpui::{
    AppContext as _, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext,
    VisualTestContext, point, px,
};
use matsu_commands::edit_options::{self, EditOptions};
use matsu_commands::keymap::{Key, MouseAction, UserRow};
use matsu_core::buffer::{Document, Pos};
use matsu_core::model::DocumentModel;

use super::EditorView;
use super::mouse::next_click_phase;
use super::tests::{Fixture, point_of, setup};
use crate::document::SharedDocument;
use crate::settings::UserSettings;

/// The tests that read or change the options of the mouse run one at a time: the options are
/// shared by the whole process.
static OPTIONS: Mutex<()> = Mutex::new(());

/// Puts the options back when a test ends, also when it fails.
struct Restore<'a>(
    #[expect(
        dead_code,
        reason = "the field is never read: it holds the lock until the value is dropped"
    )]
    std::sync::MutexGuard<'a, ()>,
);

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        edit_options::set(EditOptions::default());
    }
}

fn options() -> Restore<'static> {
    let guard = OPTIONS.lock().unwrap_or_else(|e| e.into_inner());
    edit_options::set(EditOptions::default());
    Restore(guard)
}

fn down(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>, count: usize, m: Modifiers) {
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: m,
        click_count: count,
        first_mouse: false,
    });
}

fn up(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>, m: Modifiers) {
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: m,
        click_count: 1,
    });
}

fn drag_to(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>, m: Modifiers) {
    cx.simulate_mouse_move(at, MouseButton::Left, m);
}

/// A click series: a press and a release for each count.
fn click_series(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>, count: usize) {
    for n in 1..=count {
        down(cx, at, n, Modifiers::default());
        up(cx, at, Modifiers::default());
    }
}

/// A point in the line number column at the row.
fn gutter_of(f: &Fixture, cx: &mut VisualTestContext, row: usize) -> gpui::Point<gpui::Pixels> {
    let p = point_of(f, cx, row, 0);
    let origin = f.view.read_with(cx, |v, _| v.paint.unwrap().origin_x);
    point(px(origin - 2.0), p.y)
}

fn down_at(
    f: &Fixture,
    cx: &mut VisualTestContext,
    row: usize,
    col: usize,
    n: usize,
    m: Modifiers,
) {
    let p = point_of(f, cx, row, col);
    down(cx, p, n, m);
}

fn up_at(f: &Fixture, cx: &mut VisualTestContext, row: usize, col: usize, m: Modifiers) {
    let p = point_of(f, cx, row, col);
    up(cx, p, m);
}

fn drag_at(f: &Fixture, cx: &mut VisualTestContext, row: usize, col: usize, m: Modifiers) {
    let p = point_of(f, cx, row, col);
    drag_to(cx, p, m);
}

fn down_g(f: &Fixture, cx: &mut VisualTestContext, row: usize, n: usize, m: Modifiers) {
    let p = gutter_of(f, cx, row);
    down(cx, p, n, m);
}

fn up_g(f: &Fixture, cx: &mut VisualTestContext, row: usize, m: Modifiers) {
    let p = gutter_of(f, cx, row);
    up(cx, p, m);
}

fn drag_g(f: &Fixture, cx: &mut VisualTestContext, row: usize, m: Modifiers) {
    let p = gutter_of(f, cx, row);
    drag_to(cx, p, m);
}

fn selection(f: &Fixture, cx: &mut VisualTestContext) -> Option<(Pos, Pos)> {
    f.view.read_with(cx, |v, _| v.cursor.selection())
}

fn alt() -> Modifiers {
    Modifiers {
        alt: true,
        ..Default::default()
    }
}

fn ctrl() -> Modifiers {
    Modifiers {
        control: true,
        ..Default::default()
    }
}

#[test]
fn the_series_of_clicks_goes_to_four_and_starts_over() {
    assert_eq!(next_click_phase(1, 1), 1);
    assert_eq!(next_click_phase(1, 2), 2);
    assert_eq!(next_click_phase(2, 3), 3);
    assert_eq!(next_click_phase(3, 4), 4);
    // `OnLBUTTONDBLCLK` clears the check after the quadruple click: the next press is a plain one
    assert_eq!(next_click_phase(4, 5), 1);
    assert_eq!(next_click_phase(1, 6), 2);
    // a lone count of 3 (the press before it got lost) is still a click of the series
    assert_eq!(next_click_phase(1, 3), 2);
}

// ---- double, triple and quadruple clicks ----

#[gpui::test]
fn a_double_click_selects_a_word_and_the_drag_goes_by_words(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "foo bar baz");
    let p = point_of(&f, cx, 0, 5);
    click_series(cx, p, 1);
    down(cx, p, 2, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 4), Pos::new(0, 7))));
    // dragging to the middle of "baz" takes the whole word (`m_bBeginWordSelect`)
    drag_at(&f, cx, 0, 9, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 4), Pos::new(0, 11))));
    // and back into "foo"
    drag_at(&f, cx, 0, 1, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 0), Pos::new(0, 7))));
    up(cx, p, Modifiers::default());
}

#[gpui::test]
fn a_triple_click_selects_the_line_and_the_drag_goes_by_lines(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abc def\r\nghi\r\njkl\r\nmno");
    let p = point_of(&f, cx, 1, 1);
    click_series(cx, p, 2);
    down(cx, p, 3, Modifiers::default());
    // the line with its ending (`F_SELECTLINE`)
    assert_eq!(selection(&f, cx), Some((Pos::new(1, 0), Pos::new(2, 0))));
    // the "2.5 click": the drag takes whole lines, down
    drag_at(&f, cx, 2, 1, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(1, 0), Pos::new(3, 0))));
    // and up
    drag_at(&f, cx, 0, 2, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 0), Pos::new(2, 0))));
    up(cx, p, Modifiers::default());
    // the next press is a plain click: the caret moves and the selection is gone
    down_at(&f, cx, 3, 2, 1, Modifiers::default());
    up_at(&f, cx, 3, 2, Modifiers::default());
    assert_eq!(selection(&f, cx), None);
    assert_eq!(f.caret(cx), Pos::new(3, 2));
}

#[gpui::test]
fn a_quadruple_click_selects_all_and_the_series_starts_over(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abc\ndef\nghi");
    let p = point_of(&f, cx, 1, 1);
    click_series(cx, p, 3);
    down(cx, p, 4, Modifiers::default());
    up(cx, p, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 0), Pos::new(2, 3))));
    // the fifth press is a plain one, the sixth a double click
    down(cx, p, 5, Modifiers::default());
    up(cx, p, Modifiers::default());
    assert_eq!(selection(&f, cx), None);
    assert_eq!(f.caret(cx), Pos::new(1, 1));
    down(cx, p, 6, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(1, 0), Pos::new(1, 3))));
}

#[gpui::test]
fn the_double_click_follows_the_key_assignment(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abc def\nghi");
    // Sakura reads the row `ダブルクリック`: here it is changed to `F_SELECTLINE`
    f.view.update(cx, |v, _| {
        v.keymap.apply_user_rows(&[UserRow {
            key: Key::Mouse(MouseAction::DoubleClick),
            functions: [30403; 8],
        }]);
    });
    let p = point_of(&f, cx, 0, 5);
    down(cx, p, 1, Modifiers::default());
    up(cx, p, Modifiers::default());
    down(cx, p, 2, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 0), Pos::new(1, 0))));
}

// ---- the line number column ----

#[gpui::test]
fn a_click_in_the_line_number_column_selects_the_row(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abc\r\ndef\r\nghi\r\njkl");
    let p = gutter_of(&f, cx, 1);
    down(cx, p, 1, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(1, 0), Pos::new(2, 0))));
    // dragging down along the column adds rows
    drag_g(&f, cx, 2, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(1, 0), Pos::new(3, 0))));
    // up: from the end of the row that was pressed
    drag_g(&f, cx, 0, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 0), Pos::new(2, 0))));
    up(cx, p, Modifiers::default());
    // the last row has no ending: it is selected to the end of the text
    down_g(&f, cx, 3, 1, Modifiers::default());
    up_g(&f, cx, 3, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(3, 0), Pos::new(3, 3))));
    // a second press there is not a double click: it selects the row again
    down_g(&f, cx, 0, 1, Modifiers::default());
    down_g(&f, cx, 0, 2, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 0), Pos::new(1, 0))));
}

#[gpui::test]
fn shift_and_the_line_number_column_is_a_click_at_the_start_of_the_row(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abc\ndef\nghi");
    let at = point_of(&f, cx, 0, 2);
    down(cx, at, 1, Modifiers::default());
    up(cx, at, Modifiers::default());
    down_g(&f, cx, 2, 1, Modifiers::shift());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 2), Pos::new(2, 0))));
}

#[gpui::test]
fn the_ruler_does_nothing(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abc\ndef\nghi");
    let p = point_of(&f, cx, 2, 1);
    down(cx, p, 1, Modifiers::default());
    up(cx, p, Modifiers::default());
    let origin_y = f.view.read_with(cx, |v, _| v.paint.unwrap().origin_y);
    let ruler = point(p.x, px(origin_y - 2.0));
    down(cx, ruler, 1, Modifiers::default());
    up(cx, ruler, Modifiers::default());
    assert_eq!(f.caret(cx), Pos::new(2, 1));
}

// ---- Ctrl, Shift, Alt ----

#[gpui::test]
fn ctrl_click_selects_the_word_and_the_drag_goes_by_words(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "hello world again");
    down_at(&f, cx, 0, 7, 1, ctrl());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 6), Pos::new(0, 11))));
    drag_at(&f, cx, 0, 14, ctrl());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 6), Pos::new(0, 17))));
    up_at(&f, cx, 0, 14, ctrl());
}

#[gpui::test]
fn shift_click_extends_a_box_from_the_caret(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcd\nefgh\nijkl");
    down_at(&f, cx, 0, 1, 1, alt());
    drag_at(&f, cx, 1, 3, alt());
    up_at(&f, cx, 1, 3, alt());
    assert!(f.view.read_with(cx, |v, _| v.cursor.is_box()));
    // Sakura drops the box and selects from the caret
    down_at(&f, cx, 2, 2, 1, Modifiers::shift());
    f.view.read_with(cx, |v, _| {
        assert!(!v.cursor.is_box());
        assert_eq!(v.cursor.selection(), Some((Pos::new(1, 3), Pos::new(2, 2))));
    });
}

#[gpui::test]
fn alt_drag_selects_a_box_and_the_release_of_an_empty_one_ends_it(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcd\nefgh\nij");
    let start = point_of(&f, cx, 0, 1);
    down(cx, start, 1, alt());
    drag_at(&f, cx, 1, 3, alt());
    f.view.read_with(cx, |v, _| {
        assert!(v.cursor.is_box());
        assert_eq!(v.cursor.box_anchor_col(), Some(64));
        assert_eq!(v.cursor.box_caret_col(), Some(3 * 64));
    });
    // the corner can go right of a short row, into the empty space
    drag_at(&f, cx, 2, 5, alt());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.box_caret_col(), Some(5 * 64));
        assert_eq!(v.cursor.caret(), Pos::new(2, 2));
    });
    // back on the pressed cell: nothing is covered, and the release ends the box
    drag_to(cx, start, alt());
    up(cx, start, alt());
    f.view.read_with(cx, |v, _| {
        assert!(!v.cursor.is_box());
        assert_eq!(v.cursor.caret(), Pos::new(0, 1));
    });
    // a box that stays keeps its mode after the release
    down(cx, start, 1, alt());
    drag_at(&f, cx, 1, 3, alt());
    up_at(&f, cx, 1, 3, alt());
    f.view.read_with(cx, |v, cx| {
        assert!(v.cursor.is_box());
        let text = v.document.read(cx).doc().line(1).unwrap().unwrap().text;
        assert_eq!(text, "efgh");
    });
}

#[gpui::test]
fn a_box_over_tabs_and_wide_characters_follows_display_columns(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "あいう\r\na\tbc\r\nxyz");
    // Alt press between あ and い (column 2), drag to column 4 of the next row
    down_at(&f, cx, 0, 2, 1, alt());
    drag_at(&f, cx, 1, 4, alt());
    up_at(&f, cx, 1, 4, alt());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.box_anchor_col(), Some(2 * 64));
        assert_eq!(v.cursor.box_caret_col(), Some(4 * 64));
        assert_eq!(v.cursor.anchor(), Some(Pos::new(0, 3)));
        // the tab of the second row reaches column 4: the corner is on it or after it
        assert_eq!(v.cursor.caret().line, 1);
    });
    // the text of the box is what the columns cover: い on the first row, the tab on the second
    let text = f.view.update(cx, |v, cx| {
        v.run_with(cx, |c| c.box_text())
            .unwrap()
            .unwrap_or_default()
    });
    assert!(text.starts_with("い\r\n"), "{text:?}");
}

// ---- URLs ----

fn with_url_color<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
) -> (Fixture, &'a mut VisualTestContext) {
    let doc = Document::from_utf8(text.as_bytes().to_vec()).unwrap();
    let document = cx.new(|_| SharedDocument::new(DocumentModel::new(doc), None));
    let shared = document.clone();
    let settings = UserSettings::none().view_settings(Some("a.txt"));
    assert!(settings.coloring.shows_url(), "the basic type colors URLs");
    let (view, vcx) = cx.add_window_view(move |window, cx| {
        let mut view = EditorView::new(shared, cx);
        view.apply_settings(settings, cx);
        window.focus(&view.focus_handle, cx);
        view
    });
    (Fixture { document, view }, vcx)
}

#[gpui::test]
fn a_click_on_a_url_selects_it_and_a_double_click_opens_it(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = with_url_color(cx, "see https://example.com/a?b=1 now");
    let p = point_of(&f, cx, 0, 10);
    down(cx, p, 1, Modifiers::default());
    up(cx, p, Modifiers::default());
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 4), Pos::new(0, 29))));
    down(cx, p, 2, Modifiers::default());
    up(cx, p, Modifiers::default());
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://example.com/a?b=1")
    );
    // a click beside it selects nothing
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    up_at(&f, cx, 0, 1, Modifiers::default());
    assert_eq!(selection(&f, cx), None);
}

#[gpui::test]
fn the_setting_turns_the_selecting_of_urls_off(cx: &mut TestAppContext) {
    let _o = options();
    edit_options::set(EditOptions {
        select_clicked_url: false,
        ..EditOptions::default()
    });
    let (f, cx) = with_url_color(cx, "see https://example.com/a now");
    let p = point_of(&f, cx, 0, 10);
    down(cx, p, 1, Modifiers::default());
    up(cx, p, Modifiers::default());
    assert_eq!(selection(&f, cx), None);
    assert_eq!(f.caret(cx), Pos::new(0, 10));
}

#[gpui::test]
fn a_mail_address_opens_as_mailto(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = with_url_color(cx, "write to someone@example.com today");
    let p = point_of(&f, cx, 0, 12);
    down(cx, p, 1, Modifiers::default());
    up(cx, p, Modifiers::default());
    down(cx, p, 2, Modifiers::default());
    up(cx, p, Modifiers::default());
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("mailto:someone@example.com")
    );
}

// ---- drag and drop ----

fn select(f: &Fixture, cx: &mut VisualTestContext, from: Pos, to: Pos) {
    f.view.update(cx, |v, cx| {
        v.run_with(cx, |c| c.select_range(from, to)).unwrap();
    });
}

#[gpui::test]
fn dragging_the_selection_moves_it_as_one_undo_step(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    let inside = point_of(&f, cx, 0, 1);
    down(cx, inside, 1, Modifiers::default());
    let target = point_of(&f, cx, 0, 8);
    drag_to(cx, target, Modifiers::default());
    // the caret shows where the text would go, the selection stays
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.drop_caret, Some(Pos::new(0, 8)));
        assert_eq!(v.cursor.selection(), Some((Pos::new(0, 0), Pos::new(0, 3))));
    });
    up(cx, target, Modifiers::default());
    assert_eq!(f.lines(cx), ["def gabchi"]);
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 5), Pos::new(0, 8))));
    f.view.read_with(cx, |v, _| assert_eq!(v.drop_caret, None));
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(f.lines(cx), ["abcdef ghi"]);
}

#[gpui::test]
fn dragging_with_ctrl_copies(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "あいう\r\nえお");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, "あい".len()));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    let target = point_of(&f, cx, 1, 2);
    drag_to(cx, target, ctrl());
    up(cx, target, ctrl());
    assert_eq!(f.lines(cx), ["あいう", "えあいお"]);
    assert_eq!(
        selection(&f, cx),
        Some((Pos::new(1, "え".len()), Pos::new(1, "えあい".len())))
    );
}

#[gpui::test]
fn a_press_in_the_selection_without_a_drag_is_a_click(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef");
    select(&f, cx, Pos::new(0, 1), Pos::new(0, 5));
    let p = point_of(&f, cx, 0, 3);
    down(cx, p, 1, Modifiers::default());
    // nothing has changed until the button is released
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 1), Pos::new(0, 5))));
    up(cx, p, Modifiers::default());
    assert_eq!(selection(&f, cx), None);
    assert_eq!(f.caret(cx), Pos::new(0, 3));
}

#[gpui::test]
fn text_let_go_outside_the_view_is_not_moved(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 8, Modifiers::default());
    f.view.read_with(cx, |v, _| assert!(v.drop_caret.is_some()));
    let outside = point(px(-50.0), px(-50.0));
    up(cx, outside, Modifiers::default());
    assert_eq!(f.lines(cx), ["abcdef ghi"]);
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 0), Pos::new(0, 3))));
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.drop_caret, None);
        assert_eq!(v.drag, super::Drag::None);
    });
}

#[gpui::test]
fn dropping_on_the_selection_changes_nothing(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef");
    select(&f, cx, Pos::new(0, 1), Pos::new(0, 5));
    down_at(&f, cx, 0, 2, 1, Modifiers::default());
    let target = point_of(&f, cx, 0, 4);
    drag_to(cx, target, Modifiers::default());
    up(cx, target, Modifiers::default());
    assert_eq!(f.lines(cx), ["abcdef"]);
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 1), Pos::new(0, 5))));
}

#[gpui::test]
fn without_drag_and_drop_a_press_in_the_selection_selects_again(cx: &mut TestAppContext) {
    let _o = options();
    edit_options::set(EditOptions {
        drag_drop: false,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 8, Modifiers::default());
    up_at(&f, cx, 0, 8, Modifiers::default());
    assert_eq!(f.lines(cx), ["abcdef ghi"]);
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 1), Pos::new(0, 8))));
    // the drop source alone off: the same
    edit_options::set(EditOptions {
        drop_source: false,
        ..EditOptions::default()
    });
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 8, Modifiers::default());
    up_at(&f, cx, 0, 8, Modifiers::default());
    assert_eq!(f.lines(cx), ["abcdef ghi"]);
}

#[gpui::test]
fn dragging_a_box_moves_it(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcd\r\nefgh\r\nijkl\r\n");
    down_at(&f, cx, 0, 0, 1, alt());
    drag_at(&f, cx, 1, 2, alt());
    up_at(&f, cx, 1, 2, alt());
    // press inside the box, drop two rows down
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    let target = point_of(&f, cx, 2, 2);
    drag_to(cx, target, Modifiers::default());
    up(cx, target, Modifiers::default());
    assert_eq!(f.lines(cx), ["cd", "gh", "ijabkl", "  ef"]);
}

// ---- the side buttons ----

#[gpui::test]
fn the_side_buttons_run_their_functions(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abc\ndef");
    // no function is assigned to the side buttons by default: nothing happens
    let p = point_of(&f, cx, 1, 1);
    for button in [
        gpui::NavigationDirection::Back,
        gpui::NavigationDirection::Forward,
    ] {
        let button = MouseButton::Navigate(button);
        cx.simulate_mouse_down(p, button, Modifiers::default());
        cx.simulate_mouse_up(p, button, Modifiers::default());
    }
    assert_eq!(f.caret(cx), Pos::new(0, 0));
    // F_GOFILEEND on the back button, and F_GOFILETOP on the forward button with Ctrl
    f.view.update(cx, |v, _| {
        let mut back = [0; 8];
        back[0] = 30351;
        let mut forward = [0; 8];
        forward[2] = 30350;
        v.keymap.apply_user_rows(&[
            UserRow {
                key: Key::Mouse(MouseAction::LeftSideClick),
                functions: back,
            },
            UserRow {
                key: Key::Mouse(MouseAction::RightSideClick),
                functions: forward,
            },
        ]);
    });
    let back = MouseButton::Navigate(gpui::NavigationDirection::Back);
    cx.simulate_mouse_down(p, back, Modifiers::default());
    cx.simulate_mouse_up(p, back, Modifiers::default());
    assert_eq!(f.caret(cx), Pos::new(1, 3));
    let forward = MouseButton::Navigate(gpui::NavigationDirection::Forward);
    cx.simulate_mouse_down(p, forward, ctrl());
    cx.simulate_mouse_up(p, forward, ctrl());
    assert_eq!(f.caret(cx), Pos::new(0, 0));
}

// ---- the free cursor ----

#[gpui::test]
fn in_the_free_cursor_mode_a_click_right_of_the_text_puts_the_caret_there(cx: &mut TestAppContext) {
    // `CCaret::MoveCursorProperly`: the column of the click, when the mode is on.
    // This thread only: the other tests run at the same time with the options of the process.
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "ab\ncdef");
    down_at(&f, cx, 0, 6, 1, Modifiers::default());
    up_at(&f, cx, 0, 6, Modifiers::default());
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 2));
        assert_eq!(v.cursor.free_col(), Some(6 * 64));
        assert_eq!(v.caret_x(app).raw(), 6 * 64);
    });
    // typing there fills the gap with spaces
    cx.simulate_input("x");
    assert_eq!(f.lines(cx), ["ab    x", "cdef"]);
    // a click on the text leaves the gap
    down_at(&f, cx, 1, 1, 1, Modifiers::default());
    up_at(&f, cx, 1, 1, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.caret(), Pos::new(1, 1));
        assert_eq!(v.cursor.free_col(), None);
    });
}

#[gpui::test]
fn in_the_free_cursor_mode_a_click_right_of_a_wrapped_row_puts_the_caret_there(
    cx: &mut TestAppContext,
) {
    // `CCaret::MoveCursorProperly` tests `i >= nLineLen`, which is true at the end of a wrapped
    // layout row as well. The caret position is the end of the row, which the layout puts at the
    // start of the next row: the stored column says that the caret is on the row before.
    // This thread only: the other tests run at the same time with the options of the process.
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "abcdefghijklmnop\nxy");
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    // a click just at the end of the row (between columns 10 and 11) keeps the end of the row
    // and does not go to the start of the next one
    down_at(&f, cx, 0, 10, 1, Modifiers::default());
    up_at(&f, cx, 0, 10, Modifiers::default());
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 10));
        assert_eq!(v.cursor.free_col(), Some(10 * 64));
        assert_eq!(v.caret_row(app).row, 0);
    });
    // a layout change drops the mark: the caret is not in the gap when the wrap goes back
    f.view.update(cx, |v, cx| v.set_wrap_columns(20, cx));
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.free_col(), None);
        assert_eq!(v.caret_row(app).row, 1);
    });
    // row 0 is "abcdefghij", which fills the wrap column: the gap after it has no width, and
    // a click at column 14 puts the caret at the end of the row (`nMaxX`, the wrap column)
    down_at(&f, cx, 0, 14, 1, Modifiers::default());
    up_at(&f, cx, 0, 14, Modifiers::default());
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 10));
        assert_eq!(v.cursor.free_col(), Some(10 * 64));
        // drawn at the end of the first row, not at the start of the second
        assert_eq!(v.caret_row(app).row, 0);
        assert_eq!(v.caret_x(app).raw(), 10 * 64);
        // the status bar shows Sakura's line and column: line 1, column 11
        let status = crate::status_options::StatusbarOptions::default();
        assert_eq!(v.status_position(status, app), (1, 11));
    });
    // typing there adds no spaces: the caret is at the end of the text
    cx.simulate_input("z");
    assert_eq!(f.lines(cx), ["abcdefghijzklmnop", "xy"]);
    // a click on the next row's text leaves the gap
    down_at(&f, cx, 1, 1, 1, Modifiers::default());
    up_at(&f, cx, 1, 1, Modifiers::default());
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.free_col(), None);
        assert_eq!(v.caret_row(app).row, 1);
    });
}

#[gpui::test]
fn in_the_free_cursor_mode_the_caret_follows_a_drag_into_the_gap(cx: &mut TestAppContext) {
    // `OnMOUSEMOVE` moves the caret with `MoveCursorProperly`, which puts it in the gap too; the
    // selected text is the same as without the mode.
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "abcd\nef");
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 1, 6, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.selection(), Some((Pos::new(0, 1), Pos::new(1, 2))));
        assert_eq!(v.cursor.caret(), Pos::new(1, 2));
        assert_eq!(v.cursor.free_col(), Some(6 * 64));
    });
    // back on the text: the gap is left
    drag_at(&f, cx, 1, 1, Modifiers::default());
    up_at(&f, cx, 1, 1, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.caret(), Pos::new(1, 1));
        assert_eq!(v.cursor.free_col(), None);
    });
}

#[gpui::test]
fn without_the_free_cursor_mode_a_click_right_of_the_text_goes_to_its_end(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "ab\ncdef");
    down_at(&f, cx, 0, 6, 1, Modifiers::default());
    up_at(&f, cx, 0, 6, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 2));
        assert_eq!(v.cursor.free_col(), None);
    });
}

#[gpui::test]
fn an_ime_composition_in_the_gap_follows_spaces_in_one_undo_step(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler as _;
    // This thread only: the other tests run at the same time with the options of the process.
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "ab\ncd");
    down_at(&f, cx, 0, 5, 1, Modifiers::default());
    up_at(&f, cx, 0, 5, Modifiers::default());
    f.view.update_in(cx, |v, window, cx| {
        v.replace_and_mark_text_in_range(None, "に", Some(1..1), window, cx);
        v.replace_text_in_range(None, "日", window, cx);
    });
    assert_eq!(f.lines(cx), ["ab   日", "cd"]);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(f.lines(cx), ["ab", "cd"]);
}

#[gpui::test]
fn cancelling_a_composition_in_the_gap_takes_the_spaces_with_it(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler as _;
    // This thread only: the other tests run at the same time with the options of the process.
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "ab\ncd");
    down_at(&f, cx, 0, 5, 1, Modifiers::default());
    up_at(&f, cx, 0, 5, Modifiers::default());
    // One call: the test window ends a composition between two calls.
    f.view.update_in(cx, |v, window, cx| {
        let first_line = |v: &EditorView, cx: &gpui::App| {
            v.document.read(cx).doc().line(0).unwrap().unwrap().text
        };
        v.replace_and_mark_text_in_range(None, "に", Some(1..1), window, cx);
        v.replace_and_mark_text_in_range(None, "にほ", Some(2..2), window, cx);
        assert_eq!(first_line(v, cx), "ab   にほ");
        v.replace_and_mark_text_in_range(None, "", None, window, cx);
        assert_eq!(first_line(v, cx), "ab");
    });
    assert_eq!(f.lines(cx), ["ab", "cd"]);
}

#[gpui::test]
fn the_backends_cancel_a_composition_in_the_gap_with_an_empty_commit(cx: &mut TestAppContext) {
    // Windows ends a composition with `replace_text_in_range(None, "")`; X11 and Wayland with the
    // marked range and an empty text.
    use gpui::EntityInputHandler as _;
    // This thread only: the other tests run at the same time with the options of the process.
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "ab\ncd");
    down_at(&f, cx, 0, 5, 1, Modifiers::default());
    up_at(&f, cx, 0, 5, Modifiers::default());
    for with_range in [false, true] {
        f.view.update_in(cx, |v, window, cx| {
            let first_line = |v: &EditorView, cx: &gpui::App| {
                v.document.read(cx).doc().line(0).unwrap().unwrap().text
            };
            v.replace_and_mark_text_in_range(None, "に", Some(1..1), window, cx);
            assert_eq!(first_line(v, cx), "ab   に");
            let range = if with_range {
                v.marked_text_range(window, cx)
            } else {
                None
            };
            v.replace_text_in_range(range, "", window, cx);
            assert_eq!(first_line(v, cx), "ab");
        });
        assert_eq!(f.lines(cx), ["ab", "cd"]);
        // the caret is back at the end of the text; the click put it in the gap again
        down_at(&f, cx, 0, 5, 1, Modifiers::default());
        up_at(&f, cx, 0, 5, Modifiers::default());
    }
}

#[gpui::test]
fn an_empty_commit_in_the_gap_changes_nothing(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler as _;
    // This thread only: the other tests run at the same time with the options of the process.
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "ab\ncd");
    down_at(&f, cx, 0, 5, 1, Modifiers::default());
    up_at(&f, cx, 0, 5, Modifiers::default());
    f.view.update_in(cx, |v, window, cx| {
        v.replace_text_in_range(None, "", window, cx);
    });
    assert_eq!(f.lines(cx), ["ab", "cd"]);
    assert!(!f.document.read_with(cx, |d, _| d.model().is_modified()));
}

#[gpui::test]
fn cancelling_with_the_marked_range_takes_the_gap_spaces_too(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler as _;
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "ab\ncd");
    down_at(&f, cx, 0, 5, 1, Modifiers::default());
    up_at(&f, cx, 0, 5, Modifiers::default());
    f.view.update_in(cx, |v, window, cx| {
        v.replace_and_mark_text_in_range(None, "に", Some(1..1), window, cx);
        let range = v.marked_text_range(window, cx);
        v.replace_and_mark_text_in_range(range, "", None, window, cx);
    });
    assert_eq!(f.lines(cx), ["ab", "cd"]);
}

// ---- the click that activates the window ----

/// The window became active, as the observer of the application notes it.
fn activate(cx: &mut VisualTestContext) {
    cx.update(|window, app| {
        super::mouse::window_activated(app, window.window_handle().window_id())
    });
}

fn no_caret_move_by_activation(cx: &mut VisualTestContext, on: bool) {
    cx.update(|_, app| app.set_global(crate::common_settings::NoCaretMoveByActivation(on)));
}

#[gpui::test]
fn the_click_that_activates_the_window_does_not_move_the_caret_when_asked(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "foo bar\nbaz");
    no_caret_move_by_activation(cx, true);
    activate(cx);
    // `WM_MOUSEACTIVATE` eats the click (`MA_ACTIVATEANDEAT`): no caret, no selection.
    down_at(&f, cx, 1, 2, 1, Modifiers::default());
    up_at(&f, cx, 1, 2, Modifiers::default());
    assert_eq!(f.caret(cx), Pos::new(0, 0));
    assert_eq!(selection(&f, cx), None);
    // The next click is an ordinary one.
    down_at(&f, cx, 1, 2, 1, Modifiers::default());
    up_at(&f, cx, 1, 2, Modifiers::default());
    assert_eq!(f.caret(cx), Pos::new(1, 2));
}

#[gpui::test]
fn the_click_that_activates_the_window_moves_the_caret_when_not_asked(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "foo bar\nbaz");
    no_caret_move_by_activation(cx, false);
    activate(cx);
    down_at(&f, cx, 1, 2, 1, Modifiers::default());
    up_at(&f, cx, 1, 2, Modifiers::default());
    assert_eq!(f.caret(cx), Pos::new(1, 2));
}

#[gpui::test]
fn a_click_in_a_window_that_was_already_active_moves_the_caret(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "foo bar\nbaz");
    no_caret_move_by_activation(cx, true);
    // No activation came before: the window was active already.
    down_at(&f, cx, 1, 2, 1, Modifiers::default());
    up_at(&f, cx, 1, 2, Modifiers::default());
    assert_eq!(f.caret(cx), Pos::new(1, 2));
}

#[gpui::test]
fn a_click_long_after_the_activation_is_an_ordinary_click(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "foo bar\nbaz");
    no_caret_move_by_activation(cx, true);
    activate(cx);
    std::thread::sleep(std::time::Duration::from_millis(300));
    down_at(&f, cx, 1, 2, 1, Modifiers::default());
    up_at(&f, cx, 1, 2, Modifiers::default());
    assert_eq!(f.caret(cx), Pos::new(1, 2));
}

#[gpui::test]
fn the_platform_can_say_which_click_was_the_first(cx: &mut TestAppContext) {
    // macOS and Wayland say it with `first_mouse` and need no timing.
    let _o = options();
    let (f, cx) = setup(cx, "foo bar\nbaz");
    no_caret_move_by_activation(cx, true);
    let at = point_of(&f, cx, 1, 2);
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: true,
    });
    up(cx, at, Modifiers::default());
    assert_eq!(f.caret(cx), Pos::new(0, 0));
}

#[gpui::test]
fn alt_and_the_line_number_column_begins_a_box_and_moves_it_one_row_down(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcd\nefgh\nij");
    // `Command_DOWN( true, false )` after the box begins at the left edge of the row.
    down_g(&f, cx, 0, 1, alt());
    f.view.read_with(cx, |v, _| {
        assert!(v.cursor.is_box());
        assert_eq!(v.cursor.box_anchor_col(), Some(0));
        assert_eq!(v.cursor.caret(), Pos::new(1, 0));
    });
    up_g(&f, cx, 0, alt());
    // the box of no width over two rows stays after the release
    assert!(f.view.read_with(cx, |v, _| v.cursor.is_box()));
    // on the last row there is no row below: the box covers nothing and the release ends it
    down_g(&f, cx, 2, 1, alt());
    up_g(&f, cx, 2, alt());
    f.view.read_with(cx, |v, _| {
        assert!(!v.cursor.is_box());
        assert_eq!(v.cursor.caret(), Pos::new(2, 0));
    });
}

// ---- the shape of the pointer and the drag of text ----

fn move_to(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>, m: Modifiers) {
    cx.simulate_mouse_move(at, None, m);
}

/// The shape the view shows: what the last event or render left in its memo.
fn style(f: &Fixture, cx: &mut VisualTestContext) -> gpui::CursorStyle {
    cx.run_until_parked();
    f.view.read_with(cx, |v, _| {
        v.cursor_memo
            .as_ref()
            .map_or(gpui::CursorStyle::IBeam, |memo| memo.style)
    })
}

#[gpui::test]
fn the_pointer_is_the_i_beam_in_the_text_the_arrow_in_the_numbers_and_the_hand_on_a_url(
    cx: &mut TestAppContext,
) {
    let _o = options();
    let (f, cx) = with_url_color(cx, "see https://example.com/a now\nline two");
    // `OnMOUSEMOVE`: the hand over a URL
    let on_url = point_of(&f, cx, 0, 10);
    move_to(cx, on_url, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::PointingHand);
    // beside it the I-beam again
    let beside = point_of(&f, cx, 0, 1);
    move_to(cx, beside, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::IBeam);
    // the line number column: Sakura's arrow that points right, here the arrow
    let numbers = gutter_of(&f, cx, 1);
    move_to(cx, numbers, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::Arrow);
}

#[gpui::test]
fn the_pointer_is_the_arrow_over_the_selection_that_can_be_dragged(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    let inside = point_of(&f, cx, 0, 1);
    move_to(cx, inside, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::Arrow);
    let outside = point_of(&f, cx, 0, 6);
    move_to(cx, outside, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::IBeam);
    // with the drag source off the selection is plain text to the pointer
    edit_options::set(EditOptions {
        drop_source: false,
        ..EditOptions::default()
    });
    move_to(cx, inside, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::IBeam);
}

#[gpui::test]
fn the_pointer_of_a_drag_of_text_shows_the_copy_with_ctrl(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 8, Modifiers::default());
    // the drag starts with this move; the shape follows with the next
    drag_at(&f, cx, 0, 9, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::Arrow);
    drag_at(&f, cx, 0, 7, ctrl());
    assert_eq!(style(&f, cx), gpui::CursorStyle::DragCopy);
    up_at(&f, cx, 0, 7, ctrl());
    // after the drop the shape is the one of the place again
    let p = point_of(&f, cx, 0, 1);
    move_to(cx, p, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::IBeam);
}

#[gpui::test]
fn a_drag_that_selects_has_the_i_beam(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 5, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::IBeam);
    up_at(&f, cx, 0, 5, Modifiers::default());
}

#[gpui::test]
fn esc_ends_a_drag_of_text_and_nothing_is_dropped(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 8, Modifiers::default());
    f.view.read_with(cx, |v, _| assert!(v.drop_caret.is_some()));
    cx.simulate_keystrokes("escape");
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.drop_caret, None);
        assert_eq!(v.drag, super::Drag::None);
    });
    // the release that follows drops nothing
    up_at(&f, cx, 0, 8, Modifiers::default());
    assert_eq!(f.lines(cx), ["abcdef ghi"]);
    assert_eq!(selection(&f, cx), Some((Pos::new(0, 0), Pos::new(0, 3))));
}

#[gpui::test]
fn esc_without_a_drag_is_left_to_the_keys(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abc");
    f.view.update(cx, |v, cx| assert!(!v.cancel_drag(cx)));
}

#[gpui::test]
fn a_drag_of_text_near_the_bottom_scrolls_the_view(cx: &mut TestAppContext) {
    let _o = options();
    let text = (0..200)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (f, cx) = setup(cx, &text);
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 4));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    let visible = f.view.read_with(cx, |v, _| v.metrics.visible_rows());
    assert!(visible > 3 && visible < 200, "{visible} rows");
    // the pointer in the last row of the view
    let last = point_of(&f, cx, visible - 1, 2);
    drag_to(cx, last, Modifiers::default());
    for _ in 0..3 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    }
    let scrolled = f.view.read_with(cx, |v, _| v.scroll_y());
    assert!(scrolled > 0.0, "the view scrolled down");
    // above the view it scrolls back
    let above = point(last.x, px(0.0));
    drag_to(cx, above, Modifiers::default());
    for _ in 0..3 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    }
    let back = f.view.read_with(cx, |v, _| v.scroll_y());
    assert!(back < scrolled, "{back} < {scrolled}");
    up(cx, above, Modifiers::default());
}

#[gpui::test]
fn ctrl_pressed_or_released_with_the_mouse_still_changes_the_shape_of_a_drag(
    cx: &mut TestAppContext,
) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 8, Modifiers::default());
    drag_at(&f, cx, 0, 9, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::Arrow);
    cx.simulate_modifiers_change(ctrl());
    assert_eq!(style(&f, cx), gpui::CursorStyle::DragCopy);
    cx.simulate_modifiers_change(Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::Arrow);
    // Esc with Ctrl held and the pointer still: the drag is over, the copy mark goes
    cx.simulate_modifiers_change(ctrl());
    assert_eq!(style(&f, cx), gpui::CursorStyle::DragCopy);
    cx.simulate_keystrokes("escape");
    assert_ne!(style(&f, cx), gpui::CursorStyle::DragCopy);
}

#[gpui::test]
fn a_drag_of_text_resting_at_the_edge_goes_on_scrolling(cx: &mut TestAppContext) {
    let _o = options();
    let text = (0..200)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (f, cx) = setup(cx, &text);
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 4));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    let visible = f.view.read_with(cx, |v, _| v.metrics.visible_rows());
    let last = point_of(&f, cx, visible - 1, 2);
    drag_to(cx, last, Modifiers::default());
    drag_to(cx, last, Modifiers::default());
    let first = f.view.read_with(cx, |v, _| v.scroll_y());
    // the pointer does not move: the task scrolls by itself
    for _ in 0..10 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    }
    let later = f.view.read_with(cx, |v, _| v.scroll_y());
    assert!(
        later >= first + 3.0 * f.view.read_with(cx, |v, _| v.metrics.line_height),
        "{first} -> {later}"
    );
    // the drop caret follows the scroll
    f.view.read_with(cx, |v, _| {
        assert!(v.drop_caret.is_some_and(|p| p.line > visible))
    });
    // the release ends the task: no more scrolling
    up(cx, last, Modifiers::default());
    let at_release = f.view.read_with(cx, |v, _| v.scroll_y());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(500));
    cx.run_until_parked();
    assert_eq!(f.view.read_with(cx, |v, _| v.scroll_y()), at_release);
    f.view
        .read_with(cx, |v, _| assert!(v.drag_scroll_task.is_none()));
}

#[gpui::test]
fn alt_and_the_line_numbers_start_the_box_at_the_left_edge_when_scrolled_sideways(
    cx: &mut TestAppContext,
) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdefghijklmnop\nabcdefghijklmnop\nabc");
    f.view
        .update(cx, |v, _| v.scroll_x = 3.0 * v.metrics.cell_width);
    cx.run_until_parked();
    down_g(&f, cx, 0, 1, alt());
    f.view.read_with(cx, |v, _| {
        assert!(v.cursor.is_box());
        assert_eq!(v.cursor.box_anchor_col(), Some(0));
        assert_eq!(v.cursor.box_caret_col(), Some(0));
        assert_eq!(v.cursor.caret(), Pos::new(1, 0));
    });
    up_g(&f, cx, 0, alt());
}

#[gpui::test]
fn alt_and_the_line_numbers_beside_a_partly_visible_row_grow_the_box_by_one_row(
    cx: &mut TestAppContext,
) {
    let _o = options();
    let text = (0..30)
        .map(|i| format!("l{i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (f, cx) = setup(cx, &text);
    // the view shows a whole number of rows and a part of the next one
    let row = f.view.update(cx, |v, _| {
        v.metrics.view_height = v.metrics.line_height * 4.5;
        v.metrics.visible_rows()
    });
    cx.run_until_parked();
    down_g(&f, cx, row, 1, alt());
    f.view.read_with(cx, |v, _| {
        assert!(v.cursor.is_box());
        assert_eq!(v.cursor.caret(), Pos::new(row + 1, 0));
    });
    up_g(&f, cx, row, alt());
}

#[gpui::test]
fn a_still_drag_of_text_away_from_the_edges_redraws_nothing(cx: &mut TestAppContext) {
    let _o = options();
    let text = (0..200)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (f, cx) = setup(cx, &text);
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 4));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    // the middle of the view: no edge
    let middle = point_of(&f, cx, 2, 3);
    drag_to(cx, middle, Modifiers::default());
    drag_to(cx, middle, Modifiers::default());
    cx.run_until_parked();
    let count = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let seen = count.clone();
    let _sub = cx.update(|_, app| app.observe(&f.view, move |_, _| seen.set(seen.get() + 1)));
    for _ in 0..10 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    }
    assert_eq!(count.get(), 0, "the task redrew a drag that rests");
    up(cx, middle, Modifiers::default());
}

#[gpui::test]
fn the_hand_does_not_show_below_the_last_row(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = with_url_color(cx, "see https://example.com/a now");
    let on_url = point_of(&f, cx, 0, 10);
    move_to(cx, on_url, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::PointingHand);
    // the rows below the text clamp to the last row in the hit test, but there is no text
    let below = point_of(&f, cx, 3, 10);
    move_to(cx, below, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::IBeam);
}

#[gpui::test]
fn every_end_of_a_drag_of_text_drops_the_scrolling_task(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 8, Modifiers::default());
    f.view
        .read_with(cx, |v, _| assert!(v.drag_scroll_task.is_some()));
    // the button is not down any more at the next move (a release that was lost)
    let at = point_of(&f, cx, 0, 8);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.drag, super::Drag::None);
        assert!(v.drag_scroll_task.is_none());
    });
}

#[gpui::test]
fn losing_the_activation_ends_a_drag_of_text_and_its_scrolling(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdef ghi");
    select(&f, cx, Pos::new(0, 0), Pos::new(0, 3));
    down_at(&f, cx, 0, 1, 1, Modifiers::default());
    drag_at(&f, cx, 0, 8, Modifiers::default());
    f.view
        .read_with(cx, |v, _| assert!(v.drag_scroll_task.is_some()));
    // what `app.rs` does to every pane when the window is deactivated
    f.view.update(cx, |v, cx| v.cancel_scroll_press(cx));
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.drag, super::Drag::None);
        assert_eq!(v.drop_caret, None);
        assert!(v.drag_scroll_task.is_none());
    });
    assert_eq!(f.lines(cx), ["abcdef ghi"]);
}

#[gpui::test]
fn a_change_of_the_metrics_makes_the_shape_again(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = with_url_color(cx, "x\nsee https://example.com/a now");
    let on_url = point_of(&f, cx, 1, 10);
    move_to(cx, on_url, Modifiers::default());
    assert_eq!(style(&f, cx), gpui::CursorStyle::PointingHand);
    // taller rows put the same point on the first row, which has no URL
    let now = f.view.update(cx, |v, cx| {
        v.metrics.line_height *= 4.0;
        v.current_cursor(on_url, Modifiers::default(), cx)
    });
    assert_eq!(now, gpui::CursorStyle::IBeam);
}

// ---- the end of a wrapped row, with the free cursor mode off ----

#[gpui::test]
fn without_the_mode_a_click_right_of_a_wrapped_row_stands_on_its_end(cx: &mut TestAppContext) {
    // Sakura's caret is in layout coordinates (`CLayoutPoint`): the end of a wrapped row and the
    // start of the next row are two places in every mode.
    let _o = options();
    let (f, cx) = setup(cx, "abcdefghijklmnop\nxy");
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    down_at(&f, cx, 0, 14, 1, Modifiers::default());
    up_at(&f, cx, 0, 14, Modifiers::default());
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 10));
        // the end of the text only: the space right of it is for the mode
        assert_eq!(v.cursor.free_col(), Some(10 * 64));
        assert_eq!(v.caret_row(app).row, 0);
        assert_eq!(v.caret_x(app).raw(), 10 * 64);
        // the status bar shows the end of the first row: line 1, column 11
        let status = crate::status_options::StatusbarOptions::default();
        assert_eq!(v.status_position(status, app), (1, 11));
    });
    // typing inserts at the end of the row, and the mark goes
    cx.simulate_input("z");
    assert_eq!(f.lines(cx), ["abcdefghijzklmnop", "xy"]);
    f.view
        .read_with(cx, |v, _| assert_eq!(v.cursor.free_col(), None));
    // a click on the text of the next row leaves it
    down_at(&f, cx, 1, 1, 1, Modifiers::default());
    up_at(&f, cx, 1, 1, Modifiers::default());
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.free_col(), None);
        assert_eq!(v.caret_row(app).row, 1);
    });
}

#[gpui::test]
fn end_on_a_wrapped_row_stays_on_it_and_a_row_command_takes_that_row(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdefghijklmnop\nxy");
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    down_at(&f, cx, 0, 3, 1, Modifiers::default());
    up_at(&f, cx, 0, 3, Modifiers::default());
    cx.simulate_keystrokes("end");
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 10));
        assert_eq!(v.cursor.free_col(), Some(10 * 64));
        assert_eq!(v.caret_row(app).row, 0);
    });
    // 行削除 (Shift+Ctrl+E) takes the first row, not the second
    cx.simulate_keystrokes("shift-ctrl-e");
    assert_eq!(f.lines(cx), ["klmnop", "xy"]);
}

#[gpui::test]
fn the_ime_and_the_screen_reader_follow_the_caret_in_the_gap_of_a_wrapped_row(
    cx: &mut TestAppContext,
) {
    use gpui::EntityInputHandler as _;
    // This thread only: the other tests run at the same time with the options of the process.
    let _free = edit_options::options_for_this_thread(EditOptions {
        free_cursor: true,
        ..EditOptions::default()
    });
    let (f, cx) = setup(cx, "abcdefghijklmnop\nxy");
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    down_at(&f, cx, 0, 14, 1, Modifiers::default());
    up_at(&f, cx, 0, 14, Modifiers::default());
    cx.run_until_parked();
    let line_height = f.view.read_with(cx, |v, _| v.metrics.line_height);
    f.view.read_with(cx, |v, app| {
        let paint = v.paint.expect("the window was painted");
        // the caret is drawn at the end of the first row, which the position `(0, 10)` is not
        assert_eq!(v.caret_row(app).row, 0);
        let at = v.point_of(Pos::new(0, 10), app).unwrap();
        assert_eq!(f32::from(at.y), paint.origin_y - v.scroll_y());
        let end = v.x_scale().px(matsu_layout::X::from_raw(10 * 64));
        assert_eq!(f32::from(at.x), paint.origin_x + end - v.scroll_x);
        // what the screen reader is told: the focus is on the first row
        let snapshot = v.a11y_text.borrow();
        let focus = snapshot.as_ref().expect("a paint left the rows").focus;
        assert_eq!((focus.row, focus.pos), (0, Pos::new(0, 10)));
    });
    // the window of the IME is asked for the place of the caret
    let bounds = f
        .view
        .update_in(cx, |v, window, cx| {
            v.bounds_for_range(10..10, gpui::Bounds::default(), window, cx)
        })
        .expect("bounds");
    f.view.read_with(cx, |v, _| {
        let paint = v.paint.expect("the window was painted");
        assert_eq!(f32::from(bounds.origin.y), paint.origin_y - v.scroll_y());
    });
    // without the mark the caret is at the start of the second row, and so is the window
    down_at(&f, cx, 1, 0, 1, Modifiers::default());
    up_at(&f, cx, 1, 0, Modifiers::default());
    cx.run_until_parked();
    f.view.read_with(cx, |v, app| {
        let paint = v.paint.expect("the window was painted");
        assert_eq!(v.cursor.caret(), Pos::new(0, 10));
        assert_eq!(v.cursor.free_col(), None);
        let at = v.point_of(Pos::new(0, 10), app).unwrap();
        assert_eq!(f32::from(at.y), paint.origin_y + line_height - v.scroll_y());
        assert_eq!(f32::from(at.x), paint.origin_x - v.scroll_x);
        let snapshot = v.a11y_text.borrow();
        assert_eq!(snapshot.as_ref().unwrap().focus.row, 1);
    });
}

// ---- the ends of a selection at the end of a wrapped row ----

fn shift() -> Modifiers {
    Modifiers {
        shift: true,
        ..Default::default()
    }
}

fn selection_text(f: &Fixture, cx: &mut VisualTestContext) -> Option<String> {
    f.view.update(cx, |v, cx| {
        v.selection_message(crate::status_options::StatusbarOptions::default(), cx)
    })
}

#[gpui::test]
fn a_drag_from_a_click_at_the_end_of_a_wrapped_row_starts_on_that_row(cx: &mut TestAppContext) {
    // The click puts the caret at the end of the first row (`CCaret::MoveCursorProperly`, #575).
    // The anchor of the drag is that point: Sakura's `BeginSelectArea` copies the caret's layout
    // point into `m_sSelectBgn`, so the selection from row 0 to row 1 is 2 lines.
    let _o = options();
    let (f, cx) = setup(cx, "abcdefghijklmnop\nxy");
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    down_at(&f, cx, 0, 10, 1, Modifiers::default());
    drag_at(&f, cx, 1, 3, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert_eq!(
            v.cursor.selection(),
            Some((Pos::new(0, 10), Pos::new(0, 13)))
        );
        assert_eq!(v.cursor.anchor_free_col(), Some(10 * 64));
    });
    assert_eq!(
        selection_text(&f, cx).as_deref(),
        Some("3 chars (2 lines) selected.")
    );
    // dragging back above the click: the anchor stays, the caret is on row 0
    drag_at(&f, cx, 0, 4, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert_eq!(
            v.cursor.selection(),
            Some((Pos::new(0, 4), Pos::new(0, 10)))
        );
        assert_eq!(v.cursor.anchor_free_col(), Some(10 * 64));
    });
    assert_eq!(
        selection_text(&f, cx).as_deref(),
        Some("6 chars (1 lines) selected.")
    );
    up_at(&f, cx, 0, 4, Modifiers::default());
    // a click on the text drops the selection and its mark
    down_at(&f, cx, 1, 1, 1, Modifiers::default());
    up_at(&f, cx, 1, 1, Modifiers::default());
    f.view
        .read_with(cx, |v, _| assert_eq!(v.cursor.anchor_free_col(), None));
}

#[gpui::test]
fn shift_click_from_a_click_at_the_end_of_a_wrapped_row_starts_on_that_row(
    cx: &mut TestAppContext,
) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdefghijklmnop\nxy");
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    down_at(&f, cx, 0, 10, 1, Modifiers::default());
    up_at(&f, cx, 0, 10, Modifiers::default());
    down_at(&f, cx, 1, 3, 1, shift());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.anchor(), Some(Pos::new(0, 10)));
        assert_eq!(v.cursor.anchor_free_col(), Some(10 * 64));
    });
    assert_eq!(
        selection_text(&f, cx).as_deref(),
        Some("3 chars (2 lines) selected.")
    );
    // the drag that follows keeps the anchor, with its mark
    drag_at(&f, cx, 1, 5, shift());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.anchor_free_col(), Some(10 * 64));
    });
    up_at(&f, cx, 1, 5, shift());
    // a second Shift+click moves the caret and keeps the anchor and its mark
    down_at(&f, cx, 1, 2, 1, shift());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.anchor(), Some(Pos::new(0, 10)));
        assert_eq!(v.cursor.anchor_free_col(), Some(10 * 64));
    });
}

#[gpui::test]
fn an_alt_press_at_the_end_of_a_wrapped_row_begins_the_box_in_its_gap(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdefghijklmnop\nxy");
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    down_at(&f, cx, 0, 10, 1, alt());
    drag_at(&f, cx, 1, 3, alt());
    up_at(&f, cx, 1, 3, alt());
    f.view.read_with(cx, |v, _| {
        // the corner of the press is the gap after row 0 (Sakura's corner is a layout point,
        // `x = 10`), not the last char of the row and not the start of row 1
        assert_eq!(
            v.cursor.box_corners(),
            Some(((Pos::new(0, 10), 10 * 64), (Pos::new(0, 13), 3 * 64)))
        );
        assert_eq!(v.cursor.anchor_free_col(), Some(10 * 64));
        assert_eq!(v.cursor.free_col(), None);
    });
    // the box is the columns 3..10 of the rows 0 and 1
    f.view.update(cx, |v, cx| v.run_command("copy", &[], cx));
    assert_eq!(
        cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
        Some("defghij\r\nnop\r\n")
    );
}

#[gpui::test]
fn a_layout_change_during_a_drag_drops_the_mark_of_the_click(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = setup(cx, "abcdefghijklmnop\nxy");
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    cx.run_until_parked();
    down_at(&f, cx, 0, 10, 1, Modifiers::default());
    drag_at(&f, cx, 1, 3, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.anchor_free_col(), Some(10 * 64))
    });
    // the layout changes while the button is down, and the next move must not bring the mark back
    f.view.update(cx, |v, cx| v.set_wrap_columns(10, cx));
    f.view.update(cx, |v, cx| v.set_wrap_columns(12, cx));
    cx.run_until_parked();
    drag_at(&f, cx, 0, 5, Modifiers::default());
    f.view
        .read_with(cx, |v, _| assert_eq!(v.cursor.anchor_free_col(), None));
    up_at(&f, cx, 0, 5, Modifiers::default());
}

// ---- box corners in the gap of a wrapped row ----

/// Sakura 2.4.2 measured by the coordinator on 2026-11-25 (`nTextWrapMethod=1`, wrap at 40, the free
/// cursor off): line 1 is `0123456789` ten times (rows 0, 1 and 2), line 2 is `abcdefghij` five
/// times. Each step starts at the top (Ctrl+Home) with End on row 0 and Shift+F6 (`F_BEGIN_BOX`);
/// the box text is read from the clipboard.
fn measured_text() -> String {
    format!("{}\n{}", "0123456789".repeat(10), "abcdefghij".repeat(5))
}

fn wrapped_at_40(cx: &mut TestAppContext) -> (Fixture, &mut VisualTestContext) {
    let (f, cx) = setup(cx, &measured_text());
    f.view.update(cx, |v, cx| v.set_wrap_columns(40, cx));
    cx.run_until_parked();
    (f, cx)
}

fn run_keys(f: &Fixture, cx: &mut VisualTestContext, ids: &[&str]) {
    for id in ids {
        f.view.update(cx, |v, cx| v.run_command(id, &[], cx));
    }
}

fn copied(cx: &mut VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|i| i.text())
}

#[gpui::test]
fn a_box_from_the_end_of_a_wrapped_row_copies_what_sakura_copies(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = wrapped_at_40(cx);
    // (the steps after End on row 0 and Shift+F6, what Sakura 2.4.2 copies)
    let cases: [(&[&str], &str); 3] = [
        // Down, Left: the column 39 of the rows 0 and 1 (MATSU 0.27.1 copied the column 38)
        (&["cursor_down", "cursor_left"], "9\r\n9\r\n"),
        // Down: a box of no width
        (&["cursor_down"], "\r\n\r\n"),
        // Down, Right: the gap ends at the width of the row, so the box is still of no width
        (&["cursor_down", "cursor_right"], "\r\n\r\n"),
    ];
    for (steps, expected) in cases {
        f.view
            .update(cx, |v, _| v.cursor.move_to(Pos::new(0, 0), false));
        run_keys(&f, cx, &["go_line_end", "begin_box"]);
        run_keys(&f, cx, steps);
        run_keys(&f, cx, &["copy"]);
        assert_eq!(copied(cx).as_deref(), Some(expected), "{steps:?}");
    }
}

#[gpui::test]
fn an_alt_click_right_of_a_wrapped_row_then_down_and_left_copies_the_same(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = wrapped_at_40(cx);
    // the press is right of the end of row 0; the release of a box that covers nothing ends the
    // box mode and leaves the caret in the gap
    down_at(&f, cx, 0, 40, 1, alt());
    up_at(&f, cx, 0, 40, alt());
    f.view.read_with(cx, |v, _| {
        assert!(!v.cursor.is_box());
        assert_eq!(v.cursor.caret(), Pos::new(0, 40));
        assert_eq!(v.cursor.free_col(), Some(40 * 64));
    });
    // Shift+Alt+Down and Shift+Alt+Left from there
    run_keys(&f, cx, &["cursor_down_box", "cursor_left_box", "copy"]);
    assert_eq!(copied(cx).as_deref(), Some("9\r\n9\r\n"));
}

#[gpui::test]
fn an_alt_drag_from_the_gap_of_a_wrapped_row_covers_the_rows_of_its_corners(
    cx: &mut TestAppContext,
) {
    let _o = options();
    let (f, cx) = wrapped_at_40(cx);
    // from right of row 0 to the column 37 of row 1
    down_at(&f, cx, 0, 41, 1, alt());
    drag_at(&f, cx, 1, 37, alt());
    up_at(&f, cx, 1, 37, alt());
    f.view.read_with(cx, |v, _| {
        // the press is clamped to the width of the row
        assert_eq!(v.cursor.box_anchor_col(), Some(40 * 64));
        assert_eq!(v.cursor.anchor(), Some(Pos::new(0, 40)));
        assert_eq!(v.cursor.caret(), Pos::new(0, 77));
    });
    run_keys(&f, cx, &["copy"]);
    assert_eq!(copied(cx).as_deref(), Some("789\r\n789\r\n"));
    // and the other way: from the middle of row 1 to right of row 0, going up (the press must not
    // be in the old selection, which would wait for a drag of the text)
    f.view
        .update(cx, |v, _| v.cursor.move_to(Pos::new(1, 0), false));
    down_at(&f, cx, 1, 37, 1, alt());
    drag_at(&f, cx, 0, 40, alt());
    up_at(&f, cx, 0, 40, alt());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 40));
        assert_eq!(v.cursor.free_col(), Some(40 * 64));
    });
    run_keys(&f, cx, &["copy"]);
    assert_eq!(copied(cx).as_deref(), Some("789\r\n789\r\n"));
}

#[gpui::test]
fn shift_alt_down_from_the_end_of_a_wrapped_row_and_the_status_bar(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = wrapped_at_40(cx);
    run_keys(
        &f,
        cx,
        &["go_line_end", "cursor_down_box", "cursor_left_box"],
    );
    // the box is one column wide over the rows 0 and 1: Sakura's message
    // (`PrintSelectionInfoMsg`: columns, pixels, the rows of the corners)
    let text = selection_text(&f, cx).expect("a box");
    assert!(text.starts_with("1 col ("), "{text}");
    assert!(text.ends_with("* 2 lines selected."), "{text}");
}

#[gpui::test]
fn an_alt_press_inside_the_last_char_of_a_wrapped_row_is_not_in_the_gap(cx: &mut TestAppContext) {
    let _o = options();
    // row 0 is `ab` and a char of two columns (columns 2-3) or a tab (columns 2-3), then `cdef`
    for text in ["ab\u{754c}cdef", "ab\tcdef"] {
        let (f, cx) = setup(cx, text);
        f.view.update(cx, |v, cx| v.set_wrap_columns(4, cx));
        cx.run_until_parked();
        // the pointer is in column 3, inside the last char: its left edge, column 2
        down_at(&f, cx, 0, 3, 1, alt());
        drag_at(&f, cx, 1, 1, alt());
        f.view.read_with(cx, |v, _| {
            assert_eq!(v.cursor.box_anchor_col(), Some(2 * 64), "{text:?}");
            assert_eq!(v.cursor.anchor(), Some(Pos::new(0, 2)), "{text:?}");
            assert_eq!(v.cursor.anchor_free_col(), None, "{text:?}");
        });
        up_at(&f, cx, 1, 1, alt());
        f.view
            .update(cx, |v, _| v.cursor.move_to(Pos::new(1, 0), false));
        // right of the end of the text (column 4 and further): the gap
        down_at(&f, cx, 0, 4, 1, alt());
        drag_at(&f, cx, 1, 1, alt());
        f.view.read_with(cx, |v, _| {
            assert_eq!(v.cursor.box_anchor_col(), Some(4 * 64), "{text:?}");
            assert_eq!(v.cursor.anchor_free_col(), Some(4 * 64), "{text:?}");
        });
        up_at(&f, cx, 1, 1, alt());
    }
}

#[gpui::test]
fn right_after_an_alt_drag_to_the_gap_of_a_wrapped_row_stays_on_that_row(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = wrapped_at_40(cx);
    // from column 10 of row 0 to the gap after row 1 (right of its text), then Right: the box
    // ends and the caret goes to the bottom right corner of the rectangle, on row 1
    // (`Command_RIGHT`: `Command_CANCEL_MODE( 2 )`)
    down_at(&f, cx, 0, 10, 1, alt());
    drag_at(&f, cx, 1, 40, alt());
    up_at(&f, cx, 1, 40, alt());
    f.view.read_with(cx, |v, _| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 80));
        assert_eq!(v.cursor.free_col(), Some(40 * 64));
    });
    run_keys(&f, cx, &["cursor_right"]);
    f.view.read_with(cx, |v, app| {
        assert!(!v.cursor.is_box());
        assert_eq!(v.cursor.caret(), Pos::new(0, 80));
        assert_eq!(v.cursor.free_col(), Some(40 * 64));
        assert_eq!(v.caret_row(app).row, 1);
    });
    // Left from the same kind of box: the top left corner, column 10 of row 0
    down_at(&f, cx, 0, 10, 1, alt());
    drag_at(&f, cx, 1, 40, alt());
    up_at(&f, cx, 1, 40, alt());
    run_keys(&f, cx, &["cursor_left"]);
    f.view.read_with(cx, |v, app| {
        assert_eq!(v.cursor.caret(), Pos::new(0, 10));
        assert_eq!(v.caret_row(app).row, 0);
    });
}

#[gpui::test]
fn a_plain_click_ends_a_box_in_the_gap_and_goes_where_it_is_clicked(cx: &mut TestAppContext) {
    let _o = options();
    let (f, cx) = wrapped_at_40(cx);
    run_keys(
        &f,
        cx,
        &["go_line_end", "cursor_down_box", "cursor_left_box"],
    );
    down_at(&f, cx, 2, 5, 1, Modifiers::default());
    up_at(&f, cx, 2, 5, Modifiers::default());
    f.view.read_with(cx, |v, _| {
        assert!(!v.cursor.is_box());
        assert_eq!(v.cursor.caret(), Pos::new(0, 85));
        assert_eq!(v.cursor.free_col(), None);
    });
    // and a click right of row 0 puts the caret at the end of that row
    run_keys(&f, cx, &["go_line_end", "cursor_down_box"]);
    down_at(&f, cx, 0, 41, 1, Modifiers::default());
    up_at(&f, cx, 0, 41, Modifiers::default());
    f.view.read_with(cx, |v, app| {
        assert!(!v.cursor.is_box());
        assert_eq!(v.cursor.caret(), Pos::new(0, 40));
        assert_eq!(v.caret_row(app).row, 0);
    });
}
