//! The print setting dialog (`IDD_PRINTSETTING`, `CDlgPrintSetting`).
//!
//! Sakura: `sakura_core/dlg/CDlgPrintSetting.cpp`; the layout is `IDD_PRINTSETTING` in
//! `sakura_core/sakura_rc.rc`. It is a modal panel over the view, like the other dialogs of this
//! program. The drop-down lists of Sakura are buttons that open the list below them.
//!
//! The dialog works on a copy of the eight settings. Choosing another setting in the first list
//! keeps what the controls hold for the one that was shown (`OnChangeSettingType( TRUE )`).
//! OK checks the values (`DataCheckAndCorrect`) and gives the eight back with the number of the
//! chosen one; OK cannot be pressed while the paper has no room for a character
//! (`CalcPrintableLineAndColumn`).
//!
//! The keys of a drop-down list (the arrows, Home, End, PageUp, PageDown, Enter, Escape) and the
//! access keys of the labels (Alt+letter, `access_keys`) work as in Sakura's dialog.
//!
//! The numbers have the spin buttons of Sakura's dialog (`crate::spin`). Not done: the help
//! button.

use crate::access_keys::{Entry, Found, OnAccessKey as _, pick};
use crate::check_label::WholeLabel as _;
use crate::dialog_focus::KeepTabInside as _;
use crate::input_select::{focus_selecting, input_field};
use crate::radio_group::{Group, Ring};
use crate::scroll_row::scroll_when_drawn;
use crate::support::help::OnHelpKey as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AppContext as _, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Render, ScrollHandle, StatefulInteractiveElement,
    Styled, Subscription, WeakEntity, Window, div, px, rgb,
};
use gpui_component::button::Button;
use gpui_component::checkbox::Checkbox;
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::scroll::{Scrollbar, ScrollbarMode};
use gpui_component::{Disableable as _, h_flex, v_flex};
use matsu_config::settings::print::{NAME_MAX, PrintSettings};
use matsu_config::settings::{FontSetting, LogFont};
use matsu_i18n::{Key, key, tr};
use matsu_print::{HeaderFooterFont, Orientation, PAPER_INFO, PrintSetting, find_paper_info};
use std::borrow::Cow;
use std::rc::Rc;

use super::model::{self, Number};
use crate::display_language::LanguageChange;
use crate::font_dialog::model::families;
use crate::input_dialog::InputRequest;
use crate::view::EditorView;

/// The labels that show an access key (`IDD_PRINTSETTING`: `sakura_core/sakura_rc.rc`).
mod labels {
    use matsu_i18n::{Key, key};

    pub(super) const SETTING: Key = key!("windows-print-setting");
    pub(super) const RENAME: Key = key!("windows-print-rename");
    pub(super) const FONT_HAN: Key = key!("windows-print-font-han");
    pub(super) const FONT_ZEN: Key = key!("windows-print-font-zen");
    pub(super) const FONT_HEIGHT: Key = key!("windows-print-font-height");
    pub(super) const LINE_SPACING: Key = key!("windows-print-line-spacing");
    pub(super) const DANSUU: Key = key!("windows-print-columns");
    pub(super) const DAN_SPACE: Key = key!("windows-print-column-space");
    pub(super) const PAPER: Key = key!("windows-print-paper");
    pub(super) const PORTRAIT: Key = key!("windows-print-portrait");
    pub(super) const LANDSCAPE: Key = key!("windows-print-landscape");
    pub(super) const MARGIN_TOP: Key = key!("windows-print-margin-top");
    pub(super) const MARGIN_BOTTOM: Key = key!("windows-print-margin-bottom");
    pub(super) const MARGIN_LEFT: Key = key!("windows-print-margin-left");
    pub(super) const MARGIN_RIGHT: Key = key!("windows-print-margin-right");
    pub(super) const LINE_NUMBER: Key = key!("windows-print-line-number");
    pub(super) const WORD_WRAP: Key = key!("windows-print-word-wrap");
    pub(super) const COLOR: Key = key!("windows-print-color");
    pub(super) const HEADER: Key = key!("windows-print-header");
    pub(super) const FOOTER: Key = key!("windows-print-footer");
    pub(super) const CANCEL: Key = key!("common-button-cancel");
    pub(super) const HELP: Key = key!("common-button-help");
    /// `&OK` in the resource file: the label shows no key.
    pub(super) const OK_KEY: char = 'o';
}

/// What an access key does in the dialog.
#[derive(Clone, Copy)]
enum Use {
    /// The focus goes to the combo box, and its list stays closed (`IsDialogMessage`).
    List(List),
    Rename,
    /// The focus goes to the box of the number.
    Number(Number),
    /// The focus goes to the first box of the header or the footer.
    Form(Part),
    Orientation(Orientation),
    LineNumber,
    WordWrap,
    Color,
    Ok,
    Cancel,
    /// ヘルプ(H): the page of the dialog.
    Help,
}

/// How many rows PageUp and PageDown move in an open list: what its box shows (`max_h(160)`).
const LIST_PAGE: usize = 8;

/// The resolution Sakura works the font height out at on the screen (96 dpi).
const DPI: i32 = 96;

/// The boxes of the header and of the footer for a screen reader, in their order (`m_szHeaderForm[0..3]`).
const HEADER_NAMES: [Key; 3] = [
    key!("windows-print-name-header-left"),
    key!("windows-print-name-header-center"),
    key!("windows-print-name-header-right"),
];
const FOOTER_NAMES: [Key; 3] = [
    key!("windows-print-name-footer-left"),
    key!("windows-print-name-footer-center"),
    key!("windows-print-name-footer-right"),
];

/// What OK gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Answer {
    /// The eight settings, with the changes.
    pub settings: PrintSettings,
    /// The eight settings the dialog started with: only the ones that differ are kept.
    pub original: PrintSettings,
    /// The one that was chosen (`m_nCurrentPrintSetting`).
    pub current: usize,
}

/// The list that is open under its button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum List {
    Setting,
    FontHan,
    FontZen,
    Paper,
}

impl List {
    /// The place of the list in the dialog's per-list arrays.
    const fn index(self) -> usize {
        match self {
            Self::Setting => 0,
            Self::FontHan => 1,
            Self::FontZen => 2,
            Self::Paper => 3,
        }
    }
}

