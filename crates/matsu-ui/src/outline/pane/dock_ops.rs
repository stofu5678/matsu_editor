//! What the outline pane does with its place, its sort and its right-click menu.
//!
//! Sakura: `CDlgFuncList::DoMenu` (the menu and what its items do), `ChangeLayout` (the place
//! follows the settings), `OnLButtonUp` (the size is kept when the bar is let go), `OnNotify`
//! (`LVN_COLUMNCLICK`) and `OnCbnSelEndOk` (the sort is kept in the type).

use std::collections::HashSet;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, DismissEvent, Entity, Focusable as _, InteractiveElement as _,
    IntoElement as _, ParentElement as _, Pixels, Point, PromptLevel, Subscription, Window,
    anchored, deferred, div, px,
};
use gpui_component::menu::{PopupMenu, PopupMenuItem};
use matsu_outline::{
    ListColumn, ListSort, OutlineKind, SortType, TreeNode, ViewType, tree::sort_tree,
};

use super::OutlinePane;
use crate::menu_bar::popup_keys::{self, KeyList, Rebuild};
use crate::outline::dock::{self, DockPlace, DockSide, FloatRect, OutlineDock};
use crate::outline::file_tree::model::Load;
use crate::outline::menu::{self, MenuCommand, MenuEntry, MenuState};

/// The right-click menu that is open.
pub(super) struct OpenMenu {
    popup: Entity<PopupMenu>,
    at: Point<Pixels>,
    _dismiss: Subscription,
}

impl OutlinePane {
    /// The place the pane has now: the one of the settings in use (`ProfDockSide` and the others),
    /// or, while the windows are not in sync, the one it had drawn before. It only reads: the
    /// place is remembered by [`Self::note_drawn`], which the window calls when it draws the pane.
    pub(crate) fn place(&self, cx: &App) -> DockPlace {
        let dock = dock::current(cx);
        if !dock.sync
            && let Some(kept) = self.shown_place
        {
            return kept;
        }
        dock.place(self.file_tree_type_index(cx))
    }

    /// Changes the place. The settings of the program take it, and the file too when `persist`
    /// (a size that is being dragged waits for the end of the drag). The windows draw again.
    fn change_place(
        &mut self,
        change: impl FnOnce(&mut DockPlace),
        persist: bool,
        cx: &mut Context<Self>,
    ) {
        let dock = dock::current(cx);
        let target = dock.target(self.file_tree_type_index(cx));
        let mut place = self.place(cx);
        change(&mut place);
        self.shown_place = Some(place);
        let apply = move |d: &mut OutlineDock| d.set_place(target, place);
        if persist {
            dock::update(cx, apply, move |profile, d| {
                dock::write_place(profile, target, &d.place_of(target))
            });
        } else {
            dock::set_memory(cx, apply);
        }
        self.relayout(cx);
    }

    /// The window lays the pane out again; the other windows too, if they follow.
    fn relayout(&self, cx: &mut Context<Self>) {
        cx.notify();
        cx.refresh_windows();
    }

    /// The pane is open (`bOutlineDockDisp`): kept for the next start.
    pub(crate) fn set_disp(&mut self, open: bool, cx: &mut Context<Self>) {
        self.change_place(|p| p.disp = open, true, cx);
    }

    /// 左ドッキング ... ドッキング禁止.
    pub(crate) fn set_side(&mut self, side: DockSide, cx: &mut Context<Self>) {
        let was = self.place(cx).side;
        if side.is_docked() {
            // `OnDestroy`: the floating pane that goes keeps its place
            self.leave(cx);
        } else if was.is_docked() {
            // `ChangeLayout`: it is opened again with `m_xPos = -1`, then `OnInitDialog` gives it
            // the remembered place, if the box is on
            self.reset_float(cx);
        }
        self.change_place(
            |p| {
                p.side = side;
                p.disp = true;
            },
            true,
            cx,
        );
    }

    /// The splitter is dragged: the width (height) of the side the pane is on.
    pub(crate) fn resize(&mut self, size: i32, cx: &mut Context<Self>) {
        let side = self.place(cx).side.size_side();
        self.change_place(|p| p.set_size(side, size), false, cx);
    }

    /// The window is drawing the pane at `place`: the pane remembers it (what it keeps while the
    /// windows are not in sync) and its side (`m_eDockSide`). The window calls this from its own
    /// `render`, through `Entity::update`, so the pane needs no `Cell` for it.
    pub(crate) fn note_drawn(&mut self, place: DockPlace) {
        self.shown_place = Some(place);
        self.drawn_side = Some(place.side);
    }

