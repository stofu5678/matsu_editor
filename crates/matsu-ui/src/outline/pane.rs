// Ported from Sakura Editor (https://github.com/sakura-editor/sakura) and modified for MATSU Editor.
//
// Original files: sakura_core/outline/CDlgFuncList.cpp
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

//! The outline pane: Sakura's アウトライン解析 dialog (`IDD_FUNCLIST`) as a pane of the window,
//! docked at any side or floating over the text ([`super::dock`], [`super::layout`]).
//!
//! The analysis runs in the background on a clone of the document; the pane then shows the list
//! (C, Perl, Visual Basic, the bookmarks) or the tree (the others). A click on an item moves the
//! caret there without taking the focus (`OnJump( false, false )` of the docked dialog), Enter and a
//! double click move it and give the focus back to the text (`MYWM_SETACTIVEPANE`), the space key
//! moves it and keeps the focus. After an edit the result is kept but no longer follows the caret
//! (`NotifyDocModification`); 更新, `F_OUTLINE` and a switch to another tab analyze again.
//!
//! Sakura: `sakura_core/outline/CDlgFuncList.cpp`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::a11y::AriaDisabled as _;
use crate::access_keys::OnAccessKey as _;
use gpui::{
    App, ClickEvent, ClipboardItem, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement, Render, ScrollStrategy,
    SharedString, StatefulInteractiveElement, Styled, Subscription, UniformListScrollHandle,
    WeakEntity, Window, div, px, rgb, uniform_list,
};
use matsu_commands::keymap::Resolved;
use matsu_core::buffer::Pos;
use matsu_i18n::{Key, key, tr};
use matsu_outline::tree::{
    build_java_tree, build_tree, clip_text_java, clip_text_list, clip_text_tree, clip_text_vb,
    item_at_where, list_order, list_remark, prepare_append_texts, sort_tree, vb_remark,
};
use matsu_outline::{
    Analysis, ListColumn, ListSort, OutlineKind, Request, SortType, TreeNode, ViewType, analyze,
};

mod dock_ops;
mod plugin;

use super::dock::{self, DockPlace, FloatRect};
use super::file_tree::model::FileTreeModel;
use super::file_tree::source::{Inputs, load_dialog_setting, load_setting};
use super::{OutlineOptions, Requested, Show};
use crate::document::{DocumentEvent, SharedDocument};
use crate::keys::chord_of;
use crate::view::EditorView;

/// What the pane says about a file that is read by ranges (ADR-0020, 9.11).
pub(crate) const HUGE_FILE_MESSAGE: Key = key!("outline-huge-file");

/// `ApiWrap::TreeView_ExpandAll( hwndTree, true, 64 )`: how deep すべて展開 goes.
const EXPAND_ALL_DEPTH: usize = 64;
/// The labels of the pane that show an access key (`IDD_FUNCLIST`: `sakura_core/sakura_rc.rc`).
const SETTINGS: Key = key!("outline-button-settings");
const COPY: Key = key!("outline-button-copy");
const IGNORE_BLANK: Key = key!("outline-check-ignore-blank");
const TEXT: u32 = 0x1e1e1e;
const SELECTED_BG: u32 = 0x2f6fd0;
const STALE_TEXT: u32 = 0x777777;

/// One line of what is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    /// The number of the node (`lParam`) in a tree, the index of the item in a list.
    pub key: usize,
    /// The item of the analysis, if this is one.
    pub item: Option<usize>,
    pub depth: usize,
    pub label: SharedString,
    pub has_children: bool,
    pub expanded: bool,
    /// The columns of a list: line, column, remark.
    pub columns: Option<[SharedString; 3]>,
    /// The file that a double click or Enter opens (the file tree).
    pub path: Option<PathBuf>,
}

/// What an analysis gave, ready to show.
struct Shown {
    analysis: Analysis,
    /// For each item: it is in another file than the document (a plugin's `AddFuncInfo3`), so it is no
    /// place in this document. Worked out once, when the analysis is installed (it asks the file system).
    foreign: Vec<bool>,
    /// The title of the pane: the one of the kind, or the one the rule file sets.
    title: String,
    view: ViewType,
    tree: Vec<TreeNode>,
    /// The line numbers as the list shows them (the rows of the wrapped view, or the lines).
    list_lines: Vec<usize>,
    clip_text: String,
    /// A message under the title: a regular expression of the rule file that cannot be used.
    error: Option<String>,
}

pub(crate) struct OutlinePane {
    host: WeakEntity<crate::app::Workspace>,
    view: WeakEntity<EditorView>,
    view_id: gpui::EntityId,
    document: Entity<SharedDocument>,
    /// What was asked for: the kind of the type, or the bookmarks (`m_nOutlineType`).
    requested: Requested,
    /// The kind after the file name settled C/C++ (what `CheckListType` compares).
    outline_type: OutlineKind,
    shown: Option<Shown>,
    /// The file tree, when that is what the pane shows (`OUTLINE_FILETREE`).
    file_tree: Option<FileTreeModel>,
    analyzing: bool,
    generation: u64,
    /// The text changed after the analysis (`m_bFuncInfoArrIsUpToDate` is false).
    stale: bool,
    /// The file the result was made for.
    analyzed_path: Option<PathBuf>,
    list_sort: ListSort,
    sort_type: SortType,
    expanded: HashSet<usize>,
    /// The すべて展開 that goes on down the file tree as the folders are listed (its number), until
    /// the next one or すべて縮小.
    expanding: Option<u64>,
    /// The folders that were being listed when すべて展開 was chosen: they go on down when listed.
    expand_inflight: HashSet<usize>,
    expand_counter: u64,
    rows: Vec<Row>,
    selected: Option<usize>,
    last_caret: Option<Pos>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    // `shown_place`, `float_shown` and `drawn_side` are what the window records while it draws the
    // pane (`note_drawn`, `set_float_shown`, through `Entity::update` from its `render`).
    // `float_rect` is a setting of the pane, written by the user's moves. No `Cell` is needed:
    // `Workspace::render_text_area` has `&mut Context`, and the pane is not being drawn yet there.
    /// The place this pane has drawn last. While the windows are not in sync
    /// (`bOutlineDockSync` is off) it stays, whatever the other windows do; the settings are
    /// taken again when the type changes (`ChangeLayout` for a changed file).
    shown_place: Option<DockPlace>,
    /// The position and the size of the floating pane that were set (by moving it, by sizing it,
    /// or the remembered ones): `None` is the default place. Relative to the area of the pane.
    float_rect: Option<FloatRect>,
    /// The position and the size the floating pane was drawn with at the last paint.
    float_shown: Option<FloatRect>,
    /// The side the pane was drawn at last (what `m_eDockSide` of the dialog says).
    drawn_side: Option<super::dock::DockSide>,
    /// The right-click menu, while it is open.
    menu: Option<dock_ops::OpenMenu>,
    _follow_language: Subscription,
    /// Those of the view that is shown: `listen` replaces them.
    _subscriptions: Vec<Subscription>,
}

