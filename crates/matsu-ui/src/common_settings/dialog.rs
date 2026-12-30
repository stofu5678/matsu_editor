//! The window of the common settings: the list of pages, the page, OK and キャンセル.
//!
//! The pages are lists of controls ([`super::model`]); this file draws them, keeps the values
//! while the window is open and does what Sakura's property sheet does (`CPropCommon`): OK takes
//! every page (`PSN_KILLACTIVE` for each, then the apply), キャンセル changes nothing.
//!
//! The keys are those of a property sheet: Tab moves between the controls, Ctrl+Tab and
//! Ctrl+PageDown go to the next page, Ctrl+Shift+Tab and Ctrl+PageUp to the previous one, Enter is
//! OK, Esc is キャンセル, and Alt with the letter of a label (`(&F)`) uses the control.
//!
//! The window is a *sheet*: a list of pages, their controls, the values, and what OK does with
//! them. The common settings are one sheet ([`Target::Common`]); the type settings
//! (`crate::type_settings`) are another ([`Target::Type`]), which brings its own pages and
//! values and writes to a `Types(N)` section.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use crate::boxes::BoxButton;
use crate::check_label::WholeLabel as _;
use crate::column_width::{line_width, widest_word};
use crate::input_select::input_field;
use crate::radio_group::{Group, Ring};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, ClickEvent, Context, Div, ElementId, Entity,
    FocusHandle, Focusable, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels,
    PromptLevel, Render, Role, ScrollHandle, SharedString, Size, StatefulInteractiveElement,
    Styled, Subscription, Window, div, prelude::FluentBuilder as _, px, rgb, size,
};
use gpui_component::button::Button;
use gpui_component::checkbox::Checkbox;
use gpui_component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::radio::Radio;
use gpui_component::scroll::{Scrollbar, ScrollbarMode};
use gpui_component::{Disableable as _, Selectable as _, h_flex, v_flex};
use matsu_config::Profile;
use matsu_config::settings::{FontSetting, convert_type_name};
use matsu_i18n::{Key, Language, key, tr};

use super::label::Label;
use super::model::{Control, Item, Kind, Value, Values, parse_label};
use super::semantics;
use super::table::{self, Op, Refused};
use super::{LastPage, Page, all_controls, apply};
use crate::a11y::{AriaDisabled as _, plain_name};
use crate::access_keys::{Entry, Found, letter_of, pick};
use crate::display_language::LanguageChange;
use crate::file_dialog::{self, Ask};
use crate::file_ops::windows::editors;
use crate::type_settings::{self, TYPE_NAME, TypeSheet, TypeTarget};

/// The note after a control that MATSU Editor cannot use yet.
pub(crate) const NOT_AVAILABLE: Key = key!("settings-not-available");

/// The width of the list of the pages: as its longest name needs, inside of these.
const PAGE_LIST_WIDTH: std::ops::Range<Pixels> = px(150.)..px(200.);
/// What a name in the list of the pages has at its left and at its right.
const PAGE_NAME_PADDING: Pixels = px(12.);

/// The width of the list of the pages with these names.
fn page_list_width(titles: impl Iterator<Item = &'static str>, cx: &App) -> Pixels {
    let longest = titles
        .map(|title| line_width(title, FONT_SIZE, cx))
        .fold(px(0.), Pixels::max);
    // with the border
    (longest + PAGE_NAME_PADDING * 2. + px(1.)).clamp(PAGE_LIST_WIDTH.start, PAGE_LIST_WIDTH.end)
}

/// The size that the window opens with: a wider list takes nothing from the pages.
pub(crate) fn window_size(titles: impl Iterator<Item = &'static str>, cx: &App) -> Size<Pixels> {
    let wider = page_list_width(titles, cx) - PAGE_LIST_WIDTH.start;
    size(px(800.) + wider, px(620.))
}

/// The size of the letters of the dialog.
pub(super) const FONT_SIZE: Pixels = px(13.);

/// How often the window looks whether the editor windows are still there.
const REFRESH: Duration = Duration::from_millis(500);

const TEXT: u32 = 0x222222;
const MUTED: u32 = 0x888888;
const BORDER: u32 = 0xaaaaaa;
const SELECTED_BG: u32 = 0x2f6fd0;

/// A page of a sheet: the name on the tab and its items; `None` for a page that is not available
/// yet.
pub(crate) struct SheetPage {
    pub title: Label,
    pub items: Option<Vec<Item>>,
}

/// What OK writes.
pub(crate) enum Target {
    /// The common settings: `[Common]`, and every window takes them.
    Common,
    /// One document type: `Types(N)`, and the windows of that type take it.
    Type(TypeTarget),
}

