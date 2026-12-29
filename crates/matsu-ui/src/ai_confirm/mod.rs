//! The confirmation window before text is sent to a generative AI (ADR-0030, 案 2, 4 and 7).
//!
//! Before a destination of `[AI]` runs (ADR-0035), this window shows where the
//! text goes (the name of the destination), the command line, the first and the last lines of the
//! text, how big it is, and the lines that look like secrets (partly masked). Nothing is sent
//! until 「送る」 is pressed. It is drawn inside the editor window and covers the view, which takes
//! no keys meanwhile (like [`crate::input_dialog`]).
//!
//! The API for the code that runs the one-liner: build a [`Request`] with the preview of the text
//! (`matsu_core::ai_send::preview_range` reads only the head, the tail and the counts, within a
//! byte budget), then `view.ask_ai_confirm(request, window, cx).await` gives an [`Answer`].
//! [`details`], [`button`] and [`overlay`] are shared with the window of mode b (`crate::ai_ask`).
//!
//! Large text (over 100 KB, ADR-0030 案 4): the window says so and 「送らない」 has the focus, so
//! that a hasty Enter does not send it.
//!
//! Keys: Esc is 「送らない」; Tab and Shift+Tab move among the check box and the two buttons;
//! Space toggles the check box; Enter and Space press the focused button. Closing the window
//! without an answer is 「送らない」.

use std::future::Future;

use gpui::{
    AppContext as _, ClickEvent, Context, FocusHandle, Focusable, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, WeakEntity, Window, div, px, rgb, rgba,
};
use matsu_core::ai_send::{LARGE_TEXT_BYTES, PreviewLine, SecretKind, TextPreview};
use matsu_i18n::{Key, key, tr};

use crate::view::EditorView;

/// What to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Request {
    /// The destination: the name the user gave it.
    pub name: String,
    /// The command line that will run.
    pub command_line: String,
    /// The text, as far as the window shows it.
    pub preview: TextPreview,
    /// A line at the top of the window that says what is sent (mode a: the selected text goes as the prompt).
    pub lead: Option<Key>,
}

/// What came of the question. Only [`Answer::Send`] sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    /// 「送る」 was pressed.
    Send {
        /// The check box 「次から聞かない（この送り先だけ）」 was on. (Not sending changes no setting.)
        dont_ask_again: bool,
    },
    /// Esc, 「送らない」, or the window was closed.
    DontSend,
    /// The window could not be shown because another dialog is open: nobody was asked.
    NotShown,
}

pub(crate) struct AiConfirmDialog {
    view: WeakEntity<EditorView>,
    request: Request,
    dont_ask_again: bool,
    /// Sends the answer once; dropping it unanswered (the window closed) is 「送らない」.
    answer: Option<async_channel::Sender<Answer>>,
    check_focus: FocusHandle,
    send_focus: FocusHandle,
    dont_send_focus: FocusHandle,
    /// The contents, which scroll in an area of very little height.
    scroll: ScrollHandle,
}