impl OutlinePane {
    pub(crate) fn new(
        host: WeakEntity<crate::app::Workspace>,
        view: &Entity<EditorView>,
        cx: &mut Context<Self>,
    ) -> Self {
        let document = view.read(cx).document().clone();
        // The title, the labels, the remarks and the reasons are made by the analysis. The file tree has names only.
        let follow_language =
            cx.observe_global::<crate::display_language::LanguageChange>(|this, cx| {
                if this.outline_type != OutlineKind::FileTree
                    && (this.analyzing || this.shown.is_some())
                {
                    this.analyze(this.requested, cx);
                }
            });
        let mut pane = Self {
            host,
            view: view.downgrade(),
            view_id: view.entity_id(),
            document,
            requested: Requested::Default,
            outline_type: OutlineKind::Text,
            shown: None,
            file_tree: None,
            analyzing: false,
            generation: 0,
            stale: false,
            analyzed_path: None,
            list_sort: ListSort::default(),
            sort_type: SortType::default(),
            expanded: HashSet::new(),
            expanding: None,
            expand_inflight: HashSet::new(),
            expand_counter: 0,
            rows: Vec::new(),
            selected: None,
            last_caret: None,
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            shown_place: None,
            float_rect: None,
            float_shown: None,
            drawn_side: None,
            menu: None,
            _follow_language: follow_language,
            _subscriptions: Vec::new(),
        };
        pane.listen(view, cx);
        pane.reset_float(cx);
        pane
    }

    /// Listens to the view (the caret) and its document (edits, a new type).
    fn listen(&mut self, view: &Entity<EditorView>, cx: &mut Context<Self>) {
        let document = view.read(cx).document().clone();
        self.document = document.clone();
        self.view = view.downgrade();
        self.view_id = view.entity_id();
        self.last_caret = None;
        let observe = cx.observe(view, |this, view, cx| this.caret_moved(&view, cx));
        let events = cx.subscribe(&document, |this, _, event, cx| match event {
            // NotifyDocModification: the result stays, but it no longer follows the caret
            DocumentEvent::Changed { .. } => {
                // a file loaded into this tab replaces the document (`Refresh` after a load)
                if this.document.read(cx).path() != this.analyzed_path.as_deref() {
                    this.analyze(this.requested, cx);
                } else if !this.stale && this.requested != Requested::FileTree {
                    // (the file tree does not depend on the text)
                    this.stale = true;
                    cx.notify();
                }
            }
            // a new type: analyze again when its kind of outline differs (ChangeType)
            DocumentEvent::TypeChanged { .. } => this.type_changed(cx),
        });
        self._subscriptions = vec![observe, events];
    }

    pub(crate) fn outline_type(&self) -> OutlineKind {
        self.outline_type
    }

    pub(crate) fn view_id(&self) -> gpui::EntityId {
        self.view_id
    }

    /// The sort of the list and of the tree.
    #[cfg(test)]
    pub(crate) fn sorts(&self) -> (ListSort, SortType) {
        (self.list_sort, self.sort_type)
    }

    #[cfg(test)]
    pub(crate) fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub(crate) fn selected_row(&self) -> Option<usize> {
        let key = self.selected?;
        self.rows.iter().position(|r| r.key == key)
    }

    pub(crate) fn title(&self) -> &str {
        if self.outline_type == OutlineKind::FileTree {
            return OutlineKind::FileTree.title();
        }
        self.shown.as_ref().map_or("", |s| s.title.as_str())
    }

    #[cfg(test)]
    pub(crate) fn message(&self) -> Option<&str> {
        self.shown.as_ref().and_then(|s| s.error.as_deref())
    }

    #[cfg(test)]
    pub(crate) fn is_stale(&self) -> bool {
        self.stale
    }

    #[cfg(test)]
    pub(crate) fn is_analyzing(&self) -> bool {
        self.analyzing
    }

    pub(crate) fn clip_text(&self) -> &str {
        self.shown.as_ref().map_or("", |s| s.clip_text.as_str())
    }