pub(crate) struct CommonSettingsDialog {
    /// The index of the page that is shown.
    page: usize,
    pub(crate) pages: Vec<SheetPage>,
    target: Target,
    /// Every control of every available page.
    controls: Vec<Control>,
    values: Values,
    /// The values when the window opened: what OK compares with.
    original: Values,
    /// The edit boxes (numbers and texts) by control id.
    inputs: HashMap<&'static str, Entity<InputState>>,
    /// The color pickers by control id.
    pickers: HashMap<&'static str, Entity<ColorPickerState>>,
    /// The edit boxes under the editable lists by list id and column.
    table_inputs: HashMap<(&'static str, usize), Entity<InputState>>,
    /// The selected row of each editable list.
    table_selected: HashMap<&'static str, Option<usize>>,
    opener: Option<AnyWindowHandle>,
    /// The focus of each choice of each choice list by control id and value: the access key of
    /// the label of a list moves the focus to the chosen one. The handle belongs to the element
    /// that holds the choice's button (the button of gpui-component keeps a focus handle of its
    /// own and ignores one that is given to it). Made before the page is drawn
    /// ([`ensure_choice_focus`](Self::ensure_choice_focus)).
    choice_focus: HashMap<(&'static str, i32), FocusHandle>,
    /// The focus of each list box that shows all its rows (`Kind::List`) by control id: the access
    /// key of its label or of its group box moves the focus here and keeps the chosen row. Made
    /// with the choices' ([`ensure_choice_focus`](Self::ensure_choice_focus)).
    list_focus: HashMap<&'static str, FocusHandle>,
    /// The groups of radio buttons of the page by control id (a group is the radio controls that
    /// share an id; `WS_GROUP` in the rc files). Made, and the values made again, with the choices'
    /// ([`ensure_choice_focus`](Self::ensure_choice_focus)), the one place that makes them.
    pub(super) radio_groups: HashMap<&'static str, RadioSet>,
    focus: FocusHandle,
    focused: bool,
    /// The scroll position of the page body; the scroll bar draws from it.
    pub(crate) body_scroll: ScrollHandle,
    /// The scroll position of the list of the pages, which is longer than a low window.
    pub(crate) pages_scroll: ScrollHandle,
    /// The width of the list of the pages, for the language and the font it was measured with: a measurement asks the
    /// system for every letter, which is too much for every drawing.
    list_width: Option<(Language, SharedString, Pixels)>,
    /// The size of the window at the last drawing.
    window_size: Size<Pixels>,
    /// The scale factor of the window, as of the last paint (pictures in a page are made sharp
    /// for it).
    scale_factor: f32,
    _subscriptions: Vec<Subscription>,
}

/// What `GetDlgItemInt(..., FALSE)` makes of the text of a number: the number, or 0 when it is not
/// one (a sign, a letter, a number too large).
pub(crate) fn parse_number(text: &str) -> i32 {
    text.trim()
        .parse::<u32>()
        .ok()
        .and_then(|n| i32::try_from(n).ok())
        .unwrap_or(0)
}

/// What `GetDlgItemInt(..., TRUE)` makes of the text of a signed number: the number, or 0 when it
/// is not one.
pub(crate) fn parse_signed_number(text: &str) -> i32 {
    text.trim().parse::<i32>().unwrap_or(0)
}

/// The red, green and blue (0 to 255) of a `COLORREF` (`0x00BBGGRR`).
fn channels(color: i32) -> (u32, u32, u32) {
    let c = u32::from_ne_bytes(color.to_ne_bytes());
    (c & 0xff, (c >> 8) & 0xff, (c >> 16) & 0xff)
}

/// The color a `COLORREF` is, as gpui draws it.
fn rgb_of(color: i32) -> gpui::Rgba {
    let (r, g, b) = channels(color);
    gpui::rgb((r << 16) | (g << 8) | b)
}

/// A `COLORREF` as the color picker holds it.
fn hsla_of(color: i32) -> gpui::Hsla {
    rgb_of(color).into()
}

/// The `COLORREF` of a color the picker holds.
fn colorref_of(color: gpui::Hsla) -> i32 {
    let rgba = gpui::Rgba::from(color);
    // A channel is in 0..=1, so the rounded value is in 0..=255.
    let channel = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    let packed = channel(rgba.r) | (channel(rgba.g) << 8) | (channel(rgba.b) << 16);
    i32::from_ne_bytes(packed.to_ne_bytes())
}

impl CommonSettingsDialog {
    pub(crate) fn new(
        page: Page,
        opener: Option<AnyWindowHandle>,
        profile: &Profile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let pages = Page::ALL
            .iter()
            .map(|p| SheetPage {
                title: p.title().into(),
                items: p.items(),
            })
            .collect();
        let controls = all_controls();
        // The page プラグイン looks for the plugin folders while its values are loaded.
        super::pages::plugin::refresh_dirs(cx);
        let values = Values::load(&controls, profile);
        Self::build(
            page.index(),
            pages,
            controls,
            values,
            Target::Common,
            opener,
            window,
            cx,
        )
    }

    /// The type settings of one document type (`crate::type_settings`).
    pub(crate) fn for_type(
        page: usize,
        sheet: TypeSheet,
        opener: Option<AnyWindowHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let TypeSheet {
            pages,
            controls,
            values,
            target,
        } = sheet;
        let page = page.min(pages.len().saturating_sub(1));
        Self::build(
            page,
            pages,
            controls,
            values,
            Target::Type(target),
            opener,
            window,
            cx,
        )
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "a plain list of the values the function needs; a struct would only move the same fields"
    )]
    fn build(
        page: usize,
        pages: Vec<SheetPage>,
        controls: Vec<Control>,
        values: Values,
        target: Target,
        opener: Option<AnyWindowHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut inputs = HashMap::new();
        let mut pickers = HashMap::new();
        let mut table_inputs = HashMap::new();
        let mut table_selected = HashMap::new();
        let mut subscriptions = Vec::new();
        for control in &controls {
            if let Kind::Table { spec } = control.kind {
                // `SetData`: the first row is selected, and the edit boxes show it.
                let rows = values.rows(control.id);
                table_selected.insert(control.id, (!rows.is_empty()).then_some(0));
                for column in 0..spec.columns.len() {
                    let initial = rows
                        .first()
                        .and_then(|row| row.get(column))
                        .map(|value| control.cell_text(column, value).to_owned())
                        .unwrap_or_default();
                    let state = cx.new(|cx| input_field(window, cx));
                    state.update(cx, |state, cx| state.set_value(initial, window, cx));
                    table_inputs.insert((control.id, column), state);
                }
                continue;
            }
            if matches!(control.kind, Kind::Color) {
                let picker = cx.new(|cx| ColorPickerState::new(window, cx));
                picker.update(cx, |state, cx| {
                    state.set_value(hsla_of(values.int(control.id)), window, cx);
                });
                let id = control.id;
                subscriptions.push(cx.subscribe_in(
                    &picker,
                    window,
                    move |this: &mut Self, _, event: &ColorPickerEvent, _, cx| {
                        let ColorPickerEvent::Change(Some(color)) = event else {
                            return;
                        };
                        this.set_color(id, colorref_of(*color), cx);
                    },
                ));
                pickers.insert(control.id, picker);
            }
            if !matches!(control.kind, Kind::Number { .. } | Kind::Text) {
                continue;
            }
            let initial = match values.get(control.id) {
                Some(Value::Int(n)) => n.to_string(),
                Some(Value::Text(t)) => t.clone(),
                _ => String::new(),
            };
            let state = cx.new(|cx| input_field(window, cx));
            state.update(cx, |state, cx| state.set_value(initial, window, cx));
            subscriptions.push(cx.subscribe_in(
                &state,
                window,
                |this: &mut Self, _, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.ok(window, cx);
                    } else if matches!(event, InputEvent::Change) {
                        // What a page shows of the text (the note under the shell's command line) follows it.
                        cx.notify();
                    }
                },
            ));
            inputs.insert(control.id, state);
        }
        subscriptions.push(cx.observe_global_in::<LanguageChange>(window, Self::follow_language));
        // The dialog belongs to the editor: it goes when the last window does.
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH).await;
                let alive = this
                    .update_in(cx, |this, window, cx| {
                        if editors(cx).is_empty() {
                            window.remove_window();
                        }
                        // The keyword sets may have been renumbered in the common settings.
                        this.follow_keyword_renumbering(cx);
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();
        Self {
            page,
            pages,
            target,
            controls,
            original: values.clone(),
            values,
            inputs,
            pickers,
            table_inputs,
            table_selected,
            opener,
            choice_focus: HashMap::new(),
            radio_groups: HashMap::new(),
            list_focus: HashMap::new(),
            focus: cx.focus_handle(),
            focused: false,
            body_scroll: ScrollHandle::default(),
            pages_scroll: ScrollHandle::default(),
            list_width: None,
            window_size: Size::default(),
            scale_factor: 1.0,
            _subscriptions: subscriptions,
        }
    }

    // ---- state, for the window and for the tests ----

    /// The window that the dialog was opened from.
    pub(crate) fn opener(&self) -> Option<AnyWindowHandle> {
        self.opener
    }

    #[cfg(test)]
    pub(crate) fn page(&self) -> Page {
        Page::ALL.get(self.page).copied().unwrap_or(Page::General)
    }

    /// The pages, for a test that gives them other texts.
    #[cfg(test)]
    pub(super) fn pages_mut(&mut self) -> &mut [SheetPage] {
        &mut self.pages
    }

    /// The index of the page that is shown.
    #[cfg(test)]
    pub(crate) fn page_index(&self) -> usize {
        self.page
    }

    /// The scale factor of the window.
    pub(crate) fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    /// The values the controls hold now, for a custom widget to read.
    pub(crate) fn values(&self) -> &Values {
        &self.values
    }

    /// Changes several values at once (an import of a page). The controls show them afterwards.
    pub(crate) fn edit_values(&mut self, change: impl FnOnce(&mut Values), cx: &mut Context<Self>) {
        change(&mut self.values);
        cx.notify();
    }

    /// Is this the sheet of a document type?
    pub(crate) fn is_type_sheet(&self) -> bool {
        matches!(self.target, Target::Type(_))
    }

    /// Changes the type the sheet started from (what OK compares the values with).
    pub(crate) fn change_type_original(
        &mut self,
        change: impl FnOnce(&mut matsu_config::settings::TypeSettings),
    ) {
        if let Target::Type(target) = &mut self.target {
            change(&mut target.original);
        }
    }

    /// The controls of the page that is shown, in the order they are drawn.
    pub(crate) fn page_controls(&self) -> Vec<Control> {
        self.pages[self.page]
            .items
            .as_deref()
            .map(super::model::controls)
            .unwrap_or_default()
    }

    /// Whether the control can be used now: its feature is there and the other controls allow it.
    pub(crate) fn is_usable(&self, control: &Control) -> bool {
        control.live && (control.enabled)(&self.values)
    }

    /// The color the picker of a color control shows.
    #[cfg(test)]
    pub(crate) fn picker_color(&self, id: &str, cx: &App) -> Option<i32> {
        self.pickers
            .get(id)
            .and_then(|picker| picker.read(cx).value())
            .map(colorref_of)
    }

    /// The text in the edit box of a number or a text control.
    pub(crate) fn input_text(&self, id: &str, cx: &App) -> Option<String> {
        self.inputs
            .get(id)
            .map(|input| input.read(cx).value().to_string())
    }

    /// Whether the list box `id` has the keyboard focus.
    #[cfg(test)]
    pub(crate) fn list_has_focus(&self, id: &str, window: &Window) -> bool {
        self.list_focus
            .get(id)
            .is_some_and(|handle| handle.is_focused(window))
    }

    /// Whether the button of choice `value` of the list `id` has the keyboard focus.
    #[cfg(test)]
    pub(crate) fn choice_has_focus(&self, id: &str, value: i32, window: &Window) -> bool {
        self.choice_focus
            .iter()
            .any(|((i, v), handle)| *i == id && *v == value && handle.is_focused(window))
    }

    /// The selected row of an editable list.
    pub(crate) fn selected_row(&self, id: &str) -> Option<usize> {
        self.table_selected.get(id).copied().flatten()
    }

    /// The text in the edit box of one column of an editable list.
    #[cfg(test)]
    pub(crate) fn table_input_text(&self, id: &str, column: usize, cx: &App) -> Option<String> {
        self.table_inputs
            .get(&(self.control(id)?.id, column))
            .map(|input| input.read(cx).value().to_string())
    }

    fn list_width(&mut self, font: &SharedString, cx: &App) -> Pixels {
        let language = matsu_i18n::language();
        match &self.list_width {
            Some((of, with, width)) if *of == language && with == font => *width,
            _ => {
                let width = page_list_width(self.pages.iter().map(|page| page.title.text()), cx);
                self.list_width = Some((language, font.clone(), width));
                width
            }
        }
    }

    // ---- changes ----

    /// Shows a page (a click on its name, Ctrl+Tab, `F_OPTION_*`). The page is remembered for the
    /// next `F_OPTION` (`m_nPageNum`).
    pub(crate) fn select_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.select_index(page.index(), cx);
    }

    /// Shows the page at `index` of the sheet and remembers it for the next time.
    pub(crate) fn select_index(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.pages.len() {
            return;
        }
        self.page = index;
        // The next page starts at its top.
        self.body_scroll.set_offset(gpui::point(px(0.), px(0.)));
        self.pages_scroll.scroll_to_item(index);
        match &self.target {
            Target::Common => {
                if let Some(page) = Page::ALL.get(index) {
                    cx.set_global(LastPage(*page));
                }
            }
            Target::Type(_) => type_settings::remember_page(cx, index),
        }
        if matches!(&self.target, Target::Common) && Page::ALL.get(index) == Some(&Page::Plugin) {
            super::pages::plugin::page_shown(self, cx);
        }
        cx.notify();
    }

    fn step_page(&mut self, forward: bool, cx: &mut Context<Self>) {
        let count = self.pages.len();
        let at = self.page;
        let next = if forward {
            (at + 1) % count
        } else {
            (at + count - 1) % count
        };
        self.select_index(next, cx);
    }

    fn control(&self, id: &str) -> Option<Control> {
        self.controls.iter().find(|c| c.id == id).copied()
    }

    /// A check box.
    pub(crate) fn set_bool(&mut self, id: &'static str, on: bool, cx: &mut Context<Self>) {
        if let Some(control) = self.control(id).filter(|c| self.is_usable(c)) {
            self.values.set(id, Value::Bool(on));
            (control.changed)(&mut self.values, id);
            cx.notify();
        }
    }

    /// A radio group, a drop-down list or a list box.
    pub(crate) fn set_int(&mut self, id: &'static str, value: i32, cx: &mut Context<Self>) {
        if let Some(control) = self.control(id).filter(|c| self.is_usable(c)) {
            self.values.set(id, Value::Int(value));
            (control.changed)(&mut self.values, id);
            cx.notify();
        }
    }

    /// A font chosen with the font dialog ([`Kind::Font`]). The control's `changed` runs, so that a
    /// page can set the controls that go with it (the check box of the font of a type).
    pub(crate) fn set_font(&mut self, id: &'static str, font: FontSetting, cx: &mut Context<Self>) {
        if self.control(id).is_some() {
            self.values.set(id, Value::Font(font));
            if let Some(control) = self.control(id) {
                (control.changed)(&mut self.values, id);
            }
            cx.notify();
        }
    }

    /// Shows the font dialog starting at `initial` for the font control `id`: the font the user
    /// chooses becomes its value. The dialog may answer after this has returned.
    pub(crate) fn choose_font(
        &mut self,
        id: &'static str,
        initial: FontSetting,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let this = cx.entity().downgrade();
        let owner = crate::font_dialog::owner_of(window);
        crate::font_dialog::choose(
            cx,
            owner,
            initial,
            Box::new(move |app: &mut App, font| {
                this.update(app, |dialog, cx| dialog.set_font(id, font, cx))
                    .ok();
            }),
        );
    }

    /// A list of numbers that a custom widget edits ([`Kind::Numbers`]).
    pub(crate) fn set_numbers(&mut self, id: &'static str, list: Vec<i32>, cx: &mut Context<Self>) {
        if self.control(id).is_some_and(|c| self.is_usable(&c)) {
            self.values.set(id, Value::Numbers(list));
            cx.notify();
        }
    }

    /// The rows of an editable list that a page edits with a widget of its own (the keyword sets).
    pub(crate) fn set_rows(
        &mut self,
        id: &'static str,
        rows: Vec<table::Row>,
        cx: &mut Context<Self>,
    ) {
        if self.control(id).is_some_and(|c| self.is_usable(&c)) {
            self.values.set(id, Value::Rows(rows));
            cx.notify();
        }
    }

    /// Edits the rows of an editable list in place, in one short borrow, with no copy of the list. The window is
    /// told only when `edit` succeeds: a refused edit must leave the rows as they were, and `edit` is to change
    /// nothing when it refuses. A list that is not there or not usable is not edited, and `edit` is not run.
    pub(crate) fn edit_rows<E>(
        &mut self,
        id: &'static str,
        edit: impl FnOnce(&mut [table::Row]) -> Result<(), E>,
        cx: &mut Context<Self>,
    ) -> Result<(), E> {
        if !self.control(id).is_some_and(|c| self.is_usable(&c)) {
            return Ok(());
        }
        let Some(rows) = self.values.rows_mut(id) else {
            return Ok(());
        };
        edit(rows)?;
        cx.notify();
        Ok(())
    }

    /// Puts new rows into an editable list after an import (`SetData`): no row is selected and the
    /// edit boxes are empty.
    pub(crate) fn replace_rows(
        &mut self,
        id: &'static str,
        rows: Vec<table::Row>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.table_control(id).is_none() {
            return;
        }
        self.values.set(id, Value::Rows(rows));
        self.table_selected.insert(id, None);
        self.show_row(id, None, window, cx);
        cx.notify();
    }

    /// A color (`COLORREF`).
    pub(crate) fn set_color(&mut self, id: &'static str, color: i32, cx: &mut Context<Self>) {
        self.set_int(id, color, cx);
    }

    /// Types into the edit box of a number or a text control.
    pub(crate) fn set_input(
        &mut self,
        id: &'static str,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(input) = self.inputs.get(id).cloned()
            && self.control(id).is_some_and(|c| self.is_usable(&c))
        {
            let text = text.to_owned();
            input.update(cx, |state, cx| state.set_value(text, window, cx));
            cx.notify();
        }
    }

    fn table_control(&self, id: &str) -> Option<(Control, &'static table::TableSpec)> {
        let control = self.control(id).filter(|c| self.is_usable(c))?;
        match control.kind {
            Kind::Table { spec } => Some((control, spec)),
            _ => None,
        }
    }

    /// Puts the texts of row `row` of the list in its edit boxes, or empties them (`LVN_ITEMCHANGED`
    /// of `IDC_LIST_FNAME`).
    fn show_row(
        &mut self,
        id: &'static str,
        row: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(control) = self.control(id) else {
            return;
        };
        let values = row.and_then(|i| self.values.rows(id).get(i));
        for ((table, column), input) in &self.table_inputs {
            if *table != id {
                continue;
            }
            let text = values
                .and_then(|row| row.get(*column))
                .map(|value| control.cell_text(*column, value).to_owned())
                .unwrap_or_default();
            input.update(cx, |state, cx| state.set_value(text, window, cx));
        }
    }

    /// A click on a row of an editable list.
    pub(crate) fn select_row(
        &mut self,
        id: &'static str,
        row: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.table_control(id).is_none() || row >= self.values.rows(id).len() {
            return;
        }
        self.table_selected.insert(id, Some(row));
        self.show_row(id, Some(row), window, cx);
        cx.notify();
    }

    /// Replaces all the rows of an editable list (an import) and selects the first one, with its
    /// texts in the edit boxes (`SetDataKeywordList`: `ListView_SetItemState( 0, ... )`).
    pub(crate) fn replace_table_rows(
        &mut self,
        id: &'static str,
        rows: Vec<table::Row>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.table_control(id).is_none() {
            return;
        }
        let selected = (!rows.is_empty()).then_some(0);
        self.values.set(id, Value::Rows(rows));
        self.table_selected.insert(id, selected);
        self.show_row(id, selected, window, cx);
        cx.notify();
    }

    /// Types into the edit box of one column of an editable list.
    #[cfg(test)]
    pub(crate) fn set_table_input(
        &mut self,
        id: &'static str,
        column: usize,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.table_control(id).is_some()
            && let Some(input) = self.table_inputs.get(&(id, column)).cloned()
        {
            let text = text.to_owned();
            input.update(cx, |state, cx| state.set_value(text, window, cx));
            cx.notify();
        }
    }

    /// A button of an editable list (`CPropFileName::DispatchEvent`, `BN_CLICKED`).
    pub(crate) fn table_op(
        &mut self,
        id: &'static str,
        op: Op,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((_, spec)) = self.table_control(id) else {
            return;
        };
        if !spec.ops.contains(&op) {
            return;
        }
        let fields: Vec<String> = (0..spec.columns.len())
            .map(|column| {
                self.table_inputs
                    .get(&(id, column))
                    .map(|input| input.read(cx).value().to_string())
                    .unwrap_or_default()
            })
            .collect();
        let mut rows = self.values.rows(id).to_vec();
        let mut selected = self.selected_row(id);
        let base = crate::doc_types::with_user(cx, |user| {
            crate::settings::history_file(user)
                .and_then(|path| path.parent().map(std::path::Path::to_owned))
        });
        match table::apply_in(spec, &mut rows, &mut selected, op, &fields, base.as_deref()) {
            Ok(true) => {
                let question = spec
                    .confirm
                    .filter(|_| matches!(op, Op::Insert | Op::Add | Op::Update))
                    .and_then(|confirm| selected.and_then(|at| rows.get(at)).and_then(confirm));
                match question {
                    None => self.put_rows(id, rows, selected, window, cx),
                    Some(question) => {
                        // GPUI has no default-button setting: its box makes the first button the
                        // default (Enter), so いいえ comes first (`MB_DEFBUTTON2`). GPUI has no
                        // question icon either; the information icon is the nearest.
                        let answer = crate::boxes::prompt(
                            window,
                            PromptLevel::Info,
                            question.text(),
                            None,
                            &[tr!("settings-box-no"), tr!("settings-box-yes")]
                                .map(BoxButton::Other),
                            cx,
                        );
                        cx.spawn_in(window, async move |this, cx| {
                            if let Ok(1) = answer.await {
                                this.update_in(cx, |this, window, cx| {
                                    this.put_rows(id, rows, selected, window, cx)
                                })
                                .ok();
                            }
                        })
                        .detach();
                    }
                }
            }
            Ok(false) => {}
            Err(Refused::Full) => {
                // Nobody waits for this answer.
                crate::boxes::tell(
                    window,
                    PromptLevel::Info,
                    spec.full_message.text(),
                    None,
                    cx,
                );
            }
            Err(Refused::Rejected(message)) => {
                crate::boxes::tell(window, PromptLevel::Info, &message, None, cx);
            }
        }
    }

    /// Takes the rows a button of an editable list made, and shows the selected one.
    fn put_rows(
        &mut self,
        id: &'static str,
        rows: Vec<table::Row>,
        selected: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.values.set(id, Value::Rows(rows));
        self.table_selected.insert(id, selected);
        self.show_row(id, selected, window, cx);
        cx.notify();
    }

    /// Alt with the letter of a button or of an edit box under an editable list.
    fn use_table_key(&mut self, key: char, window: &mut Window, cx: &mut Context<Self>) -> bool {
        for control in self.page_controls() {
            let Some((control, spec)) = self.table_control(control.id) else {
                continue;
            };
            if let Some(op) = spec
                .ops
                .iter()
                .find(|op| parse_label(op.label().text()).1 == Some(key))
            {
                self.table_op(control.id, *op, window, cx);
                return true;
            }
            let column = spec
                .columns
                .iter()
                .position(|c| parse_label(c.edit_label.text()).1 == Some(key));
            if let Some(input) = column.and_then(|c| self.table_inputs.get(&(control.id, c))) {
                input.update(cx, |state, cx| state.focus(window, cx));
                return true;
            }
        }
        false
    }

    /// `PSN_KILLACTIVE` of every page (`GetData`): the edit boxes become values, numbers into their
    /// range.
    fn commit_inputs(&mut self, cx: &App) {
        for control in &self.controls {
            if !control.live {
                continue;
            }
            let Some(input) = self.inputs.get(control.id) else {
                continue;
            };
            let text = input.read(cx).value().to_string();
            match control.kind {
                Kind::Number { min, .. } if min < 0 => self
                    .values
                    .set(control.id, Value::Int(parse_signed_number(&text))),
                Kind::Number { .. } => self.values.set(control.id, Value::Int(parse_number(&text))),
                Kind::Text => self.values.set(control.id, Value::Text(text)),
                _ => {}
            }
        }
        self.values.clamp_numbers(&self.controls);
    }

    /// The language changed while the sheet of a type is open (the common settings close with the OK that changes it):
    /// a name of the type that is a default takes the one of the new language, in the box and in what the sheet started
    /// from, so that it is no change of the user. The other values of a type have no words.
    fn follow_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let LanguageChange { from, to } = *cx.global::<LanguageChange>();
        let Target::Type(target) = &mut self.target else {
            return;
        };
        if let Some(name) = convert_type_name(&target.original.type_name, from, to) {
            target.original.type_name = name.to_owned();
        }
        for values in [&mut self.values, &mut self.original] {
            if let Some(name) = convert_type_name(values.text(TYPE_NAME), from, to) {
                values.set(TYPE_NAME, Value::Text(name.to_owned()));
            }
        }
        if let Some(input) = self.inputs.get(TYPE_NAME) {
            input.update(cx, |input, cx| {
                if let Some(name) = convert_type_name(&input.value(), from, to) {
                    input.set_value(name, window, cx);
                }
            });
        }
    }

    /// OK: the values are written and every window takes them; the window closes.
    pub(crate) fn ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_keyword_renumbering(cx);
        self.commit_inputs(cx);
        // The dialog 位置と大きさの設定 closes with the sheet; what it holds goes in first.
        if matches!(self.target, Target::Common) {
            super::pages::window::absorb_win_size_dialog(self, cx);
        }
        match &self.target {
            Target::Common => {
                if let Some(message) = super::pages::tab::blocked(cx, &self.values, &self.original)
                {
                    // Nothing is written; the dialog stays so that the user can choose again.
                    crate::boxes::tell(window, PromptLevel::Info, message, None, cx);
                    return;
                }
                apply::commit(
                    cx,
                    &self.controls,
                    &self.original,
                    &self.values,
                    self.opener,
                );
            }
            Target::Type(target) => type_settings::commit(cx, target, &self.values),
        }
        window.remove_window();
    }

    /// キャンセル: nothing is changed.
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.target, Target::Common) {
            crate::win_size_dialog::discard_open(cx);
        }
        window.remove_window();
    }

    /// Asks (OK / キャンセル), and when it is OK runs `action` and says `done`. For the buttons
    /// that act at once, such as 履歴をクリア.
    pub(crate) fn confirm_then(
        &mut self,
        question: Key,
        done: Key,
        window: &mut Window,
        cx: &mut Context<Self>,
        action: impl FnOnce(&mut App) + 'static,
    ) {
        let answer =
            crate::boxes::ok_or_cancel(window, PromptLevel::Info, question.text(), None, cx);
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(0) = answer.await {
                this.update_in(cx, |_, window, cx| {
                    action(cx);
                    // Nobody waits for this answer.
                    crate::boxes::tell(window, PromptLevel::Info, done.text(), None, cx);
                })
                .ok();
            }
        })
        .detach();
    }

    /// The button beside a folder box: chooses a folder, starting where the box says (its meta
    /// folders expanded), and puts it in the box with `%` doubled (`IDC_BUTTON_FILEOPENDIR`).
    pub(crate) fn choose_folder(
        &mut self,
        id: &'static str,
        title: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = self.input_text(id, cx).unwrap_or_default();
        let start = file_dialog::expanded_folder(cx, &text);
        let receiver = file_dialog::ask(
            window,
            cx,
            Ask::folder()
                .start(start)
                .titled(title, tr!("common-button-select")),
        );
        cx.spawn_in(window, async move |this, cx| {
            let chosen = receiver.await.ok().flatten();
            if let Some(path) = chosen.and_then(|paths| paths.into_iter().next()) {
                let text = path.to_string_lossy().replace('%', "%%");
                this.update_in(cx, |this, window, cx| this.set_input(id, &text, window, cx))
                    .ok();
            }
        })
        .detach();
    }

    /// Alt with the letter of a label: uses that control of the page. A check box is switched, a
    /// radio button chosen, an edit box gets the focus, a drop-down list goes to its next choice, a
    /// button is pressed. Returns whether a control was used.
    pub(crate) fn use_access_key(
        &mut self,
        key: char,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = key.to_lowercase().next().unwrap_or(key);
        // The buttons of the window itself.
        match key {
            'o' if self
                .page_controls()
                .iter()
                .all(|c| parse_label(c.label.text()).1 != Some('o')) =>
            {
                self.ok(window, cx);
                return true;
            }
            'x' if self
                .page_controls()
                .iter()
                .all(|c| parse_label(c.label.text()).1 != Some('x')) =>
            {
                self.cancel(window, cx);
                return true;
            }
            _ => {}
        }
        let mut entries: Vec<_> = self
            .page_controls()
            .into_iter()
            .map(|c| Entry {
                key: parse_label(c.label.text()).1,
                usable: self.is_usable(&c),
                what: c,
            })
            .collect();
        // the title of a group box that holds a list box
        if let Some(items) = self.pages[self.page].items.as_deref() {
            entries.extend(
                super::model::group_keys(items)
                    .into_iter()
                    .map(|(key, c)| Entry {
                        key: Some(key),
                        usable: self.is_usable(&c),
                        what: c,
                    }),
            );
        }
        let control = match pick(key, &entries) {
            Found::One(control) => control,
            Found::Nothing => return self.use_table_key(key, window, cx),
            // A mnemonic that several controls share only moves the focus between them in a Windows
            // dialog (`IsDialogMessage`); it clicks none of them. These controls have no focus to
            // move, so nothing is done (the custom menu page has two controls with S).
            Found::Several => return true,
        };
        match control.kind {
            Kind::Check => {
                let on = self.values.bool(control.id);
                self.set_bool(control.id, !on, cx);
            }
            Kind::Radio { value } => {
                self.set_int(control.id, value, cx);
                // the button takes the focus as well (a radio button of a group; the arrow keys
                // then move in its group)
                let place = self
                    .radio_groups
                    .get(control.id)
                    .and_then(|set| Some((set.ring.clone(), set.index_of(value)?)));
                if let Some((ring, index)) = place {
                    ring.focus(index, window, cx);
                }
            }
            // The label of a drop-down list: the focus goes to the list and the choice stays
            // (`IsDialogMessage` moves the focus to the next control; the list is not opened).
            // MATSU's lists are rows of buttons: the focus goes to the chosen one. A choice that a
            // page draws with its own code (a hidden control) has no such button to focus: its
            // access key goes to the next choice, as before.
            Kind::Choice { .. } | Kind::Dynamic { .. } => {
                let now = self.values.int(control.id);
                if let Some(handle) = self.choice_focus.get(&(control.id, now)).cloned() {
                    window.focus(&handle, cx);
                } else if let Kind::Choice { options } = control.kind {
                    let at = options.values().position(|v| v == now).unwrap_or(0);
                    let next = options.value((at + 1) % options.len());
                    self.set_int(control.id, next, cx);
                } else if let Kind::Dynamic { options } = control.kind {
                    let options = options(cx, now);
                    let at = options.iter().position(|(_, v)| *v == now).unwrap_or(0);
                    if let Some((_, next)) = options.get((at + 1) % options.len().max(1)) {
                        self.set_int(control.id, *next, cx);
                    }
                }
            }
            // The label (or the group box) of a list box: the focus goes to the list and the chosen
            // row stays (`IsDialogMessage` moves the focus to the next control; a list box does not
            // take the letter for itself). A list that is not drawn has no focus to move.
            Kind::List { .. } => {
                if let Some(handle) = self.list_focus.get(control.id).cloned() {
                    window.focus(&handle, cx);
                }
            }
            Kind::Number { .. } | Kind::Text => {
                if let Some(input) = self.inputs.get(control.id).cloned() {
                    input.update(cx, |state, cx| state.focus(window, cx));
                }
            }
            Kind::Color => {
                if let Some(picker) = self.pickers.get(control.id).cloned() {
                    picker.update(cx, |state, cx| state.set_open(true, cx));
                }
            }
            Kind::Button { run } => run(self, window, cx),
            Kind::Numbers { .. } | Kind::Table { .. } | Kind::Font { .. } => {}
        }
        true
    }

    /// Up and Down in a page with a list box move its choice (the arrow keys of a list box), when
    /// no edit box is being typed in. Returns whether a choice was moved.
    fn step_list(&mut self, forward: bool, window: &Window, cx: &mut Context<Self>) -> bool {
        let typing = self
            .inputs
            .values()
            .any(|input| input.read(cx).focus_handle(cx).is_focused(window));
        if typing {
            return false;
        }
        let Some((control, options)) =
            self.page_controls().into_iter().find_map(|c| match c.kind {
                Kind::List { options } if self.is_usable(&c) => Some((c, options)),
                _ => None,
            })
        else {
            return false;
        };
        let now = self.values.int(control.id);
        let at = options.values().position(|v| v == now).unwrap_or(0);
        let next = if forward {
            (at + 1).min(options.len().saturating_sub(1))
        } else {
            at.saturating_sub(1)
        };
        self.set_int(control.id, options.value(next), cx);
        true
    }

    /// Makes a focus handle for every choice of the choice lists of the page, before the page is
    /// drawn (the drawing only reads them).
    fn ensure_choice_focus(&mut self, cx: &mut Context<Self>) {
        let drawn = self.pages[self.page]
            .items
            .as_deref()
            .map(super::model::drawn_controls)
            .unwrap_or_default();
        // the values of each group of radio buttons, in the order they are drawn in, found once
        // for the page (every radio button asks for its group on every drawing)
        let mut radio_values: HashMap<&'static str, Vec<i32>> = HashMap::new();
        for control in drawn {
            if let Kind::Radio { value } = control.kind {
                radio_values.entry(control.id).or_default().push(value);
                continue;
            }
            if matches!(control.kind, Kind::List { .. }) {
                self.list_focus
                    .entry(control.id)
                    .or_insert_with(|| cx.focus_handle().tab_stop(true));
                continue;
            }
            let current = self.values.int(control.id);
            let values: Vec<i32> = match control.kind {
                Kind::Choice { options } => options.values().collect(),
                Kind::Dynamic { options } => options(cx, current).iter().map(|(_, v)| *v).collect(),
                _ => continue,
            };
            for value in values {
                self.choice_focus
                    .entry((control.id, value))
                    .or_insert_with(|| cx.focus_handle().tab_stop(true));
            }
        }
        for (id, values) in radio_values {
            self.radio_groups.entry(id).or_default().values = values.into();
        }
    }

    /// Makes the color pickers show the colors of the values (a change of another control may have
    /// set them, such as the choice of a color item).
    fn sync_pickers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (id, picker) in &self.pickers {
            let wanted = self.values.int(id);
            let shown = picker.read(cx).value().map(colorref_of);
            if shown != Some(wanted) {
                picker.update(cx, |state, cx| state.set_value(hsla_of(wanted), window, cx));
            }
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let handled = match key {
            "escape" => {
                self.cancel(window, cx);
                true
            }
            "enter" if !modifiers.alt => {
                self.ok(window, cx);
                true
            }
            "tab" if modifiers.control => {
                self.step_page(!modifiers.shift, cx);
                true
            }
            "pagedown" if modifiers.control => {
                self.step_page(true, cx);
                true
            }
            "pageup" if modifiers.control => {
                self.step_page(false, cx);
                true
            }
            "up" | "down" if !modifiers.modified() => self.step_list(key == "down", window, cx),
            _ => letter_of(event).is_some_and(|letter| self.use_access_key(letter, window, cx)),
        };
        if handled {
            cx.stop_propagation();
        }
    }

    // ---- drawing ----

    fn element_id(control: &Control) -> ElementId {
        let (id, value) = control.element_id();
        ElementId::from(SharedString::from(format!("cs-{id}-{value}")))
    }

    fn not_available_note() -> impl IntoElement {
        text_block(NOT_AVAILABLE.text())
            .min_w_0()
            .text_size(px(11.))
            .text_color(rgb(MUTED))
    }

    /// The place of a control in the page, with a name for the tests.
    fn place(control: &Control, place: Div) -> Div {
        let (id, value) = control.element_id();
        place.debug_selector(move || format!("cs-place-{id}-{value}"))
    }

    /// The place of a control that has its label inside (a check box, a radio button, a push
    /// button), with the note after it: the note goes onto the next line when both do not fit.
    fn place_with_note(control: &Control) -> Div {
        Self::place(control, h_flex().gap_2().items_center().flex_wrap())
    }

    /// The group of radio buttons that the radio control belongs to (the radio controls of the
    /// page that share its id, in the order they are drawn in), and the position of the control
    /// in it.
    ///
    /// `None` when the page was not prepared for it (`ensure_choice_focus` makes every group
    /// before the page is drawn, so a debug build stops here): the button is then drawn alone.
    fn radio_group(&self, control: &Control, cx: &mut Context<Self>) -> Option<(Group, usize)> {
        let id = control.id;
        let set = self.radio_groups.get(id);
        debug_assert!(
            set.is_some(),
            "the group {id} was not made before the drawing"
        );
        let set = set?.clone();
        let Kind::Radio { value } = control.kind else {
            return None;
        };
        let here = set.index_of(value)?;
        let selected = set.index_of(self.values.int(id));
        let values = set.values;
        let group = Group::new(
            &set.ring,
            values.len(),
            selected,
            Rc::new(cx.listener(move |this, index: &usize, _, cx| {
                if let Some(value) = values.get(*index) {
                    this.set_int(id, *value, cx);
                }
            })),
        );
        Some((group, here))
    }

    fn control_element(
        &self,
        control: &Control,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let usable = self.is_usable(control);
        let (label, _) = parse_label(control.label.text());
        let name = control.accessible_name();
        let id = control.id;
        let note = (!control.live).then(Self::not_available_note);
        match control.kind {
            Kind::Check => Self::place_with_note(control)
                .child(
                    Checkbox::new(Self::element_id(control))
                        .min_w_0()
                        .whole_label(label)
                        .accessibility_label(name)
                        .checked(self.values.bool(id))
                        .disabled(!usable)
                        .aria_disabled(!usable)
                        .on_click(cx.listener(move |this, on: &bool, _, cx| {
                            this.set_bool(id, *on, cx);
                        })),
                )
                .children(note)
                .into_any_element(),
            Kind::Radio { value } => {
                let checked = self.values.int(id) == value;
                let button = match self.radio_group(control, cx) {
                    Some((group, index)) => group
                        .radio(index, Self::element_id(control), usable, |radio| {
                            radio
                                .child(radio_label(label, usable, cx))
                                .accessibility_label(name)
                                .checked(checked)
                        })
                        .into_any_element(),
                    // no group to move in: the button chooses itself, as a plain radio button
                    None => Radio::new(Self::element_id(control))
                        .child(radio_label(label, usable, cx))
                        .accessibility_label(name)
                        .checked(checked)
                        .disabled(!usable)
                        .aria_disabled(!usable)
                        .on_click(cx.listener(move |this, _: &bool, _, cx| {
                            this.set_int(id, value, cx);
                        }))
                        .into_any_element(),
                };
                Self::place_with_note(control)
                    // the place of the button, for the tests that click it
                    .child(
                        div()
                            .min_w_0()
                            .debug_selector(move || format!("cs-{id}-{value}"))
                            .child(button),
                    )
                    .children(note)
                    .into_any_element()
            }
            Kind::List { options } => {
                let current = self.values.int(id);
                let rows = options.iter().map(|(text, value)| {
                    let text = text.text();
                    semantics::list_option(
                        div().id(Self::element_id(&Control {
                            kind: Kind::Radio { value },
                            ..*control
                        })),
                        &plain_name(text),
                        current == value,
                    )
                    .px_2()
                    .min_h(px(20.))
                    .line_height(px(20.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .when(current == value, |d| {
                        d.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff))
                    })
                    .child(text_block(text).min_w_0())
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.set_int(id, value, cx);
                        },
                    ))
                });
                Self::place(control, v_flex())
                    .gap_1()
                    .when(!label.is_empty(), |this| this.child(text_block(label)))
                    .child(
                        semantics::list_box(div().id(Self::element_id(control)), &name)
                            .when_some(self.list_focus.get(id).filter(|_| usable), |d, focus| {
                                d.track_focus(focus)
                            })
                            .focus(|style| style.border_color(rgb(SELECTED_BG)))
                            .h(px(150.))
                            .overflow_y_scroll()
                            .bg(rgb(0xffffff))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .children(rows),
                    )
                    .into_any_element()
            }
            Kind::Color => {
                let chooser = match self.pickers.get(id) {
                    Some(picker) if usable => ColorPicker::new(picker)
                        .accessibility_label(name.clone())
                        .into_any_element(),
                    _ => div()
                        .w(px(25.))
                        .h(px(14.))
                        .border_1()
                        .border_color(rgb(BORDER))
                        .bg(rgb_of(self.values.int(id)))
                        .into_any_element(),
                };
                semantics::named_group(
                    Self::place(control, h_flex()).id(SharedString::from(format!("cs-{id}-color"))),
                    Role::Group,
                    name,
                )
                .gap_2()
                .items_center()
                .when(!label.is_empty(), |this| {
                    this.child(text_block(label).min_w_0())
                })
                .child(chooser)
                .children(note)
                .into_any_element()
            }
            Kind::Choice { .. } | Kind::Dynamic { .. } => {
                let current = self.values.int(id);
                let options: Vec<(SharedString, i32)> = match control.kind {
                    Kind::Dynamic { options } => options(cx, current)
                        .into_iter()
                        .map(|(text, value)| (SharedString::from(text), value))
                        .collect(),
                    Kind::Choice { options } => options
                        .iter()
                        .map(|(text, value)| (SharedString::from(text.text()), value))
                        .collect(),
                    _ => Vec::new(),
                };
                let choices = options.into_iter().map(|(text, value)| {
                    let name = text.clone();
                    let button = Button::new(Self::element_id(&Control {
                        kind: Kind::Radio { value },
                        ..*control
                    }))
                    .label(text)
                    .selected(current == value)
                    // The element around it is the radio button of the group for assistive
                    // technology (`semantics::choice`).
                    .role(gpui_component::RoleOverride::Presentational)
                    .disabled(!usable)
                    // The element around it is the tab stop and has the focus
                    .tab_stop(false)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_int(id, value, cx)));
                    let wrapper = semantics::choice(
                        div().id(SharedString::from(format!("cs-{id}-choice-{value}"))),
                        &name,
                        current == value,
                        usable,
                        cx.listener(move |this, _, _, cx| this.set_int(id, value, cx)),
                    )
                    .debug_selector(move || format!("cs-button-{id}-{value}"))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .rounded_md();
                    // A choice that cannot be used is no tab stop and takes no focus
                    match self.choice_focus.get(&(id, value)).filter(|_| usable) {
                        Some(focus) => wrapper
                            .track_focus(focus)
                            .focus(|style| style.border_color(rgb(SELECTED_BG)))
                            // Space and Enter choose it, as they press the button
                            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                                if matches!(event.keystroke.key.as_str(), "space" | "enter") {
                                    this.set_int(id, value, cx);
                                    cx.stop_propagation();
                                }
                            }))
                            .child(button)
                            .into_any_element(),
                        None => wrapper.child(button).into_any_element(),
                    }
                });
                Self::place(control, v_flex())
                    .gap_1()
                    .when(!label.is_empty(), |this| this.child(text_block(label)))
                    .child(
                        semantics::named_group(
                            h_flex().id(SharedString::from(format!("cs-{id}-choices"))),
                            Role::RadioGroup,
                            name,
                        )
                        .gap_1()
                        .items_center()
                        .flex_wrap()
                        .children(choices)
                        .children(note),
                    )
                    .into_any_element()
            }
            Kind::Number { .. } | Kind::Text => {
                let Some(input) = self.inputs.get(id) else {
                    return div().into_any_element();
                };
                let wide = matches!(control.kind, Kind::Text);
                let field = div()
                    .when(wide, |d| d.flex_1().min_w(px(160.)))
                    .when(!wide, |d| d.w(px(80.)))
                    .child(Input::new(input).aria_label(name.clone()).disabled(!usable));
                // The up-down control of Sakura's number box (`IDC_SPIN_*`), with its Up and
                // Down keys.
                let field = match control.spin {
                    Some(range) => crate::spin::spin_box(
                        format!("cs-{id}-spin"),
                        input,
                        &name,
                        range,
                        usable,
                        field,
                        window,
                        cx,
                    )
                    .into_any_element(),
                    None => field.into_any_element(),
                };
                Self::place(control, v_flex())
                    .gap_1()
                    .when(!label.is_empty(), |this| this.child(text_block(label)))
                    .child(h_flex().gap_2().items_center().child(field).children(note))
                    .into_any_element()
            }
            Kind::Table { spec } => self.table_element(control, spec, usable, cx),
            Kind::Button { run } => Self::place_with_note(control)
                .child(
                    Button::new(Self::element_id(control))
                        .debug_selector(move || format!("cs-button-{id}-0"))
                        .label(label)
                        .accessibility_label(name)
                        .disabled(!usable)
                        .on_click(cx.listener(move |this, _, window, cx| run(this, window, cx))),
                )
                .children(note)
                .into_any_element(),
            // A list of numbers is drawn by the `Item::Custom` that edits it.
            Kind::Numbers { .. } | Kind::Font { .. } => div().into_any_element(),
        }
    }

    /// An editable list: the rows with their headings, the edit boxes of the columns under them,
    /// and the buttons beside them (the moves above, the changes below, as `IDD_PROP_FNAME`).
    fn table_element(
        &self,
        control: &Control,
        spec: &'static table::TableSpec,
        usable: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = control.id;
        let (label, _) = parse_label(control.label.text());
        let name = control.accessible_name();
        let selected = self.selected_row(id);
        let widths = spec.widths(px(8.), cx);
        let heading =
            semantics::header_row(h_flex().id(SharedString::from(format!("cs-{id}-head"))))
                .bg(rgb(0xe6e6e6))
                .border_b_1()
                .border_color(rgb(BORDER))
                .children(spec.columns.iter().enumerate().map(|(column, c)| {
                    let cell = semantics::column_header(
                        div().id(SharedString::from(format!("cs-{id}-head-{column}"))),
                        c.title.text(),
                        column,
                    );
                    widths[column].of(cell).px_2().child(c.title.text())
                }));
        let rows: Vec<AnyElement> =
            self.values
                .rows(id)
                .iter()
                .enumerate()
                .map(|(index, row)| {
                    let texts: Vec<&str> = row
                        .iter()
                        .enumerate()
                        .map(|(column, value)| control.cell_text(column, value))
                        .collect();
                    semantics::table_row(
                        h_flex().id(SharedString::from(format!("cs-{id}-row-{index}"))),
                        &texts,
                        index,
                        selected == Some(index),
                    )
                    .debug_selector(move || format!("cs-{id}-row-{index}"))
                    // a longer text takes a second line, also in a list that scrolls
                    .flex_none()
                    .min_h(px(20.))
                    .line_height(px(20.))
                    .items_center()
                    .cursor_pointer()
                    .when(selected == Some(index), |d| {
                        d.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff))
                    })
                    .children(spec.columns.iter().zip(texts).enumerate().map(
                        |(column, (c, text))| {
                            let cell = semantics::cell(
                                div().id(SharedString::from(format!(
                                    "cs-{id}-row-{index}-{column}"
                                ))),
                                text,
                                c.title.text(),
                                column,
                            );
                            widths[column]
                                .of(cell)
                                .px_2()
                                .text_ellipsis()
                                .line_clamp(2)
                                .child(text.to_owned())
                        },
                    ))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.select_row(id, index, window, cx);
                    }))
                    .into_any_element()
                })
                .collect();
        let label_width = spec
            .columns
            .iter()
            .map(|c| widest_word(&parse_label(c.edit_label.text()).0, FONT_SIZE, cx))
            .fold(px(90.), gpui::Pixels::max);
        let edits = spec.columns.iter().enumerate().filter_map(|(column, c)| {
            let input = self.table_inputs.get(&(id, column))?;
            Some(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(label_width)
                            .child(parse_label(c.edit_label.text()).0),
                    )
                    .child(
                        div().flex_1().child(
                            Input::new(input)
                                .aria_label(plain_name(c.edit_label.text()))
                                .disabled(!usable),
                        ),
                    ),
            )
        });
        let button = |op: Op, cx: &mut Context<Self>| {
            Button::new(SharedString::from(format!("cs-{id}-{op:?}")))
                .label(parse_label(op.label().text()).0)
                .disabled(!usable)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.table_op(id, op, window, cx);
                }))
        };
        let (moves, changes): (Vec<Op>, Vec<Op>) = Op::ALL
            .into_iter()
            .filter(|op| spec.ops.contains(op))
            .partition(|op| matches!(op, Op::Top | Op::Up | Op::Down | Op::Last));
        let moves: Vec<Button> = moves.into_iter().map(|op| button(op, cx)).collect();
        let changes: Vec<Button> = changes.into_iter().map(|op| button(op, cx)).collect();
        Self::place(control, v_flex())
            .gap_1()
            .when(!label.is_empty(), |this| this.child(text_block(label)))
            .child(
                h_flex()
                    .gap_2()
                    .items_start()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(
                                semantics::table(
                                    v_flex().id(Self::element_id(control)),
                                    &name,
                                    self.values.rows(id).len(),
                                    spec.columns.len(),
                                )
                                .h(px(150.))
                                .bg(rgb(0xffffff))
                                .border_1()
                                .border_color(rgb(BORDER))
                                .child(heading)
                                .child(
                                    v_flex()
                                        .id(SharedString::from(format!("cs-{id}-rows")))
                                        .flex_1()
                                        .overflow_y_scroll()
                                        .children(rows),
                                ),
                            )
                            .children(edits),
                    )
                    .child(
                        v_flex()
                            .gap_3()
                            .child(v_flex().gap_1().children(moves))
                            .child(v_flex().gap_1().children(changes)),
                    ),
            )
            .children((!control.live).then(Self::not_available_note))
            .into_any_element()
    }

    fn item_element(&self, item: &Item, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match item {
            Item::Control(control) => self.control_element(control, window, cx),
            Item::Label(text) => text_block(parse_label(text.text()).0)
                .text_color(rgb(MUTED))
                .into_any_element(),
            Item::Custom(draw) => draw(self, cx),
            Item::Hidden(_) => div().into_any_element(),
            Item::Group(title, items) => {
                let children: Vec<AnyElement> = items
                    .iter()
                    .map(|item| self.item_element(item, window, cx))
                    .collect();
                semantics::group(
                    v_flex().id(SharedString::from(format!("cs-group-{:p}", items.as_ptr()))),
                    &plain_name(title.text()),
                )
                .debug_selector(|| format!("cs-group-{}", parse_label(title.text()).0))
                .gap_1()
                .p_2()
                .border_1()
                .border_color(rgb(BORDER))
                .rounded_md()
                .child(text_block(parse_label(title.text()).0).font_weight(gpui::FontWeight::BOLD))
                .children(children)
                .into_any_element()
            }
            Item::Columns(columns) => {
                let columns: Vec<AnyElement> = columns
                    .iter()
                    .map(|column| {
                        let children: Vec<AnyElement> = column
                            .iter()
                            .map(|item| self.item_element(item, window, cx))
                            .collect();
                        v_flex()
                            .flex_1()
                            // equal parts, also when the longest line of a column is wider
                            .min_w_0()
                            .gap_2()
                            .children(children)
                            .into_any_element()
                    })
                    .collect();
                h_flex()
                    .gap_3()
                    .items_start()
                    .children(columns)
                    .into_any_element()
            }
            Item::Row(items) => {
                // an item that is wider than the row has a line of its own and wraps in it
                let children: Vec<Div> = items
                    .iter()
                    .map(|item| div().min_w_0().child(self.item_element(item, window, cx)))
                    .collect();
                h_flex()
                    .gap_3()
                    .items_center()
                    .flex_wrap()
                    .children(children)
                    .into_any_element()
            }
        }
    }

    fn page_element(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.pages[self.page].items.as_deref() {
            Some(items) => {
                let children: Vec<AnyElement> = items
                    .iter()
                    .map(|item| self.item_element(item, window, cx))
                    .collect();
                v_flex().gap_2().children(children).into_any_element()
            }
            None => div()
                .text_color(rgb(MUTED))
                .child(tr!(
                    "settings-page-not-available",
                    page = self.pages[self.page].title.text()
                ))
                .into_any_element(),
        }
    }
}

