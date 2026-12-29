//! Tests of the AI confirmation window in GPUI's headless test window.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{AppContext as _, Entity, TestAppContext, VisualTestContext};
use matsu_core::ai_send::{LARGE_TEXT_BYTES, PreviewLimits, preview_range};
use matsu_core::buffer::{Document, Pos};
use matsu_core::model::DocumentModel;

use super::{Answer, Request, count_text, counts_text, size_text};
use crate::document::SharedDocument;
use crate::view::EditorView;

type Slot = Rc<RefCell<Option<Answer>>>;

fn setup(cx: &mut TestAppContext) -> (Entity<EditorView>, &mut VisualTestContext) {
    cx.update(gpui_component::init);
    let doc = Document::from_utf8(b"abc".to_vec()).unwrap();
    let document = cx.new(|_| SharedDocument::new(DocumentModel::new(doc), None));
    cx.add_window_view(move |window, cx| {
        let view = EditorView::new(document, cx);
        window.focus(&view.focus_handle, cx);
        view
    })
}

fn request_for(text: &str) -> Request {
    let doc = Document::from_utf8(text.as_bytes().to_vec()).unwrap();
    let end = doc.end_pos().unwrap();
    Request {
        name: "Claude に聞く".into(),
        command_line: "claude -p".into(),
        preview: preview_range(&doc, Pos::new(0, 0), end, &PreviewLimits::default()).unwrap(),
        lead: None,
    }
}

fn open(view: &Entity<EditorView>, cx: &mut VisualTestContext, request: Request) -> Slot {
    let slot: Slot = Rc::default();
    let answer = view.update_in(cx, |v, window, cx| v.ask_ai_confirm(request, window, cx));
    let out = slot.clone();
    cx.update(|_, app| {
        app.spawn(async move |_| {
            *out.borrow_mut() = Some(answer.await);
        })
        .detach();
    });
    cx.run_until_parked();
    slot
}

fn is_open(view: &Entity<EditorView>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |v, _| v.ai_confirm.is_some())
}

const SEND: Answer = Answer::Send {
    dont_ask_again: false,
};
const SEND_AND_DONT_ASK: Answer = Answer::Send {
    dont_ask_again: true,
};
const NO: Answer = Answer::DontSend;

#[gpui::test]
fn nothing_is_answered_until_a_button_is_pressed(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let slot = open(&view, cx, request_for("こんにちは"));
    assert!(is_open(&view, cx));
    assert_eq!(*slot.borrow(), None);
}

#[gpui::test]
fn enter_sends_by_default(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let slot = open(&view, cx, request_for("こんにちは"));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(SEND));
    assert!(!is_open(&view, cx));
}

#[gpui::test]
fn escape_does_not_send(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let slot = open(&view, cx, request_for("こんにちは"));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(NO));
    assert!(!is_open(&view, cx));
}

#[gpui::test]
fn the_dont_send_button_does_not_send(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let slot = open(&view, cx, request_for("こんにちは"));
    // 送る -> 送らない
    cx.simulate_keystrokes("tab enter");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(NO));
}

#[gpui::test]
fn the_check_box_is_in_the_answer_when_sending(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let slot = open(&view, cx, request_for("こんにちは"));
    // 送る -> (Shift+Tab) check box, Space toggles it, Tab back to 送る.
    cx.simulate_keystrokes("shift-tab space tab enter");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(SEND_AND_DONT_ASK));

    // Toggled twice: off again.
    let slot = open(&view, cx, request_for("こんにちは"));
    cx.simulate_keystrokes("shift-tab space space tab enter");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(SEND));
}

#[gpui::test]
fn the_check_box_is_ignored_when_not_sending(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let slot = open(&view, cx, request_for("こんにちは"));
    cx.simulate_keystrokes("shift-tab space escape");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(NO), "not sending changes no setting");
}

#[gpui::test]
fn enter_on_the_check_box_does_nothing(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let slot = open(&view, cx, request_for("こんにちは"));
    cx.simulate_keystrokes("shift-tab enter");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), None);
    assert!(is_open(&view, cx));
}

#[gpui::test]
fn large_text_starts_on_dont_send(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let line = "x".repeat(1000) + "\n";
    let request = request_for(&line.repeat(LARGE_TEXT_BYTES / 1000 + 5));
    assert!(request.preview.large);
    let slot = open(&view, cx, request);
    // Enter at once must not send.
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(NO));

    // 送る is one Shift+Tab away.
    let request = request_for(&line.repeat(LARGE_TEXT_BYTES / 1000 + 5));
    let slot = open(&view, cx, request);
    cx.simulate_keystrokes("shift-tab enter");
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(SEND));
}

