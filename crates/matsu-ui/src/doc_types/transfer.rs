//! インポート and エクスポート of one type in the type list (`CDlgTypeList::Import` and `Export`, with
//! `CImpExpType`, `CDlgTypeAscertain`; `sakura_core/typeprop/CDlgTypeList.cpp`, `CImpExpManager.cpp`,
//! `CDlgTypeAscertain.cpp`). The files are in `matsu_config::settings::type_file`.
//!
//! エクスポート asks for a file name (the name of the type with `.ini`), writes the type, and writes the
//! keyword definition files of its keyword sets next to it.
//!
//! インポート asks for a file, checks that it is a type file (`STR_IMPEXP_ERR_TYPE`) and, when it was
//! written with another version of the settings structure, whether to go on (`STR_IMPEXP_VER`). Then
//! the question of `CDlgTypeAscertain`: add the type to the list, or replace the selected one; and
//! where the colors come from: the file, a type of the list, or a color file (`*.col`) in the folder of
//! the file. Sakura asks nothing about a type of the same name: two types may have the same name.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    App, ClickEvent, Context, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};
use matsu_config::settings::type_file::{
    self, Colors, STRUCTURE_VERSION, TYPE_WILDCARD, Target, TypeFile,
};
use matsu_config::settings::type_list::ListError;
use matsu_config::settings::{DocumentTypes, TypeSettings};
use matsu_i18n::{Key, key, tr};

use super::edit::edit_types;
use super::list::{SELECTED_BG, TEXT, TypeList, label};
use super::with_user;
use crate::a11y::Labelled as _;
use crate::access_keys::OnAccessKey as _;
use crate::common_settings::transfer::{cannot_export, cannot_open, exported};
use crate::dialog_focus::KeepTabInside as _;
use crate::drop_down::{DropDown, Hooks, Keyed, Look};
use crate::file_dialog::{self, Ask, import_folder};
use crate::radio_group::{Group, Ring};
use crate::support::help::OnHelpKey as _;

/// `STR_IMPEXP_ERR_TYPE`
const NOT_A_TYPE_FILE: Key = key!("windows-import-not-a-type-file");
/// `STR_DLGTYPEASC_IMPORT`
const AS_IT_IS: Key = key!("windows-import-color-as-is");

/// Where the colors of the imported type come from (`IDC_COMBO_COLORS`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ColorChoice {
    /// The colors of the file.
    AsFile,
    /// The colors of the type with this number.
    OfType(i32),
    /// A color file in the folder of the file.
    File(String),
}

/// The question of the import (`CDlgTypeAscertain`).
pub(crate) struct Ascertain {
    file: TypeFile,
    path: PathBuf,
    /// 新規追加 (`IDC_RADIO_TYPE_ADD`), or the selected type (`IDC_RADIO_TYPE_TO`).
    pub(super) add: bool,
    /// The name of the selected type, the other choice of 読込先.
    pub(super) to_name: String,
    /// The id of that type: it is found again when the question is answered.
    to_id: Option<i32>,
    /// The choices of 色選択 with their text.
    choices: Vec<(ColorChoice, String)>,
    /// The choice of 色選択: the one writer is `set_color`.
    pub(super) color: usize,
    /// The focus of the two radio buttons of 読込先 (one group).
    pub(super) location_ring: Ring,
    /// 色選択 as a closed drop-down list (`IDC_COMBO_COLORS` is `CBS_DROPDOWNLIST | WS_VSCROLL |
    /// WS_TABSTOP`): the Tab stop after the group (`crate::drop_down`).
    pub(super) colors: DropDown,
    /// OK, キャンセル and ヘルプ: push buttons are Tab stops, in this order after the colors.
    pub(super) ok_focus: FocusHandle,
    pub(super) cancel_focus: FocusHandle,
    pub(super) help_focus: FocusHandle,
}

