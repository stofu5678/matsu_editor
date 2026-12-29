//! 「ワンライナーを入力して実行」 (`F_ONELINER_DIALOG`, ADR-0029): one line with the history of the lines that were run,
//! the place for the result, 実行, 「登録...」 and キャンセル.
//!
//! Sakura has no such dialog; this one is made like the one of 外部コマンド実行 (`crate::exec::dialog`): a modal panel over
//! the view, the history a list under a button 履歴, a box with the line in which Enter runs it.
//!
//! * 実行 gives the line and the place to the flow ([`run_dialog`]), which adds the line to the history (the
//!   history of 外部コマンド実行 is another one).
//! * 「登録...」 shows a box for the name. 登録 stores the line under that name in the first slot that has no
//!   command ([`super::store::register`]), with the place that is chosen, and says which slot it took; when all 50
//!   slots are taken it says so. The dialog stays open, so the line can be run as well.
//! * A document that cannot be edited offers only アウトプットに出す, as 外部コマンド実行's 編集中のウィンドウ is not
//!   offered then.

use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AppContext as _, AsyncWindowContext, Context, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, WeakEntity, Window, div, px, rgb,
};
use gpui_component::button::Button;
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{h_flex, v_flex};
use matsu_config::settings::oneliner::OutputTo;
use matsu_i18n::{Key, key, tr};

use super::flow::{Job, can_edit};
use crate::a11y::Labelled as _;
use crate::access_keys::{Entry, Found, OnAccessKey as _, pick};
use crate::dialog_focus::KeepTabInside as _;
use crate::input_select::{focus_selecting, hinted_field};
use crate::radio_group::{Group, GroupRadio, Ring};
use crate::view::EditorView;

/// The labels with their access keys (Alt+letter, [`OneLinerDialog::use_access_key`]).
const RUN: Key = key!("oneliner-run");
const REGISTER: Key = key!("oneliner-register");
const CANCEL: Key = key!("common-button-cancel");
const REPLACE: Key = key!("oneliner-replace");
const NEXT_LINE: Key = key!("oneliner-next-line");
const OUTPUT: Key = key!("oneliner-output");

/// What an access key does.
#[derive(Clone, Copy)]
enum Use {
    Run,
    Register,
    Cancel,
    /// A radio button of the place for the result.
    Place(OutputTo),
}

/// What the dialog gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub line: String,
    pub output: OutputTo,
}

/// The radio buttons of 結果の置き場所, in the order they are drawn in.
const PLACES: [OutputTo; 3] = [
    OutputTo::Replace,
    OutputTo::NextLine,
    OutputTo::OutputWindow,
];

