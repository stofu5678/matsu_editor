//! The tag jump list (ダイレクトタグジャンプ一覧): the window that lists the hits of a tags file and
//! asks which one to jump to.
//!
//! Sakura: `CDlgTagJumpList` (`sakura_core/dlg/CDlgTagJumpList.cpp`; the layout is `IDD_TAGJUMPLIST`
//! in `sakura_core/sakura_rc.rc`). It has two forms:
//!
//! * the direct tag jump (`F_DIRECT_TAGJUMP`, and `F_TAGJUMP` when the line names nothing) opens it
//!   when the word under the caret has several hits; the keyword is fixed and there are only the
//!   list and the buttons (the page buttons only when the hits do not fit one page);
//! * the keyword form (`F_TAGJUMP_KEYWORD`) has the keyword and two check boxes (大文字小文字の同一視,
//!   文字列の途中にマッチ); the list follows what is typed, 0.7 second after the last key (0.05
//!   second after the dialog opens and after a check box is clicked).
//!
//! The columns are キーワード, 階層, 行番号, 種類, ファイル名 and 備考. The first choice is the hit
//! that is the likeliest to be wanted ([`best_item`]). 50 hits are listed at a time; 前へ and 次へ
//! turn the pages. Enter, a double click or ジャンプ chooses, Esc or キャンセル does not.
//!
//! Here the dialog is a modal panel over the view (as the command list is), and the search runs on
//! a background thread so that a large tags file does not stop the window.
//!
//! The keyword has the history that `CRecentTagjumpKeyword` keeps ([`crate::search::history`]): the
//! newest is filled in and a list under the box shows the others.
//!
//! The two check boxes of the keyword form are kept in the settings file (`m_bTagJumpICase`,
//! `m_bTagJumpAnyWhere` of `[Other]`, [`crate::saved_state::other`]). Not done: the size and position
//! that Sakura's dialog remembers (`rcTagJumpDialog`; a panel in the editor window has none), the
//! help button.

use crate::combo_rows::{arrow_row, row_of};
use crate::dialog_focus::KeepTabInside as _;
use crate::support::help::OnHelpKey as _;
use std::path::PathBuf;
use std::time::Duration;

use crate::a11y::Labelled as _;
use crate::access_keys::{Entry, Found, OnAccessKey as _, pick};
use crate::input_select::{focus_selecting, hinted_field};
use crate::scroll_row::scroll_when_drawn;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AppContext as _, ClickEvent, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement, Render, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, Subscription, WeakEntity, Window, div, px,
    relative, rgb,
};
use gpui_component::button::Button;
use gpui_component::checkbox::Checkbox;
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Disableable as _, h_flex, v_flex};
use matsu_core::tag_file::{
    PAGE_SIZE, TagItem, TagPage, TagQuery, best_item, find_tags, kind_name,
};
use matsu_i18n::{Key, key, tr};

use super::{TagJumpPrefs, prefs, remember_prefs};
use crate::view::EditorView;

/// `TAGJUMP_TIMER_DELAY`: the wait after a key before the list follows.
pub(crate) const TYPING_DELAY: Duration = Duration::from_millis(700);
/// `TAGJUMP_TIMER_DELAY_SHORT`.
pub(crate) const SHORT_DELAY: Duration = Duration::from_millis(50);

/// `STR_DLGTAGJMP1`, `STR_DLGTAGJMP2`: the row that says nothing was found.
const NOTICE: Key = key!("tags-list-notice");
const NOT_FOUND: Key = key!("tags-list-not-found");

/// The labels that show an access key (`IDD_TAGJUMPLIST`: `sakura_core/sakura_rc.rc`).
mod labels {
    use matsu_i18n::{Key, key};

    pub(super) const KEYWORD: Key = key!("tags-list-keyword-label");
    pub(super) const IGNORE_CASE: Key = key!("tags-list-ignore-case");
    pub(super) const PARTIAL: Key = key!("tags-list-partial");
    pub(super) const PREVIOUS: Key = key!("tags-list-previous");
    pub(super) const NEXT: Key = key!("tags-list-next");
    pub(super) const JUMP: Key = key!("tags-list-jump");
    pub(super) const CANCEL: Key = key!("common-button-cancel");
    pub(super) const HELP: Key = key!("common-button-help");
}

