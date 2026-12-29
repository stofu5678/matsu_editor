//! The list of document types: the dialog of `F_TYPE_LIST` (タイプ別設定一覧).
//!
//! Sakura: `Command_TYPE_LIST` (`sakura_core/cmd/CViewCommander_Settings.cpp`) shows
//! `CDlgTypeList` (`sakura_core/typeprop/CDlgTypeList.cpp`): a list of the types, each as
//! `名前 ( 拡張子 )` (just the name when the type has no extensions), the current type selected.
//! 一時適用 (or a double click) applies the selected type to this document with `F_CHANGETYPE`.
//! 設定変更 (the default button, so Enter; `IDOK`) opens the type settings of the selected type
//! (`OpenPropertySheetTypes`, `crate::type_settings`).
//!
//! The buttons that change the list are 追加 (`AddType`), 複製 (`CopyType`), 削除 (`DelType`), ↑ and ↓
//! (`UpType`, `DownType`), 初期化 (`InitializeType`), and インポート and エクスポート (`Import`, `Export`,
//! in `transfer`). The list stays open after each of them, with the type they made or moved selected.
//! Whether a button works for the selected type is `LBN_SELCHANGE` of `DispatchEvent`: ↑ from the
//! third type on, ↓ for every type but 基本 and the last, 削除 for every type but 基本; 追加 and
//! 複製 while there are less than 60 types (`SetData`).
//!
//! The file association (the two check boxes and `AlertFileAssociation`, which write to the
//! registry of Windows) is in `list_assoc`; only Windows shows it.
//!
//! Drawn over the editor view, like the window list: the dialog of Sakura is a Windows dialog.

use crate::access_keys::{Entry, Found, OnAccessKey as _, pick};
use crate::dialog_focus::KeepTabInside as _;
use crate::display_language::LanguageChange;
use crate::scroll_row::{show_range, show_row};
use crate::support::help::OnHelpKey as _;
use gpui::{
    App, AppContext as _, ClickEvent, Context, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, ScrollHandle, StatefulInteractiveElement,
    Styled, Subscription, WeakEntity, Window, div, px, rgb, rgba,
};
use matsu_config::settings::TypeSettings;
use matsu_i18n::tr;

use super::transfer::Ascertain;
use crate::view::EditorView;

/// `IDC_BUTTON_HELP`: `CDlgTypeList` opens the page of `F_TYPE_LIST`; so does the question of the
/// import (`CDlgTypeAscertain`: a topic of the same help). The dialog stays.
pub(super) fn open_help(cx: &mut gpui::App) {
    crate::support::help::open_function_page(cx, "F_TYPE_LIST");
}

/// The line of a type in the list (`CDlgTypeList::SetData`).
pub(crate) fn label(t: &TypeSettings) -> String {
    if t.type_exts.is_empty() {
        t.type_name.clone()
    } else {
        format!("{} ( {} )", t.type_name, t.type_exts)
    }
}

/// The labels that show an access key (`IDD_TYPELIST`: `sakura_core/sakura_rc.rc`).
pub(super) mod labels {
    use matsu_i18n::{Key, key};

    pub(in crate::doc_types) const SETTINGS: Key = key!("windows-type-list-settings");
    pub(in crate::doc_types) const APPLY: Key = key!("windows-type-list-apply");
    pub(in crate::doc_types) const CANCEL: Key = key!("common-button-cancel");
    pub(in crate::doc_types) const IMPORT: Key = key!("windows-type-list-import");
    pub(in crate::doc_types) const EXPORT: Key = key!("windows-type-list-export");
    pub(in crate::doc_types) const RESET: Key = key!("windows-type-list-reset");
    pub(in crate::doc_types) const COPY: Key = key!("windows-type-list-copy");
    // An arrow is the same in every language.
    pub(in crate::doc_types) const UP: &str = "↑(U)";
    pub(in crate::doc_types) const DOWN: &str = "↓(O)";
    pub(in crate::doc_types) const ADD: Key = key!("windows-type-list-add");
    pub(in crate::doc_types) const DELETE: Key = key!("windows-type-list-delete");
    pub(in crate::doc_types) const HELP: Key = key!("common-button-help");
}