/// The header or the footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Header,
    Footer,
}

pub(crate) struct PrintSettingDialog {
    view: WeakEntity<EditorView>,
    /// The eight settings being edited: the dialog's own copy (`m_PrintSettingArr`), the one
    /// owner of every value except the text of the edit boxes. In the setting shown (`current`)
    /// the numbers and the forms are stale until [`Self::keep_current`]: the edit boxes own
    /// that text while it is typed.
    pub(super) settings: PrintSettings,
    /// The eight settings as they were when the dialog opened: what Cancel leaves, and what
    /// OK compares with when writing only the changed ones.
    original: PrintSettings,
    current: usize,
    pub(super) numbers: [Entity<InputState>; 8],
    pub(super) header: [Entity<InputState>; 3],
    pub(super) footer: [Entity<InputState>; 3],
    /// The width of the line numbers in characters (`m_nLineNumberColumns`).
    pub(super) number_columns: u32,
    /// The fonts of the OS that the dialog lists, filtered, sorted and without duplicates (made
    /// once: the OS does not change them while the dialog is open).
    installed: Vec<String>,
    list: Option<List>,
    /// The row of the open list that the keys are on (`CB_SETCURSEL` of the list of a combo box).
    list_cursor: usize,
    list_scroll: ScrollHandle,
    /// The focus of each combo box with its list closed, by [`List::index`]: the access key of
    /// its label moves the focus here without opening the list, and the arrow keys then change the
    /// choice, as in a combo box. The handle belongs to the element that holds the button (the
    /// button of gpui-component keeps a focus handle of its own and ignores one that is given to
    /// it); keys of the button reach this element too.
    combo_focus: [FocusHandle; 4],
    result: Option<async_channel::Sender<Option<Answer>>>,
    /// The focus of the radio buttons of 用紙の向き (`IDC_RADIO_PORTRAIT`, `IDC_RADIO_LANDSCAPE`).
    pub(super) orientation_ring: Ring,
    focus: FocusHandle,
    /// The scroll position of the dialog, which the scroll bar draws from.
    pub(super) scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

/// The buttons of 用紙の向き in the order they are drawn: the one place that maps an orientation to
/// a button, for the drawing, the `select` closure and the access keys.
const ORIENTATIONS: [Orientation; 2] = [Orientation::Portrait, Orientation::Landscape];

fn orientation_index(orientation: Orientation) -> usize {
    ORIENTATIONS
        .iter()
        .position(|o| *o == orientation)
        .unwrap_or_default()
}

impl PrintSettingDialog {
    pub(crate) fn new(
        settings: PrintSettings,
        current: usize,
        number_columns: u32,
        view: WeakEntity<EditorView>,
        result: async_channel::Sender<Option<Answer>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let make =
            |window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| input_field(window, cx));
        let numbers = [(); 8].map(|()| make(window, cx));
        let header = [(); 3].map(|()| make(window, cx));
        let footer = [(); 3].map(|()| make(window, cx));
        let mut subscriptions = Vec::new();
        for input in numbers.iter().chain(&header).chain(&footer) {
            subscriptions.push(cx.subscribe_in(
                input,
                window,
                |this: &mut Self, _, event: &InputEvent, window, cx| match event {
                    // the two numbers of the printable size follow the edit boxes
                    InputEvent::Change => cx.notify(),
                    // Enter in an open list takes the row (`on_capture_key`), not OK
                    InputEvent::PressEnter { .. } if this.list.is_none() => this.ok(window, cx),
                    _ => {}
                },
            ));
        }
        // Both, so that a name that only follows the language is no change of the user.
        subscriptions.push(cx.observe_global::<LanguageChange>(|this, cx| {
            let change = *cx.global::<LanguageChange>();
            this.settings.rename_defaults(change.from, change.to);
            this.original.rename_defaults(change.from, change.to);
            cx.notify();
        }));
        let current = current.min(settings.slots().len() - 1);
        let mut dialog = Self {
            view,
            original: settings.clone(),
            settings,
            current,
            numbers,
            header,
            footer,
            number_columns,
            installed: families(cx.text_system().all_font_names(), ""),
            list: None,
            list_cursor: 0,
            list_scroll: ScrollHandle::default(),
            combo_focus: std::array::from_fn(|_| cx.focus_handle()),
            result: Some(result),
            orientation_ring: Ring::default(),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::default(),
            _subscriptions: subscriptions,
        };
        dialog.show_setting(window, cx);
        dialog
    }

    pub(crate) fn focus_first(&self, window: &mut Window, cx: &mut Context<Self>) {
        focus_selecting(&self.numbers[0], window, cx);
    }

    /// `OnChangeSettingType`, the part that sets the edit boxes: they show the setting shown.
    fn show_setting(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.settings.get(self.current);
        for (number, input) in Number::ALL.into_iter().zip(&self.numbers) {
            let text = number.of(shown).to_string();
            input.update(cx, |state, cx| state.set_value(text, window, cx));
        }
        for (form, input) in shown
            .header_form
            .iter()
            .chain(&shown.footer_form)
            .zip(self.header.iter().chain(&self.footer))
        {
            let text = form.clone();
            input.update(cx, |state, cx| state.set_value(text, window, cx));
        }
        cx.notify();
    }

    fn texts<const N: usize>(inputs: &[Entity<InputState>; N], cx: &gpui::App) -> [String; N] {
        std::array::from_fn(|i| inputs[i].read(cx).value().to_string())
    }

    /// `GetData`: the setting the controls make now, checked and corrected.
    pub(crate) fn collect(&self, cx: &gpui::App) -> PrintSetting {
        model::collect(
            self.shown(),
            &Self::texts(&self.numbers, cx),
            Self::texts(&self.header, cx),
            Self::texts(&self.footer, cx),
        )
    }

    /// The setting shown has its place among the eight again, with the values checked.
    fn keep_current(&mut self, cx: &gpui::App) {
        let setting = self.collect(cx);
        self.settings.set(self.current, setting);
    }

    /// The first list: another setting is shown (`CBN_SELCHANGE` of `IDC_COMBO_SETTINGNAME`).
    pub(crate) fn select_setting(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if index >= self.settings.slots().len() {
            return;
        }
        self.keep_current(cx);
        self.current = index;
        self.list = None;
        self.show_setting(window, cx);
    }