/// A text of a page. It wraps where it is wider than its place. In a row (`h_flex`) it needs
/// `min_w_0` for that: without it, an item of a row is as wide as its longest line.
fn text_block(text: impl Into<SharedString>) -> Div {
    let text = text.into();
    let name = text.clone();
    div()
        .debug_selector(move || format!("cs-text-{name}"))
        .child(text)
}

/// The label of a radio button, given to `Radio` as a child in place of its `label`: `Radio` of
/// gpui-component 0.7.2 lays the label out as wide as the whole button and lets it be no narrower
/// than its longest line, so a long one ran out of the button by the width of the circle
/// (`Checkbox` hides the overflow of its label, and so has no such limit). A grid with one column
/// of a fraction has no smallest width of its own, and is as wide as the text where there is room.
fn radio_label(label: String, usable: bool, cx: &App) -> Div {
    div()
        .grid()
        .grid_cols(1)
        // as `Radio` draws its label
        .when(!usable, |this| {
            this.text_color(gpui_component::Theme::global(cx).muted_foreground)
        })
        .child(text_block(label))
}

impl Focusable for CommonSettingsDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// A group of radio buttons of a page: the focus of its buttons and the value of each.
#[derive(Clone, Default)]
pub(super) struct RadioSet {
    pub(super) ring: Ring,
    values: Rc<[i32]>,
}

