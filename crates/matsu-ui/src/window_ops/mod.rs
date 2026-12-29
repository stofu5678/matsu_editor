//! Sakura's window functions (ウィンドウ系) on the editor windows of this program: arranging
//! them, going to the next one, the list of them, closing the others.
//!
//! This program opens one window per file, like Sakura without the tab mode; tabs and groups are
//! not decided yet, so every window is in one group.
//!
//! * [`Screen`] is what the arranging needs from the OS: the work area, the place of a window, and
//!   raising it. [`Os`] is the real one (GPUI and `matsu_platform::window`); the tests use a fake
//!   that remembers the rectangles.
//! * The rest are the flows of the functions. The arithmetic (where a window goes) is in
//!   `matsu_platform::window::arrange`.
//! * [`list`] is the window list: the popup of `F_WINLIST` and the dialog of `F_DLGWINLIST`.

pub(crate) mod list;
pub(crate) mod menu_list;

use gpui::{AnyWindowHandle, App, AsyncWindowContext, Entity, Window};
use matsu_commands::command::CommandError;
use matsu_i18n::{Key, key};
use matsu_platform::window::arrange::{
    Direction, Rect, cascade, cascade_order, maximize_h, maximize_v, neighbor, tile_h, tile_order,
    tile_v,
};
use matsu_platform::window::{self, Error, RawWindowHandle};

use crate::boxes::BoxButton;
use crate::file_ops::windows::activate;
use crate::view::EditorView;

/// What the OS does with a window. All the windows are told apart by their GPUI handle.
pub(crate) trait Screen {
    /// The usable area of the screen of the window.
    fn work_area(&mut self, window: AnyWindowHandle) -> Result<Rect, Error>;
    /// The rectangle of the window with its frame.
    fn frame(&mut self, window: AnyWindowHandle) -> Result<Rect, Error>;
    fn is_minimized(&mut self, window: AnyWindowHandle) -> Result<bool, Error>;
    /// Restores the window and puts it at `rect`.
    fn place(&mut self, window: AnyWindowHandle, rect: Rect) -> Result<(), Error>;
    /// The shift of a cascade.
    fn cascade_step(&self) -> (i32, i32);
    /// Minimizes the window.
    fn minimize(&mut self, window: AnyWindowHandle);
    /// Brings the window to the front.
    fn raise(&mut self, window: AnyWindowHandle);
    fn is_topmost(&mut self, window: AnyWindowHandle) -> Result<bool, Error>;
    fn set_topmost(&mut self, window: AnyWindowHandle, topmost: bool) -> Result<(), Error>;
}

/// The OS handle of a GPUI window (`None` when it has none, as in the headless tests).
pub(crate) fn raw_handle(window: &Window) -> Option<RawWindowHandle> {
    use raw_window_handle::HasWindowHandle;
    HasWindowHandle::window_handle(window)
        .ok()
        .map(|handle| handle.as_raw())
}

/// What is done to the windows after the command, in order.
enum Deferred {
    /// A call into the OS that changes a window.
    Call(Box<dyn FnOnce()>),
    /// Brings the window to the front.
    Raise(AnyWindowHandle),
}

/// The real screen. The window that runs the command is borrowed by GPUI while the command runs,
/// so it is reached through `window`; the others through their handles.
///
/// Moving, resizing and raising a window make the OS call GPUI back (`WM_SIZE` and the like), and
/// GPUI's callbacks need the application, which the command holds while it runs. GPUI's own
/// `Window::resize` therefore sends the call to the foreground executor; so does this: what
/// changes a window is queued in `deferred` and run by [`with_screen`] after the command.
pub(crate) struct Os<'a> {
    window: &'a mut Window,
    cx: &'a mut App,
    current: AnyWindowHandle,
    deferred: Vec<Deferred>,
}

impl<'a> Os<'a> {
    pub(crate) fn new(window: &'a mut Window, cx: &'a mut App) -> Self {
        let current = window.window_handle();
        Self {
            window,
            cx,
            current,
            deferred: Vec::new(),
        }
    }