    /// The name of the setting `index` as the list shows it.
    fn name_ref(&self, index: usize) -> &str {
        &self.settings.get(index).name
    }

    /// Whether the combo box of `list` has the focus (the list closed or open).
    #[cfg(test)]
    pub(crate) fn combo_has_focus(&self, list: List, window: &Window) -> bool {
        self.combo_focus[list.index()].is_focused(window)
    }

    #[cfg(test)]
    pub(crate) fn name_of(&self, index: usize) -> String {
        self.name_ref(index).to_owned()
    }

    #[cfg(test)]
    pub(crate) fn current(&self) -> usize {
        self.current
    }

    /// The list that is open and the row the keys are on (for the tests).
    #[cfg(test)]
    pub(crate) fn open_list_and_cursor(&self) -> Option<(List, usize)> {
        self.list.map(|list| (list, self.list_cursor))
    }

    /// OK can be pressed when there is room to print.
    pub(crate) fn can_ok(&self, cx: &gpui::App) -> bool {
        model::has_printable_area(&self.collect(cx), self.number_columns)
    }

    /// OK: the values are checked and the dialog gives the eight settings back.
    pub(crate) fn ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_ok(cx) {
            return;
        }
        self.keep_current(cx);
        // the boxes show the corrected values (`SetDlgItemInt` in `GetData`)
        self.show_setting(window, cx);
        let answer = Answer {
            settings: self.settings.clone(),
            original: self.original.clone(),
            current: self.current,
        };
        if let Some(result) = self.result.take() {
            let _ = result.try_send(Some(answer));
        }
        self.close(window, cx);
    }

    /// `IDC_BUTTON_HELP`: `CDlgPrintSetting` opens the page of `F_PRINT_PAGESETUP`.
    fn open_help(&self, cx: &mut Context<Self>) {
        crate::support::help::open_function_page(cx, "F_PRINT_PAGESETUP");
    }

    /// キャンセル: nothing is kept.
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(result) = self.result.take() {
            let _ = result.try_send(None);
        }
        self.close(window, cx);
    }

    /// Takes the dialog away from the view and gives the focus back.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.view.clone();
        view.update(cx, |view, cx| {
            view.print.setup_dialog = None;
            let target = match &view.print.preview {
                Some(preview) => preview.focus_handle(cx),
                None => view.focus_handle.clone(),
            };
            window.focus(&target, cx);
            cx.notify();
        })
        .ok();
    }

    /// 設定名変更(2)...: asks for the name with the one-line input dialog (`CDlgInput1`).
    pub(crate) fn rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let request = InputRequest {
            title: tr!("windows-print-rename-title").into(),
            message: tr!("windows-print-rename-message").into(),
            default: self.shown().name.clone(),
            max_len: NAME_MAX,
        };
        let answer = view.update(cx, |view, cx| view.open_input_dialog(request, window, cx));
        cx.spawn_in(window, async move |this, cx| {
            // The input dialog gives the focus to the view when it ends, whatever the answer was.
            let name = answer.await;
            this.update_in(cx, |this, window, cx| {
                this.set_name(name.as_deref().unwrap_or_default(), window, cx);
            })
            .ok();
        })
        .detach();
    }

    /// An empty name is not taken (`if( szWork[0] != L'\0' )`).
    pub(crate) fn set_name(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !name.is_empty() {
            self.shown_mut().name = name.chars().take(NAME_MAX).collect();
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// The font dialog for the header or the footer (`IDC_BUTTON_FONT_HEAD`). It starts at the
    /// font of the part, or at the font for half-width characters at the height of the print font.
    fn choose_font(&mut self, part: Part, window: &mut Window, cx: &mut Context<Self>) {
        let initial = self.font_start(part, cx);
        let owner = crate::font_dialog::owner_of(window);
        let dialog = cx.weak_entity();
        crate::font_dialog::choose(
            cx,
            owner,
            initial,
            Box::new(move |app, font| {
                dialog
                    .update(app, |this, cx| this.set_font(part, &font, cx))
                    .ok();
            }),
        );
    }

    /// The start of the font dialog for what the controls show now: Sakura reads its fields on
    /// every change, here they are taken before the dialog opens.
    pub(crate) fn font_start(&mut self, part: Part, cx: &gpui::App) -> FontSetting {
        self.keep_current(cx);
        self.font_dialog_start(part)
    }

    fn font_dialog_start(&self, part: Part) -> FontSetting {
        let font = match part {
            Part::Header => self.shown().header_font.as_ref(),
            Part::Footer => self.shown().footer_font.as_ref(),
        };
        let mut start = FontSetting::default();
        match font.filter(|f| !f.face.is_empty()) {
            Some(f) => {
                start.log_font.face_name.clone_from(&f.face);
                start.point_size = f.point_size;
                start.log_font.height = start.height_for_dpi(DPI);
            }
            None => {
                // `lf.lfHeight = -( m_nPrintFontHeight * dpi / 254 )`
                start.log_font = LogFont {
                    face_name: self.shown().print_font_face_han.clone(),
                    height: -(self.shown().print_font_height * DPI / 254),
                    ..start.log_font
                };
                start.point_size = 0;
            }
        }
        start
    }

    /// The font the user chose for the header or the footer.
    pub(crate) fn set_font(&mut self, part: Part, font: &FontSetting, cx: &mut Context<Self>) {
        if font.log_font.face_name.is_empty() {
            return;
        }
        let chosen = Some(HeaderFooterFont {
            face: font.log_font.face_name.clone(),
            point_size: font.point_size_for_dpi(DPI),
        });
        match part {
            Part::Header => self.shown_mut().header_font = chosen,
            Part::Footer => self.shown_mut().footer_font = chosen,
        }
        cx.notify();
    }

    /// 使用: unchecking it drops the font (`IDC_CHECK_USE_FONT_HEAD`).
    pub(crate) fn drop_font(&mut self, part: Part, cx: &mut Context<Self>) {
        match part {
            Part::Header => self.shown_mut().header_font = None,
            Part::Footer => self.shown_mut().footer_font = None,
        }
        cx.notify();
    }

    /// The setting shown, to edit in place.
    pub(super) fn shown_mut(&mut self) -> &mut PrintSetting {
        self.settings.get_mut(self.current)
    }

    /// 用紙の向き: the radio buttons, the arrow keys and the access keys all come here.
    fn choose_orientation(&mut self, orientation: Orientation, cx: &mut Context<Self>) {
        self.shown_mut().print_paper_orientation = orientation;
        cx.notify();
    }

    /// The setting shown.
    pub(super) fn shown(&self) -> &PrintSetting {
        self.settings.get(self.current)
    }

    fn toggle_list(&mut self, list: List, window: &mut Window, cx: &mut Context<Self>) {
        if self.list == Some(list) {
            self.close_list(window, cx);
        } else {
            self.open_list(list, window, cx);
        }
    }

    /// Closes the open list and gives the focus back to its combo box (`open_list` took it to the
    /// dialog), so that the arrow keys and F4 go on there. A list that a click or Tab has left
    /// (the focus is elsewhere) keeps the focus where it is.
    fn close_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(list) = self.list.take()
            && self.focus.is_focused(window)
        {
            window.focus(&self.combo_focus[list.index()], cx);
        }
        cx.notify();
    }

    /// Opens the list with the row of the value that is set under the keys.
    ///
    /// The focus goes to the dialog itself: a box keeps Home, End and the like for its text (they
    /// are its actions, which come before the keys of the dialog).
    fn open_list(&mut self, list: List, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        self.list = Some(list);
        self.list_cursor = self.list_selected(list).unwrap_or(0);
        scroll_when_drawn(&self.list_scroll, self.list_cursor, window);
        cx.notify();
    }

    /// The keys of an open list, as those of the list of a combo box: the arrows, Home, End, PageUp
    /// and PageDown move, Enter takes the row (`CBN_SELCHANGE` of the first list shows another
    /// setting), Escape closes it (`on_key_down`). They are taken before the control that has the
    /// focus, a button or a box, sees them. Returns whether the key was one of the list's.
    fn list_key(&mut self, key: &str, cx: &mut Context<Self>) -> Option<usize> {
        let list = self.list?;
        let last = self.list_len(list).checked_sub(1)?;
        let cursor = self.list_cursor.min(last);
        let to = match key {
            "up" => cursor.saturating_sub(1),
            "down" => (cursor + 1).min(last),
            "home" => 0,
            "end" => last,
            "pageup" => cursor.saturating_sub(LIST_PAGE),
            "pagedown" => (cursor + LIST_PAGE).min(last),
            "enter" => return Some(cursor),
            _ => return None,
        };
        self.list_cursor = to;
        self.list_scroll.scroll_to_item(to);
        cx.notify();
        Some(to)
    }

    fn on_capture_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        if self.list.is_none() {
            return;
        }
        // The list was opened with the focus on the dialog itself. Once the focus is in a box or on
        // a button, the list is closed, as a combo box closes its list when it loses the focus: the
        // keys belong to the control that has the focus.
        if !self.focus.is_focused(window) {
            self.list = None;
            cx.notify();
            return;
        }
        if modifiers.modified() {
            return;
        }
        let key = event.keystroke.key.as_str();
        let list = self.list;
        if let Some(row) = self.list_key(key, cx) {
            if key == "enter"
                && let Some(list) = list
            {
                // after the key has been through the control that has the focus (a box says
                // PressEnter, a button is clicked), which see the list still open
                let this = cx.entity();
                window.defer(cx, move |window, cx| {
                    this.update(cx, |dialog, cx| dialog.pick(list, row, window, cx));
                });
            }
            cx.stop_propagation();
        }
    }

    /// Alt with the access key of a label (`IsDialogMessage`). The label of a drop-down list
    /// moves the focus to its combo box and leaves the list closed, as Sakura's dialog does
    /// (`CDlgPrintSetting`: the labels of `IDC_COMBO_SETTINGNAME`, `IDC_COMBO_FONT_HAN`,
    /// `IDC_COMBO_FONT_ZEN` and `IDC_COMBO_PAPER` in `sakura_rc.rc`, which the dialog manager
    /// handles). Returns whether the letter was one of the dialog's.
    pub(crate) fn use_access_key(
        &mut self,
        letter: char,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let ok = self.can_ok(cx);
        let entries = [
            Entry::labelled(labels::SETTING.text(), true, Use::List(List::Setting)),
            Entry::labelled(labels::RENAME.text(), true, Use::Rename),
            Entry::labelled(labels::FONT_HAN.text(), true, Use::List(List::FontHan)),
            Entry::labelled(labels::FONT_ZEN.text(), true, Use::List(List::FontZen)),
            Entry::labelled(
                labels::FONT_HEIGHT.text(),
                true,
                Use::Number(Number::FontHeight),
            ),
            Entry::labelled(
                labels::LINE_SPACING.text(),
                true,
                Use::Number(Number::LineSpacing),
            ),
            Entry::labelled(labels::DANSUU.text(), true, Use::Number(Number::Dansuu)),
            Entry::labelled(
                labels::DAN_SPACE.text(),
                true,
                Use::Number(Number::DanSpace),
            ),
            Entry::labelled(labels::PAPER.text(), true, Use::List(List::Paper)),
            Entry::labelled(
                labels::PORTRAIT.text(),
                true,
                Use::Orientation(Orientation::Portrait),
            ),
            Entry::labelled(
                labels::LANDSCAPE.text(),
                true,
                Use::Orientation(Orientation::Landscape),
            ),
            Entry::labelled(
                labels::MARGIN_TOP.text(),
                true,
                Use::Number(Number::MarginTop),
            ),
            Entry::labelled(
                labels::MARGIN_BOTTOM.text(),
                true,
                Use::Number(Number::MarginBottom),
            ),
            Entry::labelled(
                labels::MARGIN_LEFT.text(),
                true,
                Use::Number(Number::MarginLeft),
            ),
            Entry::labelled(
                labels::MARGIN_RIGHT.text(),
                true,
                Use::Number(Number::MarginRight),
            ),
            Entry::labelled(labels::LINE_NUMBER.text(), true, Use::LineNumber),
            Entry::labelled(labels::WORD_WRAP.text(), true, Use::WordWrap),
            Entry::labelled(labels::COLOR.text(), true, Use::Color),
            Entry::labelled(labels::HEADER.text(), true, Use::Form(Part::Header)),
            Entry::labelled(labels::FOOTER.text(), true, Use::Form(Part::Footer)),
            // OK is greyed out while the paper has no room (`can_ok`)
            Entry::keyed(labels::OK_KEY, ok, Use::Ok),
            Entry::labelled(labels::CANCEL.text(), true, Use::Cancel),
            Entry::labelled(labels::HELP.text(), true, Use::Help),
        ];
        let what = match pick(letter, &entries) {
            Found::Nothing => return false,
            Found::Several => return true,
            Found::One(what) => what,
        };
        // a key in the dialog closes the list that is open, as a click elsewhere does
        self.list = None;
        match what {
            Use::List(list) => window.focus(&self.combo_focus[list.index()], cx),
            Use::Rename => self.rename(window, cx),
            Use::Number(number) => {
                let at = Number::ALL.iter().position(|n| *n == number).unwrap_or(0);
                focus_selecting(&self.numbers[at], window, cx);
            }
            Use::Form(Part::Header) => focus_selecting(&self.header[0], window, cx),
            Use::Form(Part::Footer) => focus_selecting(&self.footer[0], window, cx),
            Use::Orientation(orientation) => {
                self.choose_orientation(orientation, cx);
                self.orientation_ring
                    .focus(orientation_index(orientation), window, cx);
            }
            Use::LineNumber => {
                let on = &mut self.shown_mut().print_line_number;
                *on = !*on;
            }
            Use::WordWrap => {
                let on = &mut self.shown_mut().print_word_wrap;
                *on = !*on;
            }
            Use::Color => {
                let on = &mut self.shown_mut().color_print;
                *on = !*on;
            }
            Use::Ok => self.ok(window, cx),
            Use::Cancel => self.cancel(window, cx),
            Use::Help => self.open_help(cx),
        }
        cx.notify();
        true
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            if self.list.is_some() {
                self.close_list(window, cx);
            } else {
                self.cancel(window, cx);
            }
            cx.stop_propagation();
        }
    }

    /// How many rows the list has, without making them (the keys ask on every press).
    fn list_len(&self, list: List) -> usize {
        match list {
            List::Setting => self.settings.slots().len(),
            List::FontHan => font_count(&self.installed, &self.shown().print_font_face_han),
            List::FontZen => font_count(&self.installed, &self.shown().print_font_face_zen),
            List::Paper => PAPER_INFO.len(),
        }
    }

    /// The row of the value that is set, without making the rows.
    fn list_selected(&self, list: List) -> Option<usize> {
        match list {
            List::Setting => Some(self.current),
            List::FontHan => font_index(&self.installed, &self.shown().print_font_face_han),
            List::FontZen => font_index(&self.installed, &self.shown().print_font_face_zen),
            List::Paper => PAPER_INFO
                .iter()
                .position(|p| p.id == self.shown().print_paper_size),
        }
    }

    /// The rows of the list, for drawing it (once per frame, while it is open).
    fn list_rows(&self, list: List) -> (Vec<String>, Option<usize>) {
        match list {
            List::Setting => (
                (0..self.settings.slots().len())
                    .map(|i| self.name_ref(i).to_owned())
                    .collect(),
                Some(self.current),
            ),
            List::FontHan => {
                let names =
                    font_names(&self.installed, &self.shown().print_font_face_han).into_owned();
                let at = names
                    .iter()
                    .position(|n| *n == self.shown().print_font_face_han);
                (names, at)
            }
            List::FontZen => {
                let names =
                    font_names(&self.installed, &self.shown().print_font_face_zen).into_owned();
                let at = names
                    .iter()
                    .position(|n| *n == self.shown().print_font_face_zen);
                (names, at)
            }
            List::Paper => (
                PAPER_INFO.iter().map(|p| p.name.to_owned()).collect(),
                PAPER_INFO
                    .iter()
                    .position(|p| p.id == self.shown().print_paper_size),
            ),
        }
    }

    /// A row of an open list was chosen.
    pub(crate) fn pick(
        &mut self,
        list: List,
        row: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match list {
            List::Setting => {
                // `select_setting` closes the list
                let had_focus = self.focus.is_focused(window);
                self.select_setting(row, window, cx);
                if had_focus {
                    window.focus(&self.combo_focus[list.index()], cx);
                }
                return;
            }
            List::FontHan => {
                let name = font_names(&self.installed, &self.shown().print_font_face_han)
                    .get(row)
                    .cloned();
                if let Some(name) = name {
                    self.shown_mut().print_font_face_han = name;
                }
            }
            List::FontZen => {
                let name = font_names(&self.installed, &self.shown().print_font_face_zen)
                    .get(row)
                    .cloned();
                if let Some(name) = name {
                    self.shown_mut().print_font_face_zen = name;
                }
            }
            List::Paper => {
                if let Some(info) = PAPER_INFO.get(row) {
                    self.shown_mut().print_paper_size = info.id;
                }
            }
        }
        self.close_list(window, cx);
    }

    fn list_view(&self, list: List, cx: &mut Context<Self>) -> impl IntoElement {
        let (rows, _) = self.list_rows(list);
        let selected = Some(self.list_cursor);
        let (id, name) = match list {
            List::Setting => (
                "ps-list-setting",
                crate::a11y::without_key_hint(labels::SETTING.text()),
            ),
            List::FontHan => (
                "ps-list-han",
                crate::a11y::without_key_hint(labels::FONT_HAN.text()),
            ),
            List::FontZen => (
                "ps-list-zen",
                crate::a11y::without_key_hint(labels::FONT_ZEN.text()),
            ),
            List::Paper => (
                "ps-list-paper",
                crate::a11y::without_key_hint(labels::PAPER.text()),
            ),
        };
        let mut view = v_flex()
            .id(id)
            .role(gpui::Role::ListBox)
            .aria_label(name)
            .max_h(px(160.))
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .border_1()
            .border_color(rgb(0xaaaaaa))
            .bg(rgb(0xffffff));
        for (i, text) in rows.into_iter().enumerate() {
            view = view.child(
                crate::a11y::list_row(div().id((id, i)), &text, selected == Some(i))
                    .px_1()
                    .cursor_pointer()
                    .when(selected == Some(i), |row| row.bg(rgb(0xc8dcf5)))
                    .hover(|style| style.bg(rgb(0xdde8f5)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pick(list, i, window, cx);
                    }))
                    .child(text),
            );
        }
        view
    }

    /// A key on a combo box with its list closed (the box has the focus, or its button does):
    /// the arrows, Home, End, PageUp and PageDown choose another row at once (`CBN_SELCHANGE`), F4
    /// and Alt+Down open the list, and so does Space when the box itself has the focus (the
    /// button of the box opens it by its own on Space).
    fn on_combo_key(
        &mut self,
        list: List,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.list.is_some() {
            return;
        }
        let modifiers = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let own_focus = self.combo_focus[list.index()].is_focused(window);
        if key == "f4" && !modifiers.modified()
            || key == "down" && modifiers.alt
            || key == "space" && own_focus && !modifiers.modified()
        {
            self.open_list(list, window, cx);
            cx.stop_propagation();
            return;
        }
        if modifiers.modified() {
            return;
        }
        let Some(last) = self.list_len(list).checked_sub(1) else {
            return;
        };
        let at = self.list_selected(list).unwrap_or(0).min(last);
        let to = match key {
            "up" => at.saturating_sub(1),
            "down" => (at + 1).min(last),
            "home" => 0,
            "end" => last,
            "pageup" => at.saturating_sub(LIST_PAGE),
            "pagedown" => (at + LIST_PAGE).min(last),
            _ => return,
        };
        if to != at {
            self.pick(list, to, window, cx);
        }
        cx.stop_propagation();
    }

    fn combo(
        &self,
        id: &'static str,
        text: &str,
        list: List,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex_1()
            .track_focus(&self.combo_focus[list.index()])
            .on_key_down(cx.listener(move |this, event, window, cx| {
                this.on_combo_key(list, event, window, cx);
            }))
            .child(
                Button::new(id)
                    .label(text.to_owned())
                    .dropdown_caret(true)
                    .w_full()
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.toggle_list(list, window, cx)),
                    ),
            )
    }

    /// A number box with its label and the unit after it.
    fn number_row(
        &self,
        label: &'static str,
        number: Number,
        unit: &'static str,
        window: &mut Window,
        cx: &mut gpui::App,
    ) -> impl IntoElement {
        let index = Number::ALL.iter().position(|n| *n == number).unwrap_or(0);
        h_flex()
            .gap_2()
            .items_center()
            .child(div().w(px(104.)).text_right().child(label))
            .child(crate::spin::spin_box(
                format!("print-setting-spin-{index}"),
                &self.numbers[index],
                number.name(),
                number.range(),
                true,
                div()
                    .w(px(64.))
                    .child(Input::new(&self.numbers[index]).aria_label(number.name())),
                window,
                cx,
            ))
            .child(unit)
    }

    fn form_row(&self, part: Part, cx: &mut Context<Self>) -> impl IntoElement {
        let (label, names, inputs, font, use_id, button_id) = match part {
            Part::Header => (
                labels::HEADER.text(),
                HEADER_NAMES,
                &self.header,
                self.shown().header_font.as_ref(),
                "ps-use-font-head",
                "ps-font-head",
            ),
            Part::Footer => (
                labels::FOOTER.text(),
                FOOTER_NAMES,
                &self.footer,
                self.shown().footer_font.as_ref(),
                "ps-use-font-foot",
                "ps-font-foot",
            ),
        };
        let has_font = font.is_some_and(|f| !f.face.is_empty());
        v_flex()
            .gap_1()
            .child(label)
            .child(
                h_flex()
                    .gap_1()
                    .children(inputs.iter().zip(names).map(|(input, name)| {
                        div()
                            .flex_1()
                            .child(Input::new(input).aria_label(name.text()))
                    })),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(
                        Checkbox::new(use_id)
                            .whole_label(tr!("windows-print-use-font"))
                            .checked(has_font)
                            .disabled(!has_font)
                            .on_click(cx.listener(move |this, _: &bool, _, cx| {
                                this.drop_font(part, cx);
                            })),
                    )
                    .child(
                        Button::new(button_id)
                            .label(tr!("windows-print-font"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.choose_font(part, window, cx);
                            })),
                    )
                    .child(
                        div()
                            .text_color(rgb(0x444444))
                            .child(model::header_font_label(font)),
                    ),
            )
    }

    fn check(
        &self,
        id: &'static str,
        label: &'static str,
        checked: bool,
        cx: &mut Context<Self>,
        set: impl Fn(&mut PrintSetting, bool) + 'static,
    ) -> impl IntoElement {
        Checkbox::new(id)
            .whole_label(label)
            .checked(checked)
            .on_click(cx.listener(move |this, value: &bool, _, cx| {
                set(this.shown_mut(), *value);
                cx.notify();
            }))
    }
}