    pub(crate) fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus, cx);
    }

    /// Points the pane at another view. A view of the same document keeps the result; another
    /// document is analyzed (`Refresh` when the file changes).
    pub(crate) fn follow(&mut self, view: &Entity<EditorView>, cx: &mut Context<Self>) {
        if view.entity_id() == self.view_id {
            return;
        }
        let same_document = view.read(cx).document().entity_id() == self.document.entity_id();
        self.listen(view, cx);
        if same_document {
            self.caret_moved(view, cx);
        } else {
            // the result belongs to the other document: nothing of it stays to be clicked or
            // copied while the new one is made
            self.shown_place = None;
            self.shown = None;
            self.rows.clear();
            self.selected = None;
            self.analyze(self.requested, cx);
        }
    }

    fn type_changed(&mut self, cx: &mut Context<Self>) {
        self.shown_place = None;
        // the sort belongs to the type (`nOutlineSortCol` and the others of `Types(N)`)
        if self.sync_sort(cx) {
            self.resort(cx);
        }
        // the file tree may be set for each type (`nOutlineDockSet`)
        if self.requested == Requested::FileTree {
            self.analyze(Requested::FileTree, cx);
            return;
        }
        if self.requested != Requested::Default {
            return;
        }
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let kind = super::resolve_kind(Requested::Default, &view, cx);
        // a rule file may differ from type to type, so the outline of a rule file is made again
        if kind != self.outline_type || kind == OutlineKind::RuleFile {
            self.analyze(Requested::Default, cx);
        }
    }

    /// `Command_FUNCLIST`: analyzes the document of the view in the background and shows the
    /// result when it is there.
    pub(crate) fn analyze(&mut self, requested: Requested, cx: &mut Context<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        self.requested = requested;
        self.outline_type = super::resolve_kind(requested, &view, cx);
        self.sync_sort(cx);
        self.generation += 1;
        let generation = self.generation;
        self.analyzed_path = self.document.read(cx).path().map(Path::to_path_buf);
        let version = self.document.read(cx).version();
        self.analyzing = true;

        // `Command_FUNCLIST` analyzes nothing for the file tree; the pane makes the tree
        if self.outline_type == OutlineKind::FileTree {
            self.analyze_file_tree(generation, cx);
            return;
        }
        self.file_tree = None;

        // The outline of a plugin: the plug is called once, now (the jack `Outline`, ADR-0026)
        if let OutlineKind::Plugin(code) = self.outline_type {
            let file_path = self
                .document
                .read(cx)
                .path()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.analyze_plugin(code, generation, version, file_path, cx);
            return;
        }

        let kind = self.outline_type;
        let options = cx
            .try_global::<OutlineOptions>()
            .copied()
            .unwrap_or_default();
        let heading_marks = cx
            .try_global::<super::HeadingMarks>()
            .map(|marks| marks.0.clone());
        // the rule file of the type, read by the analysis (`CTextInputStream_AbsIni`)
        let rule_file = (kind == OutlineKind::RuleFile).then(|| {
            let name = view.read(cx).view_settings().outline.rule_file.clone();
            let ini_dir = crate::doc_types::with_user(cx, |user| {
                crate::settings::history_file(user)
                    .and_then(|path| path.parent().map(Path::to_owned))
            });
            (name, ini_dir)
        });
        // The outline of the text is not made for a file read by ranges (ADR-0020, 9.11): it would
        // read the whole file. The pane says so.
        let huge = kind != OutlineKind::Bookmark && self.document.read(cx).is_ranged();
        let (doc, file_path, bookmarks, new_line_len) = {
            let shared = self.document.read(cx);
            let bookmarks: Vec<usize> = if kind == OutlineKind::Bookmark {
                shared.model().bookmarks().iter().collect()
            } else {
                Vec::new()
            };
            (
                if huge {
                    matsu_core::buffer::Document::empty()
                } else {
                    shared.doc().clone()
                },
                shared.path().map(|p| p.to_string_lossy().into_owned()),
                bookmarks,
                shared.new_line().as_str().len(),
            )
        };
        let source = DocumentSource { doc, new_line_len };
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (analysis, path_for_clip) = cx
                .background_executor()
                .spawn(async move {
                    let rule_bytes = rule_file
                        .as_ref()
                        .and_then(|(name, ini_dir)| read_rule_file(name, ini_dir.as_deref()));
                    let mut request = Request::new(kind);
                    request.rule_file = rule_bytes.as_deref();
                    request.file_path = file_path.as_deref();
                    request.bookmarks = &bookmarks;
                    request.ignore_blank_bookmarks = options.ignore_blank_bookmarks;
                    if let Some(marks) = &heading_marks {
                        request.heading_marks = marks;
                    }
                    let mut analysis = analyze(&source, &request);
                    if huge {
                        analysis.error = Some(HUGE_FILE_MESSAGE.text().to_owned());
                    }
                    (analysis, file_path.unwrap_or_default())
                })
                .await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                // the text was edited while the analysis ran: its line numbers are old, so it
                // is made again
                if this.document.read(cx).version() != version {
                    this.analyze(this.requested, cx);
                    return;
                }
                this.finish(analysis, &path_for_clip, cx);
            })
            .ok();
        })
        .detach();
    }

    /// `Redraw` and `SetData`: the result is shown.
    fn finish(&mut self, mut analysis: Analysis, file_path: &str, cx: &mut Context<Self>) {
        self.analyzing = false;
        self.stale = false;
        let kind = analysis.kind;
        let foreign = self.foreign_items(&analysis.items, cx);
        let line_num_is_crlf = self
            .view
            .upgrade()
            .map(|v| v.read(cx).view_settings().outline.line_num_is_crlf)
            .unwrap_or(true);
        // SetDocLineFuncList: the lines of the functions get the marks F_FUNCLIST_NEXT and _PREV
        // move between (not for the bookmarks)
        if kind != OutlineKind::Bookmark
            && let Some(view) = self.view.upgrade()
        {
            let lines: Vec<usize> = analysis
                .items
                .items()
                .iter()
                // Only the items of this document: an item a plugin put in another file
                // (`AddFuncInfo3`) has no line here. Sakura marks the line of every item
                // (`SetDocLineFuncList`, `CDlgFuncList.cpp:1505-1527`); that is a fault of its own.
                .zip(&foreign)
                .filter(|(i, foreign)| i.line > 0 && !**foreign)
                .map(|(i, _)| i.line - 1)
                .collect();
            view.update(cx, |view, cx| {
                view.run_with(cx, |c| c.set_funclist_marks(lines));
            });
        }
        let list_lines = match self.view.upgrade() {
            Some(view) if !line_num_is_crlf => {
                let view = view.read(cx);
                analysis
                    .items
                    .items()
                    .iter()
                    .zip(&foreign)
                    .map(|(i, foreign)| {
                        // the line of an item of another file is that file's
                        if *foreign {
                            i.line
                        } else {
                            view.layout().first_row_of_line(i.line.saturating_sub(1)) + 1
                        }
                    })
                    .collect()
            }
            _ => analysis.items.items().iter().map(|i| i.line).collect(),
        };
        let view_type = kind.view();
        let java_tree = matches!(
            kind,
            OutlineKind::CCpp
                | OutlineKind::Cpp
                | OutlineKind::Java
                | OutlineKind::Cobol
                | OutlineKind::ClassTree
        );
        let mut tree = Vec::new();
        let clip_text;
        if java_tree {
            prepare_append_texts(&mut analysis.items, analysis.language);
            // COBOL is the same tree without the class texts (`SetTreeJava(..., FALSE)`)
            tree = build_java_tree(&analysis.items, kind != OutlineKind::Cobol);
            clip_text = clip_text_java(&analysis.items, file_path);
        } else if view_type == ViewType::Tree {
            tree = build_tree(&analysis.items);
            // Python writes lines the tag jump can follow (SetTree with tagjump)
            let tag_jump = matches!(kind, OutlineKind::Python | OutlineKind::TreeTagJump);
            clip_text = clip_text_tree(&analysis.items, file_path, tag_jump);
        } else if kind == OutlineKind::VisualBasic {
            clip_text = clip_text_vb(&analysis.items, file_path);
        } else {
            clip_text = clip_text_list(&analysis.items, file_path);
        }
        sort_tree(&mut tree, self.sort_type);
        // the nodes at the top of the tree of C++ and Java are open (TreeView_Expand)
        self.expanded.clear();
        if java_tree {
            self.expanded.extend(tree.iter().map(|n| n.order));
        }
        self.shown = Some(Shown {
            foreign,
            title: analysis
                .title
                .take()
                .unwrap_or_else(|| kind.title().to_owned()),
            view: view_type,
            tree,
            list_lines,
            clip_text,
            error: analysis.error.take(),
            analysis,
        });
        self.rebuild_rows();
        // the item for the caret is selected, and opened (SetItemSelection with bAllowExpand)
        self.select_for_caret(true, cx);
        cx.notify();
    }

    /// The rows from the list order or the open nodes of the tree.
    fn rebuild_rows(&mut self) {
        if self.outline_type == OutlineKind::FileTree {
            self.rows = self.file_tree_rows();
            return;
        }
        let Some(shown) = &self.shown else {
            self.rows.clear();
            return;
        };
        let items = shown.analysis.items.items();
        let mut rows = Vec::new();
        match shown.view {
            ViewType::List => {
                let kind = shown.analysis.kind;
                for index in list_order(&shown.analysis.items, self.list_sort) {
                    let item = &items[index];
                    let remark = if kind == OutlineKind::VisualBasic {
                        vb_remark(item.info)
                    } else {
                        list_remark(item.info_value()).to_owned()
                    };
                    rows.push(Row {
                        key: index,
                        item: Some(index),
                        depth: 0,
                        label: item.name.clone().into(),
                        has_children: false,
                        expanded: false,
                        columns: Some([
                            shown
                                .list_lines
                                .get(index)
                                .copied()
                                .unwrap_or(item.line)
                                .to_string()
                                .into(),
                            item.col.to_string().into(),
                            remark.into(),
                        ]),
                        path: None,
                    });
                }
            }
            ViewType::Tree => {
                // depth first, an explicit stack so that a deep tree does not use the stack
                let mut stack: Vec<(&TreeNode, usize)> =
                    shown.tree.iter().rev().map(|n| (n, 0)).collect();
                while let Some((node, depth)) = stack.pop() {
                    let open = self.expanded.contains(&node.order);
                    rows.push(Row {
                        key: node.order,
                        item: node.item,
                        depth,
                        label: node.label.clone().into(),
                        has_children: !node.children.is_empty(),
                        expanded: open && !node.children.is_empty(),
                        columns: None,
                        path: None,
                    });
                    if open {
                        stack.extend(node.children.iter().rev().map(|n| (n, depth + 1)));
                    }
                }
            }
        }
        self.rows = rows;
    }

    /// The path of keys from the top of the tree to the node of an item.
    fn path_to_item(nodes: &[TreeNode], item: usize) -> Option<Vec<usize>> {
        for node in nodes {
            if node.item == Some(item) {
                return Some(vec![node.order]);
            }
            if let Some(mut rest) = Self::path_to_item(&node.children, item) {
                rest.insert(0, node.order);
                return Some(rest);
            }
        }
        None
    }

    /// `SetItemSelection`: selects the item of the analysis for the caret. With `allow_expand` the
    /// nodes above it open; else the closed node that holds it is selected.
    fn select_for_caret(&mut self, allow_expand: bool, cx: &mut Context<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let caret = view.read(cx).cursor().caret();
        self.last_caret = Some(caret);
        let Some(shown) = &self.shown else {
            return;
        };
        let mut opened = false;
        // The columns of the items are in UTF-16 units (a plugin's `AddFuncInfo`), the caret's in bytes.
        let caret_col = self
            .document
            .read(cx)
            .doc()
            .utf16_col(caret.line, caret.col);
        // (an item of another file is no place in this document)
        let Some(index) = item_at_where(
            &shown.analysis.items,
            caret.line + 1,
            caret_col + 1,
            |i, _| !shown.foreign.get(i).copied().unwrap_or(false),
        ) else {
            self.selected = None;
            return;
        };
        let key = match shown.view {
            ViewType::List => index,
            ViewType::Tree => {
                let Some(path) = Self::path_to_item(&shown.tree, index) else {
                    return;
                };
                if allow_expand {
                    let (_, parents) = path.split_last().expect("a path has a node");
                    let before = self.expanded.len();
                    self.expanded.extend(parents.iter().copied());
                    opened = self.expanded.len() != before;
                    *path.last().expect("a path has a node")
                } else {
                    // a node that is closed hides what is below: select the highest one
                    let mut chosen = path[path.len() - 1];
                    for &parent in &path[..path.len() - 1] {
                        if !self.expanded.contains(&parent) {
                            chosen = parent;
                            break;
                        }
                    }
                    chosen
                }
            }
        };
        self.selected = Some(key);
        // the rows change only when a node opened (a move of the caret in a large list is cheap)
        if opened {
            self.rebuild_rows();
        }
        if let Some(row) = self.selected_row() {
            self.scroll.scroll_to_item(row, ScrollStrategy::Center);
        }
    }

    /// `NotifyCaretMovement`: the selection follows the caret while the result is up to date.
    fn caret_moved(&mut self, view: &Entity<EditorView>, cx: &mut Context<Self>) {
        if self.stale || self.shown.is_none() {
            return;
        }
        let caret = view.read(cx).cursor().caret();
        if self.last_caret == Some(caret) {
            return;
        }
        self.select_for_caret(false, cx);
        cx.notify();
    }

    // ---- actions ----

    /// `OnJump`: moves the caret to the item of the row. `focus_text` gives the focus to the
    /// text afterwards (the docked pane does that for Enter and a double click).
    pub(crate) fn jump(
        &mut self,
        row: usize,
        focus_text: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.outline_type == OutlineKind::FileTree {
            self.open_file_row(row, focus_text, window, cx);
            return;
        }
        let Some(item) = self.rows.get(row).and_then(|r| r.item) else {
            return;
        };
        let Some((line, col, file)) = self
            .shown
            .as_ref()
            .and_then(|s| s.analysis.items.get(item))
            .map(|i| (i.line, i.col, i.file.clone()))
        else {
            return;
        };
        self.selected = self.rows.get(row).map(|r| r.key);
        let Some(view) = self.view.upgrade() else {
            return;
        };
        // An item a plugin put in another file (`AddFuncInfo3`): the same jump as a tag jump
        // (`TagJumpTimer`), which opens the file if need be and moves to the line and the column.
        if self.is_in_another_file(&file, cx) {
            let target = matsu_core::tag_jump::TagTarget {
                path: PathBuf::from(file),
                window: None,
                line: (line > 0).then_some(line),
                column: (col > 0).then_some(col),
            };
            view.update(cx, |_, cx| {
                crate::file_ops::start(window, cx, async move |view, cx| {
                    crate::file_ops::tag_jump::jump_to_target(&view, cx, &target, false).await;
                });
            });
            cx.notify();
            return;
        }
        // MYWM_SETCARETPOS with PM_SETCARETPOS_KEEPSELECT: the caret goes to the place of the
        // item (the column of the analyzers is 1, so the start of the line) and a locked selection
        // is extended
        let target = self.item_position(line, col, cx);
        view.update(cx, |view, cx| {
            view.run_with(cx, |c| {
                let extend = c.extends(false);
                c.move_caret(target, extend)
            })
            .ok();
        });
        self.last_caret = Some(target);
        if focus_text {
            view.update(cx, |view, cx| window.focus(&view.focus_handle, cx));
        }
        cx.notify();
    }

    pub(crate) fn toggle_node(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(r) = self.rows.get(row) else {
            return;
        };
        if !r.has_children {
            return;
        }
        let key = r.key;
        if !self.expanded.remove(&key) {
            self.expanded.insert(key);
            // `TVN_ITEMEXPANDING`: a folder of the file tree is listed when it is opened
            self.start_load(key, None, cx);
        }
        self.rebuild_rows();
        cx.notify();
    }

    pub(crate) fn set_node(&mut self, row: usize, open: bool, cx: &mut Context<Self>) {
        let Some(r) = self.rows.get(row) else {
            return;
        };
        // the node is open once it is asked to be, also while its folder is being listed (the row
        // shows it open when the children are there)
        if r.has_children && self.expanded.contains(&r.key) != open {
            self.toggle_node(row, cx);
        }
    }

    /// Whether the copy button works. The file tree has no text to copy: its button is
    /// `WS_DISABLED` in the dialog resource (`sakura_rc.rc` line 117) and `SetTreeFile` never
    /// enables it, so it stays gray. Sakura's F_COPY/F_CUT in the pane click the button anyway
    /// (`CDlgFuncList.cpp` 2565-2567) and put an empty string on the clipboard; here they do
    /// nothing and the clipboard is left alone.
    pub(crate) fn copy_enabled(&self) -> bool {
        self.outline_type != OutlineKind::FileTree
    }

    /// The copy button: the text of the result to the clipboard.
    pub(crate) fn copy(&mut self, cx: &mut Context<Self>) {
        if !self.copy_enabled() {
            return;
        }
        let text = self.clip_text().to_owned();
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }

    /// 更新: analyzes again.
    pub(crate) fn reload(&mut self, cx: &mut Context<Self>) {
        self.analyze(self.requested, cx);
    }

    pub(crate) fn set_sort_type(&mut self, sort_type: SortType, cx: &mut Context<Self>) {
        if self.sort_type == sort_type {
            return;
        }
        self.sort_type = sort_type;
        self.resort(cx);
        // `OnCbnSelEndOk` keeps the choice in the type
        self.keep_sort(cx);
    }

    /// `LVN_COLUMNCLICK`.
    pub(crate) fn click_column(&mut self, column: ListColumn, cx: &mut Context<Self>) {
        self.list_sort = self.list_sort.click(column);
        self.rebuild_rows();
        cx.notify();
        // `LVN_COLUMNCLICK` keeps the column and the direction in the type
        self.keep_sort(cx);
    }

    /// Alt with the access key of a button or a check box of the pane (`IsDialogMessage`). Only
    /// what is shown and works answers: 設定 is the file tree's, 空行を無視する the bookmarks', and
    /// コピー is gray for the file tree. Returns whether the letter was the pane's.
    pub(crate) fn use_access_key(
        &mut self,
        letter: char,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        use crate::access_keys::{Entry, Found, pick};
        #[derive(Clone, Copy)]
        enum Use {
            Settings,
            Copy,
            IgnoreBlank,
        }
        let entries = [
            Entry::labelled(
                SETTINGS.text(),
                self.outline_type == OutlineKind::FileTree,
                Use::Settings,
            ),
            Entry::labelled(COPY.text(), self.copy_enabled(), Use::Copy),
            Entry::labelled(
                IGNORE_BLANK.text(),
                self.outline_type == OutlineKind::Bookmark,
                Use::IgnoreBlank,
            ),
        ];
        match pick(letter, &entries) {
            Found::Nothing => return false,
            Found::Several => {}
            Found::One(Use::Settings) => self.open_file_tree_settings(window, cx),
            Found::One(Use::Copy) => self.copy(cx),
            Found::One(Use::IgnoreBlank) => {
                let on = cx
                    .try_global::<OutlineOptions>()
                    .is_some_and(|o| o.ignore_blank_bookmarks);
                self.set_ignore_blank(!on, cx);
            }
        }
        true
    }

    fn set_ignore_blank(&mut self, on: bool, cx: &mut Context<Self>) {
        cx.set_global(OutlineOptions {
            ignore_blank_bookmarks: on,
        });
        if self.outline_type == OutlineKind::Bookmark {
            self.reload(cx);
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let host = self.host.clone();
        window.defer(cx, move |window, cx| {
            host.update(cx, |workspace, cx| workspace.close_outline(window, cx))
                .ok();
        });
    }

    /// Key2Command: a key the pane does not use itself runs the function the key map binds it to,
    /// for the outline functions and the copy.
    fn function_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(chord) = chord_of(&event.keystroke) else {
            return false;
        };
        let Some(view) = self.view.upgrade() else {
            return false;
        };
        let Resolved::Code(code) = view.read(cx).keymap.resolve(chord) else {
            return false;
        };
        let name = matsu_commands::sakura::FUNCTIONS
            .iter()
            .find(|f| f.code == code)
            .map(|f| f.name);
        match name {
            // Key2Command: these run the function again with the action SHOW_RELOAD, except the
            // toggle, which closes the pane (`HandleCommand` gives it SHOW_TOGGLE); F_REDRAW
            // makes the same kind again
            Some(
                name @ ("F_OUTLINE" | "F_OUTLINE_TOGGLE" | "F_BOOKMARK_VIEW" | "F_FILETREE"
                | "F_REDRAW"),
            ) => {
                let (requested, show) = match name {
                    "F_OUTLINE" => (Requested::Default, Show::Reload),
                    "F_OUTLINE_TOGGLE" => (Requested::Default, Show::Toggle),
                    "F_BOOKMARK_VIEW" => (Requested::Bookmark, Show::Reload),
                    "F_FILETREE" => (Requested::FileTree, Show::Reload),
                    _ => (self.requested, Show::Reload),
                };
                let host = self.host.clone();
                window.defer(cx, move |window, cx| {
                    host.update(cx, |workspace, cx| {
                        workspace.outline_command(requested, show, window, cx)
                    })
                    .ok();
                });
                true
            }
            Some("F_BOOKMARK_SET") => {
                if let Some(row) = self.selected_row() {
                    self.jump(row, false, window, cx);
                }
                view.update(cx, |view, cx| {
                    view.run_function(code, &[], window, cx);
                });
                true
            }
            Some("F_COPY" | "F_CUT") => {
                self.copy(cx);
                true
            }
            _ => false,
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let last = self.rows.len().saturating_sub(1);
        let current = self.selected_row();
        let tree = self.outline_type == OutlineKind::FileTree
            || self
                .shown
                .as_ref()
                .is_some_and(|s| s.view == ViewType::Tree);
        let mods = event.keystroke.modifiers;
        let plain = !mods.control && !mods.alt && !mods.platform && !mods.shift;
        let move_to = |this: &mut Self, row: usize, cx: &mut Context<Self>| {
            if let Some(r) = this.rows.get(row) {
                this.selected = Some(r.key);
                this.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
                cx.notify();
            }
        };
        match event.keystroke.key.as_str() {
            "up" if plain => move_to(self, current.map_or(0, |c| c.saturating_sub(1)), cx),
            "down" if plain => move_to(self, current.map_or(0, |c| (c + 1).min(last)), cx),
            "pageup" if plain => move_to(self, current.map_or(0, |c| c.saturating_sub(10)), cx),
            "pagedown" if plain => move_to(self, current.map_or(0, |c| (c + 10).min(last)), cx),
            "home" if plain => move_to(self, 0, cx),
            "end" if plain => move_to(self, last, cx),
            "right" if plain && tree => {
                if let Some(row) = current {
                    self.set_node(row, true, cx);
                }
            }
            "left" if plain && tree => {
                if let Some(row) = current {
                    self.set_node(row, false, cx);
                }
            }
            // OK: the caret goes there and the text has the focus
            "enter" if plain => {
                if let Some(row) = current {
                    self.jump(row, true, window, cx);
                }
            }
            // OnJump( false ): the caret goes there, the focus stays
            "space" if plain => {
                if let Some(row) = current {
                    self.jump(row, false, window, cx);
                }
            }
            // IDCANCEL of a docked dialog: the focus goes back to the text
            "escape" if plain => {
                // while the title is dragged it only gives the drag up (`Track`)
                if !self.cancel_track(cx)
                    && let Some(view) = self.view.upgrade()
                {
                    view.update(cx, |view, cx| window.focus(&view.focus_handle, cx));
                }
            }
            _ => {
                if !self.function_key(event, window, cx) {
                    return;
                }
            }
        }
        cx.stop_propagation();
    }
}

