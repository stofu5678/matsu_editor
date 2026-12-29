//! The message boxes (`window.prompt`) of the editor, in one place.
//!
//! Two things are decided here for every box, so that the call sites do not have to:
//!
//! * The buttons. GPUI's Windows box lets Esc and the close button of the title bar through only
//!   when one of its buttons is a [`PromptButton::Cancel`]. The call site says which button that is
//!   ([`BoxButton`]). Windows' `MessageBox`, which Sakura uses everywhere
//!   (`sakura_core/util/MessageBoxF.cpp`), closes a box with Esc and the close button when it has
//!   a cancel button (the result is `IDCANCEL`) or only an OK button (the result is `IDOK`), and
//!   keeps it open when it has Yes / No or Abort / Retry / Ignore. [`windows_buttons`] gives the
//!   same rules. macOS and Linux keep the buttons as they were.
//! * The answer. GPUI's Windows box is cancelled when the receiver of its answer is dropped, so a
//!   box whose answer nobody needs has to be held until it is closed ([`tell`], [`hold`]).

use std::future::Future;

use gpui::{App, AsyncWindowContext, PromptButton, PromptLevel, Window};
use matsu_i18n::tr;

/// The box went away without an answer.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Closed;

/// A button of a box: what it does to Esc and the close button, and its label. The label decides nothing: it is in the
/// language of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoxButton<'a> {
    Ok(&'a str),
    /// The button that Esc presses (on Windows).
    Cancel(&'a str),
    Other(&'a str),
}

impl BoxButton<'_> {
    /// OK
    pub(crate) fn ok() -> Self {
        Self::Ok(tr!("common-button-ok"))
    }

    /// キャンセル
    pub(crate) fn cancel() -> Self {
        Self::Cancel(tr!("common-box-cancel"))
    }

    /// はい(Y) and いいえ(N)
    pub(crate) fn yes_no() -> [Self; 2] {
        [tr!("common-box-yes"), tr!("common-box-no")].map(Self::Other)
    }

    /// はい(Y), いいえ(N) and キャンセル
    pub(crate) fn yes_no_cancel() -> [Self; 3] {
        let [yes, no] = Self::yes_no();
        [yes, no, Self::cancel()]
    }
}

/// The buttons of a box on Windows. The rules of `MessageBox`:
///
/// * a cancel button is the one that Esc and the close button press;
/// * a box with the OK button only is closed by Esc and the close button as OK (its button is
///   given as the cancel one, so that GPUI lets them through; the answer is its index, 0);
/// * the other boxes (Yes / No, ...) have no Esc.
fn windows_buttons(buttons: &[BoxButton<'_>]) -> Vec<PromptButton> {
    if let [BoxButton::Ok(only)] = *buttons {
        return vec![PromptButton::cancel(only)];
    }
    buttons
        .iter()
        .map(|button| match *button {
            BoxButton::Ok(label) => PromptButton::ok(label),
            BoxButton::Cancel(label) => PromptButton::cancel(label),
            BoxButton::Other(label) => PromptButton::new(label),
        })
        .collect()
}

/// The buttons of a box on this system.
fn system_buttons(buttons: &[BoxButton<'_>]) -> Vec<PromptButton> {
    if cfg!(windows) {
        return windows_buttons(buttons);
    }
    buttons
        .iter()
        .map(|button| match *button {
            BoxButton::Ok(label) => PromptButton::ok(label),
            BoxButton::Cancel(label) | BoxButton::Other(label) => PromptButton::new(label),
        })
        .collect()
}

/// Shows a box in `window`. The answer is the index of the button that was pressed.
pub(crate) fn prompt(
    window: &mut Window,
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    buttons: &[BoxButton<'_>],
    cx: &mut App,
) -> impl Future<Output = Result<usize, Closed>> + use<> {
    let answer = window.prompt(level, message, detail, &system_buttons(buttons), cx);
    async move { answer.await.map_err(|_| Closed) }
}

/// [`prompt`] for a task of the window.
pub(crate) fn prompt_async(
    cx: &mut AsyncWindowContext,
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    buttons: &[BoxButton<'_>],
) -> impl Future<Output = Result<usize, Closed>> + use<> {
    let answer = cx.prompt(level, message, detail, &system_buttons(buttons));
    async move { answer.await.map_err(|_| Closed) }
}

/// Shows a box with OK and キャンセル in `window`. The answer is 0 for OK.
pub(crate) fn ok_or_cancel(
    window: &mut Window,
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    cx: &mut App,
) -> impl Future<Output = Result<usize, Closed>> + use<> {
    let buttons = [BoxButton::ok(), BoxButton::cancel()];
    prompt(window, level, message, detail, &buttons, cx)
}

/// The caption of a message box (Sakura shows its own name).
pub(crate) const CAPTION: &str = "MATSU Editor";

/// Tells the user something in a box with an OK button, and does not wait for the OK.
pub(crate) fn tell(
    window: &mut Window,
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    cx: &mut App,
) {
    let answer = prompt(window, level, message, detail, &[BoxButton::ok()], cx);
    hold(answer, cx);
}

/// Keeps the answer of a box until it comes, and then drops it. Dropping an answer at once would
/// cancel the box on Windows.
pub(crate) fn hold(answer: impl Future + 'static, cx: &mut App) {
    cx.spawn(async move |_| {
        answer.await;
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::pin::Pin;
    use std::rc::Rc;
    use std::task::{Context, Poll, Waker};

    use gpui::TestAppContext;

    use super::*;

    fn kinds(buttons: &[PromptButton]) -> Vec<(&'static str, String)> {
        buttons
            .iter()
            .map(|b| {
                let kind = match b {
                    PromptButton::Ok(_) => "ok",
                    PromptButton::Cancel(_) => "cancel",
                    PromptButton::Other(_) => "other",
                };
                (kind, b.label().to_string())
            })
            .collect()
    }

    fn kind(kind: &'static str, label: &str) -> (&'static str, String) {
        (kind, label.to_string())
    }

    #[test]
    fn the_cancel_button_is_the_one_that_the_caller_says() {
        for label in ["キャンセル", "キャンセル(C)", "Cancel", "Abbrechen"] {
            assert_eq!(
                kinds(&windows_buttons(&[
                    BoxButton::Other("保存する(Y)"),
                    BoxButton::Cancel(label)
                ])),
                [kind("other", "保存する(Y)"), kind("cancel", label)],
            );
        }
        // The cancel button that is not the last one, too.
        assert_eq!(
            kinds(&windows_buttons(&[
                BoxButton::cancel(),
                BoxButton::Other("再実行"),
                BoxButton::Other("続行")
            ])),
            [
                kind("cancel", "キャンセル"),
                kind("other", "再実行"),
                kind("other", "続行")
            ]
        );
        // A label alone does not make one.
        assert_eq!(
            kinds(&windows_buttons(&[
                BoxButton::Other("Cancel"),
                BoxButton::Other("OK")
            ])),
            [kind("other", "Cancel"), kind("other", "OK")]
        );
    }

    #[test]
    fn a_box_with_the_ok_button_only_is_closed_by_esc() {
        assert_eq!(
            kinds(&windows_buttons(&[BoxButton::ok()])),
            [kind("cancel", "OK")]
        );
    }

    #[test]
    fn ok_with_cancel_keeps_its_ok() {
        assert_eq!(
            kinds(&windows_buttons(&[BoxButton::ok(), BoxButton::cancel()])),
            [kind("ok", "OK"), kind("cancel", "キャンセル")]
        );
    }

    #[test]
    fn boxes_without_a_cancel_button_have_no_esc() {
        for labels in [
            &["はい", "いいえ"][..],
            &["はい(Y)", "いいえ(N)"],
            &["中止", "再試行", "無視"],
            &["消す", "残す"],
        ] {
            let buttons: Vec<BoxButton> = labels.iter().copied().map(BoxButton::Other).collect();
            assert!(
                kinds(&windows_buttons(&buttons))
                    .iter()
                    .all(|(kind, _)| *kind == "other"),
                "{labels:?}"
            );
        }
        assert_eq!(
            BoxButton::yes_no(),
            [BoxButton::Other("はい(Y)"), BoxButton::Other("いいえ(N)")]
        );
    }

    #[test]
    fn the_buttons_of_other_systems_are_the_plain_ones() {
        if cfg!(windows) {
            return;
        }
        assert_eq!(
            kinds(&system_buttons(&[BoxButton::ok(), BoxButton::cancel()])),
            [kind("ok", "OK"), kind("other", "キャンセル")]
        );
    }

    /// An answer that comes when `ready` is set, and says when it is dropped.
    struct Watched {
        dropped: Rc<Cell<bool>>,
        ready: Rc<Cell<bool>>,
        waker: Rc<RefCell<Option<Waker>>>,
    }

    impl Future for Watched {
        type Output = ();

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            if self.ready.get() {
                Poll::Ready(())
            } else {
                *self.waker.borrow_mut() = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }

    impl Drop for Watched {
        fn drop(&mut self) {
            self.dropped.set(true);
        }
    }

    #[gpui::test]
    fn a_held_answer_is_kept_until_it_comes(cx: &mut TestAppContext) {
        let dropped = Rc::new(Cell::new(false));
        let ready = Rc::new(Cell::new(false));
        let waker = Rc::new(RefCell::new(None));
        let answer = Watched {
            dropped: dropped.clone(),
            ready: ready.clone(),
            waker: waker.clone(),
        };
        cx.update(|app| hold(answer, app));
        cx.run_until_parked();
        assert!(!dropped.get(), "the answer must not be dropped at once");
        ready.set(true);
        waker.borrow_mut().take().expect("it waited").wake();
        cx.run_until_parked();
        assert!(dropped.get(), "the answer is dropped when it has come");
    }
}
