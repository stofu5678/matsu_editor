//! The layout of the dialog: `IDD_FILETREE` of `sakura_core/sakura_rc.rc`.
//!
//! Sakura's window has the settings above, the item boxes on the left, a column of buttons in the
//! middle and the tree on the right, with the import and export buttons, OK, キャンセル and
//! ヘルプ at the bottom. The texts are Sakura's; an access key `(&X)` is drawn as `(X)` and left
//! out of the name that a screen reader says (`crate::a11y::label_name`).

use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
    rgb,
};
use gpui_component::button::Button;
use gpui_component::checkbox::Checkbox;
use gpui_component::input::{Input, InputState};
use gpui_component::{Disableable as _, h_flex, v_flex};
use matsu_i18n::{Key, key, tr};

use super::actions::PATH_MENU;
use super::{FileTreeDialog, Kind};
use crate::a11y::{AriaDisabled as _, label_name};
use crate::access_keys::OnAccessKey as _;
use crate::check_label::WholeLabel as _;
use crate::common_settings::model::parse_label;
use crate::dialog_focus::tab_inside;
use crate::outline::file_tree::source::SettingFrom;
use crate::radio_group::{Group, GroupRadio};
use crate::support::help::OnHelpKey as _;

/// The name of the "..." button of the box 「デフォルト設定ファイル名」 (`IDC_BUTTON_REF1`) for a
/// screen reader.
const DEFAULT_INI_BROWSE_NAME: Key = key!("filetree-default-ini-browse-name");

/// The name of the "..." button of the path box (`IDC_BUTTON_REF2`) for a screen reader.
const PATH_BROWSE_NAME: Key = key!("filetree-path-browse-name");

const TEXT: u32 = 0x222222;
const MUTED: u32 = 0x888888;
const BORDER: u32 = 0xaaaaaa;
const SELECTED_BG: u32 = 0x2f6fd0;
const FOCUS_RING: u32 = 0x2f6fd0;

/// The name of the dialog (`IDD_FILETREE`).
pub(crate) const TITLE: Key = key!("filetree-title");
/// The name of the tree for a screen reader.
pub(crate) const TREE_NAME: Key = key!("command-f-filetree");

impl FileTreeDialog {
    /// `IDC_STATIC_SETTFING_FROM` (`SetDataInit`): where the items come from.
    pub(crate) fn setting_text(&self) -> String {
        match (self.loaded_from(), &self.loaded_project_ini) {
            // `STR_FILETREE_FROM_FILE`
            (SettingFrom::File, Some(path)) => {
                tr!("filetree-from-file", path = path.display().to_string())
            }
            // `STR_FILETREE_FROM_COMMON` and `STR_FILETREE_FROM_TYPE`, and `+` with
            // `LS(F_FILE_TOPMENU)` for a project file
            (SettingFrom::Common | SettingFrom::File, None) => {
                tr!("filetree-from-common").to_owned()
            }
            (SettingFrom::Common, Some(_)) => tr!("filetree-from-common-file").to_owned(),
            (SettingFrom::Type, None) => tr!("filetree-from-type").to_owned(),
            (SettingFrom::Type, Some(_)) => tr!("filetree-from-type-file").to_owned(),
        }
    }

    fn button(
        &self,
        id: &'static str,
        label: &'static str,
        enabled: bool,
        cx: &mut Context<Self>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Button {
        self.button_named(id, label, label_name(label), enabled, cx, run)
    }

    /// A button whose name for a screen reader is `name`, for a label that says nothing alone
    /// (the "..." browse button: `name` tells which box it browses).
    fn button_named(
        &self,
        id: &'static str,
        label: &'static str,
        name: impl Into<SharedString>,
        enabled: bool,
        cx: &mut Context<Self>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Button {
        // Every dialog that is drawn in the tests goes through here: a button that is only dots
        // fails them.
        let name = name.into();
        debug_assert!(
            !crate::a11y::says_nothing(&name),
            "the button {id} has no name that says what it is"
        );
        Button::new(id)
            .label(parse_label(label).0)
            .accessibility_label(name)
            .disabled(!enabled)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| run(this, window, cx)))
    }