pub(crate) struct OneLinerDialog {
    view: WeakEntity<EditorView>,
    pub(crate) line: Entity<InputState>,
    pub(crate) name: Entity<InputState>,
    /// The history, the most recent first.
    history: Vec<String>,
    pub(crate) output: OutputTo,
    /// The focus of the radio buttons of 結果の置き場所 (one group, in the order of [`PLACES`]).
    pub(super) places_ring: Ring,
    /// The document can be edited (otherwise only アウトプットに出す is offered).
    editable: bool,
    list: bool,
    /// The box of the name is shown (after 「登録...」).
    pub(crate) registering: bool,
    /// What the last 「登録...」 said, under the choices.
    pub(crate) message: Option<String>,
    result: Option<async_channel::Sender<Option<Choice>>>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl OneLinerDialog {
    pub(crate) fn new(
        view: WeakEntity<EditorView>,
        history: Vec<String>,
        editable: bool,
        result: async_channel::Sender<Option<Choice>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // the newest line of the history is where the box starts, as in 外部コマンド実行
        let line = cx.new(|cx| hinted_field(window, cx, || tr!("oneliner-line-hint").into()));
        let first = history.first().cloned().unwrap_or_default();
        line.update(cx, |state, cx| state.set_value(first, window, cx));
        let name = cx.new(|cx| hinted_field(window, cx, || tr!("oneliner-name-hint").into()));
        let subscriptions = vec![
            cx.subscribe_in(
                &line,
                window,
                |this: &mut Self, _, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) && !this.registering {
                        this.ok(window, cx);
                    }
                },
            ),
            cx.subscribe_in(
                &name,
                window,
                |this: &mut Self, _, event: &InputEvent, _window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.register(cx);
                    }
                },
            ),
        ];
        Self {
            view,
            line,
            name,
            history,
            output: if editable {
                OutputTo::Replace
            } else {
                OutputTo::OutputWindow
            },
            places_ring: Ring::default(),
            editable,
            list: false,
            registering: false,
            message: None,
            result: Some(result),
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    pub(crate) fn focus_first(&self, window: &mut Window, cx: &mut Context<Self>) {
        focus_selecting(&self.line, window, cx);
    }

    /// The line and the place as they are now.
    pub(crate) fn choice(&self, cx: &gpui::App) -> Choice {
        Choice {
            line: self.line.read(cx).value().to_string(),
            output: self.output,
        }
    }

    /// 実行(E).
    pub(crate) fn ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let choice = self.choice(cx);
        if choice.line.trim().is_empty() {
            self.message = Some(tr!("oneliner-no-line").to_owned());
            cx.notify();
            return;
        }
        if let Some(result) = self.result.take() {
            let _ = result.try_send(Some(choice));
        }
        self.close(window, cx);
    }

    /// キャンセル(X).
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(result) = self.result.take() {
            let _ = result.try_send(None);
        }
        self.close(window, cx);
    }

    /// 「登録...」(R): shows the box for the name.
    pub(crate) fn start_registering(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.line.read(cx).value().trim().is_empty() {
            self.message = Some(tr!("oneliner-no-line-to-register").to_owned());
            cx.notify();
            return;
        }
        self.registering = true;
        self.list = false;
        self.message = None;
        focus_selecting(&self.name, window, cx);
        cx.notify();
    }

    /// 登録: keeps the line under the name in the first free slot and says which, or why not.
    pub(crate) fn register(&mut self, cx: &mut Context<Self>) {
        let choice = self.choice(cx);
        let name = self.name.read(cx).value().to_string();
        self.message = Some(
            match super::store::register(cx, &name, &choice.line, choice.output) {
                Ok(index) => {
                    self.registering = false;
                    tr!("oneliner-registered", number = index)
                }
                Err(error) => error.to_string(),
            },
        );
        cx.notify();
    }

    /// Takes the dialog away from the view and gives the focus back to the text.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.view.clone();
        view.update(cx, |view, cx| {
            view.support.oneliner_dialog = None;
            window.focus(&view.focus_handle, cx);
            cx.notify();
        })
        .ok();
    }

    /// Alt with the letter of a label (`IsDialogMessage`): presses the button or chooses the place. Returns
    /// whether the letter was one of the dialog's (then the key is not typed into the box).
    pub(crate) fn use_access_key(
        &mut self,
        letter: char,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // 実行 and 「登録...」 are not there while the box of the name is.
        let buttons = !self.registering;
        let entries = [
            Entry::labelled(RUN.text(), buttons, Use::Run),
            Entry::labelled(REGISTER.text(), buttons, Use::Register),
            Entry::labelled(CANCEL.text(), buttons, Use::Cancel),
            Entry::labelled(REPLACE.text(), self.editable, Use::Place(OutputTo::Replace)),
            Entry::labelled(
                NEXT_LINE.text(),
                self.editable,
                Use::Place(OutputTo::NextLine),
            ),
            Entry::labelled(OUTPUT.text(), true, Use::Place(OutputTo::OutputWindow)),
        ];
        match pick(letter, &entries) {
            Found::Nothing => return false,
            Found::Several => {}
            Found::One(Use::Run) => self.ok(window, cx),
            Found::One(Use::Register) => self.start_registering(window, cx),
            Found::One(Use::Cancel) => self.cancel(window, cx),
            Found::One(Use::Place(output)) => {
                self.choose_place(output, cx);
                if let Some(index) = PLACES.iter().position(|to| *to == output) {
                    self.places_ring.focus(index, window, cx);
                }
            }
        }
        true
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            if self.registering {
                self.registering = false;
                focus_selecting(&self.line, window, cx);
                cx.notify();
            } else if self.list {
                self.list = false;
                cx.notify();
            } else {
                self.cancel(window, cx);
            }
            cx.stop_propagation();
        }
    }

    /// 履歴: opens or closes the list.
    fn toggle_list(&mut self, cx: &mut Context<Self>) {
        self.list = !self.list;
        cx.notify();
    }

    /// A row of the list: its text goes into the box.
    pub(crate) fn pick(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = text.to_owned();
        self.line
            .update(cx, |state, cx| state.set_value(text, window, cx));
        self.list = false;
        cx.notify();
    }

    /// The history, the most recent first, as the list shows it.
    #[cfg(test)]
    pub(crate) fn history_rows(&self) -> &[String] {
        &self.history
    }

    fn history_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list =
            crate::a11y::list_box(v_flex().id("oneliner-history"), tr!("oneliner-history"))
                .max_h(px(140.))
                .overflow_y_scroll()
                .border_1()
                .border_color(rgb(0xaaaaaa))
                .bg(rgb(0xffffff));
        if self.history.is_empty() {
            list = list.child(
                div()
                    .p_1()
                    .text_color(rgb(0x888888))
                    .child(tr!("oneliner-no-history")),
            );
        }
        for (i, text) in self.history.iter().cloned().enumerate() {
            let pick = text.clone();
            list = list.child(
                crate::a11y::list_row(div().id(("oneliner-history", i)), &text, false)
                    .px_1()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(0xdde8f5)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pick(&pick, window, cx);
                    }))
                    .child(text),
            );
        }
        list
    }

    /// 結果の置き場所: the radio buttons, the arrow keys and the access keys all come here.
    fn choose_place(&mut self, to: OutputTo, cx: &mut Context<Self>) {
        self.output = to;
        cx.notify();
    }

    /// The radio button of `PLACES[index]`.
    fn radio(
        &self,
        group: &Group,
        index: usize,
        id: &'static str,
        label: Key,
        enabled: bool,
    ) -> GroupRadio {
        let to = PLACES[index];
        group.radio(index, id, enabled, |radio| {
            radio.labelled(label.text()).checked(self.output == to)
        })
    }
}