    fn raw(&mut self, handle: AnyWindowHandle) -> Result<RawWindowHandle, Error> {
        let raw = if handle == self.current {
            raw_handle(self.window)
        } else {
            handle
                .update(self.cx, |_, window, _| raw_handle(window))
                .ok()
                .flatten()
        };
        raw.ok_or(Error::Unsupported("このウィンドウのハンドルが取れない"))
    }
}

impl Screen for Os<'_> {
    fn work_area(&mut self, window: AnyWindowHandle) -> Result<Rect, Error> {
        window::work_area(self.raw(window)?)
    }

    fn frame(&mut self, window: AnyWindowHandle) -> Result<Rect, Error> {
        window::frame(self.raw(window)?)
    }

    fn is_minimized(&mut self, window: AnyWindowHandle) -> Result<bool, Error> {
        window::is_minimized(self.raw(window)?)
    }

    fn place(&mut self, window: AnyWindowHandle, rect: Rect) -> Result<(), Error> {
        let raw = self.raw(window)?;
        if let Some(why) = window::unsupported() {
            return Err(Error::Unsupported(why));
        }
        self.deferred.push(Deferred::Call(Box::new(move || {
            // The command has ended; a refusal of the OS has nowhere to go.
            let _ = window::place(raw, rect);
        })));
        Ok(())
    }

    fn cascade_step(&self) -> (i32, i32) {
        window::cascade_step()
    }

    fn minimize(&mut self, window: AnyWindowHandle) {
        if window == self.current {
            self.window.minimize_window();
        } else {
            window
                .update(self.cx, |_, other, _| other.minimize_window())
                .ok();
        }
    }

    fn raise(&mut self, window: AnyWindowHandle) {
        // After the placements: restoring a window activates it.
        self.deferred.push(Deferred::Raise(window));
    }

    fn is_topmost(&mut self, window: AnyWindowHandle) -> Result<bool, Error> {
        window::is_topmost(self.raw(window)?)
    }

    fn set_topmost(&mut self, window: AnyWindowHandle, topmost: bool) -> Result<(), Error> {
        let raw = self.raw(window)?;
        if let Some(why) = window::unsupported() {
            return Err(Error::Unsupported(why));
        }
        self.deferred.push(Deferred::Call(Box::new(move || {
            let _ = window::set_topmost(raw, topmost);
        })));
        Ok(())
    }
}

/// Runs `f` with the real screen, the editor windows (oldest first) and the window that runs the
/// command.
pub(crate) fn with_screen<R>(
    window: &mut Window,
    cx: &mut App,
    f: impl FnOnce(&mut dyn Screen, &[AnyWindowHandle], AnyWindowHandle) -> Result<R, Error>,
) -> Result<R, Error> {
    let all = all_handles(cx);
    let mut screen = Os::new(window, cx);
    let current = screen.current;
    let result = f(&mut screen, &all, current);
    let deferred = std::mem::take(&mut screen.deferred);
    cx.spawn(async move |cx| {
        for step in deferred {
            match step {
                Deferred::Call(call) => call(),
                Deferred::Raise(handle) => {
                    cx.update(|app| activate(app, handle));
                }
            }
        }
    })
    .detach();
    result
}

/// Whether the OS says `window` is on top of the others (`F_TOPMOST`'s check mark). False where
/// the OS cannot tell, as in the headless tests.
pub(crate) fn is_topmost(window: &mut Window, cx: &mut App) -> bool {
    let current = window.window_handle();
    Os::new(window, cx).is_topmost(current).unwrap_or(false)
}

/// The error of a command for a window the OS cannot place.
pub(crate) fn unavailable(error: &Error) -> CommandError {
    match error {
        Error::Unsupported(what) | Error::Failed(what) => CommandError::Unavailable(what),
    }
}

/// The editor windows that can be arranged, in the order they were opened: not the minimized ones
/// (`IsIconic`). `current` is the position of the window that runs the command.
fn arrangeable(
    screen: &mut dyn Screen,
    all: &[AnyWindowHandle],
    current: AnyWindowHandle,
) -> Result<(Vec<AnyWindowHandle>, usize), Error> {
    let mut windows = Vec::new();
    let mut at = usize::MAX;
    for handle in all {
        if screen.is_minimized(*handle)? {
            continue;
        }
        if *handle == current {
            at = windows.len();
        }
        windows.push(*handle);
    }
    Ok((windows, at))
}