impl Ascertain {
    #[cfg(test)]
    pub(crate) fn choices(&self) -> &[(ColorChoice, String)] {
        &self.choices
    }
}

/// The names of the `*.col` files in `dir`, in the order of their names.
fn color_files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("col"))
        })
        .collect();
    names.sort();
    names
}

/// The text of a type in 色選択 (`CDlgTypeAscertain::SetData` has no spaces inside the parentheses).
fn type_choice(t: &TypeSettings) -> String {
    if t.type_exts.is_empty() {
        t.type_name.clone()
    } else {
        format!("{} ({})", t.type_name, t.type_exts)
    }
}

/// The buttons of 読込先: 新規追加 is the first, the selected type the second. The one place that
/// maps the choice to a button, for the drawing, the `select` closure and the access key.
fn location_index(add: bool) -> usize {
    usize::from(!add)
}

impl TypeList {
    /// インポート: asks for a file.
    pub(super) fn import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ask = import_folder::ask_for(
            cx,
            Ask::open(false).titled(
                tr!("windows-type-list-import-title"),
                tr!("windows-type-list-import-button"),
            ),
            TYPE_WILDCARD,
        );
        let receiver = file_dialog::ask(window, cx, ask);
        cx.spawn_in(window, async move |this, cx| {
            let path = receiver
                .await
                .ok()
                .flatten()
                .and_then(|paths| paths.into_iter().next());
            if let Some(path) = path {
                this.update_in(cx, |this, window, cx| {
                    import_folder::remember(cx, &path);
                    this.import_chosen(&path, window, cx);
                })
                .ok();
            }
        })
        .detach();
    }

    /// `CImpExpType::ImportAscertain` for the file `path`: checks the file, and shows the question.
    /// Returns whether the file was a type file that can be read.
    pub(super) fn import_chosen(
        &mut self,
        path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Ok(bytes) = std::fs::read(path) else {
            self.say(&cannot_open(path), window, cx);
            return false;
        };
        let Some(file) = TypeFile::parse(&bytes) else {
            self.say(NOT_A_TYPE_FILE.text(), window, cx);
            return false;
        };
        if file.structure_version() == STRUCTURE_VERSION {
            self.ask(file, path.to_owned(), cx);
        } else {
            // `STR_IMPEXP_VER`
            let message = tr!(
                "windows-import-other-version",
                version = file.version(),
                structure = file.structure_version()
            );
            let path = path.to_owned();
            self.confirm(&message, window, cx, move |this, _, cx| {
                this.ask(file, path, cx)
            });
        }
        true
    }

    /// Shows the question of the import.
    fn ask(&mut self, file: TypeFile, path: PathBuf, cx: &mut Context<Self>) {
        let mut choices = vec![(ColorChoice::AsFile, AS_IT_IS.text().to_owned())];
        with_user(cx, |user| {
            for t in user.document_types().iter() {
                choices.push((ColorChoice::OfType(t.id), type_choice(t)));
            }
        });
        if let Some(dir) = path.parent() {
            for name in color_files(dir) {
                choices.push((ColorChoice::File(name.clone()), format!("File -- {name}")));
            }
        }
        let to_name = self.labels.get(self.selected).cloned().unwrap_or_default();
        let to_id = with_user(cx, |user| {
            user.document_types().get(self.selected).map(|t| t.id)
        });
        self.ascertain = Some(Ascertain {
            file,
            path,
            // The default is 新規追加 (`CheckDlgButton(IDC_RADIO_TYPE_ADD, TRUE)`) when there is room.
            add: self.has_room(),
            to_name,
            to_id,
            choices,
            color: 0,
            location_ring: Ring::default(),
            colors: DropDown::new(cx),
            ok_focus: cx.focus_handle().tab_stop(true),
            cancel_focus: cx.focus_handle().tab_stop(true),
            help_focus: cx.focus_handle().tab_stop(true),
        });
        cx.notify();
    }

    /// The names in the question, in the new language. The types are found by their ids, not by their place in the
    /// list: another process may have moved them, and OK overwrites the type of `to_id`.
    pub(super) fn rename_ascertain(&mut self, cx: &App) {
        let Some(question) = self.ascertain.as_mut() else {
            return;
        };
        let name_of = |id: i32, name: fn(&TypeSettings) -> String| {
            with_user(cx, |user| {
                let mut types = user.document_types().iter();
                types.find(|t| t.id == id).map(name)
            })
        };
        if let Some(name) = question.to_id.and_then(|id| name_of(id, label)) {
            question.to_name = name;
        }
        for (choice, text) in &mut question.choices {
            let name = match choice {
                ColorChoice::AsFile => Some(AS_IT_IS.text().to_owned()),
                ColorChoice::OfType(id) => name_of(*id, type_choice),
                ColorChoice::File(_) => None,
            };
            if let Some(name) = name {
                *text = name;
            }
        }
    }

    /// 読込先: a new type (true, while there is room) or the selected one. The one writer of the
    /// choice: the click, the arrow keys and the access key all come here.
    pub(super) fn set_location(&mut self, add: bool, cx: &mut Context<Self>) {
        // the button is greyed out without room, and its access key is gated the same way
        debug_assert!(!add || self.has_room(), "a new type is chosen without room");
        if let Some(q) = self.ascertain.as_mut() {
            q.add = add;
        }
        cx.notify();
    }

    /// 色選択: chooses the entry `index` (`CBN_SELCHANGE`). The one writer of the choice: the
    /// keys of the closed box, the open list and a click on a row all come here.
    fn set_color(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(q) = self.ascertain.as_mut() {
            q.color = index.min(q.choices.len().saturating_sub(1));
        }
        cx.notify();
    }

    /// What a key of the 色選択 box did, as the drop-down tells it.
    fn colors_keyed(&mut self, keyed: Keyed, cx: &mut Context<Self>) {
        match keyed {
            Keyed::Ignored => {}
            Keyed::Redraw => cx.notify(),
            Keyed::Handled => {
                cx.notify();
                cx.stop_propagation();
            }
            Keyed::Choose(row) => {
                self.set_color(row, cx);
                cx.stop_propagation();
            }
        }
    }

    /// A key on the 色選択 box with its list closed.
    fn on_colors_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(q) = self.ascertain.as_mut() else {
            return;
        };
        let keyed = q
            .colors
            .on_key(event, window, cx, q.color, q.choices.len(), true);
        self.colors_keyed(keyed, cx);
    }

    /// The keys of the open list, before the control that has the focus sees them (Enter would
    /// press OK, Escape would cancel the question).
    pub(super) fn on_ascertain_capture_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(q) = self.ascertain.as_mut() else {
            return;
        };
        let keyed = q.colors.on_capture_key(event, window, cx, q.choices.len());
        self.colors_keyed(keyed, cx);
    }

    /// Closes the question (the one place: キャンセル, Escape and OK all come here) and gives the
    /// focus back to the list before the question is dropped: its radio buttons and its colors
    /// can hold the focus, and a focus on a handle that is gone leaves the list without keys.
    fn close_ascertain(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Ascertain> {
        window.focus(&self.focus, cx);
        cx.notify();
        self.ascertain.take()
    }

    /// キャンセル of the question.
    pub(super) fn ascertain_cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_ascertain(window, cx);
    }

    /// OK of the question: `CImpExpType::Import` and the rest of `CDlgTypeList::Import`.
    pub(super) fn ascertain_ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(question) = self.close_ascertain(window, cx) else {
            return;
        };
        let Ascertain {
            file,
            path,
            add,
            to_id,
            choices,
            color,
            ..
        } = question;
        let dir = path.parent().map(Path::to_owned).unwrap_or_default();
        // The types named in the question are found again inside the settings transaction (by id): another
        // window or process may have moved or deleted them.
        // The color file is read here, so that the message can say if it was not.
        let mut shown = Vec::new();
        let mut color_type = None;
        let colors = match choices.get(color).map(|(choice, _)| choice) {
            None | Some(ColorChoice::AsFile) => Colors::AsFile,
            Some(ColorChoice::OfType(id)) => {
                color_type = Some(*id);
                Colors::AsFile
            }
            Some(ColorChoice::File(name)) => {
                let base = with_user(cx, |user| {
                    user.document_types()
                        .get(0)
                        .map(|t| t.colors.clone())
                        .unwrap_or_default()
                });
                match std::fs::read(dir.join(name))
                    .ok()
                    .and_then(|bytes| type_file::parse_colors(&bytes, &base))
                {
                    Some(set) => {
                        shown.push(name.clone());
                        Colors::Given(Box::new(set))
                    }
                    None => {
                        // Not read: the colors of 基本, without a message.
                        shown.push(format!("× {name}"));
                        Colors::OfType(0)
                    }
                }
            }
        };
        let mut read_keyword_file = |name: &str| std::fs::read(dir.join(name)).ok();
        let me = cx.entity_id();
        let result = edit_types(cx, me, |profile| {
            let index_of = |id: i32| {
                DocumentTypes::from_profile(profile)
                    .iter()
                    .position(|t| t.id == id)
                    .ok_or(ListError::NoSuchType)
            };
            let target = if add {
                Target::Add
            } else {
                Target::Overwrite(index_of(to_id.ok_or(ListError::NoSuchType)?)?)
            };
            let colors = match color_type {
                Some(id) => Colors::OfType(index_of(id)?),
                None => colors,
            };
            type_file::import_type(profile, &file, target, colors, &mut read_keyword_file)
        });
        match result {
            Ok(imported) => {
                self.reload(imported.index, cx);
                for (name, read) in imported.keyword_files {
                    shown.push(if read { name } else { format!("× {name}") });
                }
                // `STR_IMPEXP_OK_IMPORT`, the file, and the files that came with it.
                let mut message = tr!("windows-import-done", path = path.display().to_string());
                for line in shown {
                    message.push('\n');
                    message.push_str(&line);
                }
                self.say(&message, window, cx);
            }
            Err(ListError::NoSuchType) => self.say(tr!("windows-import-gone"), window, cx),
            Err(e) => self.explain(&e, window, cx),
        }
    }

    /// Keys of the question: Escape is キャンセル; Enter presses the button that has the focus, and OK
    /// (the default button, `DEFPUSHBUTTON`) anywhere else; Space presses a button that has the
    /// focus. The keys of 色選択 are its own (`on_colors_key`).
    pub(super) fn on_ascertain_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(q) = self.ascertain.as_ref() else {
            return;
        };
        let key = event.keystroke.key.as_str();
        let on = |focus: &FocusHandle| focus.is_focused(window);
        let (on_cancel, on_help, on_ok) = (on(&q.cancel_focus), on(&q.help_focus), on(&q.ok_focus));
        match key {
            "escape" => self.ascertain_cancel(window, cx),
            "enter" | "space" if on_cancel => self.ascertain_cancel(window, cx),
            "enter" | "space" if on_help => super::list::open_help(cx),
            "enter" => self.ascertain_ok(window, cx),
            "space" if on_ok => self.ascertain_ok(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// エクスポート: asks for a file name.
    pub(super) fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((id, name)) = with_user(cx, |user| {
            user.document_types()
                .get(self.selected)
                .map(|t| (t.id, type_file::export_file_name(&t.type_name)))
        }) else {
            return;
        };
        let ask = import_folder::ask_for(
            cx,
            Ask::save().name(Some(name)).titled(
                tr!("windows-type-list-export-title"),
                tr!("windows-type-list-export-button"),
            ),
            TYPE_WILDCARD,
        );
        let receiver = file_dialog::ask(window, cx, ask);
        cx.spawn_in(window, async move |this, cx| {
            let path = receiver
                .await
                .ok()
                .flatten()
                .and_then(|paths| paths.into_iter().next());
            if let Some(path) = path {
                this.update_in(cx, |this, window, cx| {
                    import_folder::remember(cx, &path);
                    this.export_to(id, &path, window, cx);
                })
                .ok();
            }
        })
        .detach();
    }

    /// `CImpExpType::Export` to `path`: the type, and the keyword files next to it. Returns whether
    /// the type was written.
    pub(super) fn export_to(
        &mut self,
        id: i32,
        path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let profile = crate::type_settings::current_profile(cx);
        // The type chosen before the dialog, found by its id in the file as it is now.
        let Some(index) = DocumentTypes::from_profile(&profile)
            .iter()
            .position(|t| t.id == id)
        else {
            self.say(tr!("windows-type-list-export-gone"), window, cx);
            return false;
        };
        let exported_type = type_file::export_type(&profile, index, env!("CARGO_PKG_VERSION"));
        let written = exported_type
            .as_ref()
            .ok()
            .is_some_and(|out| std::fs::write(path, &out.bytes).is_ok());
        let (Ok(out), true) = (exported_type, written) else {
            self.say(&cannot_export(path), window, cx);
            return false;
        };
        let mut message = exported(path);
        let dir = path.parent().map(Path::to_owned).unwrap_or_default();
        for keyword_file in out.keyword_files {
            // A keyword file that cannot be written is left out without a message.
            if std::fs::write(dir.join(&keyword_file.file_name), &keyword_file.bytes).is_ok() {
                message.push('\n');
                message.push_str(&keyword_file.file_name);
            }
        }
        self.say(&message, window, cx);
        true
    }

    /// The question of the import (`IDD_TYPE_ASCERTAIN`).
    pub(super) fn render_ascertain(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // a list that is open while the focus has left the box is closed, as a combo box does
        if let Some(q) = self.ascertain.as_mut() {
            q.colors.settle(window, cx);
        }
        let Some(q) = self.ascertain.as_ref() else {
            return div().into_any_element();
        };
        let has_room = self.has_room();
        let this = cx.entity();
        let access_ring = q.location_ring.clone();
        // `IDD_TYPE_ASCERTAIN`: `IDC_RADIO_TYPE_ADD` and `IDC_RADIO_TYPE_TO` are two
        // `BS_AUTORADIOBUTTON` that follow each other. Neither has `WS_TABSTOP` in the resource
        // file, so Tab never reaches them in Sakura; here they are one Tab stop, like the other
        // groups (the rc looks like an oversight: `CDlgTypeAscertain.cpp` sets no focus and
        // handles no key of them).
        let locations = Group::new(
            &q.location_ring,
            2,
            Some(location_index(q.add)),
            Rc::new(cx.listener(|this, index: &usize, _, cx| {
                this.set_location(*index == location_index(true), cx)
            })),
        );
        let colors = q.colors.view(
            &Look {
                id: "type-ascertain-color",
                name: tr!("windows-import-name-color"),
                width: px(300.),
            },
            q.color,
            q.choices.iter().map(|(_, text)| text.as_str()),
            true,
            &Hooks {
                toggle: |this: &mut Self, window, cx| {
                    if let Some(q) = this.ascertain.as_mut() {
                        q.colors.toggle(q.color, window, cx);
                    }
                    cx.notify();
                },
                drop_down: |this| this.ascertain.as_mut().map(|q| &mut q.colors),
                pick: Self::set_color,
                key: Self::on_colors_key,
            },
            cx,
        );
        // push buttons are Tab stops; the one that has the focus gets a ring
        let button = |id: &'static str, text: &'static str, focus: &FocusHandle| {
            let ring = if focus.is_focused(window) {
                SELECTED_BG
            } else {
                0xaaaaaa
            };
            crate::a11y::button(div().id(id), text)
                .debug_selector(move || id.to_owned())
                .track_focus(focus)
                .px_4()
                .h(px(28.))
                .flex()
                .items_center()
                .border_1()
                .border_color(rgb(ring))
                .bg(rgb(0xf4f4f4))
                .cursor_pointer()
                .child(text)
        };
        let panel = crate::a11y::dialog(div().id("type-ascertain"), tr!("windows-import-title"))
            // F1 and Alt+H: the page of the type list (`HLP000338` is a topic of it)
            .on_help_key("F_TYPE_LIST")
            .on_access_key(move |letter, window, cx| match letter {
                'h' => {
                    super::list::open_help(cx);
                    true
                }
                // `IDC_RADIO_TYPE_ADD` is `新規追加(&A)`; a button that is grey is not an access key
                'a' if has_room => {
                    this.update(cx, |list, cx| list.set_location(true, cx));
                    access_ring.focus(location_index(true), window, cx);
                    true
                }
                // `色選択(&C)` is the label before `IDC_COMBO_COLORS`: the access key of a label
                // moves the focus to the next control
                'c' => {
                    this.update(cx, |list, cx| {
                        if let Some(q) = list.ascertain.as_ref() {
                            q.colors.focus_box(window, cx);
                        }
                    });
                    true
                }
                // `&OK` and `キャンセル(&X)`
                'o' => {
                    this.update(cx, |list, cx| list.ascertain_ok(window, cx));
                    true
                }
                'x' => {
                    this.update(cx, |list, cx| list.ascertain_cancel(window, cx));
                    true
                }
                _ => false,
            })
            .key_context("TypeList")
            .track_focus(&self.focus)
            // before the handler of Tab: the open list sees its keys first, and Tab closes it
            .capture_key_down(cx.listener(Self::on_ascertain_capture_key))
            .keep_tab_inside(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .w(px(460.))
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .bg(rgb(0xf0f0f0))
            .border_1()
            .border_color(rgb(0x888888))
            .text_color(rgb(TEXT))
            .text_size(px(14.))
            .child(div().child(tr!("windows-import-title")))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(tr!("windows-import-to"))
                    .child(locations.radio(
                        location_index(true),
                        "type-ascertain-add",
                        has_room,
                        |radio| radio.labelled(tr!("windows-import-add")).checked(q.add),
                    ))
                    .child(
                        // the place of the button, for the tests that click it
                        div()
                            .debug_selector(|| "type-ascertain-to".to_owned())
                            .child(locations.radio(
                                location_index(false),
                                "type-ascertain-to",
                                true,
                                |radio| {
                                    // the name of a type is no label with an access key, whatever it
                                    // ends with
                                    radio
                                        .label(q.to_name.clone())
                                        .accessibility_label(q.to_name.clone())
                                        .checked(!q.add)
                                },
                            )),
                    ),
            )
            .child(div().child(tr!("windows-import-type-name", name = q.file.type_name())))
            .child(div().child(tr!("windows-import-color")))
            .child(colors)
            .child(div().child(tr!("windows-import-ask")))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        button("type-ascertain-ok", tr!("common-button-ok"), &q.ok_focus).on_click(
                            cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.ascertain_ok(window, cx)
                            }),
                        ),
                    )
                    .child(
                        button(
                            "type-ascertain-cancel",
                            tr!("common-button-cancel"),
                            &q.cancel_focus,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, window, cx| this.ascertain_cancel(window, cx),
                        )),
                    )
                    .child(
                        button(
                            "type-ascertain-help",
                            tr!("common-button-help"),
                            &q.help_focus,
                        )
                        .on_click(|_: &ClickEvent, _, cx| super::list::open_help(cx)),
                    ),
            );
        div()
            .id("type-list-overlay")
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