impl Focusable for OneLinerDialog {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for OneLinerDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let editable = self.editable;
        let this = cx.entity();
        let line_row = h_flex()
            .gap_2()
            .child(div().flex_1().child(Input::new(&self.line)))
            .child(
                Button::new("oneliner-history-button")
                    .labelled(tr!("oneliner-history"))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_list(cx))),
            );
        let group = Group::new(
            &self.places_ring,
            PLACES.len(),
            PLACES.iter().position(|to| *to == self.output),
            Rc::new(cx.listener(|this, index: &usize, _, cx| {
                this.choose_place(PLACES[*index], cx);
            })),
        );
        let places = v_flex()
            .gap_1()
            .p_1()
            .border_1()
            .border_color(rgb(0xcccccc))
            .child(tr!("oneliner-place"))
            .child(
                h_flex()
                    .gap_3()
                    .flex_wrap()
                    .child(self.radio(&group, 0, "oneliner-replace", REPLACE, editable))
                    .child(self.radio(&group, 1, "oneliner-next-line", NEXT_LINE, editable))
                    .child(self.radio(&group, 2, "oneliner-output", OUTPUT, true)),
            );
        let buttons = if self.registering {
            h_flex()
                .gap_2()
                .child(div().flex_1().child(Input::new(&self.name)))
                .child(
                    Button::new("oneliner-register-ok")
                        .labelled(tr!("oneliner-register-ok"))
                        .on_click(cx.listener(|this, _, _, cx| this.register(cx))),
                )
                .child(
                    Button::new("oneliner-register-back")
                        .labelled(tr!("oneliner-register-back"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.registering = false;
                            focus_selecting(&this.line, window, cx);
                            cx.notify();
                        })),
                )
        } else {
            h_flex()
                .gap_2()
                .flex_wrap()
                .child(
                    Button::new("oneliner-ok")
                        .labelled(RUN.text())
                        .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx))),
                )
                .child(
                    Button::new("oneliner-register")
                        .labelled(REGISTER.text())
                        .on_click(
                            cx.listener(|this, _, window, cx| this.start_registering(window, cx)),
                        ),
                )
                .child(
                    Button::new("oneliner-cancel")
                        .labelled(CANCEL.text())
                        .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx))),
                )
        };
        let panel = crate::a11y::dialog(v_flex().id("oneliner-dialog"), tr!("oneliner-title"))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .track_focus(&self.focus)
            .keep_tab_inside(&self.focus)
            // Alt+letter works from the box of the line too, and does not type the letter
            .on_access_key(move |letter, window, cx| {
                this.update(cx, |dialog, cx| dialog.use_access_key(letter, window, cx))
            })
            .key_context("OneLinerDialog")
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.on_key_down(event, window, cx)
            }))
            .w(px(520.))
            .max_w_full()
            .max_h_full()
            .overflow_y_scroll()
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
                    .child(tr!("oneliner-title")),
            )
            .child(line_row)
            .when(self.list, |this| this.child(self.history_list(cx)))
            .child(
                div()
                    .text_color(rgb(0x666666))
                    .child(tr!("oneliner-input-note")),
            )
            .child(places)
            .when_some(self.message.clone(), |this, message| {
                this.child(div().text_color(rgb(0x994400)).child(message))
            })
            .child(buttons);
        div()
            .id("oneliner-dialog-overlay")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(panel)
    }
}

