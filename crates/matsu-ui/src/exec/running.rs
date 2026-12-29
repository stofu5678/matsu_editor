//! The box of a command that runs: Sakura's 「コマンド実行中・・・」 dialog (`IDD_EXECRUNNING`,
//! `CDlgCancel`) with the command line and the button キャンセル(X) that stops the process. The
//! rest of the window stays usable, but while the output goes into the document the box covers
//! the view and has the keys (Escape stops), so that nothing is typed into the text meanwhile.

use crate::a11y::Labelled as _;
use crate::access_keys::{OnAccessKey as _, hint_of};
use crate::dialog_focus::KeepTabInside as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AppContext as _, Context, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Render, Styled, Subscription, Window, div, px, rgb,
};
use gpui_component::button::Button;
use gpui_component::{Disableable as _, h_flex, v_flex};
use matsu_i18n::{Key, key, tr};
use matsu_platform::exec::Stopper;

use crate::view::EditorView;

/// キャンセル(X), the only control; Alt+X presses it.
const CANCEL: Key = key!("common-button-cancel");

pub(crate) struct ExecRunning {
    command: String,
    /// Ends the command. `None` when the flow has taken the box away ([`EditorView::close_exec_running`]): the
    /// command has ended then, or the flow is ending it.
    stopper: Option<Stopper>,
    /// The output goes into the document: the box covers the view and takes the keys.
    modal: bool,
    /// 中断 was pressed.
    stopping: bool,
    focus: FocusHandle,
    /// The end of the program while the command runs (see the `Drop` below).
    _quit: Subscription,
}

/// The box is the way to stop the command, so a box that goes away without its flow ends the command: its
/// window (or tab) was closed, and the program may be gone before the flow sees that. A client of a database
/// could otherwise go on, or wait for ever at a question that nobody sees. Stopping is not put off to another
/// thread here for the same reason. This is about a command that has a box; the time between the start of a
/// command and its box is the flow's.
impl Drop for ExecRunning {
    fn drop(&mut self) {
        self.stop_now();
    }
}

impl ExecRunning {
    fn new(command: &str, stopper: Stopper, modal: bool, cx: &mut Context<Self>) -> Self {
        Self {
            command: command.to_owned(),
            stopper: Some(stopper),
            modal,
            stopping: false,
            focus: cx.focus_handle(),
            // `Drop` alone is not enough: the program can end with its windows still there
            _quit: cx.on_app_quit(|this, _| {
                this.stop_now();
                async {}
            }),
        }
    }

    /// Ends the command on this thread, if that is still for the box to do.
    fn stop_now(&self) {
        if let Some(stopper) = &self.stopper {
            stopper.stop();
        }
    }

    /// キャンセル(X): ends the process and the ones it started. The flow sees the end and goes on.
    pub(crate) fn stop(&mut self, cx: &mut Context<Self>) {
        if self.stopping {
            return;
        }
        let Some(stopper) = self.stopper.clone() else {
            return;
        };
        self.stopping = true;
        // Stopping starts a program on Windows (`taskkill`, some milliseconds): not on the window's thread when nothing
        // is lost by that.
        cx.background_executor()
            .spawn(async move { stopper.stop() })
            .detach();
        cx.notify();
    }

    /// Alt with the letter of キャンセル (`IsDialogMessage`). Returns whether it was the letter (also while the
    /// process is being stopped and the button is grey: [`Self::stop`] does nothing then).
    pub(crate) fn use_access_key(&mut self, letter: char, cx: &mut Context<Self>) -> bool {
        if hint_of(CANCEL.text()) != Some(letter) {
            return false;
        }
        self.stop(cx);
        true
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            self.stop(cx);
        }
        if self.modal {
            // nothing reaches the text while the output goes into it
            cx.stop_propagation();
        }
    }
}

impl Focusable for ExecRunning {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ExecRunning {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let panel = crate::a11y::dialog(v_flex().id("exec-running"), tr!("exec-running-name"))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .track_focus(&self.focus)
            // only the modal one holds the keys; the other leaves the window usable
            .when(self.modal, |panel| panel.keep_tab_inside(&self.focus))
            .on_access_key(move |letter, _, cx| {
                this.update(cx, |running, cx| running.use_access_key(letter, cx))
            })
            .key_context("ExecRunning")
            .on_key_down(
                cx.listener(|this, event: &KeyDownEvent, _, cx| this.on_key_down(event, cx)),
            )
            .w(px(420.))
            .max_w_full()
            .p_3()
            .gap_2()
            .bg(rgb(0xf7f7f7))
            .text_color(rgb(0x222222))
            .text_size(px(13.))
            .border_1()
            .border_color(rgb(0x888888))
            .rounded_md()
            .shadow_md()
            .child(
                div()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(tr!("exec-running-title")),
            )
            .child(
                div()
                    .max_h(px(60.))
                    .overflow_hidden()
                    .child(self.command.clone()),
            )
            .child(
                h_flex().child(
                    Button::new("exec-stop")
                        .labelled(if self.stopping {
                            tr!("exec-running-stopping")
                        } else {
                            CANCEL.text()
                        })
                        .disabled(self.stopping)
                        .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                ),
            );
        if self.modal {
            div()
                .id("exec-running-overlay")
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .child(panel)
        } else {
            // beside the text: the window stays usable
            div()
                .id("exec-running-corner")
                .absolute()
                .bottom_2()
                .right_2()
                .child(panel)
        }
    }
}

impl EditorView {
    /// Shows the box of a running command and, when the output goes into the document, gives it
    /// the focus.
    pub(crate) fn open_exec_running(
        &mut self,
        command: &str,
        stopper: Stopper,
        modal: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let running = cx.new(|cx| ExecRunning::new(command, stopper, modal, cx));
        if modal {
            let focus = running.read(cx).focus.clone();
            window.focus(&focus, cx);
        }
        self.support.exec_running = Some(running);
        cx.notify();
    }

    /// Takes the box away for the flow of its command, which has ended or is being ended by the flow: the box
    /// does not stop it (again) on the thread of the window.
    pub(crate) fn close_exec_running(&mut self, cx: &mut Context<Self>) {
        if let Some(running) = self.support.exec_running.take() {
            running.update(cx, |running, _| running.stopper = None);
        }
    }
}
