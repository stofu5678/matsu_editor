// Ported from Sakura Editor (https://github.com/sakura-editor/sakura) and modified for MATSU Editor.
//
// Original files: sakura_core/cmd/CViewCommander_Outline.cpp, sakura_core/cmd/CViewCommander_Bookmark.cpp
//
// Original copyright notices of those files:
//   Copyright (C) 1998-2001, Norio Nakatani
//   Copyright (C) 2000-2014, the authors named in the original files (genta, zenryaku, Moca,
//     aroka, hor, YAZAKI, little YOSHI, ryoji, syat and others)
//   Copyright (C) 2018-2022, Sakura Editor Organization
//
// This file is derived from the files above and was modified: the C++ code (a UTF-16 buffer
// walked with `CDocLineMgr`, the results put in `CFuncInfoArr`, a Windows dialog) was rewritten in
// Rust on the lines of `LineSource`, the positions in the layout are left to the window, and the
// tests are new.
//
// zlib License
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
//
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
//
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.

//! Sakura's アウトライン解析 (`F_OUTLINE`, `F_OUTLINE_TOGGLE`), ブックマークの一覧 (`F_BOOKMARK_VIEW`)
//! and 次 / 前の関数リストマーク (`F_FUNCLIST_NEXT`, `F_FUNCLIST_PREV`).
//!
//! * The analyzers are the crate `matsu-outline` (no window; it reads the document line by line).
//! * [`pane`] is the dialog of Sakura (`CDlgFuncList`) as a pane of the window, one per window. It
//!   follows the active tab. Sakura's dialog docks at any side or floats: [`dock`] keeps the side,
//!   the size and the sort under Sakura's keys (`eOutlineDockSide` and the others), [`layout`]
//!   puts the pane at its side with the bar that sizes it, and [`menu`] is the right-click menu
//!   that changes them. The floating form is drawn over the text, in the window (see
//!   [`layout`]). The check boxes 自動的に閉じる and フォーカスを移す only matter for the floating
//!   dialog of Sakura (a docked dialog gives the focus back to the text), so they are not here;
//!   空行を無視する is, for the bookmark list.
//! * [`file_tree`] is Sakura's file tree (`F_FILETREE`, ファイルツリー), which the same dialog shows
//!   in place of an analysis: the pane builds it from the settings instead of the document.
//! * [`file_tree_dialog`] is the dialog 「ファイルツリー設定」 (`CDlgFileTree`) that the 設定 button of the
//!   pane opens while the pane shows the file tree.
//! * Here: what the commands do (`Command_FUNCLIST`), and the jumps between the function list marks.
//!
//! Sakura: `sakura_core/cmd/CViewCommander_Outline.cpp`, `sakura_core/outline/CDlgFuncList.cpp`,
//! `sakura_core/cmd/CViewCommander_Bookmark.cpp`.

pub(crate) mod dock;
#[cfg(test)]
mod dock_tests;
pub(crate) mod drop;
#[cfg(test)]
mod drop_tests;
pub(crate) mod file_tree;
pub(crate) mod file_tree_dialog;
#[cfg(test)]
mod file_tree_tests;
#[cfg(test)]
mod float_tests;
#[cfg(test)]
mod float_ui_tests;
pub(crate) mod layout;
#[cfg(test)]
mod layout_tests;
pub(crate) mod menu;
#[cfg(test)]
mod menu_key_tests;
#[cfg(test)]
mod menu_tests;
pub(crate) mod pane;
#[cfg(test)]
mod plugin_tests;
#[cfg(test)]
mod tests;

use gpui::{AppContext as _, Context, Entity, Global, Window};
use matsu_commands::context::FuncListJump;
use matsu_core::search::Direction;
use matsu_i18n::tr;
use matsu_outline::OutlineKind;

use crate::app::Workspace;
use crate::search::state::{not_found_status, wrapped_message};
use crate::view::EditorView;
use dock::DockSide;
use pane::OutlinePane;

/// What was asked for: the outline of the document type (`OUTLINE_DEFAULT`), the bookmarks
/// (`OUTLINE_BOOKMARK`) or the file tree (`OUTLINE_FILETREE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Requested {
    Default,
    Bookmark,
    FileTree,
}

/// What a command does when the pane is open (`SHOW_NORMAL`, `SHOW_RELOAD`, `SHOW_TOGGLE`; the
/// argument of the macro `Outline`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Show {
    /// Show it; the same kind only gets the focus.
    Normal,
    /// Show it and analyze again.
    Reload,
    /// Close it if it shows the same kind.
    Toggle,
}

impl Show {
    /// The argument of `F_OUTLINE` and `F_BOOKMARK_VIEW` (`lparam1`).
    pub(crate) fn from_argument(value: i64) -> Self {
        match value {
            1 => Self::Reload,
            2 => Self::Toggle,
            _ => Self::Normal,
        }
    }
}