/// What an access key does in the dialog.
#[derive(Clone, Copy)]
enum Use {
    Settings,
    Apply,
    Cancel,
    Import,
    Export,
    Reset,
    Copy,
    Up,
    Down,
    Add,
    Delete,
    /// ヘルプ(H): the page of the dialog.
    Help,
}

pub(crate) struct TypeList {
    pub(super) view: WeakEntity<EditorView>,
    pub(super) labels: Vec<String>,
    pub(super) selected: usize,
    pub(super) focus: FocusHandle,
    pub(super) scroll: ScrollHandle,
    /// The scrolling of the whole panel, in a window that is too low for it.
    pub(super) panel_scroll: ScrollHandle,
    /// The selected row is to be brought into view once the state of now has been drawn.
    show_selected: bool,
    /// The question of the import (`CDlgTypeAscertain`), while it is open.
    pub(super) ascertain: Option<Ascertain>,
    /// What the association check boxes show for the selected type (`m_bExtRMenu`,
    /// `m_bExtDblClick`); `None` where this OS has no association. See `list_assoc`.
    pub(super) association: Option<super::list_assoc::Shown>,
    /// Where the association is read and written.
    pub(super) backend: std::sync::Arc<dyn super::list_assoc::Backend>,
    /// The write of an association that runs in the background; dropping the list drops it.
    pub(super) write_task: Option<gpui::Task<()>>,
    /// The focus of the two check boxes (tab stops while they are not grey).
    pub(super) menu_focus: FocusHandle,
    pub(super) default_focus: FocusHandle,
    /// Whether the warning before the first change of an association was answered with はい
    /// (`m_bAlertFileAssociation`, negated).
    pub(super) alerted: bool,
    _follow_language: Subscription,
}

impl TypeList {
    fn new(
        view: WeakEntity<EditorView>,
        labels: Vec<String>,
        current: usize,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut list = Self {
            view,
            selected: current.min(labels.len().saturating_sub(1)),
            labels,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            panel_scroll: ScrollHandle::new(),
            show_selected: true,
            ascertain: None,
            association: None,
            backend: std::sync::Arc::new(super::list_assoc::System),
            write_task: None,
            menu_focus: cx.focus_handle().tab_stop(true),
            default_focus: cx.focus_handle().tab_stop(true),
            alerted: false,
            _follow_language: cx.observe_global::<LanguageChange>(Self::follow_language),
        };
        list.read_association(cx);
        list
    }

