//! The file association of the type list: the check boxes 右クリックメニューに追加 and
//! ダブルクリックで開く (`IDC_CHECK_EXT_RMENU`, `IDC_CHECK_EXT_DBLCLICK`) and the warning before
//! the first change (`CDlgTypeList::AlertFileAssociation`, `STR_DLGTYPELIST_ACC`).
//!
//! Sakura: `CDlgTypeList::DispatchEvent` (`LBN_SELCHANGE` and the two `BN_CLICKED`) in
//! `sakura_core/typeprop/CDlgTypeList.cpp`. The registry is in `matsu_platform::file_association`.
//! Linux has the same check boxes on the user's `mimeapps.list` (`file_association::xdg`): there
//! 右クリックメニューに追加 only shows whether MATSU is declared for the type (the package does
//! that; it is grey), and ダブルクリックで開く makes MATSU the default for it and declares what
//! is missing. macOS has the same two boxes (`file_association::mac`): the app declares its types in
//! `Info.plist`, so 右クリックメニューに追加 only shows that, and ダブルクリックで開く asks the
//! system to make MATSU the default app of each type (the system may ask the user to confirm). macOS
//! has no call that takes a default away, so that box cannot be turned off here: a click on it says
//! how to choose another app in Finder.
//!
//! The state of the selected type is read from the registry when the dialog opens, when the
//! selection changes and after every write (`LBN_SELCHANGE`), and kept only to draw the check
//! boxes. A click never trusts it: it reads the registry again and toggles from that, so a type
//! that shares an extension with another, or another program that changed the registry while the
//! dialog is open, cannot make the click do the wrong thing.
//!
//! The check boxes have no access keys in Sakura (`IDC_CHECK_EXT_RMENU` and `IDC_CHECK_EXT_DBLCLICK`
//! in `sakura_core/sakura_rc.rc`, lines 684-685: no `&` in the labels). Here they are tab stops of
//! the dialog and Space presses the one that has the focus. A grey one keeps its focus handle (a
//! handle without a drawn node would leave the window's focus nowhere and lose Esc and Enter) and
//! does nothing for Space.

use std::io;

use gpui::AppContext as _;
use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use matsu_platform::file_association::{
    self, Applied, CancelFlag, CancelOnDrop, Change, TypeOutcome, TypeState,
};

use super::list::TypeList;
use super::with_user;

/// `STR_DLGTYPELIST_ACC`: asked before the first change in the dialog.
const ALERT: &str = "Windowsの関連付け設定を変更しようとしています。\n\
    この操作は同じ設定を利用する他のソフトにも影響を与える可能性があります。\n\
    実施しますか？";
/// The same question on Linux (not in Sakura): the setting is by MIME type, so it also reaches the
/// extensions that share the type (`.txt` and `.conf` are both `text/plain`).
const ALERT_LINUX: &str = "ファイルの関連付け設定（mimeapps.list）を変更しようとしています。\n\
    設定は MIME の種類ごとなので、同じ種類の他の拡張子や、他のソフトにも影響する可能性があります。\n\
    実施しますか？";
/// The same question on macOS (not in Sakura): the setting is by type, and the system may ask too.
const ALERT_MAC: &str = "ファイルの関連付け設定（既定のアプリ）を変更しようとしています。\n\
    設定は種類ごとなので、同じ種類の他の拡張子や、他のソフトにも影響する可能性があります。\n\
    macOS が、変更の確認を求めることがあります。\n\
    実施しますか？";
/// macOS cannot take a default application away again: said when the box is clicked while it is on.
const NOT_OFF_MAC: &str = "macOS には、既定のアプリを外す操作がないため、ここでは外せません。\n\
    別のアプリで開くようにするには、Finder でその拡張子のファイルを選び、\
    「情報を見る」の「このアプリケーションで開く」でアプリを選んで、「すべてを変更…」を押してください。";
/// `STR_DLGTYPELIST_ERR1`: the association failed.
const ERROR_ASSOCIATE: &str = "関連付けに失敗しました\n";
/// `STR_DLGTYPELIST_ERR2`: removing the association failed.
const ERROR_UNASSOCIATE: &str = "関連付け解除に失敗しました\n";
/// The state could not be read (not in Sakura: it has no such failure).
const ERROR_READ: &str = "関連付けの状態を読めませんでした\n";