impl Focusable for PrintSettingDialog {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PrintSettingDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        // a click or Tab to another control closes the list (it has the focus of the dialog)
        if self.list.is_some() && !self.focus.is_focused(window) {
            self.list = None;
        }
        let orientations = Group::new(
            &self.orientation_ring,
            2,
            Some(orientation_index(self.shown().print_paper_orientation)),
            Rc::new(cx.listener(|this, index: &usize, _, cx| {
                if let Some(orientation) = ORIENTATIONS.get(*index) {
                    this.choose_orientation(*orientation, cx);
                }
            })),
        );
        let now = self.collect(cx);
        let printable = model::printable(&now, self.number_columns);
        let ok_enabled = model::has_printable_area(&now, self.number_columns);
        let paper_name = find_paper_info(self.shown().print_paper_size).map_or("", |p| p.name);
        let open = |list: List| self.list == Some(list);

        let top = h_flex()
            .gap_2()
            .items_center()
            .child(div().w(px(104.)).text_right().child(labels::SETTING.text()))
            .child(self.combo("ps-setting", self.name_ref(self.current), List::Setting, cx))
            .child(
                Button::new("ps-rename")
                    .label(labels::RENAME.text())
                    .on_click(cx.listener(|this, _, window, cx| this.rename(window, cx))),
            );