impl RadioSet {
    /// The position of the button of `value` in the group: the one place that maps a value to
    /// a button, for the drawing and the access keys alike.
    fn index_of(&self, value: i32) -> Option<usize> {
        self.values.iter().position(|v| *v == value)
    }
}

impl Render for CommonSettingsDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused {
            self.focused = true;
            window.focus(&self.focus, cx);
        }
        self.sync_pickers(window, cx);
        self.ensure_choice_focus(cx);
        self.scale_factor = window.scale_factor();
        // The name of the shown page stays in sight: at the opening too, which may be on a remembered page. After the
        // drawing, as GPUI scrolls to an item with the height that the list had at the drawing before.
        if self.window_size != window.viewport_size() {
            self.window_size = window.viewport_size();
            cx.defer_in(window, |this, _, cx| {
                this.pages_scroll.scroll_to_item(this.page);
                cx.notify();
            });
        }
        let ui_font = gpui_component::Theme::global(cx).font_family.clone();
        let list_width = self.list_width(&ui_font, cx);
        let pages: Vec<AnyElement> = self
            .pages
            .iter()
            .enumerate()
            .map(|(index, page)| {
                let selected = index == self.page;
                semantics::page_tab(
                    div().id(SharedString::from(format!("cs-page-{index}"))),
                    page.title.text(),
                    selected,
                    index,
                )
                .flex_none()
                .px(PAGE_NAME_PADDING)
                // the names of all the pages are in sight in a window of the usual height
                .py_0p5()
                .cursor_pointer()
                .when(selected, |d| {
                    d.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff))
                })
                .child(page.title.text())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.select_index(index, cx);
                }))
                .into_any_element()
            })
            .collect();
        let body = self.page_element(window, cx);
        let dialog_name = match self.target {
            Target::Common => tr!("settings-dialog-common"),
            Target::Type(_) => tr!("settings-dialog-type"),
        };
        semantics::dialog(div().id("common-settings"), dialog_name)
            .key_context("CommonSettings")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xf0f0f0))
            .text_color(rgb(TEXT))
            .text_size(FONT_SIZE)
            .font_family(ui_font)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    // `h_flex` centers its children. The body takes the whole height instead, so
                    // that a page taller than the window scrolls from its top: centered, it was as
                    // tall as the page and cut at the top and the bottom, with nothing to scroll.
                    .items_stretch()
                    .child(
                        // the list with its scroll bar, as the body below
                        div()
                            .relative()
                            .flex_none()
                            .w(list_width)
                            .min_h_0()
                            .border_r_1()
                            .border_color(rgb(BORDER))
                            .bg(rgb(0xe6e6e6))
                            .child(
                                semantics::page_list(v_flex().id("cs-pages"), self.pages.len())
                                    .debug_selector(|| "cs-pages".to_owned())
                                    .size_full()
                                    .py_2()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.pages_scroll)
                                    .children(pages),
                            )
                            .child(div().absolute().inset_0().child(
                                Scrollbar::vertical(&self.pages_scroll).mode(ScrollbarMode::Always),
                            )),
                    )
                    .child(
                        // The scroll bar is a sibling of the scrolling body, not its child: inside
                        // it, the bar's overlay itself made a page that fits overflow by its padding.
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .child(
                                semantics::page_panel(
                                    div().id("cs-body"),
                                    self.pages[self.page].title.text(),
                                )
                                .debug_selector(|| "cs-body".to_owned())
                                .size_full()
                                .p_3()
                                .overflow_y_scroll()
                                .track_scroll(&self.body_scroll)
                                .child(body),
                            )
                            // A page taller than the window scrolls; the bar shows that more is
                            // below (Sakura's pages fit without scrolling). It is always drawn
                            // while the page overflows: the default fades out when idle.
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .debug_selector(|| "cs-scrollbar".to_owned())
                                    .child(
                                        Scrollbar::vertical(&self.body_scroll)
                                            .mode(ScrollbarMode::Always),
                                    ),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .p_3()
                    .justify_end()
                    .flex_wrap()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(
                        Button::new("cs-ok")
                            .label(tr!("common-button-ok"))
                            .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx))),
                    )
                    .child(
                        Button::new("cs-cancel")
                            .label(tr!("common-button-cancel"))
                            .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx))),
                    )
                    .child(
                        // the page of the help for the page of the sheet that is shown
                        // (`PSN_HELP` of each page of `CPropCommon`)
                        Button::new("cs-help")
                            .label(tr!("common-button-help"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                // the sheet of a document type has its own pages (no table yet)
                                let target = match this.target {
                                    Target::Type(_) => "type-settings-window/index.md",
                                    Target::Common => {
                                        let page = Page::ALL
                                            .get(this.page)
                                            .copied()
                                            .unwrap_or(Page::General);
                                        crate::support::help::common_settings_page(page)
                                            .unwrap_or("common-settings/index.md")
                                    }
                                };
                                crate::support::help::open_page(cx, target, None);
                            })),
                    ),
            )
    }
}
