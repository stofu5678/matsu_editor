//! What the window does with its preview tab (ADR-0024, `crate::preview`): opens it, returns from
//! it to the source, and closes it.

use gpui::{AppContext as _, Context, Window};
use matsu_i18n::tr;

use super::content::TabContent;
use crate::app::Workspace;
use crate::panes::PaneSet;
use crate::preview::{PreviewTab, PreviewView};
use crate::view::EditorView;

impl Workspace {
    /// The tab that previews `document` in this window.
    fn preview_tab_of(
        &self,
        document: &gpui::Entity<crate::document::SharedDocument>,
        cx: &gpui::App,
    ) -> Option<usize> {
        (0..self.tab_count()).find(|&i| {
            self.tab_content(i)
                .and_then(TabContent::preview)
                .is_some_and(|p| p.view().read(cx).document() == document)
        })
    }

    /// `F_PREVIEW_TAB`: shows the document of the active tab in a preview tab next to it, or goes to
    /// the preview it already has. From a preview it does nothing.
    pub(crate) fn open_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.content.editor_panes().map(|p| p.active().clone()) else {
            return;
        };
        let document = editor.read(cx).document().clone();
        if let Some(index) = self.preview_tab_of(&document, cx) {
            self.activate_tab(index, window, cx);
            return;
        }
        // A document over the limit is refused before the tab (and its hidden view, which lays
        // the document out) is made.
        if !crate::preview::text::within_source_limit(document.read(cx).doc()) {
            editor.update(cx, |view, cx| {
                view.notice = Some(tr!(
                    "preview-too-large",
                    max = crate::preview::text::MAX_SOURCE_BYTES >> 20,
                ));
                cx.notify();
            });
            return;
        }
        let host = cx.weak_entity();
        let hidden = cx.new(|cx| EditorView::new(document.clone(), cx));
        // It has the type of the document, so that a later announcement of the type (when the
        // source is made again) does not make it apply the type and end the indentation of the
        // document that the views keep.
        let type_index = editor.read(cx).view_settings().type_index;
        hidden.update(cx, |view, _| view.follow_type_index(type_index));
        // The functions of the bar (next and previous window, the list of the tabs, close) run on
        // this view and reach the window through it.
        hidden.update(cx, |view, _| view.split_host = Some(host.clone()));
        let view = cx.new(|cx| PreviewView::new(document, host, cx));
        let tab = TabContent::Preview(PreviewTab::new(PaneSet::new(hidden), view));
        let at = self.active_tab() + 1;
        self.insert_content(tab, at, true, window, cx);
    }

    /// Goes from the active preview to the tab of its source. If that tab was closed, the document
    /// is opened again in a tab next to the preview.
    pub(crate) fn preview_to_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = self.active_tab();
        let Some(document) = self
            .tab_content(active)
            .and_then(TabContent::preview)
            .map(|p| p.view().read(cx).document().clone())
        else {
            return;
        };
        // The same document, or the same file: a source that was closed and opened again is a new
        // document of the same file.
        let path = document.read(cx).path().map(std::path::Path::to_path_buf);
        let is_source = |view: &gpui::Entity<EditorView>, cx: &gpui::App| {
            let other = view.read(cx).document();
            other == &document
                || path.as_deref().is_some_and(|path| {
                    other
                        .read(cx)
                        .path()
                        .is_some_and(|p| crate::file_ops::windows::same_file(p, path))
                })
        };
        let source = (0..self.tab_count())
            .find(|&i| self.tab_panes(i).is_some_and(|p| is_source(p.active(), cx)));
        // The source may have moved to another window (a separated tab, another group): go there
        // rather than open the document a second time.
        let me = cx.entity_id();
        let elsewhere = crate::file_ops::windows::listed_workspaces(cx)
            .into_iter()
            .filter(|(_, workspace)| workspace.entity_id() != me)
            .find_map(|(handle, workspace)| {
                let workspace = workspace.read(cx);
                (0..workspace.tab_count())
                    .filter_map(|i| workspace.tab_editor(i))
                    .find(|view| is_source(view, cx))
                    .map(|view| (handle, view))
            });
        match source {
            Some(index) => {
                let view = self.tab_panes(index).map(|p| p.active().clone());
                let reopened = view
                    .as_ref()
                    .is_some_and(|v| v.read(cx).document() != &document);
                match view {
                    // The source was closed and its file opened again: that is another document,
                    // so the preview, which follows the old one, is made again for the new one.
                    Some(view) if reopened => {
                        self.close_tab_now(active, window, cx);
                        if let Some(index) = self.tab_of(&view) {
                            self.activate_tab(index, window, cx);
                        }
                        self.open_preview(window, cx);
                        if let Some(index) = self.tab_of(&view) {
                            self.activate_tab(index, window, cx);
                        }
                    }
                    _ => self.activate_tab(index, window, cx),
                }
            }
            None if elsewhere.is_some() => {
                if let Some((handle, view)) = elsewhere {
                    super::flows::reveal(cx, handle, view);
                }
            }
            None => {
                let user = cx.try_global::<crate::settings::UserSettings>().cloned();
                // Read before the settings are applied: that gives every view of the document the
                // values of the type (`TypeChanged`), and the document takes them from the views.
                let kept = document.read(cx).indent();
                let editor = cx.new(|cx| EditorView::new(document, cx));
                if let Some(user) = &user {
                    editor.update(cx, |view, cx| view.apply_user_settings(user, cx));
                }
                // The tab width and the use of spaces are the document's, not the type's: the
                // detected indentation and `F_CHGTABWIDTH` stay.
                if let Some((width, ins_space)) = kept {
                    editor.update(cx, |view, cx| {
                        view.share_indent(Some(width), Some(ins_space), cx)
                    });
                }
                self.insert_tab(PaneSet::new(editor), active + 1, true, window, cx);
            }
        }
    }

    /// Where the focus goes for the active tab.
    pub(crate) fn active_focus(&self, cx: &gpui::App) -> gpui::FocusHandle {
        self.content.panel().focus_handle(cx)
    }

    /// Closes the window if every tab left in it is a preview or a shell: the documents the previews
    /// show are closed. The question about running shells is asked before (`window_ops::close_windows`).
    pub(crate) fn close_if_only_own_tabs(&mut self, window: &mut Window, _: &mut Context<Self>) {
        if self.has_own_tab() && self.tab_editors().is_empty() {
            window.remove_window();
        }
    }

    /// Whether the active tab is not an editor: a preview or a shell.
    pub(crate) fn active_is_own_tab(&self) -> bool {
        !self.content.is_editor()
    }

    /// Closes the active tab if it is not an editor (a running shell asks first, `close_own_tab`).
    pub(crate) fn close_active_own_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = self.active_tab();
        if self.tab_content(active).is_some_and(|c| !c.is_editor()) {
            self.close_own_tab(active, window, cx);
        }
    }

    /// Closes tab `index` without a question, or the window when it is the only tab. A preview has
    /// nothing to save; a shell was asked about before (`close_own_tab`).
    pub(crate) fn close_tab_or_window(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tab_count() > 1 {
            self.close_tab_now(index, window, cx);
        } else {
            window.remove_window();
        }
    }
}