/// The labels of the check boxes (`IDD_TYPELIST`: `sakura_core/sakura_rc.rc`).
const MENU_LABEL: &str = "右クリックメニューに追加";
const DEFAULT_LABEL: &str = "ダブルクリックで開く";

/// Where the association is read and written: the registry of Windows, or a fake in the tests.
pub(super) trait Backend: Send + Sync {
    /// Does this OS have the association at all?
    fn supported(&self) -> bool;
    fn read(&self, exts: &str) -> io::Result<TypeState>;
    /// `cancel` turns on when the list is closed while the write runs: a long wait must end then.
    fn write(&self, exts: &str, change: Change, cancel: &CancelFlag) -> io::Result<Applied>;
    /// Can 右クリックメニューに追加 be changed (and is ダブルクリックで開く grey without it)? Not
    /// on Linux, where it only shows what is declared.
    fn menu_editable(&self) -> bool {
        true
    }
    /// The question before the first change.
    fn alert(&self) -> &'static str {
        ALERT
    }
    /// Can ダブルクリックで開く be turned off again? Not on macOS.
    fn can_turn_off(&self) -> bool {
        true
    }
    /// What to tell the user who clicks ダブルクリックで開く while it is on and cannot be turned off.
    fn cannot_turn_off(&self) -> &'static str {
        NOT_OFF_MAC
    }
}

/// The real thing (`matsu_platform::file_association`).
pub(super) struct System;

impl Backend for System {
    fn supported(&self) -> bool {
        file_association::supported()
    }

    fn read(&self, exts: &str) -> io::Result<TypeState> {
        file_association::current_type_state(exts)
    }

    fn write(&self, exts: &str, change: Change, cancel: &CancelFlag) -> io::Result<Applied> {
        file_association::apply_to_system(exts, change, cancel)
    }

    fn menu_editable(&self) -> bool {
        file_association::menu_editable()
    }

    fn alert(&self) -> &'static str {
        if cfg!(windows) {
            ALERT
        } else if cfg!(target_os = "macos") {
            ALERT_MAC
        } else {
            ALERT_LINUX
        }
    }

    fn can_turn_off(&self) -> bool {
        file_association::can_turn_off()
    }
}

/// What the check boxes show: the state read for the selected type, or why it could not be read.
/// Everything is made when it is read, so drawing only borrows it.
pub(super) struct Shown {
    pub(super) menu: bool,
    pub(super) default: bool,
    /// The type has an extension that can be associated.
    available: bool,
    /// What to tell the user under the check boxes: why the state is unknown, or that Windows
    /// opens another program (`overridden_note`).
    pub(super) note: Option<gpui::SharedString>,
}

/// The height of a line of the note and the characters in one (12 px text in a 460 px column).
const NOTE_LINE: f32 = 16.;
const NOTE_CHARS_PER_LINE: usize = 36;
/// The row of the two check boxes and the gap above it.
const BOXES_HEIGHT: f32 = 32.;

/// How much of the window the association section takes below the list: nothing where this OS has
/// none, else the check boxes and the lines of the note that is shown (a long note wraps).
pub(super) fn section_height(note: Option<&str>) -> f32 {
    let lines = note.map_or(0, |text| {
        text.split('\n')
            .map(|line| line.chars().count().div_ceil(NOTE_CHARS_PER_LINE).max(1))
            .sum::<usize>()
    });
    BOXES_HEIGHT + lines as f32 * NOTE_LINE
}

/// The most height the rows of the list may take: the window less what the dialog needs around
/// the rows (`FIXED`: title, line of text, padding and the margins of the window) and the
/// association section. (The panel as a whole scrolls inside the area it is drawn over, see
/// `TypeList::render`; this keeps the list from being taller than that needs.) The section grows with its note, so a small window keeps the dialog's
/// bottom in view (the list scrolls instead).
pub(super) fn rows_budget(viewport_height: f32, section: f32) -> f32 {
    const FIXED: f32 = 170.;
    (viewport_height - FIXED - section).max(66.)
}

impl TypeList {
    /// The height the association section takes, for `rows_budget`.
    pub(super) fn association_height(&self) -> f32 {
        self.association
            .as_ref()
            .map_or(0., |shown| section_height(shown.note.as_deref()))
    }
}

