//! The parts of the page that the dialog does not draw itself: the two drop-down lists, the lists
//! of functions and of the items with the buttons between them, and the check box.

use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
    rgb,
};
use gpui_component::button::Button;
use gpui_component::checkbox::Checkbox;
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{Disableable as _, h_flex, v_flex};
use matsu_config::settings::custom_menu::MAX_CUSTOM_MENU;
use matsu_i18n::tr;

use super::super::super::dialog::CommonSettingsDialog;
use super::super::super::func_lookup::{kind_name, menu_kinds};
use super::super::super::model::{Kind, parse_label};
use super::super::{LIST_MIN_WIDTH, list_text};
use super::{KIND, current_menu, edit_of, function_name, functions_of_kind, menus_of, row_text};
use crate::check_label::WholeLabel as _;

const SELECTED_BG: u32 = 0x2f6fd0;
const LIST_BORDER: u32 = 0xaaaaaa;
const ROW_HEIGHT: f32 = 22.0;

/// 種別 and 選択: the kind of the functions and the menu that is edited.
pub(super) fn choosers(
    dialog: &CommonSettingsDialog,
    cx: &mut Context<CommonSettingsDialog>,
) -> AnyElement {
    let values = dialog.values();
    let kind = values.int(KIND);
    let menus = menus_of(values);
    let menu_name = menus.name(current_menu(values)).unwrap_or_default();

    let weak = cx.entity().downgrade();
    let kind_button = {
        let weak = weak.clone();
        Button::new("custmenu-kind")
            .max_w_full()
            .debug_selector(|| "custmenu-kind".into())
            .label(kind_name(kind))
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, _| {
                menu_kinds().fold(menu, |menu, (name, value)| {
                    let weak = weak.clone();
                    menu.item(PopupMenuItem::new(name).on_click(move |_, _, cx| {
                        weak.update(cx, |this, cx| this.set_int(KIND, value, cx))
                            .ok();
                    }))
                })
            })
    };
    let names: Vec<String> = (0..MAX_CUSTOM_MENU)
        .map(|i| menus.name(i).unwrap_or_default())
        .collect();
    let menu_button = Button::new("custmenu-menu")
        .max_w_full()
        .debug_selector(|| "custmenu-menu".into())
        .label(menu_name)
        .dropdown_caret(true)
        .dropdown_menu(move |menu, _, _| {
            names.iter().enumerate().fold(menu, |menu, (index, name)| {
                let weak = weak.clone();
                menu.item(
                    PopupMenuItem::new(name.clone()).on_click(move |_, window, cx| {
                        weak.update(cx, |this, cx| this.select_menu(index, window, cx))
                            .ok();
                    }),
                )
            })
        });
    h_flex()
        .gap_2()
        .items_center()
        .justify_between()
        // what has no room beside the other is under it
        .flex_wrap()
        .child(
            h_flex()
                .min_w_0()
                .flex_wrap()
                .gap_1()
                .items_center()
                .child(parse_label(tr!("settings-custom-menu-kind")).0)
                .child(div().min_w_0().child(kind_button)),
        )
        .child(
            h_flex()
                .min_w_0()
                .flex_wrap()
                .gap_1()
                .items_center()
                .child(parse_label(tr!("settings-custom-menu-menu")).0)
                .child(div().min_w_0().child(menu_button)),
        )
        .into_any_element()
}

fn row_element(
    id: (&'static str, usize),
    text: gpui::Div,
    selected: bool,
    cx: &mut Context<CommonSettingsDialog>,
    on_click: impl Fn(&mut CommonSettingsDialog, &mut Window, &mut Context<CommonSettingsDialog>)
    + 'static,
) -> AnyElement {
    h_flex()
        .id(id)
        // a long text wraps, and the row is then higher
        .flex_basis(px(ROW_HEIGHT))
        .px_1()
        .items_center()
        .when(selected, |this| {
            this.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff))
        })
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| on_click(this, window, cx)))
        .child(text)
        .into_any_element()
}

fn list_box(id: &'static str, rows: Vec<AnyElement>) -> AnyElement {
    v_flex()
        .id(id)
        .debug_selector(|| id.into())
        .w(px(250.))
        .max_w_full()
        .h(px(300.))
        .border_1()
        .border_color(rgb(LIST_BORDER))
        .overflow_y_scroll()
        .children(rows)
        .into_any_element()
}