#[test]
fn small_text_is_not_large() {
    assert!(!request_for("短い").preview.large);
}

#[gpui::test]
fn a_second_window_is_not_shown_and_says_so_at_once(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let first = open(&view, cx, request_for("一つ目"));
    let second = open(&view, cx, request_for("二つ目"));
    assert_eq!(*second.borrow(), Some(Answer::NotShown));
    assert_eq!(*first.borrow(), None);
    assert!(is_open(&view, cx));
}

#[gpui::test]
fn closing_the_window_without_an_answer_is_no(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let slot = open(&view, cx, request_for("こんにちは"));
    view.update(cx, |v, cx| {
        v.ai_confirm = None;
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(*slot.borrow(), Some(NO));
}

#[gpui::test]
fn the_window_holds_the_destination_the_command_and_the_ends_of_the_text(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let text: String = (1..=40).map(|i| format!("行{i}\n")).collect();
    let _slot = open(&view, cx, request_for(&text));
    view.read_with(cx, |v, cx| {
        let request = v.ai_confirm.as_ref().unwrap().read(cx).request().clone();
        assert_eq!(request.name, "Claude に聞く");
        assert_eq!(request.command_line, "claude -p");
        let p = &request.preview;
        assert_eq!(p.head.len(), 10);
        assert_eq!(p.tail.len(), 5);
        assert_eq!(p.tail[4].text, "行40");
        assert_eq!(p.lines, 40);
    });
}

#[test]
fn the_counts_are_written_with_a_lower_bound_mark() {
    let mut p = request_for("あいう\nえお").preview;
    assert_eq!(counts_text(&p), "6 文字 / 2 行 / 1 KB");
    p.chars_exact = false;
    assert!(counts_text(&p).contains("以上"));
}

#[test]
fn counts_and_sizes_read_well() {
    assert_eq!(count_text(0), "0");
    assert_eq!(count_text(999), "999");
    assert_eq!(count_text(1000), "1,000");
    assert_eq!(count_text(1234567), "1,234,567");
    assert_eq!(size_text(1), "1 KB");
    assert_eq!(size_text(100 * 1024), "100 KB");
    assert_eq!(size_text(3 * 1024 * 1024 / 2), "1.5 MB");
}

#[test]
fn a_secret_in_the_text_is_warned_about_and_masked() {
    let request = request_for("普通\nKEY=sk-proj-abc123DEF456ghi789JKL012mno345\n");
    let p = &request.preview;
    assert_eq!(p.secret_lines_total, 1);
    assert_eq!(p.secrets[0].number, 2);
    assert!(!p.secrets[0].text.contains("abc123"));
    assert!(p.head.iter().all(|l| !l.text.contains("abc123")));
}

#[test]
fn the_two_buttons_cannot_be_mixed_up_in_any_language() {
    use matsu_i18n::Language;

    for language in Language::ALL {
        let send = super::SEND.text_for(language).to_lowercase();
        let dont_send = super::DONT_SEND.text_for(language).to_lowercase();
        // a glance at the start of a button tells which one it is, and the longer one is the refusal
        assert_ne!(send, dont_send, "{language:?}");
        assert!(dont_send.len() > send.len(), "{language:?}");
        let first_word = |text: &str| text.split(' ').next().map(str::to_owned);
        assert_ne!(first_word(&send), first_word(&dont_send), "{language:?}");
    }
}

// ---- the window in an area of little height (the output panel is open) ----

/// Set for the process that [`in_english`] starts: the tests of this process stay in Japanese.
const ENGLISH: &str = "AI_WINDOW_TEST_IN_ENGLISH";

/// Makes this process English when [`in_english`] started it.
pub(crate) fn language_of_this_process() {
    if std::env::var_os(ENGLISH).is_some() {
        matsu_i18n::set_language(matsu_i18n::Language::English);
    }
}

/// Runs the test `name` (its whole path) alone in a process of its own, in English.
pub(crate) fn in_english(name: &str) {
    in_a_process_of_its_own(name, ENGLISH);
}

/// Runs the test `name` (its whole path) alone in a process of its own, which has the variable `mark`.
pub(crate) fn in_a_process_of_its_own(name: &str, mark: &str) {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact"])
        .env(mark, "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("1 passed"), "{text}");
}

/// Texts that fill the window: lines that look like secrets, and a long one.
pub(crate) fn texts_that_fill() -> [String; 2] {
    let key = format!("api_key = sk-proj-{}", "0123456789abcdefABCD".repeat(2));
    let secrets = format!("{key}\n").repeat(6);
    let long = "とても長い行です。long words in a line. ".repeat(40) + "\n";
    [secrets, long.repeat(200)]
}

/// Checks that the painted elements are inside of the layer that covers the view.
pub(crate) fn assert_inside(
    cx: &mut VisualTestContext,
    layer: &'static str,
    names: &[&'static str],
) {
    let area = cx.debug_bounds(layer).expect("the layer");
    for name in names {
        let at = cx.debug_bounds(name).expect(name);
        assert!(
            at.top() >= area.top() && at.bottom() <= area.bottom(),
            "{name}: {at:?} is not inside of {area:?}"
        );
    }
}

/// The part between the title and the buttons has room for three lines of text.
pub(crate) fn assert_three_rows(cx: &mut VisualTestContext, name: &'static str) {
    let height = cx.debug_bounds(name).expect(name).size.height;
    assert!(
        height >= gpui::px(super::MIDDLE_MIN_HEIGHT),
        "{name}: {height:?}"
    );
}

/// Turns the wheel far down over the middle of the window.
pub(crate) fn wheel_down(cx: &mut VisualTestContext) {
    let size = cx.update(|window, _| window.viewport_size());
    cx.simulate_event(gpui::ScrollWheelEvent {
        position: gpui::point(size.width / 2., size.height / 2.),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-100_000.))),
        ..Default::default()
    });
    cx.run_until_parked();
}

/// The name of the control that has the focus.
fn focused(view: &Entity<EditorView>, cx: &mut VisualTestContext) -> &'static str {
    let dialog = view.read_with(cx, |v, _| v.ai_confirm.clone().unwrap());
    cx.update(|window, app| {
        let dialog = dialog.read(app);
        [
            (&dialog.check_focus, "ai-confirm-dont-ask"),
            (&dialog.send_focus, "ai-confirm-send"),
            (&dialog.dont_send_focus, "ai-confirm-dont-send"),
        ]
        .into_iter()
        .find(|(focus, _)| focus.is_focused(window))
        .expect("a control has the focus")
        .1
    })
}