    /// The side the pane was drawn at last (`m_eDockSide`); the side of the settings if it has not
    /// been drawn yet.
    pub(crate) fn drawn_side(&self, cx: &App) -> DockSide {
        self.drawn_side.unwrap_or_else(|| self.place(cx).side)
    }

    /// The pane takes the settings again (`ChangeLayout`): while the windows are not in sync it
    /// would keep the place it had drawn.
    pub(crate) fn retake_place(&mut self, cx: &mut Context<Self>) {
        self.shown_place = None;
        self.relayout(cx);
    }

    // ---- the floating pane ----

    /// The place a floating pane starts at: the remembered one, if the box is on
    /// (`OnInitDialog`), else the default one.
    pub(super) fn reset_float(&mut self, cx: &App) {
        self.float_rect = dock::current(cx).float_if_remembered();
    }

    /// The position and the size that were set (`None`: the default place).
    pub(crate) fn float_rect(&self) -> Option<FloatRect> {
        self.float_rect
    }

    /// The position and the size the floating pane was drawn with.
    pub(crate) fn float_shown(&self) -> Option<FloatRect> {
        self.float_shown
    }

    /// The window is drawing the floating pane with `rect` (from its `render`, as `note_drawn`).
    pub(crate) fn set_float_shown(&mut self, rect: FloatRect) {
        self.float_shown = Some(rect);
    }

    /// The floating pane is moved or sized: the window draws it again.
    pub(crate) fn set_float(&mut self, rect: FloatRect, cx: &mut Context<Self>) {
        self.float_rect = Some(rect);
        self.float_shown = Some(rect);
        self.relayout(cx);
    }

    /// `OnDestroy`: the position and the size are kept when the box is on.
    fn save_float_rect(&self, rect: FloatRect, cx: &mut Context<Self>) {
        if dock::current(cx).remember {
            dock::update(cx, move |d| d.float = rect, dock::write_float);
        }
    }

    /// A floating pane that goes (is closed, or docks) keeps its place. `drawn_side` is the side
    /// it was drawn at: the settings may already say another one (`ChangeLayout`).
    pub(crate) fn leave(&self, cx: &mut Context<Self>) {
        if self.drawn_side(cx).is_floating()
            && let Some(rect) = self.float_shown
        {
            self.save_float_rect(rect, cx);
        }
    }

    /// The button ■ / □ (`IDC_BUTTON_WINSIZE`): `bRememberOutlineWindowPos` is switched.
    pub(crate) fn toggle_remember(&mut self, cx: &mut Context<Self>) {
        let rect = self.float_shown;
        dock::update(
            cx,
            move |d| {
                d.remember = !d.remember;
                if d.remember
                    && let Some(rect) = rect
                {
                    d.float = rect;
                }
            },
            dock::write_float,
        );
        cx.notify();
    }

    /// The title was let go at `side`, with `rect` (relative to the area of the pane; for a docked
    /// side its width or height is the size): `CDlgFuncList::Track`, `WM_LBUTTONUP`.
    pub(crate) fn drop_at(&mut self, side: DockSide, rect: FloatRect, cx: &mut Context<Self>) {
        let was = self.place(cx).side;
        if side.is_docked() {
            self.leave(cx);
            let size = if side.is_vertical() { rect.w } else { rect.h };
            self.change_place(
                |p| {
                    p.side = side;
                    p.disp = true;
                    p.set_size(side, size);
                },
                true,
                cx,
            );
            return;
        }
        // a pane that cannot dock stays one
        let side = if was == DockSide::Undockable {
            DockSide::Undockable
        } else {
            DockSide::Float
        };
        self.float_rect = Some(rect);
        self.float_shown = Some(rect);
        if was.is_docked() {
            self.change_place(
                |p| {
                    p.side = side;
                    p.disp = true;
                },
                true,
                cx,
            );
        } else {
            self.relayout(cx);
        }
        self.save_float_rect(rect, cx);
    }

    /// Esc or the right button while the title is dragged: the drag is given up. Returns whether
    /// one was going.
    pub(super) fn cancel_track(&mut self, cx: &mut Context<Self>) -> bool {
        self.host
            .update(cx, |workspace, cx| workspace.outline_track_cancel(cx))
            .unwrap_or(false)
    }

