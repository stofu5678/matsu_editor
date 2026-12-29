//! The DIFF dialog (`F_DIFF_DIALOG`, DIFF差分表示): Sakura's `IDD_DIFF`
//! (`sakura_core/sakura_rc.rc`, `sakura_core/dlg/CDlgDiff.cpp`).
//!
//! Like the Grep dialog it is a panel in the editor window. The other side is a file (外部ファイル
//! を指定) or another editor window (他の編集中のファイル, selected by name as Sakura does); the
//! check boxes are the options of `diff` (the bits of `matsu_core::diff::DiffOptions`), the choice
//! says whether this window is the new or the old file, and two of the boxes are the search options
//! that the jumps to the next and the previous difference follow.
//!
//! The button ヘルプ (`IDC_BUTTON_HELP`) opens the page of `F_DIFF_DIALOG` (`CDlgDiff`).

use crate::access_keys::{Entry, Found, OnAccessKey as _, pick};
use crate::dialog_focus::KeepTabInside as _;
use crate::support::help::OnHelpKey as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::a11y::Labelled as _;
use crate::input_select::{focus_selecting, hinted_field};
use crate::radio_group::{Group, Ring};
use gpui::{
    App, AppContext as _, ClickEvent, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, StatefulInteractiveElement, Styled,
    Subscription, WeakEntity, Window, div, px, rgb,
};
use gpui_component::button::Button;
use gpui_component::checkbox::Checkbox;
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{h_flex, v_flex};
use matsu_core::diff::DiffOptions;
use matsu_i18n::tr;

use super::{
    Candidate, DocRef, Owner, Remembered, Target, best_candidate, candidates, remember, remembered,
};
use crate::display_language::LanguageChange;
use crate::file_dialog::{self, Ask};
use crate::search::SearchOptions;
use crate::view::EditorView;

/// The labels that show an access key (`IDD_DIFF`: `sakura_core/sakura_rc.rc`).
mod labels {
    use matsu_i18n::{Key, key};

    pub(super) const BROWSE: Key = key!("diff-button-browse");
    pub(super) const CASE: Key = key!("diff-check-case");
    pub(super) const SPACE: Key = key!("diff-check-space");
    pub(super) const SPACE_CHANGE: Key = key!("diff-check-space-change");
    pub(super) const BLANK_LINES: Key = key!("diff-check-blank-lines");
    pub(super) const TAB_SPACE: Key = key!("diff-check-tab-space");
    pub(super) const NEW: Key = key!("diff-radio-new");
    pub(super) const OLD: Key = key!("diff-radio-old");
    pub(super) const NOTIFY: Key = key!("diff-check-notify");
    pub(super) const WRAP: Key = key!("diff-check-wrap");
    pub(super) const CANCEL: Key = key!("common-button-cancel");
    pub(super) const HELP: Key = key!("common-button-help");
    /// `&OK` in the resource file: the label shows no key.
    pub(super) const OK_KEY: char = 'o';
}

/// What an access key does in the dialog.
#[derive(Clone, Copy)]
enum Use {
    Browse,
    Case,
    Space,
    SpaceChange,
    BlankLines,
    TabSpace,
    OwnIsOld(bool),
    Notify,
    Wrap,
    Ok,
    Cancel,
    /// ヘルプ(H): the page of the dialog.
    Help,
}

pub struct DiffPanel {
    editor: WeakEntity<EditorView>,
    /// The panel as a whole: Tab stays inside it.
    pub(crate) scope: FocusHandle,
    owner: Owner,
    /// The label of this window (編集中のファイル).
    own_label: String,
    file: Entity<InputState>,
    /// 外部ファイルを指定 is chosen (else the list).
    use_file: bool,
    selected: Option<DocRef>,
    options: DiffOptions,
    notify_not_found: bool,
    wrap: bool,
    /// The focus of the two radio buttons of 比較するファイル (`IDC_RADIO_DIFF_DST1` and `_DST2`,
    /// one group in `IDD_DIFF`) and of the two of 編集中ファイルが... (`IDC_RADIO_DIFF_FILE1`
    /// and `_FILE2`, another).
    pub(crate) destination_ring: Ring,
    pub(crate) side_ring: Ring,
    _subscriptions: Vec<Subscription>,
}