/// The file tree (`OUTLINE_FILETREE`): see [`super::file_tree`].
impl OutlinePane {
    /// `SetTreeFile`: reads the settings and builds the tree in the background, then shows it.
    fn analyze_file_tree(&mut self, generation: u64, cx: &mut Context<Self>) {
        // The old tree goes at once: a folder opened while the new one is made would be listed
        // for a node of the old tree and put under the node of the same number in the new one.
        self.shown = None;
        self.file_tree = None;
        self.expanded.clear();
        self.selected = None;
        self.rows.clear();
        let type_index = self.file_tree_type_index(cx);
        let base_dir = self.file_tree_base_dir(cx);
        // the file as it is now (another window may have written it), else what was read at start
        let store = crate::settings::ini_store(cx);
        let fallback =
            crate::doc_types::with_user(cx, |user| user.profile().cloned()).unwrap_or_default();
        let meta = crate::file_dialog::Meta::new(cx);
        let dock_set = cx
            .try_global::<super::dock::OutlineDock>()
            .map(|dock| dock.dock_set);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let model = cx
                .background_executor()
                .spawn(async move {
                    let mut profile = store
                        .and_then(|store| store.read().ok())
                        .unwrap_or(fallback);
                    // the choice of this session (it is not in a file that cannot be written)
                    if let Some(set) = dock_set {
                        let _ = profile.set_i32("Common", "nOutlineDockSet", set);
                    }
                    let inputs = Inputs {
                        profile,
                        type_index,
                        base_dir,
                        meta: Box::new(meta),
                    };
                    let loaded = load_setting(&inputs);
                    FileTreeModel::build(&loaded, &inputs.base_dir, inputs.meta.as_ref())
                })
                .await;
            this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.finish_file_tree(model, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The index of the document type (`m_nDocType`).
    fn file_tree_type_index(&self, cx: &App) -> usize {
        self.view
            .upgrade()
            .map_or(0, |view| view.read(cx).view_settings().type_index)
    }

    /// Sakura's current folder is the folder of the document it opened.
    fn file_tree_base_dir(&self, cx: &App) -> PathBuf {
        self.document
            .read(cx)
            .path()
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .filter(|dir| !dir.as_os_str().is_empty())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."))
    }

    /// `IDC_BUTTON_SETTING`: opens the dialog 「ファイルツリー設定」 over the view. The dialog
    /// starts from the settings file as it is now (`LoadFileTreeSetting`); OK makes the pane read
    /// the tree again.
    pub(crate) fn open_file_tree_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.outline_type != OutlineKind::FileTree {
            return;
        }
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let store = crate::settings::ini_store(cx);
        let fallback =
            crate::doc_types::with_user(cx, |user| user.profile().cloned()).unwrap_or_default();
        let type_index = self.file_tree_type_index(cx);
        let base_dir = self.file_tree_base_dir(cx);
        let meta = crate::file_dialog::Meta::new(cx);
        let dock_set = cx
            .try_global::<super::dock::OutlineDock>()
            .map(|dock| dock.dock_set);
        let pane = cx.weak_entity();
        // The lookup (the settings file, the project file above the document) runs in the
        // background, as the tree's does: a slow folder does not stop the window.
        cx.spawn_in(window, async move |_, cx| {
            let (setting, inputs) = cx
                .background_executor()
                .spawn(async move {
                    let mut profile = store
                        .and_then(|store| store.read().ok())
                        .unwrap_or(fallback);
                    // the choice of this session (it is not in a file that cannot be written)
                    if let Some(set) = dock_set {
                        let _ = profile.set_i32("Common", "nOutlineDockSet", set);
                    }
                    let inputs = Inputs {
                        profile,
                        type_index,
                        base_dir,
                        meta: Box::new(meta),
                    };
                    (load_dialog_setting(&inputs), inputs)
                })
                .await;
            cx.update(|window, cx| {
                view.update(cx, |view, cx| {
                    view.open_file_tree_dialog(&setting, inputs, pane, window, cx);
                });
            })
            .ok();
        })
        .detach();
    }

    fn finish_file_tree(&mut self, model: FileTreeModel, cx: &mut Context<Self>) {
        self.analyzing = false;
        self.stale = false;
        self.expanded.clear();
        self.expanding = None;
        self.expand_inflight.clear();
        self.selected = None;
        let roots = model.pending_roots();
        self.file_tree = Some(model);
        self.rebuild_rows();
        // `SetTreeFileSub` for each Grep item, at once
        for root in roots {
            self.start_load(root, None, cx);
        }
        cx.notify();
    }

    /// Lists the folder of a node in the background, if it is still to be listed, and puts the
    /// entries below the node when they are there.
    ///
    /// `deep` is the depth reached by すべて展開, which goes on down: the folders found below the
    /// node open and are listed too, to the depth of `TreeView_ExpandAll` (64 levels).
    fn start_load(&mut self, node: usize, deep: Option<(usize, u64)>, cx: &mut Context<Self>) {
        let Some(job) = self
            .file_tree
            .as_mut()
            .and_then(|tree| tree.begin_load(node))
        else {
            return;
        };
        let generation = self.generation;
        cx.spawn(async move |this, cx| {
            let listing = cx
                .background_executor()
                .spawn(async move { job.run() })
                .await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                let mut below = Vec::new();
                // the expansion this folder belongs to, if it is still the one that goes on
                let cascade = match deep {
                    Some((depth, token)) if this.expanding == Some(token) => Some((depth, token)),
                    _ => this
                        .expand_inflight
                        .remove(&node)
                        .then(|| this.expanding.map(|token| (0, token)))
                        .flatten(),
                };
                if let Some(tree) = &mut this.file_tree {
                    tree.finish_load(node, listing);
                    if cascade.is_some_and(|(depth, _)| depth < EXPAND_ALL_DEPTH) {
                        below = tree.nodes[node]
                            .children
                            .iter()
                            .copied()
                            .filter(|&child| tree.nodes[child].has_children())
                            .collect();
                    }
                }
                if let Some((depth, token)) = cascade {
                    for child in below {
                        this.expanded.insert(child);
                        this.start_load(child, Some((depth + 1, token)), cx);
                    }
                }
                this.rebuild_rows();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The rows of the open nodes of the tree, depth first.
    fn file_tree_rows(&self) -> Vec<Row> {
        let Some(tree) = &self.file_tree else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        let mut stack: Vec<(usize, usize)> = tree.roots.iter().rev().map(|&id| (id, 0)).collect();
        while let Some((id, depth)) = stack.pop() {
            let node = &tree.nodes[id];
            let open = self.expanded.contains(&id);
            rows.push(Row {
                key: id,
                item: None,
                depth,
                label: node.label.clone().into(),
                has_children: node.has_children(),
                expanded: open && !node.children.is_empty(),
                columns: None,
                path: node.file().map(Path::to_path_buf),
            });
            if open {
                stack.extend(node.children.iter().rev().map(|&child| (child, depth + 1)));
            }
        }
        rows
    }

    /// `OnJump` for the file tree: a file is opened the way the open command does it
    /// (`TagJumpTimer`): in this window if it takes a file, else in the window that has the file
    /// or in a new one. Folders and messages do nothing. With `focus_text` the text gets the
    /// focus when the file went into this window (`MYWM_SETACTIVEPANE`).
    fn open_file_row(
        &mut self,
        row: usize,
        focus_text: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((key, Some(path))) = self.rows.get(row).map(|r| (r.key, r.path.clone())) else {
            return;
        };
        self.selected = Some(key);
        self.open_path(path, focus_text, window, cx);
    }

    /// Opens `path` the way the open command does (see [`Self::open_file_row`]).
    fn open_path(
        &mut self,
        path: PathBuf,
        focus_text: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let here = view.read(cx).accepts_load(cx);
        view.update(cx, |view, cx| {
            crate::file_ops::start(window, cx, async move |view, cx| {
                crate::file_ops::load::open_paths(&view, cx, vec![path], None).await;
            });
            if focus_text && here {
                window.focus(&view.focus_handle, cx);
            }
        });
        cx.notify();
    }
}

/// The bytes of the rule file `name` (`CTextInputStream_AbsIni`): a relative path is looked for
/// under the folder of the settings file, then under the folder of the program
/// (`GetInidirOrExedir`). `None` when it cannot be opened.
fn read_rule_file(name: &str, ini_dir: Option<&Path>) -> Option<Vec<u8>> {
    if name.is_empty() {
        return None;
    }
    // the settings are written with Windows paths; a backslash separates folders on every OS
    let on_this_os = if cfg!(windows) {
        name.to_owned()
    } else {
        name.replace('\\', "/")
    };
    let path = crate::support::help::inidir_or_exedir(
        &on_this_os,
        ini_dir,
        crate::support::help::exe_dir().as_deref(),
    );
    std::fs::read(path).ok()
}

/// A clone of the document, read by the analyzers.
struct DocumentSource {
    doc: matsu_core::buffer::Document,
    new_line_len: usize,
}

impl matsu_outline::LineSource for DocumentSource {
    fn line_count(&self) -> usize {
        matsu_outline::LineSource::line_count(&self.doc)
    }

    fn read_line(&self, index: usize, buf: &mut Vec<char>) -> bool {
        matsu_outline::LineSource::read_line(&self.doc, index, buf)
    }

    fn new_line_len(&self) -> usize {
        self.new_line_len
    }
}

impl Focusable for OutlinePane {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for OutlinePane {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let side = self.place(cx).side;
        let button = |id: &'static str, text: &'static str| {
            crate::a11y::button(div().id(id), text)
                // a press on a button does not take hold of the title
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .px_2()
                .h(px(24.))
                .flex()
                .items_center()
                .border_1()
                .border_color(rgb(0xaaaaaa))
                .bg(rgb(0xf4f4f4))
                .cursor_pointer()
                .child(text)
        };
        let is_list = self
            .shown
            .as_ref()
            .is_some_and(|s| s.view == ViewType::List);
        let is_bookmark = self.outline_type == OutlineKind::Bookmark;

        let title = if self.analyzing && self.shown.is_none() {
            tr!("outline-analyzing").to_owned()
        } else {
            self.title().to_owned()
        };
        let host = self.host.clone();
        let focus = self.focus.clone();
        let header = div()
            .id("outline-header")
            .debug_selector(|| "outline-header".to_owned())
            .flex()
            // the buttons go below a title that leaves them no room, as the French ones do in a narrow pane
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_x_1()
            .px_2()
            .py_1()
            // the title takes the pane to dock it at another side, or to move it (`OnNcLButtonDown`)
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                window.focus(&focus, cx);
                host.update(cx, |workspace, cx| {
                    workspace.outline_track_begin(event.position, cx)
                })
                .ok();
            })
            .child(
                crate::a11y::text(div().id("outline-title"), &title)
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    // `IDC_BUTTON_SETTING` is shown for the file tree only (`CDlgFuncList::SetData`)
                    .children((self.outline_type == OutlineKind::FileTree).then(|| {
                        button("outline-settings", SETTINGS.text())
                            // names the button in the tests (nothing in release builds)
                            .debug_selector(|| "outline-settings".to_owned())
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.open_file_tree_settings(window, cx);
                            }))
                    }))
                    .child(
                        button("outline-update", tr!("outline-button-update"))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.reload(cx))),
                    )
                    .child(
                        button("outline-close", tr!("outline-button-close")).on_click(
                            cx.listener(|this, _: &ClickEvent, window, cx| this.close(window, cx)),
                        ),
                    ),
            );

        // 順序 (the trees only)
        let sort_row = (!is_list && self.shown.is_some()).then(|| {
            let mut row = div()
                .flex()
                .flex_wrap()
                .gap_1()
                .px_2()
                .pb_1()
                .child(tr!("outline-sort"));
            for sort in SortType::ALL {
                let mut b = button(
                    match sort {
                        SortType::Default => "outline-sort-0",
                        SortType::DefaultDesc => "outline-sort-1",
                        SortType::AtoZ => "outline-sort-2",
                        SortType::ZtoA => "outline-sort-3",
                    },
                    sort.label(),
                );
                b = b.aria_toggled(if sort == self.sort_type {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                });
                if sort == self.sort_type {
                    b = b.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff));
                }
                row =
                    row.child(b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_sort_type(sort, cx)
                    })));
            }
            row
        });

        // the headers of the columns of a list
        let column_row = is_list.then(|| {
            let sorted = |c: ListColumn| {
                if self.list_sort.column == c { " *" } else { "" }
            };
            let name = if is_bookmark {
                tr!("outline-column-text")
            } else {
                tr!("outline-column-function")
            };
            let head =
                |id: &'static str, text: String, column: ListColumn| {
                    list_column(div().id(id), column)
                        .debug_selector(move || id.to_owned())
                        .role(gpui::Role::ColumnHeader)
                        .aria_label(plain_header(&text))
                        .cursor_pointer()
                        .child(text)
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.click_column(column, cx)
                        }))
                };
            div()
                .flex()
                .bg(rgb(0xe8e8e8))
                .child(head(
                    "outline-col-row",
                    format!("{}{}", tr!("outline-column-line"), sorted(ListColumn::Row)),
                    ListColumn::Row,
                ))
                .child(head(
                    "outline-col-col",
                    format!(
                        "{}{}",
                        tr!("outline-column-column"),
                        sorted(ListColumn::Col)
                    ),
                    ListColumn::Col,
                ))
                .child(head(
                    "outline-col-name",
                    format!("{name}{}", sorted(ListColumn::Name)),
                    ListColumn::Name,
                ))
                .child(head(
                    "outline-col-remark",
                    sorted(ListColumn::Remark).trim().to_owned(),
                    ListColumn::Remark,
                ))
        });

        let count = self.rows.len();
        let selected = self.selected;
        let stale = self.stale;
        let body = uniform_list(
            "outline-rows",
            count,
            cx.processor(
                move |this: &mut Self, range: std::ops::Range<usize>, _window, cx| {
                    range
                        .filter_map(|i| {
                            let row = this.rows.get(i)?;
                            Some(this.render_row(i, row, selected == Some(row.key), stale, cx))
                        })
                        .collect::<Vec<_>>()
                },
            ),
        )
        .track_scroll(&self.scroll)
        .flex_1();
        // The rows are a list (the lists of functions, bookmarks) or a tree (the topic tree, the file
        // tree), named by the pane's title.
        let body = div()
            .id("outline-body")
            .role(if is_list {
                gpui::Role::ListBox
            } else {
                gpui::Role::Tree
            })
            .aria_label(self.title())
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .child(body);

        let footer = div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .child(if self.copy_enabled() {
                button("outline-copy", COPY.text())
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.copy(cx)))
            } else {
                // gray, and no click
                button("outline-copy", COPY.text())
                    .aria_disabled(true)
                    .text_color(rgb(STALE_TEXT))
                    .cursor_default()
            })
            // `IDC_BUTTON_WINSIZE`: a button that stays pressed while the floating pane keeps its
            // position and size
            .children(side.is_floating().then(|| {
                let on = dock::current(cx).remember;
                button("outline-remember", if on { "■" } else { "□" })
                    .debug_selector(|| "outline-remember".to_owned())
                    .aria_label(tr!("outline-remember-name"))
                    .aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_remember(cx)))
            }))
            .when_bookmark(is_bookmark, |this| {
                let on = cx
                    .try_global::<OutlineOptions>()
                    .is_some_and(|o| o.ignore_blank_bookmarks);
                this.child(
                    div()
                        .id("outline-ignore-blank")
                        .role(gpui::Role::CheckBox)
                        .aria_label(crate::a11y::label_name(IGNORE_BLANK.text()))
                        .aria_toggled(if on {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        })
                        .cursor_pointer()
                        .child(format!(
                            "{} {}",
                            if on { "☑" } else { "☐" },
                            IGNORE_BLANK.text()
                        ))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.set_ignore_blank(!on, cx)
                        })),
                )
            });

        let pane_name = if self.title().is_empty() {
            tr!("outline-pane-name")
        } else {
            self.title()
        };
        // `ErrorMessage( STR_DOCOUTLINE_REGEX )` is a box in Sakura; here it stays under the title
        let message = self
            .shown
            .as_ref()
            .and_then(|s| s.error.as_ref())
            .map(|m| m.replace('\n', " "));

        // The window gives the pane its place and size (`crate::outline::layout`); the line is on
        // the side that faces the text.
        let pane = crate::a11y::group(div().id("outline-pane"), pane_name)
            .key_context("Outline")
            .on_access_key(move |letter, window, cx| {
                this.update(cx, |pane, cx| pane.use_access_key(letter, window, cx))
            })
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            // `OnContextMenu`: the menu opens over the title, the list and the tree
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    // the right button gives a drag of the title up (`Track`)
                    if !this.cancel_track(cx) {
                        this.open_menu(event.position, window, cx);
                    }
                    cx.stop_propagation();
                }),
            )
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xf6f6f6))
            .text_color(rgb(TEXT))
            .text_size(px(13.))
            .border_color(rgb(0xb0b0b0));
        let pane = match side {
            super::dock::DockSide::Left => pane.border_r_1(),
            super::dock::DockSide::Top => pane.border_b_1(),
            super::dock::DockSide::Right => pane.border_l_1(),
            super::dock::DockSide::Bottom => pane.border_t_1(),
            super::dock::DockSide::Float | super::dock::DockSide::Undockable => pane.border_1(),
        };
        pane.child(header)
            .children(sort_row)
            .children(column_row)
            .children(message.map(|m| div().px_2().text_color(rgb(STALE_TEXT)).child(m)))
            .child(body)
            .child(footer)
            .children(self.render_menu())
    }
}