    /// The splitter is let go (`OnLButtonUp`): the size goes to the file.
    pub(crate) fn finish_resize(&mut self, cx: &mut Context<Self>) {
        if self.place(cx).side.is_floating() {
            // the size of a floating pane is its own, and goes with the position
            if let Some(rect) = self.float_shown {
                self.float_rect = Some(rect);
                self.save_float_rect(rect, cx);
            }
            return;
        }
        let dock = dock::current(cx);
        let target = dock.target(self.file_tree_type_index(cx));
        dock::flush(cx, move |profile, d| {
            dock::write_place(profile, target, &d.place_of(target))
        });
    }

    /// ドッキング配置を同期.
    fn toggle_sync(&mut self, cx: &mut Context<Self>) {
        dock::update(cx, |d| d.sync = !d.sync, dock::write_common);
        self.shown_place = None;
        self.relayout(cx);
    }

    /// ドッキング配置を共通継承 (0) / タイプ別継承 (1).
    fn set_inherit(&mut self, set: i32, cx: &mut Context<Self>) {
        dock::update(cx, |d| d.dock_set = set, dock::write_common);
        self.shown_place = None;
        self.relayout(cx);
        // The file tree takes its items from `[Common]` or from the type, by this key: the file
        // trees of every window read them again.
        if self.outline_type == OutlineKind::FileTree {
            self.reload(cx);
        }
        let own = cx.entity_id();
        for (_, workspace) in crate::file_ops::windows::listed_workspaces(cx) {
            if workspace.entity_id() != self.host.entity_id()
                && let Some(pane) = workspace.read(cx).outline.clone()
                && pane.entity_id() != own
            {
                pane.update(cx, |pane, cx| {
                    if pane.outline_type == OutlineKind::FileTree {
                        pane.reload(cx);
                    }
                });
            }
        }
    }