    fn labelled_input(
        label: &'static str,
        input: &gpui::Entity<InputState>,
        enabled: bool,
    ) -> impl IntoElement {
        h_flex()
            .gap_2()
            .items_center()
            .child(
                div()
                    .w(px(90.))
                    .when(!enabled, |d| d.text_color(rgb(MUTED)))
                    .child(parse_label(label).0),
            )
            .child(
                div().flex_1().child(
                    Input::new(input)
                        .aria_label(label_name(label))
                        .disabled(!enabled),
                ),
            )
    }

    /// The radio button of `Kind::ALL[index]`.
    fn radio(
        &self,
        group: &Group,
        index: usize,
        id: &'static str,
        label: &'static str,
    ) -> GroupRadio {
        let kind = Kind::ALL[index];
        group.radio(index, id, true, |radio| {
            radio
                .label(parse_label(label).0)
                .accessibility_label(label_name(label))
                .checked(self.kind == kind)
        })
    }

    fn check(
        &self,
        id: &'static str,
        label: &'static str,
        on: bool,
        enabled: bool,
        cx: &mut Context<Self>,
        set: impl Fn(&mut Self, bool) + 'static,
    ) -> impl IntoElement {
        Checkbox::new(id)
            .whole_label(parse_label(label).0)
            .accessibility_label(label_name(label))
            .checked(on)
            .disabled(!enabled)
            .aria_disabled(!enabled)
            .on_click(cx.listener(move |this, value: &bool, _, cx| {
                set(this, *value);
                cx.notify();
            }))
    }

    fn group(id: &'static str, title: &'static str) -> gpui::Stateful<gpui::Div> {
        v_flex()
            .id(id)
            .role(Role::Group)
            .aria_label(title)
            .gap_1()
            .p_2()
            .border_1()
            .border_color(rgb(BORDER))
            .child(div().text_color(rgb(MUTED)).child(title))
    }