/// The width of the column of the remarks: the longest usual ones (`■Package Specification`,
/// `プロシージャ宣言（パブリック）`) fit. A narrow pane gives it [`REMARK_SHARE`] at most, so that the names
/// keep a place.
const REMARK_WIDTH: f32 = 208.;
/// The most of the width of the pane that the remarks take.
const REMARK_SHARE: f32 = 0.42;

/// The place of a column of a list: the heads and the rows both take it from here. A name or a remark that does not
/// fit is cut with an ellipsis and stays on its line.
fn list_column<E: Styled>(element: E, column: ListColumn) -> E {
    let element = element.px_1();
    match column {
        ListColumn::Row => element.w(px(52.)).flex_none(),
        ListColumn::Col => element.w(px(40.)).flex_none(),
        ListColumn::Name => element.flex_1().min_w_0().truncate(),
        ListColumn::Remark => element
            .w(px(REMARK_WIDTH))
            .max_w(gpui::relative(REMARK_SHARE))
            .flex_none()
            .truncate(),
    }
}

/// The name of a column header without the mark that shows it is the sort column (` *`); the
/// remarks column has no title in the list, Sakura calls it 備考.
fn plain_header(text: &str) -> String {
    let name = text.trim().trim_end_matches('*').trim();
    if name.is_empty() {
        tr!("outline-column-remark-name").to_owned()
    } else {
        name.to_owned()
    }
}