pub(crate) fn resize(cx: &mut VisualTestContext, height: f32) {
    cx.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(height)));
    cx.run_until_parked();
}

#[gpui::test]
fn the_title_and_the_buttons_stay_in_an_area_of_little_height(cx: &mut TestAppContext) {
    language_of_this_process();
    let (view, cx) = setup(cx);
    for text in texts_that_fill() {
        let mut request = request_for(&text);
        request.lead = Some(crate::ai_send::Target::Selection.plain_notice());
        let _slot = open(&view, cx, request);
        // a high area first: the text between the title and the buttons has its full height there
        resize(cx, 1200.);
        let body = cx.debug_bounds("ai-confirm-body").expect("the body");
        assert_eq!(body.size.height, gpui::px(430.));
        for height in [460., 300., 200.] {
            resize(cx, height);
            assert_inside(
                cx,
                "ai-confirm-overlay",
                &[
                    "ai-confirm-title",
                    "ai-confirm-dont-ask",
                    "ai-confirm-send",
                    "ai-confirm-dont-send",
                ],
            );
            assert_three_rows(cx, "ai-confirm-body");
        }
        // too low for all of it: the contents scroll, from the title and the first row on
        resize(cx, 80.);
        assert_inside(cx, "ai-confirm-overlay", &["ai-confirm-title"]);
        let first = cx.debug_bounds("ai-confirm-body").unwrap().top() + gpui::px(23.);
        assert!(first <= cx.debug_bounds("ai-confirm-overlay").unwrap().bottom());
        for _ in 0..4 {
            wheel_down(cx);
        }
        assert_inside(
            cx,
            "ai-confirm-overlay",
            &["ai-confirm-send", "ai-confirm-dont-send"],
        );
        // the focus brings its control into view, whichever way it goes
        for keys in ["tab", "shift-tab"] {
            for _ in 0..3 {
                cx.simulate_keystrokes(keys);
                cx.run_until_parked();
                let name = focused(&view, cx);
                assert_inside(cx, "ai-confirm-overlay", &[name]);
            }
        }
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

#[test]
fn the_title_and_the_buttons_stay_in_an_area_of_little_height_in_english() {
    in_english("ai_confirm::tests::the_title_and_the_buttons_stay_in_an_area_of_little_height");
}