        let fonts = v_flex()
            .gap_1()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(104.))
                            .text_right()
                            .child(labels::FONT_HAN.text()),
                    )
                    .child(self.combo(
                        "ps-font-han",
                        &self.shown().print_font_face_han,
                        List::FontHan,
                        cx,
                    )),
            )
            .when(open(List::FontHan), |this| {
                this.child(self.list_view(List::FontHan, cx))
            })
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(104.))
                            .text_right()
                            .child(labels::FONT_ZEN.text()),
                    )
                    .child(self.combo(
                        "ps-font-zen",
                        &self.shown().print_font_face_zen,
                        List::FontZen,
                        cx,
                    )),
            )
            .when(open(List::FontZen), |this| {
                this.child(self.list_view(List::FontZen, cx))
            });

        let left = v_flex()
            .gap_1()
            .flex_1()
            .child(fonts)
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(self.number_row(
                        labels::FONT_HEIGHT.text(),
                        Number::FontHeight,
                        "(1/10mm)",
                        window,
                        cx,
                    ))
                    .child(model::font_points_text(now.print_font_height)),
            )
            .child(self.number_row(
                labels::LINE_SPACING.text(),
                Number::LineSpacing,
                "(%)",
                window,
                cx,
            ))
            .child(self.number_row(labels::DANSUU.text(), Number::Dansuu, "", window, cx))
            .child(self.number_row(
                labels::DAN_SPACE.text(),
                Number::DanSpace,
                "(mm)",
                window,
                cx,
            ))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().w(px(104.)).text_right().child(labels::PAPER.text()))
                    .child(self.combo("ps-paper", paper_name, List::Paper, cx)),
            )
            .when(open(List::Paper), |this| {
                this.child(self.list_view(List::Paper, cx))
            })
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(
                        div()
                            .w(px(104.))
                            .text_right()
                            .child(tr!("windows-print-orientation")),
                    )
                    .child(orientations.radio(
                        orientation_index(Orientation::Portrait),
                        "ps-portrait",
                        true,
                        |radio| {
                            radio.label(labels::PORTRAIT.text()).checked(
                                self.shown().print_paper_orientation == Orientation::Portrait,
                            )
                        },
                    ))
                    .child(orientations.radio(
                        orientation_index(Orientation::Landscape),
                        "ps-landscape",
                        true,
                        |radio| {
                            radio.label(labels::LANDSCAPE.text()).checked(
                                self.shown().print_paper_orientation == Orientation::Landscape,
                            )
                        },
                    )),
            )
            .child(self.number_row(
                labels::MARGIN_TOP.text(),
                Number::MarginTop,
                "(mm)",
                window,
                cx,
            ))
            .child(self.number_row(
                labels::MARGIN_BOTTOM.text(),
                Number::MarginBottom,
                "(mm)",
                window,
                cx,
            ))
            .child(self.number_row(
                labels::MARGIN_LEFT.text(),
                Number::MarginLeft,
                "(mm)",
                window,
                cx,
            ))
            .child(self.number_row(
                labels::MARGIN_RIGHT.text(),
                Number::MarginRight,
                "(mm)",
                window,
                cx,
            ));

        let (columns, lines) = printable.map_or(("-".to_owned(), "-".to_owned()), |(c, l)| {
            (c.to_string(), l.to_string())
        });
        let right = v_flex()
            .gap_1()
            .flex_1()
            .child(self.check(
                "ps-line-number",
                labels::LINE_NUMBER.text(),
                self.shown().print_line_number,
                cx,
                |s, v| {
                    s.print_line_number = v;
                },
            ))
            .child(self.check(
                "ps-word-wrap",
                labels::WORD_WRAP.text(),
                self.shown().print_word_wrap,
                cx,
                |s, v| {
                    s.print_word_wrap = v;
                },
            ))
            .child(
                h_flex()
                    .gap_3()
                    .flex_wrap()
                    .child(self.check(
                        "ps-kinsoku-head",
                        tr!("windows-print-kinsoku-head"),
                        self.shown().print_kinsoku_head,
                        cx,
                        |s, v| {
                            s.print_kinsoku_head = v;
                        },
                    ))
                    .child(self.check(
                        "ps-kinsoku-ret",
                        tr!("windows-print-kinsoku-ret"),
                        self.shown().print_kinsoku_ret,
                        cx,
                        |s, v| {
                            s.print_kinsoku_ret = v;
                        },
                    )),
            )
            .child(
                h_flex()
                    .gap_3()
                    .flex_wrap()
                    .child(self.check(
                        "ps-kinsoku-tail",
                        tr!("windows-print-kinsoku-tail"),
                        self.shown().print_kinsoku_tail,
                        cx,
                        |s, v| {
                            s.print_kinsoku_tail = v;
                        },
                    ))
                    .child(self.check(
                        "ps-kinsoku-kuto",
                        tr!("windows-print-kinsoku-kuto"),
                        self.shown().print_kinsoku_kuto,
                        cx,
                        |s, v| {
                            s.print_kinsoku_kuto = v;
                        },
                    )),
            )
            .child(
                v_flex()
                    .gap_1()
                    .p_1()
                    .border_1()
                    .border_color(rgb(0xcccccc))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(tr!("windows-print-chars-per-line"))
                            .child(div().id("ps-columns").child(columns)),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(tr!("windows-print-lines"))
                            .child(div().id("ps-lines").child(lines)),
                    ),
            )
            .child(self.check(
                "ps-color",
                labels::COLOR.text(),
                self.shown().color_print,
                cx,
                |s, v| {
                    s.color_print = v;
                },
            ))
            .child(self.form_row(Part::Header, cx))
            .child(self.form_row(Part::Footer, cx));

        let body = v_flex()
            .gap_2()
            .child(top)
            .when(open(List::Setting), |this| {
                this.child(self.list_view(List::Setting, cx))
            })
            .child(
                v_flex()
                    .gap_1()
                    .p_2()
                    .border_1()
                    .border_color(rgb(0xcccccc))
                    .child(tr!("windows-print-settings"))
                    .child(h_flex().gap_4().items_start().child(left).child(right)),
            );
        // Always in sight, also when the part above them scrolls: `scrolling` ends without a padding for them.
        let buttons = h_flex()
            .gap_2()
            .justify_center()
            .flex_wrap()
            .flex_none()
            .px_3()
            .pt_2()
            .pb_3()
            .child(
                Button::new("ps-ok")
                    .label(tr!("common-button-ok"))
                    .disabled(!ok_enabled)
                    .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx))),
            )
            .child(
                Button::new("ps-cancel")
                    .label(labels::CANCEL.text())
                    .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx))),
            )
            .child(
                Button::new("ps-help")
                    .label(labels::HELP.text())
                    .on_click(cx.listener(|this, _, _, cx| this.open_help(cx))),
            );
        // The scroll bar is a sibling of the scrolling part, not its child: inside it, the bar's
        // overlay itself made a dialog that fits overflow by its padding.
        let scrolling = v_flex()
            .id("print-setting-body")
            .debug_selector(|| "print-setting-body".to_owned())
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px_3()
            .pt_3()
            .gap_2()
            .child(
                div()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(tr!("windows-print-title")),
            )
            .child(body);
        let panel =
            crate::a11y::dialog(
                v_flex().id("print-setting-dialog"),
                tr!("windows-print-title"),
            )
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .track_focus(&self.focus)
            .keep_tab_inside(&self.focus)
            // F1: the page of the dialog
            .on_help_key("F_PRINT_PAGESETUP")
            .key_context("PrintSettingDialog")
            .capture_key_down(cx.listener(Self::on_capture_key))
            // Alt+letter works from the boxes too, and does not type the letter
            .on_access_key(move |letter, window, cx| {
                this.update(cx, |dialog, cx| dialog.use_access_key(letter, window, cx))
            })
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.on_key_down(event, window, cx)
            }))
            .w(px(760.))
            .max_w_full()
            .max_h_full()
            .bg(rgb(0xf7f7f7))
            .text_color(rgb(0x222222))
            .text_size(px(13.))
            .border_1()
            .border_color(rgb(0x888888))
            .rounded_md()
            .shadow_md()
            .child(
                v_flex()
                    .relative()
                    .min_h_0()
                    .child(scrolling)
                    // The dialog scrolls when the window is short; the bar shows that more is below.
                    // It is always drawn while the dialog overflows: the default fades out when idle.
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(Scrollbar::vertical(&self.scroll).mode(ScrollbarMode::Always)),
                    ),
            )
            .child(buttons);
        div()
            .id("print-setting-overlay")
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