/// A push button of the page that is a control the dialog does not draw (so that its Alt key
/// works).
fn control_button(
    dialog: &CommonSettingsDialog,
    id: &'static str,
    cx: &mut Context<CommonSettingsDialog>,
) -> AnyElement {
    let controls = dialog.page_controls();
    let Some(control) = controls.iter().find(|c| c.id == id).copied() else {
        return div().into_any_element();
    };
    let (label, _) = parse_label(control.label.text());
    let usable = dialog.is_usable(&control);
    let Kind::Button { run } = control.kind else {
        return div().into_any_element();
    };
    Button::new(id)
        .label(label)
        .disabled(!usable)
        .on_click(cx.listener(move |this, _, window: &mut Window, cx| run(this, window, cx)))
        .into_any_element()
}

/// 機能, the buttons, and メニュー.
pub(super) fn lists(
    dialog: &CommonSettingsDialog,
    cx: &mut Context<CommonSettingsDialog>,
) -> AnyElement {
    let values = dialog.values();
    let edit = edit_of(values);
    let menus = menus_of(values);
    let macros = crate::macros::registered_table(cx);
    let oneliners = cx
        .try_global::<crate::settings::UserSettings>()
        .map(crate::settings::UserSettings::oneliners)
        .unwrap_or_default();
    let destinations = cx
        .try_global::<crate::settings::UserSettings>()
        .map(crate::settings::UserSettings::shared_ai_destinations)
        .unwrap_or_default();
    let functions = functions_of_kind(values.int(KIND));

    let function_rows = functions
        .iter()
        .enumerate()
        .map(|(i, &code)| {
            row_element(
                ("custmenu-func", i),
                list_text(
                    function_name(code, &menus, &macros, &oneliners, &destinations),
                    false,
                ),
                edit.func_sel == Some(i),
                cx,
                move |this, _, cx| this.set_int(super::FUNC_SEL, i as i32, cx),
            )
        })
        .collect();
    let item_rows = edit
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            row_element(
                ("custmenu-res", i),
                list_text(
                    row_text(item, &menus, &macros, &oneliners, &destinations),
                    item.is_separator() && !item.is_unknown(),
                ),
                edit.sel == Some(i),
                cx,
                move |this, window, cx| this.select_item(i, window, cx),
            )
        })
        .collect();

    let buttons = v_flex()
        .gap_2()
        .pt(px(30.))
        .child(control_button(dialog, "custmenu_delete", cx))
        .child(control_button(dialog, "custmenu_separator", cx))
        .child(control_button(dialog, "custmenu_insert", cx))
        .child(control_button(dialog, "custmenu_add", cx))
        .child(control_button(dialog, "custmenu_up", cx))
        .child(control_button(dialog, "custmenu_down", cx));

    // The lists are narrower than their 250 pixels where the page has no room for them, down to `LIST_MIN_WIDTH`.
    h_flex()
        .gap_2()
        .items_start()
        .child(
            v_flex()
                .min_w(LIST_MIN_WIDTH)
                .gap_1()
                .child(parse_label(tr!("settings-custom-menu-functions")).0)
                .child(list_box("custmenu-functions", function_rows)),
        )
        .child(buttons)
        .child(
            v_flex()
                .min_w(LIST_MIN_WIDTH)
                .gap_1()
                .child(parse_label(tr!("settings-custom-menu-items")).0)
                .child(list_box("custmenu-items", item_rows)),
        )
        .into_any_element()
}

/// 「サブメニューとして表示」: whether the menu is a submenu in the menus that hold it.
pub(super) fn submenu(
    dialog: &CommonSettingsDialog,
    cx: &mut Context<CommonSettingsDialog>,
) -> AnyElement {
    let values = dialog.values();
    let popup = menus_of(values)
        .get(current_menu(values))
        .is_some_and(|m| m.popup);
    Checkbox::new("custmenu-submenu")
        .whole_label(parse_label(tr!("settings-custom-menu-submenu")).0)
        .checked(popup)
        .on_click(cx.listener(|this, on: &bool, _, cx| this.set_submenu(*on, cx)))
        .into_any_element()
}