/// `F_CASCADE`: the windows overlap, each a little lower and to the right of the one before, the
/// current window last and on top (`Command_CASCADE`).
pub(crate) fn cascade_windows(
    screen: &mut dyn Screen,
    all: &[AnyWindowHandle],
    current: AnyWindowHandle,
) -> Result<(), Error> {
    let (windows, at) = arrangeable(screen, all, current)?;
    if windows.is_empty() {
        return Ok(());
    }
    let work = screen.work_area(current)?;
    let windows = cascade_order(windows, at);
    let (positions, (width, height)) = cascade(work, windows.len(), screen.cascade_step());
    for (handle, (x, y)) in windows.iter().zip(positions) {
        screen.place(*handle, Rect::at(x, y, width, height))?;
    }
    // Sakura stacks them with the first of the list at the bottom and the current window at the
    // top (`SetWindowPos` with the window before as `hWndInsertAfter`); raising them in the order
    // of the list gives the same.
    for handle in &windows {
        screen.raise(*handle);
    }
    Ok(())
}

/// `F_TILE_V` and `F_TILE_H`: the windows side by side or one above the other, the current
/// window first, which also gets the focus (`Command_TILE_V`, `Command_TILE_H`).
pub(crate) fn tile_windows(
    screen: &mut dyn Screen,
    all: &[AnyWindowHandle],
    current: AnyWindowHandle,
    vertical: bool,
) -> Result<(), Error> {
    let (windows, at) = arrangeable(screen, all, current)?;
    if windows.is_empty() {
        return Ok(());
    }
    let work = screen.work_area(current)?;
    let windows = tile_order(windows, at);
    let rects = if vertical {
        tile_v(work, windows.len())
    } else {
        tile_h(work, windows.len())
    };
    for (handle, rect) in windows.iter().zip(rects) {
        screen.place(*handle, rect)?;
    }
    screen.raise(windows[0]);
    Ok(())
}

/// `F_MINIMIZE_ALL`: minimizes every editor window (`Command_MINIMIZE_ALL`).
pub(crate) fn minimize_windows(screen: &mut dyn Screen, all: &[AnyWindowHandle]) {
    for handle in all {
        screen.minimize(*handle);
    }
}

/// `F_MAXIMIZE_V` and `F_MAXIMIZE_H`: the window as high (or as wide) as the work area, and
/// not larger in the other direction (`Command_MAXIMIZE_V`, `Command_MAXIMIZE_H`).
pub(crate) fn maximize_window(
    screen: &mut dyn Screen,
    current: AnyWindowHandle,
    vertical: bool,
) -> Result<(), Error> {
    let frame = screen.frame(current)?;
    let work = screen.work_area(current)?;
    let to = if vertical {
        maximize_v(frame, work)
    } else {
        maximize_h(frame, work)
    };
    screen.place(current, to)
}

/// `F_TOPMOST`: `how` is 0 to switch, 1 to keep the window on top, 2 to stop doing that
/// (`CEditWnd::WindowTopMost`). Any other number does nothing.
pub(crate) fn topmost(
    screen: &mut dyn Screen,
    current: AnyWindowHandle,
    how: i64,
) -> Result<(), Error> {
    let on = match how {
        0 => !screen.is_topmost(current)?,
        1 => true,
        2 => false,
        _ => return Ok(()),
    };
    screen.set_topmost(current, on)
}

/// The window that `F_NEXTWINDOW` / `F_PREVWINDOW` goes to from `current`, among the editor
/// windows in the order they were opened.
pub(crate) fn window_after(
    all: &[AnyWindowHandle],
    current: AnyWindowHandle,
    direction: Direction,
) -> Option<AnyWindowHandle> {
    let at = all.iter().position(|h| *h == current)?;
    Some(all[neighbor(all.len(), at, direction)])
}