/// The font names to list for a face: the listed fonts, and the face itself if this machine
/// lacks it. `installed` is the list that `families` made (with no face), so that only the
/// face of the setting can be missing from it.
fn font_names<'a>(installed: &'a [String], face: &str) -> Cow<'a, [String]> {
    if face.is_empty() || installed.iter().any(|f| f == face) {
        Cow::Borrowed(installed)
    } else {
        let mut list = Vec::with_capacity(installed.len() + 1);
        list.push(face.to_owned());
        list.extend_from_slice(installed);
        Cow::Owned(list)
    }
}

/// `font_names(..).len()` without making the list.
fn font_count(installed: &[String], face: &str) -> usize {
    installed.len() + usize::from(!face.is_empty() && !installed.iter().any(|f| f == face))
}

/// The row of `face` in `font_names(..)` without making the list: the first one when the machine
/// lacks the face (it is put first), none for no face.
fn font_index(installed: &[String], face: &str) -> Option<usize> {
    if face.is_empty() {
        return None;
    }
    Some(installed.iter().position(|f| f == face).unwrap_or(0))
}

impl EditorView {
    /// Opens the dialog over the view and focuses it.
    pub(crate) fn open_print_setting_dialog(
        &mut self,
        settings: PrintSettings,
        current: usize,
        number_columns: u32,
        result: async_channel::Sender<Option<Answer>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity().downgrade();
        let dialog = cx.new(|cx| {
            PrintSettingDialog::new(settings, current, number_columns, view, result, window, cx)
        });
        dialog.update(cx, |dialog, cx| dialog.focus_first(window, cx));
        self.print.setup_dialog = Some(dialog);
        cx.notify();
    }
}