impl AiConfirmDialog {
    fn new(
        request: Request,
        view: WeakEntity<EditorView>,
        answer: async_channel::Sender<Answer>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            view,
            request,
            dont_ask_again: false,
            answer: Some(answer),
            check_focus: cx.focus_handle(),
            send_focus: cx.focus_handle(),
            dont_send_focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        }
    }

    /// The focus when the window opens: 「送る」, or 「送らない」 for large text.
    fn first_focus(&self) -> &FocusHandle {
        if self.request.preview.large {
            &self.dont_send_focus
        } else {
            &self.send_focus
        }
    }

    #[cfg(test)]
    pub(crate) fn request(&self) -> &Request {
        &self.request
    }

    /// Ends the window with `send` and gives the focus back to the view.
    fn finish(&mut self, send: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(answer) = self.answer.take() {
            let _ = answer.try_send(if send {
                Answer::Send {
                    dont_ask_again: self.dont_ask_again,
                }
            } else {
                Answer::DontSend
            });
        }
        let view = self.view.clone();
        view.update(cx, |view, cx| {
            view.ai_confirm = None;
            window.focus(&view.focus_handle, cx);
            cx.notify();
        })
        .ok();
    }

    fn toggle_check(&mut self, cx: &mut Context<Self>) {
        self.dont_ask_again = !self.dont_ask_again;
        cx.notify();
    }

    /// Moves the focus to the next (or previous) of the check box, 「送る」 and 「送らない」.
    fn move_focus(&self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let order = [
            self.check_focus.clone(),
            self.send_focus.clone(),
            self.dont_send_focus.clone(),
        ];
        let at = order.iter().position(|h| h.is_focused(window));
        let next = match (at, forward) {
            (Some(i), true) => (i + 1) % order.len(),
            (Some(i), false) => (i + order.len() - 1) % order.len(),
            (None, _) => 0,
        };
        window.focus(&order[next], cx);
        self.scroll
            .scroll_to_item(if next == 0 { CHECK_ITEM } else { BUTTONS_ITEM });
        cx.notify();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let on_check = self.check_focus.is_focused(window);
        let on_send = self.send_focus.is_focused(window);
        let on_dont = self.dont_send_focus.is_focused(window);
        match event.keystroke.key.as_str() {
            "escape" => self.finish(false, window, cx),
            "space" if on_check => self.toggle_check(cx),
            "enter" | "space" if on_send => self.finish(true, window, cx),
            "enter" | "space" if on_dont => self.finish(false, window, cx),
            // Enter on the check box does nothing: it must not send by accident.
            "enter" if on_check => {}
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Focusable for AiConfirmDialog {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.first_focus().clone()
    }
}

/// The places of the check box and of the row of the buttons among the children of the contents.
const CHECK_ITEM: usize = 2;
const BUTTONS_ITEM: usize = 3;

/// The two buttons of these windows.
pub(crate) const SEND: Key = key!("ai-confirm-send");
pub(crate) const DONT_SEND: Key = key!("ai-confirm-dont-send");

pub(crate) const PANEL_TEXT: u32 = 0x222222;
pub(crate) const FOCUS_RING: u32 = 0x2f6fd0;
pub(crate) const WARNING_TEXT: u32 = 0xa02020;
pub(crate) const MUTED_TEXT: u32 = 0x555555;

/// The color of the ring around a control: blue while it has the focus.
pub(crate) fn ring_color(focused: bool) -> u32 {
    if focused { FOCUS_RING } else { 0xaaaaaa }
}

/// A push button of these windows (「送る」, 「送らない」).
pub(crate) fn button(
    id: &'static str,
    label: &'static str,
    handle: &FocusHandle,
    window: &Window,
) -> gpui::Stateful<gpui::Div> {
    crate::a11y::button(div().id(id), label)
        .debug_selector(|| id.to_owned())
        .track_focus(handle)
        .px_4()
        .h(px(28.))
        .flex()
        .items_center()
        .border_1()
        .border_color(rgb(ring_color(handle.is_focused(window))))
        .bg(rgb(0xf4f4f4))
        .child(label)
}

/// The least height of the part between the title and the buttons, in pixels: three lines of text. So nothing is sent
/// without a look at what is sent.
pub(crate) const MIDDLE_MIN_HEIGHT: f32 = 68.;

/// The box of a window of this kind around its [`contents`]. It is never higher than the area (the output panel can take
/// much of it).
pub(crate) fn framed(panel: gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div> {
    panel
        .max_w_full()
        .max_h_full()
        .flex()
        .flex_col()
        .bg(rgb(0xf0f0f0))
        .border_1()
        .border_color(rgb(0x888888))
        .text_color(rgb(PANEL_TEXT))
        .text_size(px(14.))
}

/// What is in the box. In an area of little height the part between the title and the buttons gets lower and scrolls,
/// down to [`MIDDLE_MIN_HEIGHT`]; below that all of the contents scrolls, from the title on. The border is on the box and
/// not here: GPUI leaves a border out of how far a part can scroll.
pub(crate) fn contents(id: &'static str, scroll: &ScrollHandle) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(|| id.to_owned())
        .min_h_0()
        .p_4()
        .flex()
        .flex_col()
        .gap_2()
        .overflow_y_scroll()
        .track_scroll(scroll)
}

/// The layer that covers the editor view behind a window of this kind and takes the clicks.
pub(crate) fn overlay(id: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(|| id.to_owned())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .bg(rgba(0x00000055))
        .flex()
        .items_center()
        .justify_center()
}

/// The size as the window says it, in KB or MB.
fn size_text(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{} KB", bytes.div_ceil(1024))
    }
}

/// `1,234`: the thousands are separated so that a long count can be read.
fn count_text(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The line with the counts: `12,345 文字 / 678 行 / 24 KB`. A lower bound has 「以上」.
fn counts_text(preview: &TextPreview) -> String {
    let (chars, lines) = (count_text(preview.chars), count_text(preview.lines));
    let size = size_text(preview.bytes);
    if preview.chars_exact {
        tr!(
            "ai-confirm-counts",
            chars = chars,
            lines = lines,
            size = size
        )
    } else {
        tr!(
            "ai-confirm-counts-at-least",
            chars = chars,
            lines = lines,
            size = size
        )
    }
}

fn numbered(line: &PreviewLine) -> String {
    format!("{:>5} | {}", line.number, line.text)
}

/// The name of a kind of secret.
fn secret_name(kind: SecretKind) -> &'static str {
    match kind {
        SecretKind::ApiKey => tr!("ai-confirm-secret-api-key"),
        SecretKind::GitHubToken => tr!("ai-confirm-secret-github"),
        SecretKind::GitLabToken => tr!("ai-confirm-secret-gitlab"),
        SecretKind::AwsAccessKey => tr!("ai-confirm-secret-aws"),
        SecretKind::PrivateKey => tr!("ai-confirm-secret-private-key"),
        SecretKind::SlackToken => tr!("ai-confirm-secret-slack"),
        SecretKind::GoogleApiKey => tr!("ai-confirm-secret-google"),
        SecretKind::StripeKey => tr!("ai-confirm-secret-stripe"),
        SecretKind::Jwt => tr!("ai-confirm-secret-jwt"),
        SecretKind::BearerToken => tr!("ai-confirm-secret-bearer"),
        SecretKind::UrlPassword => tr!("ai-confirm-secret-url-password"),
    }
}

/// What the window shows of `request`, between its title and its buttons: the lead, the destination, the command,
/// the counts, the warnings and the head and tail of the text. The window of mode b (`crate::ai_ask`) shows the same.
pub(crate) fn details(request: &Request) -> gpui::Stateful<gpui::Div> {
    let preview = &request.preview;
    let mut text_block = div()
        .id("ai-confirm-text")
        .role(gpui::Role::Group)
        .aria_label(tr!("ai-confirm-text-name"))
        .p_2()
        .bg(rgb(0xffffff))
        .border_1()
        .border_color(rgb(0xaaaaaa))
        .flex()
        .flex_col()
        .overflow_x_hidden();
    if preview.lines == 0 {
        text_block = text_block.child(tr!("ai-confirm-empty"));
    }
    for line in &preview.head {
        text_block = text_block.child(numbered(line));
    }
    if preview.omitted_lines > 0 {
        text_block = text_block.child(div().text_color(rgb(MUTED_TEXT)).child(format!(
            "      {}",
            tr!(
                "ai-confirm-omitted",
                count = count_text(preview.omitted_lines)
            )
        )));
    }
    for line in &preview.tail {
        text_block = text_block.child(numbered(line));
    }

    let mut body = div()
        .id("ai-confirm-body")
        .debug_selector(|| "ai-confirm-body".to_owned())
        .flex()
        .flex_col()
        .gap_2()
        .max_h(px(430.))
        .overflow_y_scroll()
        .children(request.lead.map(|lead| div().child(lead.text())))
        .child(tr!("ai-confirm-destination", name = request.name.as_str()))
        .child(div().child(tr!(
            "ai-confirm-command",
            command = request.command_line.as_str()
        )))
        .child(counts_text(preview));
    if preview.large {
        body = body.child(div().text_color(rgb(WARNING_TEXT)).child(tr!(
            "ai-confirm-large",
            size = size_text(LARGE_TEXT_BYTES),
            button = DONT_SEND.text(),
        )));
    }
    if preview.secret_lines_total > 0 {
        let mut warning = div()
            .id("ai-confirm-secrets")
            .role(gpui::Role::Group)
            .aria_label(tr!("ai-confirm-secrets-name"))
            .p_2()
            .border_1()
            .border_color(rgb(WARNING_TEXT))
            .text_color(rgb(WARNING_TEXT))
            .flex()
            .flex_col()
            .child(tr!(
                "ai-confirm-secrets",
                count = count_text(preview.secret_lines_total),
            ));
        for line in &preview.secrets {
            let kinds: Vec<&str> = line.kinds.iter().map(|&k| secret_name(k)).collect();
            warning = warning.child(tr!(
                "ai-confirm-secret-line",
                line = line.number,
                kinds = kinds.join(tr!("ai-confirm-secret-separator")),
                text = line.text.as_str(),
            ));
        }
        if preview.secret_lines_total > preview.secrets.len() {
            warning = warning.child(tr!(
                "ai-confirm-more-secrets",
                count = count_text(preview.secret_lines_total - preview.secrets.len()),
            ));
        }
        body = body.child(warning);
    }
    body = body.child(tr!("ai-confirm-text")).child(text_block);
    if !preview.secrets_complete {
        body = body.child(
            div()
                .text_color(rgb(MUTED_TEXT))
                .child(tr!("ai-confirm-partly-checked")),
        );
    }
    body = body
        .child(
            div()
                .text_color(rgb(MUTED_TEXT))
                .child(tr!("ai-confirm-tools-note")),
        )
        .child(
            div()
                .text_color(rgb(MUTED_TEXT))
                .child(tr!("ai-confirm-secrets-note")),
        );
    body
}

impl Render for AiConfirmDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ring = ring_color;
        let button = |id: &'static str, label: &'static str, handle: &FocusHandle| {
            button(id, label, handle, window)
        };
        let send = button("ai-confirm-send", SEND.text(), &self.send_focus).on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| this.finish(true, window, cx)),
        );
        let dont_send = button(
            "ai-confirm-dont-send",
            DONT_SEND.text(),
            &self.dont_send_focus,
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.finish(false, window, cx)));

        let check = div()
            .id("ai-confirm-dont-ask")
            .debug_selector(|| "ai-confirm-dont-ask".to_owned())
            .role(gpui::Role::CheckBox)
            .aria_label(tr!("ai-confirm-dont-ask"))
            .aria_toggled(if self.dont_ask_again {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .track_focus(&self.check_focus)
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px_1()
            .border_1()
            .border_color(rgb(ring(self.check_focus.is_focused(window))))
            .child(
                div()
                    .w(px(16.))
                    .h(px(16.))
                    .border_1()
                    .border_color(rgb(0x666666))
                    .bg(rgb(0xffffff))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if self.dont_ask_again { "✓" } else { "" }),
            )
            .child(tr!("ai-confirm-dont-ask"))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.toggle_check(cx);
                window.focus(&this.check_focus, cx);
            }));

        let body = details(&self.request).min_h(px(MIDDLE_MIN_HEIGHT));

        let title: SharedString = tr!("ai-confirm-title").into();
        let panel = crate::a11y::dialog(div().id("ai-confirm-dialog"), &title)
            .key_context("AiConfirmDialog")
            .on_key_down(cx.listener(Self::on_key_down))
            // Tab is taken before the window's own bindings (`gpui_component::Root` moves the
            // focus with it) and stays among the three controls.
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if event.keystroke.key == "tab"
                    && !modifiers.control
                    && !modifiers.alt
                    && !modifiers.platform
                {
                    this.move_focus(!modifiers.shift, window, cx);
                    cx.stop_propagation();
                }
            }))
            .w(px(640.));
        // the order of the children is what [`CHECK_ITEM`] and [`BUTTONS_ITEM`] say
        let contents = contents("ai-confirm-contents", &self.scroll)
            .child(
                div()
                    .debug_selector(|| "ai-confirm-title".to_owned())
                    .flex_none()
                    .child(title),
            )
            .child(body)
            .child(check)
            .child(
                div()
                    .flex_none()
                    .mt_2()
                    .flex()
                    .justify_end()
                    .flex_wrap()
                    .gap_2()
                    .child(send)
                    .child(dont_send),
            );
        let panel = framed(panel).child(contents);
        overlay("ai-confirm-overlay").child(panel)
    }
}

impl EditorView {
    /// Shows the window over the view and returns the answer to wait for. The window is modal to
    /// the editor window; if another dialog of this kind is open, the answer is
    /// [`Answer::NotShown`] at once. Nothing is sent by this call: the caller sends the text only
    /// when the answer is [`Answer::Send`].
    pub(crate) fn ask_ai_confirm(
        &mut self,
        request: Request,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl Future<Output = Answer> + use<> {
        let (sender, receiver) = async_channel::bounded(1);
        if self.ai_confirm.is_some() || self.input_dialog.is_some() {
            let _ = sender.try_send(Answer::NotShown);
        } else {
            let view = cx.weak_entity();
            let dialog = cx.new(|cx| AiConfirmDialog::new(request, view, sender, cx));
            let focus = dialog.read(cx).first_focus().clone();
            window.focus(&focus, cx);
            self.ai_confirm = Some(dialog);
            cx.notify();
        }
        async move { receiver.recv().await.unwrap_or(Answer::DontSend) }
    }
}

#[cfg(test)]
pub(crate) mod tests;