    /// Closes the list and gives the focus back to the editor.
    pub(super) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.view.clone();
        view.update(cx, |view, cx| {
            view.doc_type.list = None;
            window.focus(&view.focus_handle, cx);
            cx.notify();
        })
        .ok();
    }

    /// 設定変更 (`IDOK`): closes the list and opens the type settings of the selected type, once
    /// the click or the key has ended (the sheet looks at the window's view).
    pub(super) fn change_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let index = self.selected;
        let opener = window.window_handle();
        self.close(window, cx);
        window.defer(cx, move |_, app| {
            crate::type_settings::open(app, index, None, Some(opener));
        });
    }

    /// 一時適用: `F_CHANGETYPE` with the selected type (the argument is the number, 1 origin).
    pub(super) fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let number = i64::try_from(self.selected + 1).unwrap_or(0);
        let view = self.view.clone();
        view.update(cx, |view, cx| {
            view.doc_type.list = None;
            window.focus(&view.focus_handle, cx);
            if view.change_type(number, cx) {
                view.run_auto_macro(crate::macros::Auto::TypeChanged, None, window, cx);
            }
            cx.notify();
        })
        .ok();
    }

    /// Alt with the access key of a button (`IsDialogMessage`): presses it. A button that is grey
    /// for the selected type is not pressed. Returns whether the letter was one of the dialog's.
    pub(super) fn use_access_key(
        &mut self,
        letter: char,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let entries = [
            Entry::labelled(labels::SETTINGS.text(), true, Use::Settings),
            Entry::labelled(labels::APPLY.text(), true, Use::Apply),
            Entry::labelled(labels::CANCEL.text(), true, Use::Cancel),
            Entry::labelled(labels::IMPORT.text(), true, Use::Import),
            Entry::labelled(labels::EXPORT.text(), true, Use::Export),
            Entry::labelled(labels::RESET.text(), true, Use::Reset),
            Entry::labelled(labels::COPY.text(), self.has_room(), Use::Copy),
            Entry::labelled(labels::UP, self.can_move_up(), Use::Up),
            Entry::labelled(labels::DOWN, self.can_move_down(), Use::Down),
            Entry::labelled(labels::ADD.text(), self.has_room(), Use::Add),
            Entry::labelled(labels::DELETE.text(), self.can_delete(), Use::Delete),
            Entry::labelled(labels::HELP.text(), true, Use::Help),
        ];
        match pick(letter, &entries) {
            Found::Nothing => return false,
            Found::Several => {}
            Found::One(Use::Settings) => self.change_settings(window, cx),
            Found::One(Use::Apply) => self.apply(window, cx),
            Found::One(Use::Cancel) => self.close(window, cx),
            Found::One(Use::Import) => self.import(window, cx),
            Found::One(Use::Export) => self.export(window, cx),
            Found::One(Use::Reset) => self.reset(window, cx),
            Found::One(Use::Copy) => self.copy(window, cx),
            Found::One(Use::Up) => self.move_selected(true, window, cx),
            Found::One(Use::Down) => self.move_selected(false, window, cx),
            Found::One(Use::Add) => self.add(window, cx),
            Found::One(Use::Delete) => self.delete(window, cx),
            Found::One(Use::Help) => open_help(cx),
        }
        true
    }

    pub(super) fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.ascertain.is_some() {
            self.on_ascertain_key(event, window, cx);
            return;
        }
        let last = self.labels.len().saturating_sub(1);
        match event.keystroke.key.as_str() {
            "escape" => self.close(window, cx),
            "enter" => self.change_settings(window, cx),
            "up" => self.selected = self.selected.saturating_sub(1),
            "down" => self.selected = (self.selected + 1).min(last),
            "pageup" => self.selected = self.selected.saturating_sub(10),
            "pagedown" => self.selected = (self.selected + 10).min(last),
            "home" => self.selected = 0,
            "end" => self.selected = last,
            _ => return,
        }
        self.read_association(cx);
        self.show_selected();
        cx.stop_propagation();
        cx.notify();
    }

    /// Asks for the selected row to be in view. That is done after the next frame ([`Self::scroll_to_selected`]), which
    /// is the first one that has the places of the new state: a new row, or a note of another height under the list.
    pub(super) fn show_selected(&mut self) {
        self.show_selected = true;
    }

    /// Scrolls the list to the selected row, and the panel to the row in the list, by the places of the frame that was
    /// just drawn. Returns whether anything moved.
    fn scroll_to_selected(&self) -> bool {
        let moved = show_row(&self.scroll, self.selected);
        let (Some(middle), Some(first), Some(row)) = (
            self.panel_scroll.bounds_for_item(MIDDLE_ITEM),
            self.scroll.bounds_for_item(0),
            self.scroll.bounds_for_item(self.selected),
        ) else {
            // no types, or a question is shown in place of the list
            return moved;
        };
        // The list starts under the border of its box, at the top of the middle part. The scrolling of the panel is in
        // none of these places.
        let border = px(1.);
        let top = middle.top() - self.panel_scroll.bounds().top()
            + border
            + (row.top() - first.top())
            + self.scroll.offset().y;
        // with a border on both sides: that of the box or, at the edge, that of the panel
        let bottom = top + row.size.height + border;
        show_range(&self.panel_scroll, top - border, bottom) || moved
    }
}