impl Shown {
    fn of(read: io::Result<TypeState>) -> Self {
        match read {
            Ok(s) => {
                let note = [
                    overridden_note(&s.overridden),
                    chosen_note(&s.chosen),
                    inactive_note(&s.inactive),
                    other_apps_note(&s.other_default),
                    not_installed_note(s.not_installed),
                ]
                .into_iter()
                .flatten()
                .reduce(|a, b| format!("{a}\n{b}"))
                .map(Into::into);
                Self {
                    menu: s.menu,
                    default: s.default,
                    available: s.available,
                    note,
                }
            }
            Err(e) => Self {
                menu: false,
                default: false,
                available: false,
                note: Some(format!("{ERROR_READ}{e}").into()),
            },
        }
    }
}

/// What to tell the user about the extensions where the double click is off but Windows still
/// opens MATSU because the user chose it in the default apps (a program cannot change that).
/// `None` when there are none.
pub(super) fn chosen_note(extensions: &[String]) -> Option<String> {
    if extensions.is_empty() {
        return None;
    }
    let list = extensions
        .iter()
        .map(|e| format!(".{e}"))
        .collect::<Vec<_>>()
        .join(" ");
    Some(format!(
        "{list} は、Windows の「既定のアプリ」で MATSU Editor が選ばれているため、\
         このチェックによらず、ダブルクリックでは MATSU Editor が開きます。変えるには、Windows の\
         設定の「アプリ」の「既定のアプリ」で、拡張子ごとに別のアプリを選んでください。"
    ))
}

/// What to tell the user about the extensions where Windows opens another program for the double
/// click although MATSU is registered (`UserChoice`, which a program cannot change). `None` when
/// there are none.
pub(super) fn overridden_note(extensions: &[String]) -> Option<String> {
    if extensions.is_empty() {
        return None;
    }
    let list = extensions
        .iter()
        .map(|e| format!(".{e}"))
        .collect::<Vec<_>>()
        .join(" ");
    Some(format!(
        "{list} は、Windows の「既定のアプリ」で別のアプリが選ばれているため、\
         ダブルクリックではそのアプリが開きます。MATSU Editor で開くには、Windows の設定の\
         「アプリ」の「既定のアプリ」で、拡張子ごとに MATSU Editor を選んでください。"
    ))
}

/// Linux: the extensions whose own MIME type is written but not active, because
/// `update-mime-database` is not installed. `None` when there are none.
pub(super) fn inactive_note(extensions: &[String]) -> Option<String> {
    if extensions.is_empty() {
        return None;
    }
    let list = extensions
        .iter()
        .map(|e| format!(".{e}"))
        .collect::<Vec<_>>()
        .join(" ");
    Some(format!(
        "{list} の種類は書きましたが、update-mime-database が見つからないため、まだ有効ではありません。\
         shared-mime-info を入れてから、もう一度押してください。"
    ))
}