/// The buttons of 比較するファイル: 外部ファイルを指定 is the first, 他の編集中のファイル the second.
/// The one place that maps the choice to a button, for the drawing, the `select` closure and the
/// access keys.
fn destination_index(use_file: bool) -> usize {
    usize::from(!use_file)
}

/// The buttons of 編集中ファイルが...: 新ファイル is the first, 旧ファイル the second (see
/// [`destination_index`]).
fn side_index(own_is_old: bool) -> usize {
    usize::from(own_is_old)
}

impl DiffPanel {
    fn new(
        editor: WeakEntity<EditorView>,
        owner: Owner,
        own_label: String,
        selected: Option<DocRef>,
        search: SearchOptions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let file = cx.new(|cx| hinted_field(window, cx, || tr!("diff-compare-with").into()));
        let subscription = cx.subscribe_in(
            &file,
            window,
            |this: &mut Self, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.ok(window, cx);
                }
            },
        );
        // `(無題)` is a word of the language.
        let rename = cx.observe_global::<LanguageChange>(|this, cx| {
            if let Some(view) = this.editor.upgrade() {
                this.own_label = own_label_of(view.read(cx), cx);
                cx.notify();
            }
        });
        Self {
            editor,
            scope: cx.focus_handle(),
            owner,
            own_label,
            file,
            // "開いているファイルがある場合には初期状態でそちらを優先" (2004.02.22 じゅうじ)
            use_file: selected.is_none(),
            selected,
            options: DiffOptions::from_flags(remembered(cx).flags),
            notify_not_found: search.notify_not_found,
            wrap: search.wrap,
            destination_ring: Ring::default(),
            side_ring: Ring::default(),
            _subscriptions: vec![subscription, rename],
        }
    }

    /// Alt with the access key of a label (`IsDialogMessage`): uses that control. Returns whether the
    /// letter was one of the dialog's.
    pub(crate) fn use_access_key(
        &mut self,
        letter: char,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let entries = [
            Entry::labelled(labels::BROWSE.text(), true, Use::Browse),
            Entry::labelled(labels::CASE.text(), true, Use::Case),
            Entry::labelled(labels::SPACE.text(), true, Use::Space),
            Entry::labelled(labels::SPACE_CHANGE.text(), true, Use::SpaceChange),
            Entry::labelled(labels::BLANK_LINES.text(), true, Use::BlankLines),
            Entry::labelled(labels::TAB_SPACE.text(), true, Use::TabSpace),
            Entry::labelled(labels::NEW.text(), true, Use::OwnIsOld(false)),
            Entry::labelled(labels::OLD.text(), true, Use::OwnIsOld(true)),
            Entry::labelled(labels::NOTIFY.text(), true, Use::Notify),
            Entry::labelled(labels::WRAP.text(), true, Use::Wrap),
            Entry::keyed(labels::OK_KEY, true, Use::Ok),
            Entry::labelled(labels::CANCEL.text(), true, Use::Cancel),
            Entry::labelled(labels::HELP.text(), true, Use::Help),
        ];
        match pick(letter, &entries) {
            Found::Nothing => return false,
            Found::Several => {}
            Found::One(Use::Browse) => self.browse(window, cx),
            Found::One(Use::Case) => self.options.ignore_case = !self.options.ignore_case,
            Found::One(Use::Space) => {
                self.options.ignore_all_space = !self.options.ignore_all_space
            }
            Found::One(Use::SpaceChange) => {
                self.options.ignore_space_change = !self.options.ignore_space_change;
            }
            Found::One(Use::BlankLines) => {
                self.options.ignore_blank_lines = !self.options.ignore_blank_lines;
            }
            Found::One(Use::TabSpace) => self.options.expand_tabs = !self.options.expand_tabs,
            Found::One(Use::OwnIsOld(old)) => {
                self.set_side(old, cx);
                self.side_ring.focus(side_index(old), window, cx);
            }
            Found::One(Use::Notify) => self.notify_not_found = !self.notify_not_found,
            Found::One(Use::Wrap) => self.wrap = !self.wrap,
            Found::One(Use::Ok) => {
                self.ok(window, cx);
                return true;
            }
            Found::One(Use::Cancel) => {
                self.cancel(window, cx);
                return true;
            }
            Found::One(Use::Help) => self.open_help(cx),
        }
        cx.notify();
        true
    }

    /// 比較するファイル: the one writer of the choice, which `set_file`, `select_window` and the
    /// group's select all call. `use_file` is the file named in the box; otherwise the window
    /// `selected` of the list (kept as it is when `None`).
    fn choose(&mut self, use_file: bool, selected: Option<DocRef>, cx: &mut Context<Self>) {
        if selected.is_some() {
            self.selected = selected;
        }
        debug_assert!(
            use_file || self.selected.is_some(),
            "a window is chosen without any window"
        );
        self.use_file = use_file || self.selected.is_none();
        cx.notify();
    }

    /// The group's select: 外部ファイルを指定 (index 0) or 他の編集中のファイル (index 1, which
    /// is enabled only while there is another file: `CDlgDiff::SetData`).
    fn set_destination(&mut self, use_file: bool, cx: &mut Context<Self>) {
        // "ListBoxが選択されていなかったら，先頭のファイルを選択する"
        let first = (!use_file && self.selected.is_none())
            .then(|| candidates(cx, self.owner).first().map(|c| c.doc))
            .flatten();
        self.choose(use_file, first, cx);
    }

    /// 編集中ファイルが...: the new file (false) or the old file (true). The one writer of the
    /// choice, also for the access keys.
    fn set_side(&mut self, own_is_old: bool, cx: &mut Context<Self>) {
        self.options.own_is_old = own_is_old;
        cx.notify();
    }

    /// The flags of the options as the dialog has them now.
    pub(crate) fn flags(&self) -> u32 {
        self.options.flags()
    }

    /// The two search options of the dialog (for the tests).
    #[cfg(test)]
    pub(crate) fn search_flags(&self) -> (bool, bool) {
        (self.notify_not_found, self.wrap)
    }

    /// Sets the options as the check boxes would (for the tests).
    #[cfg(test)]
    pub(crate) fn set_flags(&mut self, flags: u32) {
        self.options = DiffOptions::from_flags(flags);
    }

    /// The other side the dialog has now, if it has one (`CDlgDiff::GetData` fails without it).
    pub(crate) fn target(&self, cx: &App) -> Option<Target> {
        if self.use_file {
            let text = self.file.read(cx).value().to_string();
            (!text.is_empty()).then(|| Target::File(PathBuf::from(text)))
        } else {
            self.selected.map(Target::Window)
        }
    }

    pub(crate) fn set_file(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        let path = path.to_owned();
        self.file
            .update(cx, |state, cx| state.set_value(path, window, cx));
        self.choose(true, None, cx);
    }

    pub(crate) fn select_window(&mut self, doc: DocRef, cx: &mut Context<Self>) {
        self.choose(false, Some(doc), cx);
    }

    pub fn focus_file(&self, window: &mut Window, cx: &mut Context<Self>) {
        focus_selecting(&self.file, window, cx);
    }

    /// OK: runs the DIFF. Without a file or a window the dialog just closes
    /// (`GetData` is false and `Command_Diff_Dialog` returns).
    pub(crate) fn ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.target(cx);
        let flags = self.flags();
        let previous = remembered(cx);
        remember(cx, Remembered { flags, ..previous });
        // `GetData` keeps all three before it looks for the other side, so a dialog that has
        // none keeps them too. キャンセル keeps nothing; the macro `Diff` has its own flags.
        crate::saved_state::other::remember_diff_flags(cx, flags);
        let (notify_not_found, wrap) = (self.notify_not_found, self.wrap);
        crate::saved_state::search::remember_notify_and_wrap(cx, notify_not_found, wrap);
        let Some(editor) = self.editor.upgrade() else {
            return;
        };
        editor.update(cx, |editor, cx| {
            // the search options of the dialog are the ones of the whole program in Sakura
            let search = editor.search.options();
            editor.search.set_options(SearchOptions {
                notify_not_found,
                wrap,
                ..search
            });
            editor.close_diff_panel(window, cx);
            if let Some(target) = target {
                editor.run_diff(target, flags, window, cx);
            }
        });
    }

    /// `IDC_BUTTON_HELP`: `CDlgDiff` opens the page of `F_DIFF_DIALOG`.
    fn open_help(&self, cx: &mut Context<Self>) {
        crate::support::help::open_function_page(cx, "F_DIFF_DIALOG");
    }

    /// キャンセル.
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor
            .update(cx, |editor, cx| editor.close_diff_panel(window, cx))
            .ok();
    }

    /// 参照: chooses the file. The dialog starts in the folder of the file of this window
    /// (`IDC_BUTTON_DIFF_DST` starts in `m_szFile1`).
    fn browse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = self
            .editor
            .read_with(cx, |editor, cx| {
                editor
                    .document()
                    .read(cx)
                    .path()
                    .and_then(Path::parent)
                    .map(Path::to_owned)
            })
            .ok()
            .flatten();
        let receiver = file_dialog::ask(window, cx, Ask::open(false).start(start));
        cx.spawn_in(window, async move |this, cx| {
            let chosen = receiver.await.ok().flatten();
            if let Some(path) = chosen.and_then(|paths| paths.into_iter().next()) {
                this.update_in(cx, |this, window, cx| {
                    this.set_file(&path.to_string_lossy(), window, cx);
                })
                .ok();
            }
        })
        .detach();
    }

    fn option(
        &self,
        id: &'static str,
        label: &'static str,
        checked: bool,
        change: impl Fn(&mut Self, bool) + 'static,
        cx: &mut Context<Self>,
    ) -> Checkbox {
        Checkbox::new(id)
            .labelled(label)
            .checked(checked)
            .on_click(cx.listener(move |this, value: &bool, _, cx| {
                change(this, *value);
                cx.notify();
            }))
    }
}

