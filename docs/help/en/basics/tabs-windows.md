<!-- ja: b26ee3f32038b1de -->
# Several Documents: Tabs and Windows

There are two ways to have several files open at the same time.

- **Separate windows** (default): each document has its own window.
- **Tabs in one window**: the documents are tabs inside one window.

The operations are the same in both. You switch between them by showing or hiding the tab bar and by choosing whether to group the windows.

## Which way is used

| Show Tab Bar | Group windows into a tab group | Way |
|---|---|---|
| No (default) | - | Separate windows. The tab bar is not shown |
| Yes | Yes (default) | Tabs in one window. One window holds several documents |
| Yes | No | One document in each window. The tab bar of each window lists all documents. Click a tab to bring its window to the front |

- Show or hide the tab bar with **Hide/Show Tab Bar** in the **Options** menu (function `F_SHOWTAB`), or with **Show Tab Bar** on the **Tab Bar** page of the common settings.
- **Group windows into a tab group** is on the **Tab Bar** page of the common settings. You can also switch it with **Group Windows** (function `F_BIND_WINDOW`) under **Tab Control** in the **Window** menu.
- When you show the tab bar and turn on grouping, the documents of all open windows gather in the tabs of the current window. When you hide the bar or turn off grouping, the tabs separate into their own windows.

In SAKURA Editor, grouping puts separate windows on top of each other so that they look like one frame. In MATSU Editor, one window holds the documents in tabs. A "group" of SAKURA Editor corresponds to one window of MATSU Editor.

## Where a new document opens

When you open a file or create a new one, the new document opens in the following place.

- With tabs in one window: in a new tab of the current window.
- Otherwise: in a new window.
- Exception: if you open a file from an untitled document without changes (dropping a file is the same), no new tab or window is made. The file is loaded into the untitled document.
- **Open New Window** (function `F_FILENEW_NEWWINDOW`) always opens a new window.
- If you turn on **Open in New Window when started from outside** on the **Tab Bar** page of the common settings, a file opened from Explorer or the like (a start from outside) always opens in a new window.

For one settings file (`matsu.ini`), only one process of MATSU Editor runs. A second or later start hands the files to open to the running MATSU Editor and ends. The running one brings the window to the front if the file is already open. Otherwise it opens the file by the rules above.

## Using the tab bar

- Click a tab to switch to its document.
- Click the close button of a tab, or click the tab with the middle button, to close its document. If there are unsaved changes, you are asked whether to save them.
- Double-click the empty part of the tab bar to the right of the tabs to create a new document.
- Right-click a tab to show the **Tab Menu** for that tab (custom menu 24).
- There are two buttons at the right end of the tab bar.
  - ▼: a left click shows a list of all tabs (their titles), and a right click shows a list of the file paths. Choose one to switch to that tab.
  - ×: with tabs in one window, it closes the current tab. If you turn on **Closing main window closes only the active file** on the **Tab Bar** page of the common settings, it closes all tabs of the window (`F_GROUPCLOSE`). With separate windows, it quits all editors (`F_EXITALLEDITORS`).
- Drag a tab to change its place in the bar.
- If you drag a tab out of the window and release it, it becomes a tab of the window at that place. If there is no other window there, a new window is made at that place.
- On the **Tab Bar** page of the common settings, you can put icons on the tabs, make the tabs equally wide, arrange them in several rows, place the bar at the bottom, and choose how the close button is shown, how the tab list is sorted and the format of the titles, among other things.
- The largest and smallest widths of a tab are not in the settings dialogs. They are set with `nTabMaxWidth`, `nTabMinWidth` and `nTabMinWidthOnMulti` (the smallest width with several rows) in `[Common]` of the settings file.

### Titles and appearance

The title of a tab is the display name of its document (the file name, the mark for changes and so on). The format is set with the title on the **Tab Bar** page of the common settings.

## Going to the next tab or window

| Key | Behavior | Function |
|---|---|---|
| `Ctrl+Tab` | To the next window (tab) | `F_NEXTWINDOW` |
| `Ctrl+Shift+Tab` | To the previous window (tab) | `F_PREVWINDOW` |

With tabs in one window, these keys go through the tabs of the same window. With separate windows, they go through all windows. **Window List** (in the **Window** menu) lists all documents either way.

## Functions of the Window menu

| Function | Behavior |
|---|---|
| Close (`F_WINCLOSE`) | Closes the current tab (window) |
| Close All (`F_WIN_CLOSEALL`) | Closes everything |
| Close All Other Windows or Tabs (`F_TAB_CLOSEOTHER`) | Closes everything except the current one |
| Next Window, Prev Window | As in the table above |
| Window List... | Switches to a document chosen from the list of open documents |
| Cascade, Tile Horizontally, Tile Vertically | Arrange the windows |
| Always on Top | Keeps this window above the others |
| Maximize Vertically, Maximize Horizontally, Minimize All | Change the size of the windows |

The submenu **Tab Control** has the functions for tabs and groups.

| Function | Behavior |
|---|---|
| Group Windows (`F_BIND_WINDOW`) | Switches between tabs in one window and separate windows |
| Close Group (`F_GROUPCLOSE`) | Closes all tabs of the window |
| Close All Tabs to the Left, Close All Tabs to the Right | Close the tabs to the left or right of the tab |
| Next Group, Prev Group | Go to another window |
| Move Tab Right, Move Tab Left | Change the order of the tabs in the window |
| New Tab Group (`F_TAB_SEPARATE`) | Moves the tab to a new window |
| Move to Next Group, Move to Prev Group | Move the tab to a neighboring window |

Each function is described in detail in the chapter "Commands: Options (File Type Settings) and Window".

## Other kinds of views in tabs

Besides documents, the shell, the preview and the AI log also open in tabs (or windows). They are described in the chapter "Features Only in MATSU Editor". The toolbar and the function key bar are not shown in these views.

## Differences from SAKURA Editor

- SAKURA Editor puts the separate windows of the documents on top of each other to look like one frame. In MATSU Editor, one window holds several documents in tabs (ADR-0015).
- Operations on a "group" are operations on a window (as in the table above).
- A new start does not make another process: there is one process for each settings file (ADR-0016).
- `-GROUP=` on the command line (which chooses the group of the tab) is only read and ignored (`docs/sakura-gaps.md`).