impl EditorView {
    /// Opens the dialog of the one-liners and focuses it.
    pub(crate) fn open_oneliner_dialog(
        &mut self,
        history: Vec<String>,
        editable: bool,
        result: async_channel::Sender<Option<Choice>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity().downgrade();
        let dialog = cx.new(|cx| OneLinerDialog::new(view, history, editable, result, window, cx));
        dialog.update(cx, |dialog, cx| dialog.focus_first(window, cx));
        self.support.oneliner_dialog = Some(dialog);
        cx.notify();
    }
}

/// `F_ONELINER_DIALOG`: asks, remembers the line, and runs it. Cancelling does nothing.
pub(crate) async fn run_dialog(view: &WeakEntity<EditorView>, cx: &mut AsyncWindowContext) {
    let Ok(editable) = view.read_with(cx, can_edit) else {
        return;
    };
    let Ok(history) = cx.update(|_, app| super::table(app).recent) else {
        return;
    };
    let (sender, receiver) = async_channel::bounded(1);
    let opened = view.update_in(cx, move |view, window, cx| {
        view.open_oneliner_dialog(history, editable, sender, window, cx);
    });
    if opened.is_err() {
        return;
    }
    // cancelling is "done": nothing runs
    let Some(choice) = receiver.recv().await.ok().flatten() else {
        return;
    };
    {
        let line = choice.line.clone();
        cx.update(|_, app| super::store::remember(app, &line)).ok();
    }
    // The window may be another by now: the flow reads it again (and says so when the text cannot be changed).
    super::flow::run(
        view,
        cx,
        Job {
            line: choice.line,
            output: choice.output,
            ai: None,
        },
    )
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_access_keys_are_the_same_in_every_language() {
        crate::access_keys::assert_letters_in_every_language(&[
            RUN, REGISTER, CANCEL, REPLACE, NEXT_LINE, OUTPUT,
        ]);
    }
}