impl Focusable for TypeList {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

pub(super) const TEXT: u32 = 0x222222;
pub(super) const SELECTED_BG: u32 = 0x2f6fd0;

/// The column of buttons beside the list: twelve buttons and a space, with a gap between each two.
const SIDE_BUTTON: f32 = 28.;
const SIDE_SPACE: f32 = 10.;
const SIDE_GAP: f32 = 4.;
const SIDE_HEIGHT: f32 = 12. * (SIDE_BUTTON + SIDE_GAP) + SIDE_SPACE;
/// The child of the panel that has the list and the buttons.
const MIDDLE_ITEM: usize = 2;

impl Render for TypeList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        if self.ascertain.is_some() {
            return self.render_ascertain(window, cx).into_any_element();
        }
        if std::mem::take(&mut self.show_selected) {
            // called at the start of the next frame, when this one has been drawn
            cx.on_next_frame(window, |this, _, cx| {
                if this.scroll_to_selected() {
                    cx.notify();
                }
            });
        }
        let items: Vec<_> = self
            .labels
            .iter()
            .enumerate()
            .map(|(i, text)| {
                let mut item =
                    crate::a11y::list_row(div().id(("type", i)), text, i == self.selected)
                        .px_2()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .cursor_pointer();
                if i == self.selected {
                    item = item.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff));
                }
                item.child(text.clone()).on_click(cx.listener(
                    move |this, event: &ClickEvent, window, cx| {
                        this.selected = i;
                        this.read_association(cx);
                        // A double click is 一時適用 (`OnLbnDblclk`).
                        if event.click_count() >= 2 {
                            this.apply(window, cx);
                        }
                        cx.notify();
                    },
                ))
            })
            .collect();
        let association = self.render_association(cx);
        let (has_room, can_up, can_down, can_delete) = (
            self.has_room(),
            self.can_move_up(),
            self.can_move_down(),
            self.can_delete(),
        );
        let rows = div()
            .id("type-list-rows")
            .role(gpui::Role::ListBox)
            .aria_label(tr!("windows-type-list-name"))
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(items);
        let button = |id: &'static str, text: &'static str| {
            crate::a11y::button(div().id(id), text)
                .px_4()
                .h(px(SIDE_BUTTON))
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(rgb(0xaaaaaa))
                .bg(rgb(0xf4f4f4))
                .cursor_pointer()
                .child(text)
        };
        // A button that does not work for the selected type is grey and says so to a screen reader.
        let grey = |id: &'static str, text: &'static str, enabled: bool| {
            let b = button(id, text);
            if enabled { b } else { b.opacity(0.45) }
        };
        let side =
            div()
                .debug_selector(|| "type-list-side".to_owned())
                .ml_3()
                .w(px(150.))
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(SIDE_GAP))
                .child(
                    button("type-list-settings", labels::SETTINGS.text()).on_click(cx.listener(
                        |this, _: &ClickEvent, window, cx| this.change_settings(window, cx),
                    )),
                )
                .child(button("type-list-apply", labels::APPLY.text()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.apply(window, cx)),
                ))
                .child(button("type-list-cancel", labels::CANCEL.text()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.close(window, cx)),
                ))
                .child(div().h(px(SIDE_SPACE)))
                .child(button("type-list-import", labels::IMPORT.text()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.import(window, cx)),
                ))
                .child(button("type-list-export", labels::EXPORT.text()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.export(window, cx)),
                ))
                .child(
                    button("type-list-help", labels::HELP.text())
                        .on_click(|_: &ClickEvent, _, cx| open_help(cx)),
                )
                .child(button("type-list-reset", labels::RESET.text()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.reset(window, cx)),
                ))
                .child(crate::a11y::disabled(
                    grey("type-list-copy", labels::COPY.text(), has_room).on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| this.copy(window, cx)),
                    ),
                    !has_room,
                ))
                .child(crate::a11y::disabled(
                    grey("type-list-up", labels::UP, can_up).on_click(cx.listener(
                        |this, _: &ClickEvent, window, cx| this.move_selected(true, window, cx),
                    )),
                    !can_up,
                ))
                .child(crate::a11y::disabled(
                    grey("type-list-down", labels::DOWN, can_down).on_click(cx.listener(
                        |this, _: &ClickEvent, window, cx| this.move_selected(false, window, cx),
                    )),
                    !can_down,
                ))
                .child(crate::a11y::disabled(
                    grey("type-list-add", labels::ADD.text(), has_room).on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| this.add(window, cx)),
                    ),
                    !has_room,
                ))
                .child(crate::a11y::disabled(
                    grey("type-list-delete", labels::DELETE.text(), can_delete).on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| this.delete(window, cx)),
                    ),
                    !can_delete,
                ));
        let panel = crate::a11y::dialog(div().id("type-list"), tr!("windows-type-list-title"))
            .aria_description(tr!("windows-type-list-name-choose"))
            // F1: the page of the dialog
            .on_help_key("F_TYPE_LIST")
            .key_context("TypeList")
            .track_focus(&self.focus)
            .keep_tab_inside(&self.focus)
            .on_access_key(move |letter, window, cx| {
                this.update(cx, |list, cx| list.use_access_key(letter, window, cx))
            })
            .on_key_down(cx.listener(Self::on_key_down))
            .min_w(px(480.))
            .max_w(px(760.))
            // The panel is at most as high as the area it is drawn over (the overlay, which has a
            // margin above and below). In a short window the list gives way, down to the height of
            // the buttons beside it; below that the panel scrolls, so that its bottom (the
            // association section and its notes) can always be reached, and `show_selected` keeps the
            // selected row in view. The order of the children is what [`MIDDLE_ITEM`] says.
            .max_h(gpui::relative(1.))
            .overflow_y_scroll()
            .track_scroll(&self.panel_scroll)
            .p_4()
            .flex()
            .flex_col()
            .bg(rgb(0xf0f0f0))
            .border_1()
            .border_color(rgb(0x888888))
            .text_color(rgb(TEXT))
            .text_size(px(14.))
            .child(
                div()
                    .flex_none()
                    .mb_2()
                    .child(tr!("windows-type-list-title")),
            )
            .child(
                div()
                    .flex_none()
                    .mb_1()
                    .child(tr!("windows-type-list-choose")),
            )
            .child(
                div()
                    .debug_selector(|| "type-list-middle".to_owned())
                    .flex_initial()
                    .min_h(px(SIDE_HEIGHT))
                    .flex()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .bg(rgb(0xffffff))
                            .border_1()
                            .border_color(rgb(0xaaaaaa))
                            .child(rows),
                    )
                    .child(side),
            )
            .children(association);
        div()
            .id("type-list-overlay")
            .debug_selector(|| "type-list-overlay".to_owned())
            .py_4()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .flex()
            .bg(rgba(0x00000055))
            .items_center()
            .justify_center()
            .child(panel)
            .into_any_element()
    }
}

/// Shows the list over `view`. A list that is open is closed instead of opening a second one.
pub(crate) fn open(view: &mut EditorView, window: &mut Window, cx: &mut Context<EditorView>) {
    if view.doc_type.list.take().is_some() {
        window.focus(&view.focus_handle, cx);
        cx.notify();
        return;
    }
    let (labels, current) = view.type_labels(cx);
    let weak = cx.weak_entity();
    let list = cx.new(|cx| TypeList::new(weak, labels, current, cx));
    let focus = list.read(cx).focus.clone();
    window.focus(&focus, cx);
    view.doc_type.list = Some(list);
    cx.notify();
}

#[cfg(test)]
mod tests {
    use super::*;
    use matsu_config::settings::DocumentTypes;

    #[test]
    fn a_line_is_the_name_and_the_extensions() {
        let types = DocumentTypes::builtin();
        // 基本 has no extensions.
        assert_eq!(label(types.get(0).unwrap()), "基本");
        assert_eq!(
            label(types.get(1).unwrap()),
            "テキスト ( txt,log,1st,err,ps )"
        );
    }
}