/// The check boxes of the dialog that are kept for the whole program (`m_sOutline`). They are not
/// written to the settings file yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct OutlineOptions {
    /// 空行を無視する (`m_bMarkUpBlankLineEnable`) of the bookmark list.
    pub ignore_blank_bookmarks: bool,
}

impl Global for OutlineOptions {}

/// 見出し記号 of the common settings page 書式 (`m_szMidashiKigou`): the characters a line of a
/// text starts with to be a topic of the outline. Without it the outline uses Sakura's default.
#[derive(Clone, Debug)]
pub(crate) struct HeadingMarks(pub(crate) String);

impl Global for HeadingMarks {}

/// The kind of outline for `requested` in the view: the one of the document type, with C/C++ settled
/// by the file name (`Command_FUNCLIST`).
pub(crate) fn resolve_kind<T: 'static>(
    requested: Requested,
    view: &Entity<EditorView>,
    cx: &mut Context<T>,
) -> OutlineKind {
    match requested {
        Requested::Bookmark => return OutlineKind::Bookmark,
        Requested::FileTree => return OutlineKind::FileTree,
        Requested::Default => {}
    }
    let view = view.read(cx);
    let setting = view.view_settings().outline.kind;
    // A number Sakura's analyzers do not serve is asked of the plugins, and without one it is the text
    // topics (`Command_FUNCLIST`, the `default:` branch).
    let kind = match OutlineKind::known_setting(setting) {
        Some(kind) => kind,
        None if crate::plugin_outline::find(cx, setting).is_some() => {
            return OutlineKind::Plugin(setting);
        }
        None => OutlineKind::Text,
    };
    if kind == OutlineKind::CCpp {
        let path = view
            .document()
            .read(cx)
            .path()
            .map(|p| p.to_string_lossy().into_owned());
        return match matsu_outline::cpp::kind_of_file_name(path.as_deref()) {
            matsu_outline::cpp::CKind::C => OutlineKind::C,
            matsu_outline::cpp::CKind::Cpp => OutlineKind::Cpp,
            matsu_outline::cpp::CKind::CCpp => OutlineKind::CCpp,
        };
    }
    kind
}

impl Workspace {
    /// `Command_FUNCLIST`: shows, reloads or closes the pane.
    pub(crate) fn outline_command(
        &mut self,
        requested: Requested,
        show: Show,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = self.panes().active().clone();
        // No analysis begins in this window while a plug of a plugin makes one (a plug that asks for
        // the outline would start itself again: `bIsProcessing` of `Command_FUNCLIST`). Another window
        // is not held back.
        if crate::plugin_outline::is_running_in(view.entity_id()) {
            return;
        }
        let kind = resolve_kind(requested, &view, cx);
        if let Some(pane) = self.outline.clone()
            && show != Show::Reload
        {
            let same = pane.read(cx).outline_type() == kind;
            match show {
                // activate it: the same kind is only given the focus
                Show::Normal if same => {
                    pane.update(cx, |pane, cx| pane.focus(window, cx));
                    return;
                }
                // close it: the same kind is closed
                Show::Toggle if same => {
                    self.close_outline(window, cx);
                    return;
                }
                _ => {}
            }
        }
        let pane = match self.outline.clone() {
            Some(pane) => {
                pane.update(cx, |pane, cx| pane.follow(&view, cx));
                pane
            }
            None => {
                let host = cx.weak_entity();
                let pane = cx.new(|cx| OutlinePane::new(host, &view, cx));
                // `ChangeLayout`: an open pane is kept for the next start (`bOutlineDockDisp`)
                // (a pane restored for a file that is still being read is not written down: the
                // document has the basic type until then)
                if !self.outline_restoring {
                    pane.update(cx, |pane, cx| pane.set_disp(true, cx));
                }
                self.outline = Some(pane.clone());
                pane
            }
        };
        pane.update(cx, |pane, cx| {
            pane.analyze(requested, cx);
            pane.focus(window, cx);
        });
        cx.notify();
    }

    /// Closes the pane and gives the focus back to the text.
    pub(crate) fn close_outline(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remove_outline(true, window, cx);
    }

    /// Takes the pane away. Only a pane the user closes is forgotten (`forget`: `bOutlineDockDisp`
    /// goes off); one that `ChangeLayout` closes, or a window that closes, keeps it.
    fn remove_outline(&mut self, forget: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.outline.take() {
            pane.update(cx, |pane, cx| {
                // `OnDestroy`: a floating pane keeps its place
                pane.leave(cx);
                if forget {
                    pane.set_disp(false, cx);
                }
            });
            let active = self.panes().active().clone();
            active.update(cx, |view, cx| window.focus(&view.focus_handle, cx));
            cx.notify();
        }
    }