    /// The left column: where the settings come from, the project file, the kind and the boxes of
    /// the item.
    fn left_column(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let path_on = self.path_enabled();
        let grep_on = self.grep_enabled();
        let can_load = self.loaded_from() != SettingFrom::File;
        let kinds = Group::new(
            &self.kind_ring,
            Kind::ALL.len(),
            Kind::ALL.iter().position(|kind| *kind == self.kind),
            Rc::new(cx.listener(|this, index: &usize, _, cx| this.set_kind(Kind::ALL[*index], cx))),
        );
        let path_menu = self.path_menu.then(|| {
            let mut menu = v_flex()
                .id("ft-path-menu")
                .role(Role::Menu)
                .aria_label(tr!("filetree-path-menu-name"))
                .border_1()
                .border_color(rgb(BORDER))
                .bg(rgb(0xffffff));
            for (index, (label, text)) in PATH_MENU.into_iter().enumerate() {
                let label = label.text();
                menu = menu.child(
                    div()
                        .id(("ft-path-menu-item", index))
                        .role(Role::MenuItem)
                        .aria_label(label_name(label))
                        .px_2()
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(0xdde8f5)))
                        .when(index == self.path_menu_at, |d| d.bg(rgb(0xdde8f5)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.put_in_path(text, window, cx);
                        }))
                        .child(label),
                );
            }
            menu
        });
        v_flex()
            .gap_2()
            .w(px(330.))
            // Without this the column is never narrower than its longest text, and beside a pane the tree is cut for
            // it. So the texts wrap, and the boxes keep a width that they can be used with.
            .min_w(px(310.))
            .child(div().child(self.setting_text()))
            .child(
                Checkbox::new("ft-load-ini")
                    .whole_label(parse_label(tr!("filetree-check-load-ini")).0)
                    .accessibility_label(label_name(tr!("filetree-check-load-ini")))
                    .checked(self.project)
                    .on_click(
                        cx.listener(|this, value: &bool, _, cx| this.set_project(*value, cx)),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(parse_label(tr!("filetree-default-ini")).0)
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                div().flex_1().child(
                                    Input::new(&self.default_ini)
                                        .aria_label(label_name(tr!("filetree-default-ini"))),
                                ),
                            )
                            .child(self.button_named(
                                "ft-ref1",
                                "...(&1)",
                                DEFAULT_INI_BROWSE_NAME.text(),
                                true,
                                cx,
                                |this, window, cx| {
                                    this.browse_default_ini(window, cx);
                                },
                            )),
                    )
                    .child(h_flex().justify_end().child(self.button(
                        "ft-load",
                        tr!("filetree-button-load"),
                        can_load,
                        cx,
                        |this, window, cx| this.load_default_ini(window, cx),
                    ))),
            )
            .child(
                Self::group("ft-group-kind", tr!("filetree-group-kind")).child(
                    h_flex()
                        .flex_wrap()
                        .gap_x_3()
                        .gap_y_1()
                        .child(self.radio(&kinds, 0, "ft-grep", "Grep(&G)"))
                        .child(self.radio(&kinds, 1, "ft-file", tr!("filetree-radio-file")))
                        .child(self.radio(&kinds, 2, "ft-folder", tr!("filetree-radio-folder"))),
                ),
            )
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(div().flex_1().child(Self::labelled_input(
                        tr!("filetree-path"),
                        &self.path,
                        path_on,
                    )))
                    .child(self.button_named(
                        "ft-ref2",
                        "&...",
                        PATH_BROWSE_NAME.text(),
                        path_on,
                        cx,
                        |this, window, cx| {
                            this.browse_path(window, cx);
                        },
                    ))
                    .child(self.button(
                        "ft-path-menu-button",
                        "▼(&3)",
                        path_on,
                        cx,
                        |this, _, cx| {
                            this.toggle_path_menu(cx);
                        },
                    )),
            )
            .children(path_menu)
            .child(Self::labelled_input(
                tr!("filetree-label"),
                &self.label,
                true,
            ))
            .child(Self::labelled_input(
                tr!("filetree-file"),
                &self.file,
                grep_on,
            ))
            .child(
                Self::group("ft-group-hide", tr!("filetree-group-hide"))
                    .child(self.check(
                        "ft-hidden",
                        tr!("filetree-check-hidden"),
                        self.hidden,
                        grep_on,
                        cx,
                        |this, on| this.hidden = on,
                    ))
                    .child(self.check(
                        "ft-read-only",
                        tr!("filetree-check-read-only"),
                        self.read_only,
                        grep_on,
                        cx,
                        |this, on| this.read_only = on,
                    ))
                    .child(self.check(
                        "ft-system",
                        tr!("filetree-check-system"),
                        self.system,
                        grep_on,
                        cx,
                        |this, on| this.system = on,
                    )),
            )
            .into_any_element()
    }

    /// The column of buttons between the boxes and the tree.
    fn button_column(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let add = self.can_add();
        let update = self.can_update();
        v_flex()
            .gap_1()
            .flex_none()
            .min_w(px(150.))
            .child(self.button(
                "ft-delete",
                tr!("filetree-button-delete"),
                true,
                cx,
                |this, window, cx| {
                    this.delete_item(window, cx);
                },
            ))
            .child(self.button(
                "ft-insert",
                tr!("filetree-button-insert-above"),
                add,
                cx,
                |this, window, cx| {
                    this.insert_above(window, cx);
                },
            ))
            .child(self.button(
                "ft-insert-a",
                tr!("filetree-button-insert-below"),
                add,
                cx,
                |this, window, cx| {
                    this.insert_below(window, cx);
                },
            ))
            .child(
                self.button("ft-add", ">>(&B)", add, cx, |this, window, cx| {
                    this.add_item(window, cx);
                }),
            )
            .child(self.button(
                "ft-update",
                tr!("filetree-button-update"),
                update,
                cx,
                |this, _, cx| {
                    this.update_item(cx);
                },
            ))
            .child(self.button(
                "ft-file-add",
                tr!("filetree-button-add-files"),
                true,
                cx,
                |this, window, cx| {
                    this.add_files(window, cx);
                },
            ))
            .child(self.button(
                "ft-replace",
                tr!("filetree-button-replace"),
                true,
                cx,
                |this, window, cx| {
                    this.replace_paths(window, cx);
                },
            ))
            .child(div().h(px(14.)))
            .child(self.button("ft-up", "↑(&U)", true, cx, |this, _, cx| this.move_up(cx)))
            .child(
                self.button("ft-down", "↓(&D)", true, cx, |this, window, cx| {
                    this.move_down(window, cx);
                }),
            )
            .child(
                self.button("ft-right", "→(&R)", true, cx, |this, window, cx| {
                    this.move_right(window, cx);
                }),
            )
            .child(
                self.button("ft-left", "←(&L)", true, cx, |this, window, cx| {
                    this.move_left(window, cx);
                }),
            )
            .into_any_element()
    }

    /// The tree (`IDC_TREE_FL`): a row for each shown node, indented by its depth.
    fn tree_column(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.tree.rows();
        let selected = self.tree.selected().cloned();
        let focused = self.tree_focus.is_focused(window);
        // the selected row comes into view when the selection has moved (a key, an added item)
        if self.revealed != selected {
            if let Some(at) = rows
                .iter()
                .position(|row| Some(&row.path) == selected.as_ref())
            {
                self.tree_scroll.scroll_to_item(at);
            }
            self.revealed.clone_from(&selected);
        }
        let mut list = v_flex()
            .id("ft-tree")
            .role(Role::Tree)
            .aria_label(TREE_NAME.text())
            .track_focus(&self.tree_focus)
            .track_scroll(&self.tree_scroll)
            .w(px(260.))
            // it gives its room before the boxes do, but stays wide enough to be used
            .flex_shrink(1000.)
            .min_w(px(90.))
            .h(px(380.))
            .overflow_y_scroll()
            .bg(rgb(0xffffff))
            .border_1()
            .border_color(rgb(if focused { FOCUS_RING } else { BORDER }));
        for (index, row) in rows.into_iter().enumerate() {
            let is_selected = selected.as_ref() == Some(&row.path);
            let path = row.path.clone();
            let toggle_path = row.path.clone();
            let mark = match (row.has_children, row.expanded) {
                (false, _) => "",
                (true, true) => "▾",
                (true, false) => "▸",
            };
            let mut node = h_flex()
                .id(("ft-row", index))
                .role(Role::TreeItem)
                .aria_label(row.label.clone())
                .aria_level(row.depth + 1)
                .aria_selected(is_selected)
                .pl(px(4. + 16. * row.depth as f32))
                .h(px(20.))
                .items_center()
                .cursor_pointer()
                .when(is_selected, |d| {
                    d.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff))
                })
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.tree_focus.focus(window, cx);
                    this.select_row(&path, window, cx);
                }))
                .child(
                    div()
                        .id(("ft-toggle", index))
                        .w(px(14.))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                this.toggle_row(&toggle_path, window, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child(mark),
                )
                .child(div().min_w_0().truncate().child(row.label));
            if row.has_children {
                node = node.aria_expanded(row.expanded);
            }
            list = list.child(node);
        }
        list.into_any_element()
    }

    fn bottom_row(&mut self, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .justify_between()
            .gap_2()
            .flex_wrap()
            .child(
                h_flex()
                    .gap_1()
                    .child(self.button(
                        "ft-import",
                        tr!("filetree-button-import"),
                        true,
                        cx,
                        |this, window, cx| {
                            this.import(window, cx);
                        },
                    ))
                    .child(self.button(
                        "ft-export",
                        tr!("filetree-button-export"),
                        true,
                        cx,
                        |this, window, cx| {
                            this.export(window, cx);
                        },
                    )),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        // names the button in the tests (nothing in release builds)
                        div()
                            .debug_selector(|| "ft-ok".to_owned())
                            .child(self.button(
                                "ft-ok",
                                tr!("common-button-ok"),
                                true,
                                cx,
                                |this, window, cx| this.ok(window, cx),
                            )),
                    )
                    .child(self.button(
                        "ft-cancel",
                        tr!("filetree-button-cancel"),
                        true,
                        cx,
                        |this, window, cx| {
                            this.cancel(window, cx);
                        },
                    ))
                    // `IDC_BUTTON_HELP`: `MyWinHelp( ..., FuncID_To_HelpContextID( F_FILETREE ) )`
                    .child(self.button(
                        "ft-help",
                        tr!("filetree-button-help"),
                        true,
                        cx,
                        |_, _, cx| {
                            crate::support::help::open_function_page(cx, "F_FILETREE");
                        },
                    )),
            )
            .into_any_element()
    }

    /// The keys that come before the focused control gets them (a capture): while the list of
    /// the path is open it takes the arrow keys, Enter and the letters of its entries, so Enter in
    /// the path box does not reach OK; Tab and Shift+Tab stay among the controls of the dialog
    /// (`IsDialogMessage`), and not on the text behind it or its menu bar.
    fn on_capture_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if key == "tab" && !modifiers.control && !modifiers.alt {
            tab_inside(&self.focus, modifiers.shift, window, cx);
            cx.stop_propagation();
        } else if self.path_menu
            && key != "escape"
            && !modifiers.modified()
            && self.path_menu_key(key, window, cx)
        {
            cx.stop_propagation();
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if key == "escape" {
            if self.path_menu {
                self.path_menu = false;
                cx.notify();
            } else {
                self.cancel(window, cx);
            }
            cx.stop_propagation();
            return;
        }
        if self.tree_focus.is_focused(window) && !modifiers.modified() {
            // Enter is the default button (OK) from the tree too
            if key == "enter" {
                self.ok(window, cx);
                cx.stop_propagation();
            } else if self.tree_key(key, window, cx) {
                cx.stop_propagation();
            }
        }
    }
}