    /// 継承情報を統一: the place of this pane goes to `[Common]` and to every type, after the
    /// question.
    fn ask_unify(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = crate::boxes::prompt(
            window,
            PromptLevel::Info,
            "MATSU Editor",
            Some(menu::UNIFY_MESSAGE),
            &["OK", "キャンセル"],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(0) = answer.await {
                this.update(cx, |this, cx| this.unify(cx)).ok();
            }
        })
        .detach();
    }

    pub(crate) fn unify(&mut self, cx: &mut Context<Self>) {
        let mut place = self.place(cx);
        place.disp = true;
        let count = crate::doc_types::with_user(cx, |user| user.document_types().len());
        dock::update(
            cx,
            move |d| d.unify(place, count),
            move |profile, d| {
                let mut changed = dock::write_place(profile, dock::Target::Common, &d.common)?;
                for index in 0..count {
                    changed |= dock::write_place(
                        profile,
                        dock::Target::Type(index),
                        &d.type_outline(index).place,
                    )?;
                }
                Ok(changed)
            },
        );
        // "（現在開いている他画面の状態も統一します。）": the other windows take it too, also
        // the ones that are not in sync
        let host = self.host.entity_id();
        for (_, workspace) in crate::file_ops::windows::listed_workspaces(cx) {
            if workspace.entity_id() != host
                && let Some(pane) = workspace.read(cx).outline.clone()
                && pane.entity_id() != cx.entity_id()
            {
                pane.update(cx, |pane, _| pane.shown_place = None);
            }
        }
        self.shown_place = None;
        self.relayout(cx);
    }

    // ---- the sort ----

    /// Takes the sort of the type of the view (`m_nSortCol`, `m_bSortDesc` and `m_nSortType` are
    /// read from the type when the dialog opens and when the type changes). Returns whether the
    /// sort changed.
    pub(super) fn sync_sort(&mut self, cx: &App) -> bool {
        let kept = dock::current(cx).type_outline(self.file_tree_type_index(cx));
        let list_sort = ListSort {
            column: ListColumn::from_index(kept.sort_col),
            descending: kept.sort_desc,
        };
        let sort_type = SortType::from_index(kept.sort_type);
        let changed = list_sort != self.list_sort || sort_type != self.sort_type;
        self.list_sort = list_sort;
        self.sort_type = sort_type;
        changed
    }

    /// The tree and the list are sorted again.
    pub(super) fn resort(&mut self, cx: &mut Context<Self>) {
        if let Some(shown) = &mut self.shown {
            sort_tree(&mut shown.tree, self.sort_type);
        }
        self.rebuild_rows();
        cx.notify();
    }

    /// The sort goes to the type (`SetTypeConfig` after a click on a column or a choice).
    pub(super) fn keep_sort(&mut self, cx: &mut Context<Self>) {
        let index = self.file_tree_type_index(cx);
        let (column, descending, tree) = (
            self.list_sort.column.index(),
            self.list_sort.descending,
            self.sort_type.index(),
        );
        dock::update(
            cx,
            move |d| d.set_sort(index, column, descending, tree),
            move |profile, d| dock::write_sort(profile, index, &d.type_outline(index)),
        );
    }

    // ---- the right-click menu ----

    fn menu_state(&self, cx: &App) -> MenuState {
        let place = self.place(cx);
        let dock = dock::current(cx);
        MenuState {
            tree: self.outline_type == OutlineKind::FileTree
                || self
                    .shown
                    .as_ref()
                    .is_some_and(|s| s.view == ViewType::Tree),
            bookmarks: self.outline_type == OutlineKind::Bookmark,
            copy_enabled: self.copy_enabled(),
            // a result that the text has left behind has old line numbers
            has_selection: self.selected.is_some() && !self.stale,
            side: place.side,
            sync: dock.sync,
            dock_set: dock.dock_set,
        }
    }

    /// `OnContextMenu`: opens the menu at `at`.
    pub(super) fn open_menu(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let entries = menu::entries(self.menu_state(cx));
        let pane = cx.weak_entity();
        let focus = self.focus.clone();
        let keys = key_list(&entries);
        let fill_again: Rebuild = Rc::new(move |popup, window, cx| {
            let popup = popup.action_context(focus.clone());
            fill(popup, &entries, &pane, &focus, window, cx).scrollable(true)
        });
        let build = fill_again.clone();
        let popup = PopupMenu::build(window, cx, move |popup, window, cx| {
            build(popup, window, cx)
        });
        popup_keys::register(&popup, keys, fill_again, cx);
        let dismiss = cx.subscribe_in(
            &popup,
            window,
            |this, popup, _: &DismissEvent, window, cx| {
                let moved = crate::menu_bar::focus_left_popup(popup, window, cx);
                this.close_menu_keeping_focus(moved, window, cx)
            },
        );
        popup.read(cx).focus_handle(cx).focus(window, cx);
        self.menu = Some(OpenMenu {
            popup,
            at,
            _dismiss: dismiss,
        });
        cx.notify();
    }

    /// Whether the right-click menu is open.
    #[cfg(test)]
    pub(crate) fn menu_is_open(&self) -> bool {
        self.menu.is_some()
    }

    /// Closes the menu and gives the focus back to the pane, unless `keep_focus`: an item has
    /// moved it into a dialog it opened.
    fn close_menu_keeping_focus(
        &mut self,
        keep_focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.take().is_some() {
            if !keep_focus {
                window.focus(&self.focus, cx);
            }
            cx.notify();
        }
    }

    /// The popup, a child of the pane while it is open.
    pub(super) fn render_menu(&self) -> Option<AnyElement> {
        let open = self.menu.as_ref()?;
        Some(
            deferred(
                anchored()
                    .position(open.at)
                    .anchor(gpui::Anchor::TopLeft)
                    .snap_to_window_with_margin(px(8.))
                    .child(div().occlude().child(open.popup.clone())),
            )
            .into_any_element(),
        )
    }

    /// What an item of the menu does (`DoMenu` after `TrackPopupMenu`).
    pub(crate) fn run_menu_command(
        &mut self,
        command: MenuCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match command {
            MenuCommand::Update => self.reload(cx),
            MenuCommand::Copy => self.copy(cx),
            MenuCommand::ExpandAll => self.expand_all(true, cx),
            MenuCommand::CollapseAll => self.expand_all(false, cx),
            MenuCommand::BookmarkDelete => self.delete_selected_bookmark(cx),
            MenuCommand::BookmarkDeleteAll => {
                if let Some(view) = self.view.upgrade() {
                    view.update(cx, |view, cx| {
                        view.run_with(cx, |c| c.clear_bookmarks());
                    });
                }
                self.reload(cx);
            }
            MenuCommand::Side(side) => self.set_side(side, cx),
            MenuCommand::Sync => self.toggle_sync(cx),
            MenuCommand::Inherit(set) => self.set_inherit(set, cx),
            MenuCommand::Unify => self.ask_unify(window, cx),
            MenuCommand::Close => self.close(window, cx),
        }
    }

    /// すべて展開 / すべて縮小 (the timers 3 and 4 of `CDlgFuncList`). A folder of the file tree
    /// that has not been listed is listed when it opens, and the folders found in it open too, down
    /// to 64 levels (`ApiWrap::TreeView_ExpandAll` opens an item before it asks for its children,
    /// so a file tree is opened to the bottom).
    pub(crate) fn expand_all(&mut self, open: bool, cx: &mut Context<Self>) {
        // an expansion that is still going on down the file tree is over
        self.expanding = None;
        self.expand_inflight.clear();
        if !open {
            self.expanded.clear();
        } else if self.outline_type == OutlineKind::FileTree {
            self.expand_counter += 1;
            let token = self.expand_counter;
            self.expanding = Some(token);
            let ids: Vec<usize> = self.file_tree.as_ref().map_or_else(Vec::new, |tree| {
                (0..tree.nodes.len())
                    .filter(|&id| tree.nodes[id].has_children())
                    .collect()
            });
            for id in ids {
                self.expanded.insert(id);
                let listing = self
                    .file_tree
                    .as_ref()
                    .is_some_and(|tree| tree.nodes[id].load == Load::Loading);
                if listing {
                    // it goes on down when its listing is there
                    self.expand_inflight.insert(id);
                } else {
                    self.start_load(id, Some((0, token)), cx);
                }
            }
        } else if let Some(shown) = &self.shown {
            fn collect(nodes: &[TreeNode], into: &mut HashSet<usize>) {
                for node in nodes {
                    if !node.children.is_empty() {
                        into.insert(node.order);
                        collect(&node.children, into);
                    }
                }
            }
            collect(&shown.tree, &mut self.expanded);
        }
        self.rebuild_rows();
        cx.notify();
    }

    /// ブックマーク削除: the bookmark of the line of the selected item goes, and the list is made
    /// again.
    fn delete_selected_bookmark(&mut self, cx: &mut Context<Self>) {
        if self.stale {
            self.reload(cx);
            return;
        }
        let line = self
            .selected_row()
            .and_then(|row| self.rows.get(row)?.item)
            .and_then(|item| self.shown.as_ref()?.analysis.items.get(item))
            .map(|item| item.line);
        if let (Some(line), Some(view)) = (line, self.view.upgrade()) {
            view.update(cx, |view, cx| {
                view.run_with(cx, |c| c.set_bookmark_line(line.saturating_sub(1), false));
            });
        }
        self.reload(cx);
    }
}