    /// A new window opens the pane when the settings say it was open and docked (`ChangeLayout`
    /// with `OUTLINE_LAYOUT_FILECHANGED` does not open a floating one). The text keeps the focus.
    pub(crate) fn restore_outline(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.outline.is_some() || !self.content.is_editor() {
            return;
        }
        let active = self.panes().active().clone();
        let index = self
            .outline_restore_type
            .take()
            .unwrap_or_else(|| active.read(cx).view_settings().type_index);
        let place = dock::current(cx).place(index);
        if !(place.disp && place.side.is_docked()) {
            return;
        }
        self.outline_restoring = true;
        self.outline_command(Requested::Default, Show::Normal, window, cx);
        self.outline_restoring = false;
        active.update(cx, |view, cx| window.focus(&view.focus_handle, cx));
    }

    /// The pane follows the pane of the text the user works in: another tab is analyzed
    /// (`ChangeView`, `Refresh`). Called when the window is drawn.
    pub(crate) fn sync_outline(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = self.panes().active().clone();
        let key = (
            active.entity_id(),
            active.read(cx).view_settings().type_index,
        );
        // another tab, or the type of the file changed: the settings of the type apply
        let changed = self
            .outline_seen
            .replace(key)
            .is_some_and(|before| before != key);
        let Some(pane) = self.outline.clone() else {
            if changed {
                cx.defer_in(window, |this, window, cx| {
                    this.outline_change_layout(None, window, cx)
                });
            }
            return;
        };
        // the side it was drawn at, before the tab takes it anywhere else
        let drawn = pane.read(cx).drawn_side(cx);
        if pane.read(cx).view_id() != active.entity_id() {
            pane.update(cx, |pane, cx| pane.follow(&active, cx));
        }
        if changed {
            cx.defer_in(window, move |this, window, cx| {
                this.outline_change_layout(Some(drawn), window, cx)
            });
        }
    }

    /// `CDlgFuncList::ChangeLayout( OUTLINE_LAYOUT_FILECHANGED )`: the settings of the type of the
    /// file now in the pane of the text say whether the pane is open and where. `drawn` is the side
    /// of the pane that is open.
    ///
    /// * Open and the type wants it closed: it closes (a floating pane stays when the type wants
    ///   a floating one, too). Nothing is forgotten: `bOutlineDockDisp` stays as it is.
    /// * Open and the type wants it open: it takes the place of the type. Docked becomes floating
    ///   by closing: a floating pane is not opened for another file.
    /// * Closed and the type wants it open and docked: it opens, with the text keeping the focus.
    fn outline_change_layout(
        &mut self,
        drawn: Option<DockSide>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.content.is_editor() {
            return;
        }
        let index = self.panes().active().read(cx).view_settings().type_index;
        let place = dock::current(cx).place(index);
        let Some(pane) = self.outline.clone() else {
            // `restore_outline` opens a docked one only
            self.restore_outline(window, cx);
            return;
        };
        let old = drawn.unwrap_or(place.side);
        if !place.disp {
            if old.is_floating() && place.side.is_floating() {
                // the floating pane is reused
                return;
            }
            self.remove_outline(false, window, cx);
            return;
        }
        if old.is_docked() && place.side.is_floating() {
            self.remove_outline(false, window, cx);
            return;
        }
        pane.update(cx, |pane, cx| {
            // a floating pane that takes a docked place keeps the place it had
            pane.leave(cx);
            pane.retake_place(cx);
        });
    }
}

impl EditorView {
    /// `F_OUTLINE`, `F_OUTLINE_TOGGLE` and `F_BOOKMARK_VIEW`: the window does it after the command
    /// ends, because it changes the panes.
    pub(crate) fn run_outline(
        &self,
        requested: Requested,
        show: Show,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> matsu_commands::command::Result {
        self.with_workspace(window, cx, move |workspace, window, cx| {
            workspace.outline_command(requested, show, window, cx);
        })
    }

    /// `F_FUNCLIST_NEXT` / `F_FUNCLIST_PREV`: moves to the next (previous) line of a function. A
    /// search that went on from the other end says so in the status bar; finding nothing says so
    /// there and in a box (if the option 見つからないときにメッセージを表示 is on).
    pub fn jump_to_funclist_mark(
        &mut self,
        direction: Direction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let options = self.search.options();
        let jump = self.run_with(cx, |c| c.jump_to_funclist_mark(direction, options.wrap));
        match jump {
            Ok(FuncListJump::Found { wrapped }) => {
                self.notice = wrapped.then(|| wrapped_message(direction).to_owned());
                cx.notify();
            }
            Ok(FuncListJump::NotFound) => {
                self.notice = Some(not_found_status(direction).to_owned());
                cx.notify();
                if options.notify_not_found {
                    self.info_box(funclist_not_found_message(direction), window, cx);
                }
            }
            Err(e) => {
                self.notice = Some(format!("funclist: {e}"));
                cx.notify();
            }
        }
    }
}

/// `STR_FUCLIST_NEXT_NOT_FOUND` / `STR_FUCLIST_PREV_NOT_FOUND` (`sakura_core/sakura_rc.rc`).
pub fn funclist_not_found_message(direction: Direction) -> &'static str {
    match direction {
        Direction::Forward => tr!("outline-next-not-found"),
        Direction::Backward => tr!("outline-prev-not-found"),
    }
}