impl Render for FileTreeDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let body = h_flex()
            .gap_3()
            .items_start()
            .child(self.left_column(cx))
            .child(self.button_column(cx))
            .child(self.tree_column(window, cx));
        let panel = v_flex()
            .id("file-tree-dialog")
            .role(Role::Dialog)
            .aria_label(TITLE.text())
            // F1: the page of the dialog
            .on_help_key("F_FILETREE")
            .key_context("FileTreeDialog")
            .track_focus(&self.focus)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .capture_key_down(cx.listener(Self::on_capture_key))
            // Alt+letter works from the boxes too, and does not type the letter
            .on_access_key(move |letter, window, cx| {
                this.update(cx, |dialog, cx| dialog.use_access_key(letter, window, cx))
            })
            .on_key_down(cx.listener(Self::on_key_down))
            .max_w_full()
            .max_h_full()
            .overflow_y_scroll()
            .p_3()
            .gap_3()
            .bg(rgb(0xf0f0f0))
            .text_color(rgb(TEXT))
            .text_size(px(13.))
            .border_1()
            .border_color(rgb(0x888888))
            .rounded_md()
            .shadow_md()
            .child(
                div()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(TITLE.text()),
            )
            .child(body)
            .child(self.bottom_row(cx));
        div()
            .id("file-tree-dialog-overlay")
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