/// After the walk of `F_NEXTWINDOW` / `F_PREVWINDOW` has entered window `handle` (tab mode off): shows its first tab
/// (going forward) or its last (going back) when it holds a shell, a preview or the AI log, so that going on the same
/// way visits every tab of every window once, as the walk inside a window does.
pub(crate) fn show_edge_tab(cx: &mut App, handle: AnyWindowHandle, last: bool) {
    let Some(workspace) = crate::file_ops::windows::workspace_of(cx, handle) else {
        return;
    };
    let (count, own) = {
        let ws = workspace.read(cx);
        (ws.tab_count(), ws.has_own_tab())
    };
    if count < 2 || !own {
        return;
    }
    let index = if last { count - 1 } else { 0 };
    handle
        .update(cx, |_, window, app| {
            workspace.update(app, |ws, cx| ws.activate_tab(index, window, cx));
        })
        .ok();
}

/// All windows of the editor, oldest first, also the ones that hold no document (only shells): the walk to
/// the next window, the arrangement and the like must reach and start from them.
pub(crate) fn all_handles(cx: &mut App) -> Vec<AnyWindowHandle> {
    crate::file_ops::windows::workspaces(cx)
        .into_iter()
        .map(|(handle, _)| handle)
        .collect()
}

/// `F_WIN_CLOSEALL` and `F_TAB_CLOSEOTHER`: asks about each window with unsaved changes and
/// closes it, one by one. A "cancel" stops it: the windows closed before stay closed
/// (`CAppNodeGroupHandle::RequestCloseEditor` sends the close request to one window after the
/// other and returns when one refuses). `keep` leaves the window alone (`F_TAB_CLOSEOTHER`).
///
/// The document that runs the flow goes last: it would take the flow with it when it closes. When
/// the last window is closed the program ends, as the editor processes of Sakura end.
/// Returns whether every document was closed.
///
/// The documents are those of the group of the window (`nGroup`): the tabs of the window in tab
/// mode, else all the windows (`crate::tabs::flows::group_views`). `keep_current` leaves the
/// document that runs the flow alone (`F_TAB_CLOSEOTHER`).
pub(crate) async fn close_windows(
    cx: &mut AsyncWindowContext,
    current: AnyWindowHandle,
    keep_current: bool,
) -> bool {
    let group = cx
        .update(|_, app| {
            let mine = crate::file_ops::windows::workspace_of(app, current)
                .map(|ws| ws.read(app).editor().clone());
            (crate::tabs::flows::group_views(app, current), mine)
        })
        .unwrap_or_default();
    let (editors, mine) = group;
    let (mine, others): (Vec<_>, Vec<_>) = editors
        .into_iter()
        .partition(|(_, view)| Some(view) == mine.as_ref());
    let mut closing = others;
    if !keep_current {
        closing.extend(mine);
    }
    // A window whose documents are all closed but that still has a preview or a shell (a tab that is not a
    // document of the group) goes with them, and so does a window that had no document at all (only shells).
    // Not when one document stays (`keep_current`).
    let windows = cx
        .update(|_, app| crate::tabs::flows::group_windows(app, current))
        .unwrap_or_default();
    let handles: Vec<_> = closing
        .iter()
        .map(|(handle, _)| *handle)
        .chain(std::iter::once(current))
        .chain(windows)
        .collect();
    // The question about closing several windows comes before anything is closed or asked about.
    if !confirm_closing_several(cx, closing.len()).await {
        return false;
    }
    // The shells of those windows end with them, so they are asked about before anything is closed (the
    // window that runs the flow may be the first to go, and the questions of the documents can be given up):
    // once, for all of them. The windows stay usable while the question is open: a shell started meanwhile is
    // asked about too.
    let mut asked: Vec<gpui::EntityId> = Vec::new();
    if !keep_current {
        loop {
            let running = cx
                .update(|_, app| running_shell_ids_of(app, &handles))
                .unwrap_or_default();
            if running.iter().all(|id| asked.contains(id)) {
                break;
            }
            if !crate::terminal::confirm_close(cx, running.len()).await {
                return false;
            }
            asked = running;
        }
        // The windows that have no document already (only shells or previews) go now: the flow may not
        // outlive its own window, and these do not depend on the answers about the documents.
        let others: Vec<_> = handles.iter().copied().filter(|h| *h != current).collect();
        close_own_tab_only_windows(cx, others, &asked);
    }
    let closed = close_each(cx, closing).await;
    if closed && !keep_current {
        close_own_tab_only_windows(cx, handles, &asked);
    }
    closed
}