/// What an access key does in the dialog.
#[derive(Clone, Copy)]
enum Use {
    Keyword,
    IgnoreCase,
    Partial,
    Previous,
    Next,
    Jump,
    Cancel,
    /// ヘルプ(H): the page of the dialog.
    Help,
}

/// The two forms of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// `CDlgTagJumpList(true)`.
    Direct,
    /// `CDlgTagJumpList(false)`.
    Keyword,
}

/// What the dialog gives back: the chosen hit, or `None` for no choice.
pub(crate) type Choice = Option<TagItem>;

pub(crate) struct TagList {
    view: WeakEntity<EditorView>,
    form: Form,
    /// The file that the search starts from (`SetFileName`).
    document: PathBuf,
    keyword: Entity<InputState>,
    ignore_case: bool,
    partial: bool,
    page: TagPage,
    top: usize,
    selected: Option<usize>,
    /// Whether a search has been made (`UpdateData(bInit)`): before it an empty list says nothing.
    searched: bool,
    busy: bool,
    /// Tells a search that a newer one has begun.
    generation: u64,
    direct_mode: u8,
    keyword_mode: u8,
    result: Option<async_channel::Sender<Choice>>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    /// Whether the history list of the keyword is open. The highlighted row is not kept: it is
    /// the row that holds the text of the box (`row_of`), read when it is needed, so that typing
    /// in the box cannot leave a stale row.
    history_open: bool,
    history_scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl TagList {
    /// A dialog of `form`. `first` is the page that the caller has already searched (the direct
    /// form), else the dialog searches when it opens.
    #[expect(
        clippy::too_many_arguments,
        reason = "a plain list of the values the function needs; a struct would only move the same fields"
    )]
    pub(crate) fn new(
        view: WeakEntity<EditorView>,
        form: Form,
        document: PathBuf,
        keyword: &str,
        first: Option<TagPage>,
        result: async_channel::Sender<Choice>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let settings = prefs(cx);
        let input = cx.new(|cx| hinted_field(window, cx, || tr!("tags-list-keyword-hint").into()));
        input.update(cx, |state, cx| {
            state.set_value(keyword.to_owned(), window, cx)
        });
        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &input,
            window,
            |this: &mut Self, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => this.search(true, TYPING_DELAY, cx),
                InputEvent::PressEnter { .. } => {
                    // The key binding of Enter runs before the key listeners (`history_key`),
                    // so an open list takes the key here: it only closes, and the box keeps the
                    // text that the arrow keys put there.
                    if std::mem::take(&mut this.history_open) {
                        cx.notify();
                    } else {
                        this.choose(window, cx);
                    }
                }
                _ => {}
            },
        ));
        let searched = first.is_some();
        let page = first.unwrap_or_default();
        let selected = (!page.items.is_empty()).then(|| best_item(&page.items, &document));
        let mut list = Self {
            view,
            form,
            document,
            keyword: input,
            // The direct form is always exact and case-sensitive (`SetData`).
            ignore_case: form == Form::Keyword && settings.ignore_case,
            partial: form == Form::Keyword && settings.partial,
            page,
            top: 0,
            selected,
            searched,
            busy: false,
            generation: 0,
            direct_mode: settings.direct_mode,
            keyword_mode: settings.keyword_mode,
            result: Some(result),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            history_open: false,
            history_scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
        };
        if form == Form::Keyword {
            // `StartTimer(TAGJUMP_TIMER_DELAY_SHORT)` at the end of `SetData`
            list.search(true, SHORT_DELAY, cx);
        }
        list
    }

    /// Moves the focus where Sakura puts it: the keyword, or the list.
    pub(crate) fn focus_first(&self, window: &mut Window, cx: &mut Context<Self>) {
        match self.form {
            Form::Keyword => focus_selecting(&self.keyword, window, cx),
            Form::Direct => window.focus(&self.focus, cx),
        }
    }

    /// `FindNext`: searches again after `delay`. `new_find` starts from the first page; else the
    /// page is the one at [`top`](Self::top). A newer call makes the older ones give up.
    pub(crate) fn search(&mut self, new_find: bool, delay: Duration, cx: &mut Context<Self>) {
        if new_find {
            self.top = 0;
        }
        self.generation += 1;
        self.busy = true;
        let generation = self.generation;
        cx.notify();
        cx.spawn(async move |this, cx| {
            if !delay.is_zero() {
                cx.background_executor().timer(delay).await;
            }
            let Ok(Some(job)) = this.update(cx, |this, cx| {
                let current = this.generation == generation;
                current.then(|| this.job(cx))
            }) else {
                return;
            };
            let page = cx
                .background_executor()
                .spawn(async move { job.run() })
                .await;
            this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.show(page, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// What `find_key` hands to `find_key_core`.
    fn job(&self, cx: &gpui::App) -> Job {
        Job {
            document: self.document.clone(),
            keyword: self.keyword.read(cx).value().to_string(),
            form: self.form,
            partial: self.partial,
            ignore_case: self.ignore_case,
            top: self.top,
            mode: match self.form {
                Form::Direct => self.direct_mode,
                Form::Keyword => self.keyword_mode,
            },
        }
    }

    /// `UpdateData(false)`: shows a page.
    fn show(&mut self, page: TagPage, cx: &mut Context<Self>) {
        self.selected = (!page.items.is_empty()).then(|| best_item(&page.items, &self.document));
        self.page = page;
        self.searched = true;
        self.busy = false;
        if let Some(selected) = self.selected {
            self.scroll.scroll_to_item(selected);
        }
        cx.notify();
    }

    /// The hits that are listed.
    #[cfg(test)]
    pub(crate) fn items(&self) -> &[TagItem] {
        &self.page.items
    }

    #[cfg(test)]
    pub(crate) fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The text of the keyword box, for the tests.
    #[cfg(test)]
    pub(crate) fn keyword_text(&self, cx: &gpui::App) -> String {
        self.keyword.read(cx).value().to_string()
    }

    /// Whether the history list is open, for the tests.
    #[cfg(test)]
    pub(crate) fn history_is_open(&self) -> bool {
        self.history_open
    }

    #[cfg(test)]
    pub(crate) fn has_next(&self) -> bool {
        self.page.has_next
    }

    #[cfg(test)]
    pub(crate) fn top(&self) -> usize {
        self.top
    }

    pub(crate) fn set_options(&mut self, ignore_case: bool, partial: bool, cx: &mut Context<Self>) {
        self.ignore_case = ignore_case;
        self.partial = partial;
        self.search(true, SHORT_DELAY, cx);
    }

    /// 次へ.
    pub(crate) fn next_page(&mut self, cx: &mut Context<Self>) {
        if self.busy || !self.page.has_next {
            return;
        }
        self.top += PAGE_SIZE;
        self.search(false, Duration::ZERO, cx);
    }

    /// 前へ.
    pub(crate) fn previous_page(&mut self, cx: &mut Context<Self>) {
        if self.busy || self.top == 0 {
            return;
        }
        self.top = self.top.saturating_sub(PAGE_SIZE);
        self.search(false, Duration::ZERO, cx);
    }

    /// Moves the choice by `delta` rows, within the page.
    pub(crate) fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.page.items.len();
        if count == 0 {
            return;
        }
        let at = self.selected.unwrap_or(0).saturating_add_signed(delta);
        let at = at.min(count - 1);
        self.selected = Some(at);
        self.scroll.scroll_to_item(at);
        cx.notify();
    }

    /// ジャンプ: `GetData`. The check boxes are kept for the next time whatever is chosen
    /// (「候補が空でもジャンプで閉じたときは、オプションを保存する」), the keyword only when a hit is
    /// chosen. Nothing chosen is the same as キャンセル.
    pub(crate) fn choose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The list still shows the answer to an older keyword: wait for the new one.
        if self.busy {
            return;
        }
        let chosen = self.selected.and_then(|i| self.page.items.get(i)).cloned();
        if self.form == Form::Keyword {
            let keyword = chosen
                .is_some()
                .then(|| self.keyword.read(cx).value().to_string());
            let (ignore_case, partial) = (self.ignore_case, self.partial);
            remember_prefs(cx, move |p: &mut TagJumpPrefs| {
                p.ignore_case = ignore_case;
                p.partial = partial;
            });
            crate::saved_state::other::remember_tag_jump_options(cx, ignore_case, partial);
            // `CRecentTagjumpKeyword::AppendItem`: kept in the settings file with the other
            // histories.
            if let Some(keyword) = keyword {
                crate::search::history::remember_tag_keyword(cx, &keyword);
            }
        }
        self.finish(chosen, window, cx);
    }

    /// Alt with the access key of a label (`IsDialogMessage`): the keyword moves the focus to its box,
    /// the buttons and the check boxes are used. What the form does not show, and the page buttons
    /// that are grey, do not answer. Returns whether the letter was one of the dialog's.
    pub(crate) fn use_access_key(
        &mut self,
        letter: char,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let keyword_form = self.form == Form::Keyword;
        let pages = self.shows_pages();
        let entries = [
            Entry::labelled(labels::KEYWORD.text(), keyword_form, Use::Keyword),
            Entry::labelled(labels::IGNORE_CASE.text(), keyword_form, Use::IgnoreCase),
            Entry::labelled(labels::PARTIAL.text(), keyword_form, Use::Partial),
            Entry::labelled(
                labels::PREVIOUS.text(),
                pages && !self.busy && self.top > 0,
                Use::Previous,
            ),
            Entry::labelled(
                labels::NEXT.text(),
                pages && !self.busy && self.page.has_next,
                Use::Next,
            ),
            Entry::labelled(labels::JUMP.text(), true, Use::Jump),
            Entry::labelled(labels::CANCEL.text(), true, Use::Cancel),
            Entry::labelled(labels::HELP.text(), true, Use::Help),
        ];
        match pick(letter, &entries) {
            Found::Nothing => return false,
            Found::Several => {}
            Found::One(Use::Keyword) => focus_selecting(&self.keyword, window, cx),
            Found::One(Use::IgnoreCase) => self.set_options(!self.ignore_case, self.partial, cx),
            Found::One(Use::Partial) => self.set_options(self.ignore_case, !self.partial, cx),
            Found::One(Use::Previous) => self.previous_page(cx),
            Found::One(Use::Next) => self.next_page(cx),
            Found::One(Use::Jump) => self.choose(window, cx),
            Found::One(Use::Cancel) => self.cancel(window, cx),
            Found::One(Use::Help) => self.open_help(cx),
        }
        true
    }

    /// The page buttons are shown unless the direct form has all its hits on one page.
    fn shows_pages(&self) -> bool {
        !(self.form == Form::Direct && self.top == 0 && !self.page.has_next)
    }

    /// `IDC_BUTTON_HELP`: `CDlgTagJumpList` opens the page of `F_TAGJUMP_LIST`.
    fn open_help(&self, cx: &mut Context<Self>) {
        crate::support::help::open_function_page(cx, "F_TAGJUMP_LIST");
    }

    /// キャンセル.
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish(None, window, cx);
    }

    fn finish(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(result) = self.result.take() {
            let _ = result.try_send(choice);
        }
        self.generation += 1;
        let view = self.view.clone();
        view.update(cx, |view, cx| {
            view.support.tag_list = None;
            window.focus(&view.focus_handle, cx);
            cx.notify();
        })
        .ok();
    }

    /// Opens the history list of the keyword (`CDlgTagJumpList` fills the combo box from
    /// `CRecentTagjumpKeyword`), or closes it. With no history there is nothing to open.
    fn toggle_history(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.history_open {
            self.history_open = false;
        } else {
            let keywords = crate::search::history::tag_keywords(cx);
            let current = self.keyword.read(cx).value();
            if !keywords.is_empty() {
                self.history_open = true;
                if let Some(at) = row_of(&keywords, current.as_str()) {
                    scroll_when_drawn(&self.history_scroll, at, window);
                }
            }
        }
        cx.notify();
    }

    /// Puts a keyword of the history in the box and searches for it.
    fn pick_keyword(&mut self, keyword: String, window: &mut Window, cx: &mut Context<Self>) {
        self.history_open = false;
        self.keyword.update(cx, |state, cx| {
            state.set_value(keyword, window, cx);
            state.focus(window, cx);
        });
        self.search(true, SHORT_DELAY, cx);
        cx.notify();
    }

    /// The keys of the history list: F4 and Alt+Down open or close it (Alt+Up closes it); with it
    /// open Up, Down, Enter (taken in the `PressEnter` handler) and Escape work in it. Returns
    /// whether the key was used.
    ///
    /// Up and Down put the row's text in the box and start the search after the typing delay: the
    /// combo box's `CBN_SELCHANGE` does `StartTimer()` as `CBN_EDITCHANGE` does
    /// (`CDlgTagJumpList::OnCbnSelChange`, `CDlgTagJumpList.cpp` 663-669). Escape and the other
    /// ways to close the list keep the text and start nothing.
    fn history_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        let m = &event.keystroke.modifiers;
        let plain = !m.alt && !m.control && !m.platform && !m.shift;
        let alt_up_closes = key == "up" && m.alt && !m.control && !m.platform && !m.shift;
        if key == "f4" || (key == "down" && m.alt) || (alt_up_closes && self.history_open) {
            self.toggle_history(window, cx);
            return true;
        }
        if !self.history_open {
            return false;
        }
        let keywords = crate::search::history::tag_keywords(cx);
        match key {
            "down" | "up" if plain && !keywords.is_empty() => {
                // From the row that holds the text now, which may have been typed since the last
                // arrow: a text that is not a row starts at the first row.
                let current = self.keyword.read(cx).value();
                let row = arrow_row(
                    row_of(&keywords, current.as_str()),
                    key == "down",
                    keywords.len(),
                );
                self.history_scroll.scroll_to_item(row);
                let keyword = keywords[row].clone();
                self.keyword
                    .update(cx, |state, cx| state.set_value(keyword, window, cx));
                self.search(true, TYPING_DELAY, cx);
                cx.notify();
            }
            "escape" => {
                self.history_open = false;
                cx.notify();
            }
            _ => return false,
        }
        true
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.form == Form::Keyword && self.history_key(event, window, cx) {
            cx.stop_propagation();
            return;
        }
        let key = event.keystroke.key.as_str();
        let plain = {
            let m = &event.keystroke.modifiers;
            !m.alt && !m.control && !m.platform && !m.shift
        };
        match key {
            "escape" => self.cancel(window, cx),
            "up" if plain => self.move_selection(-1, cx),
            "down" if plain => self.move_selection(1, cx),
            "pageup" if plain => self.move_selection(-10, cx),
            "pagedown" if plain => self.move_selection(10, cx),
            // in the keyword form Enter reaches the input, which says so
            "enter" if self.form == Form::Direct => self.choose(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

/// The search of one page, with everything it needs, so that it can run on another thread.
struct Job {
    document: PathBuf,
    keyword: String,
    form: Form,
    partial: bool,
    ignore_case: bool,
    top: usize,
    mode: u8,
}

impl Job {
    /// `find_key`.
    fn run(self) -> TagPage {
        let query = match self.form {
            // `FindDirectTagJump`
            Form::Direct => TagQuery {
                top: self.top,
                ..TagQuery::direct(&self.keyword, self.mode)
            },
            Form::Keyword => TagQuery {
                keyword: &self.keyword,
                partial: self.partial,
                exact: false,
                ignore_case: self.ignore_case,
                ignore_case_by_tags: false,
                next_mode: self.mode,
                top: self.top,
            },
        };
        find_tags(&self.document, &query)
    }
}

impl Focusable for TagList {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

const TEXT: u32 = 0x222222;
const BACKGROUND: u32 = 0xf7f7f7;
const CHOSEN: u32 = 0x2f6fd0;

/// The share of the width of each column (`col.cx = nWidth * N / 100`).
const COLUMNS: [(Key, f32); 6] = [
    (key!("tags-list-column-keyword"), 0.20),
    (key!("tags-list-column-depth"), 0.07),
    (key!("tags-list-column-line"), 0.08),
    (key!("tags-list-column-kind"), 0.09),
    (key!("tags-list-column-file"), 0.35),
    (key!("tags-list-column-note"), 0.21),
];

/// What a screen reader says for a row of the tag list: the keyword, the line, the kind, the file and the
/// note.
fn tag_row_name(item: &TagItem) -> String {
    let keyword = item.keyword.as_str();
    let kind = kind_name(item.kind, &item.file);
    let file = item.file.as_str();
    if item.note.is_empty() {
        return tr!(
            "tags-list-row",
            keyword = keyword,
            line = item.line,
            kind = kind,
            file = file
        );
    }
    tr!(
        "tags-list-row-with-note",
        keyword = keyword,
        line = item.line,
        kind = kind,
        file = file,
        note = item.note.as_str()
    )
}

impl Render for TagList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let cell = |index: usize, text: String| {
            let (_, share) = COLUMNS[index];
            div()
                .w(relative(share))
                .px_1()
                .truncate()
                .when(index == 1, |d| d.text_center())
                .when(index == 2, |d| d.flex().justify_end())
                .child(text)
        };
        let header = h_flex().bg(rgb(0xe4e4e4)).children(
            COLUMNS
                .iter()
                .enumerate()
                .map(|(i, (name, _))| cell(i, name.text().to_owned())),
        );
        let mut rows: Vec<gpui::AnyElement> = Vec::new();
        for (i, item) in self.page.items.iter().enumerate() {
            let depth = if item.via_next {
                format!("({})", item.depth)
            } else {
                item.depth.to_string()
            };
            let row = crate::a11y::list_row(
                h_flex().id(("tag-row", i)),
                &tag_row_name(item),
                self.selected == Some(i),
            )
            .children([
                cell(0, item.keyword.clone()),
                cell(1, depth),
                cell(2, item.line.to_string()),
                cell(3, kind_name(item.kind, &item.file).to_owned()),
                cell(4, item.file.clone()),
                cell(5, item.note.clone()),
            ])
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.selected = Some(i);
                if event.click_count() >= 2 {
                    this.choose(window, cx);
                }
                cx.notify();
            }));
            rows.push(if self.selected == Some(i) {
                row.bg(rgb(CHOSEN))
                    .text_color(rgb(0xffffff))
                    .into_any_element()
            } else {
                row.into_any_element()
            });
        }
        if self.searched && !self.busy && self.page.items.is_empty() {
            rows.push(
                crate::a11y::text(
                    h_flex().id("tag-none"),
                    &format!("{} {}", NOTICE.text(), NOT_FOUND.text()),
                )
                .children([
                    cell(0, NOTICE.text().to_owned()),
                    cell(1, String::new()),
                    cell(2, String::new()),
                    cell(3, String::new()),
                    cell(4, NOT_FOUND.text().to_owned()),
                    cell(5, String::new()),
                ])
                .into_any_element(),
            );
        }
        let base = self
            .document
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let direct = self.form == Form::Direct;
        let hide_pages = !self.shows_pages();
        let keyword_label = if self.busy {
            tr!("tags-list-searching")
        } else {
            labels::KEYWORD.text()
        };
        let ignore_case = self.ignore_case;
        let partial = self.partial;
        let history_list = self.history_open.then(|| {
            let keywords = crate::search::history::tag_keywords(cx);
            let open = row_of(&keywords, self.keyword.read(cx).value().as_str());
            let entries = keywords.into_iter().enumerate().map(|(i, text)| {
                let picked = text.clone();
                div()
                    .id(("tag-keyword-history", i))
                    .px_2()
                    .truncate()
                    .when(Some(i) == open, |d| d.bg(rgb(0xcce4f7)))
                    .hover(|d| d.bg(rgb(0xe5f1fb)))
                    .child(SharedString::from(text))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pick_keyword(picked.clone(), window, cx);
                    }))
            });
            div()
                .id("tag-keyword-history")
                .max_h(px(120.))
                .overflow_y_scroll()
                .track_scroll(&self.history_scroll)
                .border_1()
                .border_color(rgb(0xb0b0b0))
                .bg(rgb(0xffffff))
                .children(entries)
        });
        let title = if direct {
            tr!("tags-list-title-direct")
        } else {
            tr!("tags-list-title-keyword")
        };

        let panel = crate::a11y::dialog(v_flex().id("tag-list"), title)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .track_focus(&self.focus)
            .keep_tab_inside(&self.focus)
            // F1: the page of the dialog
            .on_help_key("F_TAGJUMP_LIST")
            .key_context("TagList")
            .on_access_key(move |letter, window, cx| {
                this.update(cx, |list, cx| list.use_access_key(letter, window, cx))
            })
            .capture_key_down(cx.listener(Self::on_key_down))
            .w(px(760.))
            .max_w_full()
            .p_2()
            .gap_2()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .text_size(px(13.))
            .border_1()
            .border_color(rgb(0x888888))
            .rounded_md()
            .shadow_md()
            .child(div().font_weight(gpui::FontWeight::BOLD).child(title))
            .child(
                v_flex()
                    .border_1()
                    .border_color(rgb(0xb0b0b0))
                    .bg(rgb(0xffffff))
                    .child(header)
                    .child(
                        v_flex()
                            .id("tag-rows")
                            .role(gpui::Role::ListBox)
                            .aria_label(tr!("tags-list-name"))
                            .h(px(260.))
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .children(rows),
                    ),
            )
            .child(div().child(base))
            .child(
                h_flex()
                    .gap_2()
                    .items_end()
                    .when(!direct, |d| {
                        d.child(
                            v_flex()
                                .gap_1()
                                .flex_1()
                                .child(keyword_label)
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child(
                                            div().flex_1().child(
                                                Input::new(&self.keyword)
                                                    .aria_label(tr!("tags-list-keyword-name")),
                                            ),
                                        )
                                        .child(
                                            Button::new("tag-keyword-history-toggle")
                                                .label("▼")
                                                .accessibility_label(tr!(
                                                    "tags-list-keyword-history"
                                                ))
                                                // `IDC_KEYWORD` is a combo box (`CBS_DROPDOWN`):
                                                // Tab skips the arrow.
                                                .tab_stop(false)
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.keyword
                                                        .update(cx, |s, cx| s.focus(window, cx));
                                                    this.toggle_history(window, cx);
                                                })),
                                        ),
                                )
                                .children(history_list)
                                .child(
                                    h_flex()
                                        .gap_3()
                                        .flex_wrap()
                                        .child(
                                            Checkbox::new("tag-icase")
                                                .labelled(labels::IGNORE_CASE.text())
                                                .checked(ignore_case)
                                                .on_click(cx.listener(
                                                    move |this, value: &bool, _, cx| {
                                                        this.set_options(*value, partial, cx)
                                                    },
                                                )),
                                        )
                                        .child(
                                            Checkbox::new("tag-anywhere")
                                                .labelled(labels::PARTIAL.text())
                                                .checked(partial)
                                                .on_click(cx.listener(
                                                    move |this, value: &bool, _, cx| {
                                                        this.set_options(ignore_case, *value, cx)
                                                    },
                                                )),
                                        ),
                                ),
                        )
                    })
                    .when(direct, |d| d.child(div().flex_1()))
                    .child(
                        v_flex()
                            .gap_1()
                            .when(!hide_pages, |d| {
                                d.child(
                                    h_flex()
                                        .gap_2()
                                        .flex_wrap()
                                        .child(
                                            Button::new("tag-prev")
                                                .labelled(labels::PREVIOUS.text())
                                                .disabled(self.busy || self.top == 0)
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.previous_page(cx)
                                                })),
                                        )
                                        .child(
                                            Button::new("tag-next")
                                                .labelled(labels::NEXT.text())
                                                .disabled(self.busy || !self.page.has_next)
                                                .on_click(
                                                    cx.listener(|this, _, _, cx| {
                                                        this.next_page(cx)
                                                    }),
                                                ),
                                        ),
                                )
                            })
                            .child(
                                h_flex()
                                    .gap_2()
                                    .flex_wrap()
                                    .child(
                                        Button::new("tag-jump")
                                            .labelled(labels::JUMP.text())
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.choose(window, cx)
                                            })),
                                    )
                                    .child(
                                        Button::new("tag-cancel")
                                            .labelled(labels::CANCEL.text())
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.cancel(window, cx)
                                            })),
                                    )
                                    .child(
                                        Button::new("tag-help")
                                            .labelled(labels::HELP.text())
                                            .on_click(
                                                cx.listener(|this, _, _, cx| this.open_help(cx)),
                                            ),
                                    ),
                            ),
                    ),
            );
        div()
            .id("tag-list-overlay")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| this.cancel(window, cx)),
            )
            .child(panel)
    }
}

impl EditorView {
    /// Opens the tag jump list and focuses it. The answer comes through `result`.
    #[expect(
        clippy::too_many_arguments,
        reason = "a plain list of the values the function needs; a struct would only move the same fields"
    )]
    pub(crate) fn open_tag_list(
        &mut self,
        form: Form,
        document: PathBuf,
        keyword: &str,
        first: Option<TagPage>,
        result: async_channel::Sender<Choice>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity().downgrade();
        let keyword = keyword.to_owned();
        let list =
            cx.new(|cx| TagList::new(view, form, document, &keyword, first, result, window, cx));
        list.update(cx, |list, cx| list.focus_first(window, cx));
        self.support.tag_list = Some(list);
        cx.notify();
    }
}

#[cfg(test)]
mod label_tests {
    use super::labels::*;
    use crate::access_keys::assert_letters_in_every_language;

    #[test]
    fn the_buttons_have_their_letters_in_every_language() {
        assert_letters_in_every_language(&[
            KEYWORD,
            IGNORE_CASE,
            PARTIAL,
            PREVIOUS,
            NEXT,
            JUMP,
            CANCEL,
            HELP,
        ]);
    }
}