/// Puts `entries` in `popup`; an item runs its command on the pane.
fn fill(
    mut popup: PopupMenu,
    entries: &[MenuEntry],
    pane: &gpui::WeakEntity<OutlinePane>,
    focus: &gpui::FocusHandle,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    for entry in entries {
        popup = match entry {
            MenuEntry::Item {
                label,
                command,
                checked,
                disabled,
            } => {
                let item = PopupMenuItem::new(label.text())
                    .checked(*checked)
                    .disabled(*disabled);
                popup.item(if *disabled {
                    item
                } else {
                    let (pane, command) = (pane.clone(), *command);
                    item.on_click(move |_, window, cx| {
                        pane.update(cx, |pane, cx| pane.run_menu_command(command, window, cx))
                            .ok();
                    })
                })
            }
            MenuEntry::Separator => popup.separator(),
            MenuEntry::Submenu { label, entries } => {
                // The submenu takes the letters too (`CMenuDrawer::OnMenuChar` answers for whichever
                // menu has the focus): it is registered, with the way to fill it again, as
                // `menu_bar::fill` does for its submenus.
                let keys = key_list(entries);
                let (entries, pane, focus) = (entries.clone(), pane.clone(), focus.clone());
                let fill_again: Rebuild = Rc::new(move |sub, window, cx| {
                    let sub = sub.action_context(focus.clone());
                    fill(sub, &entries, &pane, &focus, window, cx)
                });
                popup.submenu(label.text(), window, cx, move |sub, window, cx| {
                    popup_keys::register(&cx.entity(), keys.clone(), fill_again.clone(), cx);
                    fill_again(sub, window, cx)
                })
            }
        };
    }
    popup
}

/// The rows of `entries` as the letters see them (the labels end in the access key, `コピー(C)`).
fn key_list(entries: &[MenuEntry]) -> KeyList {
    let mut keys = KeyList::new();
    for entry in entries {
        match entry {
            MenuEntry::Item {
                label, disabled, ..
            } => keys.item(crate::a11y::key_hint(label.text()), !disabled),
            MenuEntry::Separator => keys.separator(),
            MenuEntry::Submenu { label, .. } => keys.submenu(crate::a11y::key_hint(label.text())),
        }
    }
    keys
}