/// `STR_ERR_CSHAREDATA19`.
const CLOSE_SEVERAL_MESSAGE: Key = key!("files-close-several-question");

/// With `bCloseAllConfirm` on, closing more than one window at once asks first
/// (`CAppNodeGroupHandle::RequestCloseEditor`, `sakura_core/env/CAppNodeManager.cpp`: `1 <
/// nCloseCount`). `false` when the user does not want it closed.
pub(crate) async fn confirm_closing_several(cx: &mut AsyncWindowContext, count: usize) -> bool {
    let asks = count > 1
        && cx
            .update(|_, app| crate::common_settings::close_confirm(app).close_all)
            .unwrap_or(false);
    !asks
        || crate::file_ops::ask::confirm(
            cx,
            CLOSE_SEVERAL_MESSAGE.text(),
            None,
            BoxButton::yes_no(),
        )
        .await
}

/// Asks about each of the documents with unsaved changes and closes it, one by one. A "cancel"
/// stops it: the documents closed before stay closed.
pub(crate) async fn close_views(
    cx: &mut AsyncWindowContext,
    views: Vec<(AnyWindowHandle, Entity<EditorView>)>,
) -> bool {
    if !confirm_closing_several(cx, views.len()).await {
        return false;
    }
    close_each(cx, views).await
}

/// [`close_views`] without the question about closing several windows (it was asked already).
async fn close_each(
    cx: &mut AsyncWindowContext,
    views: Vec<(AnyWindowHandle, Entity<EditorView>)>,
) -> bool {
    for (handle, view) in views {
        if !crate::tabs::bar::close_document(cx, handle, &view).await {
            return false;
        }
    }
    true
}

/// The running shells (the entities of their views) of the windows among `handles`.
fn running_shell_ids_of(app: &mut App, handles: &[AnyWindowHandle]) -> Vec<gpui::EntityId> {
    // A window is listed once for each document it had.
    let mut unique: Vec<AnyWindowHandle> = Vec::new();
    for handle in handles {
        if !unique.contains(handle) {
            unique.push(*handle);
        }
    }
    let workspaces: Vec<_> = unique
        .iter()
        .filter_map(|handle| crate::file_ops::windows::workspace_of(app, *handle))
        .collect();
    workspaces
        .iter()
        .map(|workspace| workspace.read(app))
        .flat_map(|ws| ws.running_shell_ids(app))
        .collect()
}

/// Closes the windows among `handles` that have only previews or shells left, except a window with a running
/// shell that is not among `asked` (one that was started after the question).
fn close_own_tab_only_windows(
    cx: &mut AsyncWindowContext,
    handles: Vec<AnyWindowHandle>,
    asked: &[gpui::EntityId],
) {
    let _ = cx.update(|window, app| {
        for handle in handles {
            let Some(workspace) = crate::file_ops::windows::workspace_of(app, handle) else {
                continue;
            };
            if workspace.read(app).has_unconfirmed_shell(app, asked) {
                continue;
            }
            if handle == window.window_handle() {
                workspace.update(app, |ws, cx| ws.close_if_only_own_tabs(window, cx));
            } else {
                handle
                    .update(app, |_, other, app| {
                        workspace.update(app, |ws, cx| ws.close_if_only_own_tabs(other, cx));
                    })
                    .ok();
            }
        }
    });
}

/// Runs Sakura's function `code` in the window `handle`, as if it was typed there. Used by the
/// buttons of the window list, from a task (not from inside an update of that window).
pub(crate) fn run_in_window(
    cx: &mut AsyncWindowContext,
    handle: AnyWindowHandle,
    view: &Entity<EditorView>,
    code: u16,
) -> bool {
    handle
        .update(cx, |_, window, app| {
            view.update(app, |view, cx| view.run_function(code, &[], window, cx))
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests;