/// What a screen reader says for a row of a list: the row and column, then the text and the
/// remark (`12行 5桁 見出し 備考`).
fn list_row_name(line: &str, col: &str, label: &str, remark: &str) -> String {
    let mut name = tr!("outline-row-name", line = line, column = col, text = label);
    if !remark.is_empty() {
        name.push(' ');
        name.push_str(remark);
    }
    name
}

/// `when` for a plain flag, without GPUI's `FluentBuilder` trait in scope.
trait WhenBookmark: Sized {
    fn when_bookmark(self, on: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if on { f(self) } else { self }
    }
}

impl WhenBookmark for gpui::Div {}

impl OutlinePane {
    fn render_row(
        &self,
        index: usize,
        row: &Row,
        selected: bool,
        stale: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let mut line = div()
            .id(("outline-row", index))
            .h(px(20.))
            .flex()
            .items_center()
            .cursor_pointer();
        if selected {
            line = line.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff));
        } else if stale {
            line = line.text_color(rgb(STALE_TEXT));
        }
        let line = match &row.columns {
            Some([line_no, col, remark]) => crate::a11y::list_row(
                line,
                &list_row_name(line_no, col, &row.label, remark),
                selected,
            )
            // A row of a `uniform_list` that is a flex box is only as wide as what is in it: without the width
            // the columns are not under their heads.
            .w_full()
            .debug_selector(move || format!("outline-row-{index}"))
            .children(
                [
                    (ListColumn::Row, line_no),
                    (ListColumn::Col, col),
                    (ListColumn::Name, &row.label),
                    (ListColumn::Remark, remark),
                ]
                .map(|(column, text)| {
                    list_column(div(), column)
                        .debug_selector(move || format!("outline-row-{index}-{column:?}"))
                        .child(text.clone())
                }),
            ),
            None => {
                let arrow = if !row.has_children {
                    " "
                } else if row.expanded {
                    "▾"
                } else {
                    "▸"
                };
                crate::a11y::tree_row(
                    line,
                    &row.label,
                    selected,
                    row.depth,
                    row.has_children.then_some(row.expanded),
                )
                .pl(px(4. + 14. * row.depth as f32))
                .child(
                    div()
                        .id(("outline-arrow", index))
                        .w(px(14.))
                        .child(arrow)
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.toggle_node(index, cx);
                            cx.stop_propagation();
                        })),
                )
                .child(div().flex_1().overflow_hidden().child(row.label.clone()))
            }
        };
        line.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
            // a click moves the caret and keeps the focus (OnJump( false, false )); a double
            // click gives the focus to the text (OnJump())
            this.selected = this.rows.get(index).map(|r| r.key);
            let double = event.click_count() >= 2;
            // a click on the file tree only selects (`OnJump( false, false )`: no file jump);
            // the double click opens the file, and does not open or close the folder
            // (`NM_DBLCLK` sets `DWLP_MSGRESULT` to TRUE)
            if this.outline_type == OutlineKind::FileTree && !double {
                this.focus(window, cx);
                cx.notify();
                return;
            }
            this.jump(index, double, window, cx);
            if !double {
                this.focus(window, cx);
            }
        }))
    }
}

#[cfg(test)]
mod a11y_tests {
    use super::*;

    #[test]
    fn the_name_of_a_header_has_no_sort_mark_and_the_remarks_column_is_named() {
        assert_eq!(plain_header("行 *"), "行");
        assert_eq!(plain_header("関数名"), "関数名");
        assert_eq!(plain_header(""), "備考");
        assert_eq!(plain_header(" *"), "備考");
        assert_eq!(plain_header("*"), "備考");
    }

    #[test]
    fn a_row_of_a_list_is_read_with_its_position_text_and_remark() {
        assert_eq!(list_row_name("12", "5", "見出し", ""), "12行 5桁 見出し");
        assert_eq!(list_row_name("1", "1", "main", "関数"), "1行 1桁 main 関数");
    }
}