#[cfg(test)]
mod label_tests {
    use super::labels;

    #[test]
    fn the_labels_have_the_same_letters_in_every_language() {
        crate::access_keys::assert_letters_in_every_language(&[
            labels::SETTING,
            labels::RENAME,
            labels::FONT_HAN,
            labels::FONT_ZEN,
            labels::FONT_HEIGHT,
            labels::LINE_SPACING,
            labels::DANSUU,
            labels::DAN_SPACE,
            labels::PAPER,
            labels::PORTRAIT,
            labels::LANDSCAPE,
            labels::MARGIN_TOP,
            labels::MARGIN_BOTTOM,
            labels::MARGIN_LEFT,
            labels::MARGIN_RIGHT,
            labels::LINE_NUMBER,
            labels::WORD_WRAP,
            labels::COLOR,
            labels::HEADER,
            labels::FOOTER,
            labels::CANCEL,
            labels::HELP,
        ]);
    }
}

#[cfg(test)]
mod font_name_tests {
    use super::font_names;
    use std::borrow::Cow;

    fn fonts() -> Vec<String> {
        ["Arial", "Consolas"].map(str::to_owned).to_vec()
    }

    #[test]
    fn a_listed_face_or_no_face_borrows_the_list() {
        let list = fonts();
        assert!(matches!(font_names(&list, "Consolas"), Cow::Borrowed(_)));
        assert!(matches!(font_names(&list, ""), Cow::Borrowed(_)));
    }

    #[test]
    fn the_count_and_the_row_agree_with_the_list() {
        use super::{font_count, font_index};
        let list = fonts();
        for face in ["Consolas", "Arial", "", "ＭＳ ゴシック"] {
            let names = font_names(&list, face);
            assert_eq!(font_count(&list, face), names.len(), "{face}");
            assert_eq!(
                font_index(&list, face),
                names.iter().position(|n| n == face),
                "{face}"
            );
        }
    }

    #[test]
    fn a_face_the_machine_lacks_goes_first() {
        let list = fonts();
        // a font of the settings file that this machine lacks (ＭＳ ゴシック on macOS)
        let names = font_names(&list, "ＭＳ ゴシック");
        assert_eq!(names.as_ref(), ["ＭＳ ゴシック", "Arial", "Consolas"]);
        assert_eq!(list, fonts());
    }
}