impl Focusable for DiffPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.file.read(cx).focus_handle(cx)
    }
}

impl Render for DiffPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let rows: Vec<Candidate> = candidates(cx, self.owner);
        let list = rows.iter().enumerate().map(|(i, row)| {
            let doc = row.doc;
            let selected = !self.use_file && self.selected == Some(doc);
            let mut item =
                crate::a11y::list_row(div().id(("diff-window", i)), &row.label, selected)
                    .px_2()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .child(row.label.clone())
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.select_window(doc, cx);
                    }));
            if selected {
                item = item.bg(rgb(0x2f6fd0)).text_color(rgb(0xffffff));
            }
            item
        });
        let o = self.options;
        let has_candidates = !rows.is_empty();
        // `IDD_DIFF`: the first radio button of each group has `WS_GROUP | WS_TABSTOP`
        // (`sakura_rc.rc`). The two radio buttons of 比較するファイル are the two ends of the
        // group, with the box, 参照 and the list drawn between them.
        let destinations = Group::new(
            &self.destination_ring,
            2,
            Some(destination_index(self.use_file)),
            Rc::new(cx.listener(|this, index: &usize, _, cx| {
                this.set_destination(*index == destination_index(true), cx)
            })),
        );
        let sides = Group::new(
            &self.side_ring,
            2,
            Some(side_index(o.own_is_old)),
            Rc::new(cx.listener(|this, index: &usize, _, cx| {
                this.set_side(*index == side_index(true), cx)
            })),
        );
        let destination = v_flex()
            .gap_1()
            .p_2()
            .border_1()
            .border_color(rgb(0xb0b0b0))
            .child(tr!("diff-compare-with"))
            .child(
                destinations.radio(destination_index(true), "diff-use-file", true, |radio| {
                    radio
                        .labelled(tr!("diff-external-file"))
                        .checked(self.use_file)
                }),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.file)))
                    .child(
                        Button::new("diff-browse")
                            .labelled(labels::BROWSE.text())
                            .on_click(cx.listener(|this, _, window, cx| this.browse(window, cx))),
                    ),
            )
            // without another file the button is greyed out and 外部ファイルを指定 is checked
            // (`CDlgDiff::SetData`: `count == 0`)
            .child(destinations.radio(
                destination_index(false),
                "diff-use-window",
                has_candidates,
                |radio| {
                    radio
                        .labelled(tr!("diff-other-window"))
                        .checked(!self.use_file)
                },
            ))
            .child(
                crate::a11y::list_box(div().id("diff-windows"), tr!("diff-other-window"))
                    .min_h(px(66.))
                    .max_h(px(140.))
                    .overflow_y_scroll()
                    .bg(rgb(0xffffff))
                    .border_1()
                    .border_color(rgb(0xb0b0b0))
                    .children(list),
            );
        let options = v_flex()
            .gap_1()
            .child(self.option(
                "diff-case",
                labels::CASE.text(),
                o.ignore_case,
                |s, v| s.options.ignore_case = v,
                cx,
            ))
            .child(self.option(
                "diff-space",
                labels::SPACE.text(),
                o.ignore_all_space,
                |s, v| s.options.ignore_all_space = v,
                cx,
            ))
            .child(self.option(
                "diff-space-change",
                labels::SPACE_CHANGE.text(),
                o.ignore_space_change,
                |s, v| s.options.ignore_space_change = v,
                cx,
            ))
            .child(self.option(
                "diff-blank-lines",
                labels::BLANK_LINES.text(),
                o.ignore_blank_lines,
                |s, v| s.options.ignore_blank_lines = v,
                cx,
            ))
            .child(self.option(
                "diff-tab-space",
                labels::TAB_SPACE.text(),
                o.expand_tabs,
                |s, v| s.options.expand_tabs = v,
                cx,
            ));
        let side = v_flex()
            .gap_1()
            .child(tr!("diff-own-is"))
            .child(
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .child(sides.radio(side_index(false), "diff-new", true, |radio| {
                        radio.labelled(labels::NEW.text()).checked(!o.own_is_old)
                    }))
                    .child(sides.radio(side_index(true), "diff-old", true, |radio| {
                        radio.labelled(labels::OLD.text()).checked(o.own_is_old)
                    })),
            )
            .child(tr!("diff-jump"))
            .child(self.option(
                "diff-notify",
                labels::NOTIFY.text(),
                self.notify_not_found,
                |s, v| s.notify_not_found = v,
                cx,
            ))
            .child(self.option(
                "diff-wrap",
                labels::WRAP.text(),
                self.wrap,
                |s, v| s.wrap = v,
                cx,
            ))
            .child(self.option(
                "diff-notify-none",
                tr!("diff-check-notify-none"),
                o.notify_no_diff,
                |s, v| s.options.notify_no_diff = v,
                cx,
            ));
        let buttons = h_flex()
            .gap_2()
            .flex_wrap()
            .child(
                Button::new("diff-ok")
                    .labelled(tr!("common-button-ok"))
                    .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx))),
            )
            .child(
                Button::new("diff-cancel")
                    .labelled(labels::CANCEL.text())
                    .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx))),
            )
            .child(
                Button::new("diff-help")
                    .labelled(labels::HELP.text())
                    .on_click(cx.listener(|this, _, _, cx| this.open_help(cx))),
            );
        crate::a11y::dialog(div().id("diff-panel"), tr!("diff-title"))
            .track_focus(&self.scope)
            .keep_tab_inside(&self.scope)
            // F1: the page of the dialog
            .on_help_key("F_DIFF_DIALOG")
            .absolute()
            // mouse events stop here: a click on the panel must not move the caret
            .occlude()
            .top(px(8.))
            .right(px(24.))
            .w(px(560.))
            .p_2()
            .gap_2()
            .flex()
            .flex_col()
            .bg(rgb(0xf6f6f6))
            .text_color(rgb(0x1e1e1e))
            .text_size(px(13.))
            .border_1()
            .border_color(rgb(0xb0b0b0))
            .rounded_md()
            .shadow_md()
            // Alt+letter works from the box of the file too, and does not type the letter
            .on_access_key(move |letter, window, cx| {
                this.update(cx, |panel, cx| panel.use_access_key(letter, window, cx))
            })
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.cancel(window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(tr!("diff-title")),
            )
            .child(tr!("diff-own-file", file = self.own_label.as_str()))
            .child(destination)
            .child(
                h_flex()
                    .gap_4()
                    .flex_wrap()
                    .items_start()
                    .child(options)
                    .child(side),
            )
            .child(buttons)
    }
}