/// macOS: the types whose default application is not MATSU, with the application that the system
/// answers. `None` when there are none.
pub(super) fn other_apps_note(types: &[(String, String)]) -> Option<String> {
    if types.is_empty() {
        return None;
    }
    let lines = types
        .iter()
        .map(|(id, app)| {
            if app.is_empty() {
                format!("{id}: 既定のアプリなし")
            } else {
                format!("{id}: {app}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some(format!(
        "ダブルクリックで開くアプリが MATSU Editor でない種類:\n{lines}"
    ))
}

/// macOS, after turning an association on: one message for the whole action, with the types that
/// are MATSU's now, the types that are refused or failed with the system's own words, and the
/// reminder that the system may ask for a confirmation. `None` when nothing was tried.
pub(super) fn outcome_note(outcomes: &[TypeOutcome]) -> Option<String> {
    if outcomes.is_empty() {
        return None;
    }
    let names = |done: bool| {
        outcomes
            .iter()
            .filter(|o| o.error.is_none() == done)
            .map(|o| o.name.as_str())
            .collect::<Vec<_>>()
    };
    let done = names(true);
    let mut parts = Vec::new();
    if !done.is_empty() {
        parts.push(format!(
            "MATSU Editor を既定のアプリにした種類:\n{}",
            done.join("\n")
        ));
    }
    let failed: Vec<String> = outcomes
        .iter()
        .filter_map(|o| o.error.as_ref().map(|e| format!("{}: {e}", o.name)))
        .collect();
    if !failed.is_empty() {
        parts.push(format!(
            "既定のアプリにできなかった種類（拒まれたか、失敗した）:\n{}",
            failed.join("\n")
        ));
    }
    parts.push(
        "macOS は、変更の確認を求めることがあります。許可しなかった種類は、変わりません。"
            .to_owned(),
    );
    Some(parts.join("\n\n"))
}

/// Linux, after turning an association on: what the desktop itself answers (`xdg-mime query
/// default`) when it is not MATSU. Other settings that MATSU does not read or write (a file of the
/// desktop, one of the system) win over the user's `mimeapps.list`. `None` when the desktop says
/// MATSU, or when `xdg-mime` is not there (nothing is then known).
pub(super) fn other_default_note(applied: &Applied) -> Option<String> {
    if applied.other_default.is_empty() {
        return None;
    }
    let lines = applied
        .other_default
        .iter()
        .map(|(mime, answer)| {
            if answer.is_empty() {
                format!("{mime}: 既定のアプリなし")
            } else {
                format!("{mime}: {answer}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some(format!(
        "設定は書きましたが、デスクトップのほかの設定が優先されていて、既定は MATSU Editor に\
         なっていません（デスクトップの答え）。\n{lines}\n\
         MATSU Editor は、デスクトップごとの設定やシステムの設定のファイルを書き換えません。"
    ))
}

/// Linux: MATSU's `.desktop` file is not installed (a tar.gz that was only unpacked), so no type can
/// be declared. `None` when it is.
pub(super) fn not_installed_note(not_installed: bool) -> Option<String> {
    not_installed.then(|| {
        if cfg!(target_os = "macos") {
            return "MATSU Editor が「MATSU Editor.app」から起動していないため、macOS は MATSU Editor を\
                 開けるアプリとして知りません。/Applications などに置いたアプリから起動してください。"
                .to_owned();
        }
        format!(
            "{} が見つかりません。.deb か .rpm で入れるか、tar.gz の README.txt のとおり、\
             このファイルを ~/.local/share/applications/ に置いてください。",
            file_association::LINUX_DESKTOP_ID
        )
    })
}

impl TypeList {
    /// The extension list of the selected type.
    fn selected_exts(&self, cx: &App) -> String {
        with_user(cx, |user| {
            user.document_types()
                .get(self.selected)
                .map(|t| t.type_exts.clone())
                .unwrap_or_default()
        })
    }

    /// Reads what the check boxes show for the selected type. Called when the selection changes,
    /// not while drawing. A failure is kept as the text to show and is read again next time.
    pub(super) fn read_association(&mut self, cx: &App) {
        self.association = if self.backend.supported() {
            let exts = self.selected_exts(cx);
            Some(Shown::of(self.backend.read(&exts)))
        } else {
            None
        };
    }

    /// The click on a check box, or Space on it. The wanted state is the turned round state that
    /// the box shows (not a toggle of what the registry holds later). The warning comes first,
    /// once for the dialog; what the registry holds is read again after it (`apply_association`),
    /// because another program may have changed it while the question was open.
    fn change_association(&mut self, menu: bool, window: &mut Window, cx: &mut Context<Self>) {
        // One write at a time; a second click while it runs does nothing.
        if !self.backend.supported() || self.write_task.is_some() {
            return;
        }
        let Some(shown) = self.association.as_ref() else {
            return;
        };
        // ダブルクリック is grey while 右クリック is off (`EnableWindow(hwndDblClick, m_bExtRMenu)`),
        // and 右クリック is grey where it cannot be changed.
        let editable = self.backend.menu_editable();
        if !shown.available || (menu && !editable) || (!menu && !shown.menu && editable) {
            return;
        }
        // The box is on and cannot be turned off here: say what the user can do instead.
        if !menu && shown.default && !self.backend.can_turn_off() {
            let message = self.backend.cannot_turn_off();
            self.say(message, window, cx);
            return;
        }
        let change = if menu {
            Change::Menu(!shown.menu)
        } else {
            Change::Default(!shown.default)
        };
        let exts = self.selected_exts(cx);
        if self.alerted {
            self.apply_association(exts, change, window, cx);
        } else {
            self.confirm(self.backend.alert(), window, cx, move |this, window, cx| {
                this.alerted = true;
                this.apply_association(exts, change, window, cx);
            });
        }
    }

    /// Does what `change` asks for the type with the extension list `exts`: reads the state now,
    /// writes only when it is not that already, says why when it fails, and reads the state again
    /// either way.
    ///
    /// The write runs on a background task that this list owns (`write_task`): it may run
    /// `update-mime-database`, which reads files on a disk that can be slow, and it must not freeze
    /// the window. Closing the list drops the task and with it a [`CancelOnDrop`]: the writer sees the
    /// flag and ends a long wait (macOS waits up to two minutes for the user to confirm) within a
    /// fraction of a second. A short step that has begun on Linux ends by itself (the tool has a
    /// time limit of its own). The reads of the state stay
    /// on the UI thread: they are a few small files, as the reads of the registry on Windows, and
    /// the check boxes need the answer when the selection changes (a task would have to draw an
    /// unknown state in between and order the answers).
    ///
    /// A write can leave things half done (see `file_association::xdg::system`): a failed run of
    /// `update-mime-database` leaves the XML of the user behind, and the state then says that the
    /// types are "inactive".
    fn apply_association(
        &mut self,
        exts: String,
        change: Change,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let state = match self.backend.read(&exts) {
            Ok(state) => state,
            Err(e) => {
                self.say(&format!("{ERROR_READ}{e}"), window, cx);
                self.read_association(cx);
                cx.notify();
                return;
            }
        };
        // Two questions can have been answered one after the other: only one write at a time.
        if self.write_task.is_some() {
            self.read_association(cx);
            cx.notify();
            return;
        }
        let (Change::Menu(wanted) | Change::Default(wanted)) = change;
        let current = match change {
            Change::Menu(_) => state.menu,
            Change::Default(_) => state.default,
        };
        let editable = self.backend.menu_editable();
        let allowed = state.available
            && match change {
                Change::Menu(_) => editable,
                // Grey while 右クリック is off, where that can be changed.
                Change::Default(_) => state.menu || !editable,
            };
        if current == wanted || (!allowed && wanted) {
            // Somebody else did it already, or the state changed so that the box is grey now.
            self.read_association(cx);
            cx.notify();
            return;
        }
        let backend = self.backend.clone();
        self.write_task = Some(cx.spawn_in(window, async move |this, cx| {
            // The task owns the end that cancels: dropping the task (the list closes) drops this
            // with the future and tells the writer to stop waiting.
            let cancel = CancelOnDrop::new();
            let flag = cancel.flag();
            let result = cx
                .background_spawn(async move { backend.write(&exts, change, &flag) })
                .await;
            drop(cancel);
            this.update_in(cx, |this, window, cx| {
                this.write_task = None;
                match result {
                    // A write that went through is not a success when the desktop's own answer is
                    // another application (a setting that MATSU does not touch wins): say so.
                    Ok(applied) => {
                        this.read_association(cx);
                        let note = [
                            outcome_note(&applied.outcomes),
                            other_default_note(&applied),
                        ]
                        .into_iter()
                        .flatten()
                        .reduce(|a, b| format!("{a}\n\n{b}"));
                        if wanted && let Some(note) = note {
                            this.say(&note, window, cx);
                        }
                    }
                    Err(e) => {
                        let head = if change == Change::Menu(false) {
                            ERROR_UNASSOCIATE
                        } else {
                            ERROR_ASSOCIATE
                        };
                        this.say(&format!("{head}{e}"), window, cx);
                        this.read_association(cx);
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// The check boxes under the list; nothing where this OS has no association.
    pub(super) fn render_association(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let shown = self.association.as_ref()?;
        let editable = self.backend.menu_editable();
        let available = shown.available && editable;
        let can_default = shown.available && (shown.menu || !editable);
        let menu = crate::a11y::disabled(
            check_box(
                "type-list-ext-menu",
                MENU_LABEL,
                shown.menu,
                available,
                &self.menu_focus,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.change_association(true, window, cx)
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "space" {
                    this.change_association(true, window, cx);
                    cx.stop_propagation();
                }
            })),
            !available,
        );
        let default = crate::a11y::disabled(
            check_box(
                "type-list-ext-default",
                DEFAULT_LABEL,
                shown.default,
                can_default,
                &self.default_focus,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.change_association(false, window, cx)
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "space" {
                    this.change_association(false, window, cx);
                    cx.stop_propagation();
                }
            })),
            !can_default,
        );
        Some(
            div()
                .flex_none()
                .mt_2()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().flex().child(menu).child(default))
                .children(shown.note.as_ref().map(|text| {
                    crate::a11y::text(div().id("type-list-ext-note"), text)
                        .max_w(px(460.))
                        .text_size(px(12.))
                        .text_color(rgb(0x9a3412))
                        .child(text.clone())
                }))
                .into_any_element(),
        )
    }
}

/// A check box, grey while it is not `enabled`. It always has its focus handle, so that the
/// window's focus never points at a node that is not drawn when the box turns grey; a grey one
/// does nothing for a key (`change_association` reads the registry and does not write).
fn check_box(
    id: &'static str,
    label: &'static str,
    checked: bool,
    enabled: bool,
    focus: &FocusHandle,
) -> gpui::Stateful<gpui::Div> {
    let color = if enabled { super::list::TEXT } else { 0x888888 };
    let element = div()
        .id(id)
        .role(gpui::Role::CheckBox)
        .aria_label(label)
        .aria_toggled(if checked {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .flex()
        .items_center()
        .gap_2()
        .mr_4()
        .text_color(rgb(color))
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
                .child(if checked { "✓" } else { "" }),
        )
        .child(label);
    let element = element.track_focus(focus);
    if enabled {
        element.cursor_pointer()
    } else {
        element
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_note_takes_rows_from_the_list_in_a_small_window() {
        let none = section_height(None);
        let note = overridden_note(&["c".to_owned(), "h".to_owned()]).unwrap();
        let with_note = section_height(Some(&note));
        assert!(with_note > none + 3. * NOTE_LINE, "{with_note} {none}");
        // The budget of the rows shrinks by what the section takes, down to a floor.
        assert_eq!(rows_budget(600., none), 600. - 170. - none);
        assert!(rows_budget(600., with_note) < rows_budget(600., none));
        assert_eq!(rows_budget(200., with_note), 66.);
        // The dialog stays inside the window: rows + the rest <= the window (above the floor).
        let rows = rows_budget(600., with_note);
        assert!(rows + 170. + with_note <= 600.);
    }

    #[test]
    fn the_note_names_the_extensions_and_says_where_to_change_it() {
        assert_eq!(overridden_note(&[]), None);
        let note = overridden_note(&["c".to_owned(), "h".to_owned()]).unwrap();
        assert!(note.starts_with(".c .h は"), "{note}");
        assert!(note.contains("既定のアプリ"), "{note}");
    }

    fn outcome(name: &str, error: Option<&str>) -> TypeOutcome {
        TypeOutcome {
            name: name.to_owned(),
            error: error.map(str::to_owned),
        }
    }

    #[test]
    fn one_message_names_the_types_done_the_ones_refused_and_the_confirmation() {
        assert_eq!(outcome_note(&[]), None);
        // All done: no list of failures.
        let all = outcome_note(&[
            outcome("public.plain-text", None),
            outcome("public.log", None),
        ])
        .unwrap();
        assert!(all.contains("public.plain-text\npublic.log"), "{all}");
        assert!(!all.contains("できなかった"), "{all}");
        assert!(all.contains("確認"), "{all}");
        // Some refused: both lists, the error in the system's words.
        let some = outcome_note(&[
            outcome("public.plain-text", None),
            outcome("public.log", Some("The user declined the change")),
        ])
        .unwrap();
        assert!(some.contains("既定のアプリにした種類"), "{some}");
        assert!(
            some.contains("public.log: The user declined the change"),
            "{some}"
        );
        assert!(some.contains("確認"), "{some}");
        // All failed: no list of what was done.
        let none = outcome_note(&[outcome(".zzz", Some("no text type"))]).unwrap();
        assert!(!none.contains("既定のアプリにした種類"), "{none}");
        assert!(none.contains(".zzz: no text type"), "{none}");
        assert!(none.contains("確認"), "{none}");
    }

    #[test]
    fn the_types_that_another_app_opens_are_named_with_the_app() {
        assert_eq!(other_apps_note(&[]), None);
        let note = other_apps_note(&[
            ("public.plain-text".to_owned(), "TextEdit".to_owned()),
            ("public.log".to_owned(), String::new()),
        ])
        .unwrap();
        assert!(note.contains("public.plain-text: TextEdit"), "{note}");
        assert!(note.contains("public.log: 既定のアプリなし"), "{note}");
    }
}