/// The label of this window for the top of the dialogs: the name, ` *` when modified and the
/// encoding unless it is Shift_JIS (`GetMenuFullLabel_WinListNoEscape` without the number).
pub(crate) fn own_label(
    path: Option<&Path>,
    names: &crate::file_names::FileNames,
    modified: bool,
    encoding: matsu_core::encoding::Encoding,
) -> String {
    let bracket = if encoding == matsu_core::encoding::Encoding::ShiftJis {
        String::new()
    } else {
        encoding.bracket_name()
    };
    format!(
        "{}{}{}",
        names.name_of(path, None, true),
        if modified { " *" } else { "" },
        bracket
    )
}

/// [`own_label`] of the document that `view` shows.
pub(super) fn own_label_of(view: &EditorView, cx: &App) -> String {
    let shared = view.document().read(cx);
    own_label(
        shared.path(),
        &crate::file_names::current(cx),
        shared.model().is_modified(),
        shared.file().encoding,
    )
}

impl EditorView {
    /// `F_DIFF_DIALOG`: opens the DIFF dialog with what the last one left. The window that fits
    /// this window's file name best is selected.
    pub fn open_diff_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // one of the dialogs of this kind at a time
        self.close_compare_panel(window, cx);
        let owner = Owner {
            view: cx.entity_id(),
            document: self.document.entity_id(),
        };
        let (path, encoding) = {
            let shared = self.document.read(cx);
            (shared.path().map(Path::to_path_buf), shared.file().encoding)
        };
        let others = candidates(cx, owner);
        let selected =
            best_candidate(path.as_deref(), encoding, &others, true).map(|i| others[i].doc);
        let label = own_label_of(self, cx);
        // The two search options start as the last dialog of any window left them
        // (`CDlgDiff::SetData` reads the shared data).
        let search = crate::saved_state::search::saved(cx).options();
        let editor = cx.weak_entity();
        match &self.diff.panel {
            Some(panel) => panel.update(cx, |panel, cx| panel.focus_file(window, cx)),
            None => {
                let panel =
                    cx.new(|cx| DiffPanel::new(editor, owner, label, selected, search, window, cx));
                panel.update(cx, |panel, cx| panel.focus_file(window, cx));
                self.diff.panel = Some(panel);
            }
        }
        cx.notify();
    }

    /// Closes the dialog and gives the focus back to the text.
    pub fn close_diff_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.diff.panel.take().is_some() {
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    /// Whether the dialog is open.
    pub fn diff_panel_open(&self) -> bool {
        self.diff.panel.is_some()
    }
}
