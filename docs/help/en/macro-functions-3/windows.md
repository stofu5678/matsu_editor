<!-- ja: 319ae87b800c5908 -->
# Window and Tab Functions

These are the functions for splitting, sizing, arranging, switching and closing windows, and for working with tabs.

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `SplitWinV` | None | None | Splits the window into top and bottom. If it is already split into top and bottom, removes that split. If it is split into left and right, adds the split into top and bottom, which makes 4 parts. With 4 parts, removes only the split into top and bottom. | No | None recorded |
| `SplitWinH` | None | None | Splits the window into left and right. If it is already split into left and right, removes that split. If it is split into top and bottom, adds the split into left and right, which makes 4 parts. With 4 parts, removes only the split into left and right. | No | None recorded |
| `SplitWinVH` | None | None | Splits the window into 4 parts. If it is split in only one way, adds the missing split. If it already has 4 parts, removes the splits. | No | None recorded |
| `WinMaximize` | None | None | Maximizes the window | No | If it is already maximized, does nothing (because GPUI can only switch) |
| `WinMinimize` | None | None | Minimizes the window | No | None recorded |
| `WinRestore` | None | None | Restores the size of the window, from maximized and from minimized | No | On Windows and macOS, it calls the function of the OS. On Linux, it only restores a maximized window and cannot restore a minimized one. |
| `WinClose` | None | None | Closes the window. If there are unsaved changes, asks whether to save them. | No | None recorded |
| `WinCloseAll` | None | None | Closes all windows. For a window with unsaved changes, asks whether to save them. If you cancel, the remaining windows stay. | No | When there are several windows, it asks first whether to close them, if `bCloseAllConfirm` is on in the settings (off by default) |
| `CascadeWin` | None | None | Arranges the windows overlapping each other. Minimized windows stay as they are. The others get 4/5 of the size of the work area, each one shifted to the lower right. This window is the last one and in front. | No | On Linux (Wayland), windows cannot be moved, and a message says so |
| `TileWinV` | None | None | Arranges the windows one above the other. Minimized windows stay as they are. This window is at the top. | No | On Linux, a message says that windows cannot be moved |
| `TileWinH` | None | None | Arranges the windows side by side. Minimized windows stay as they are. This window is on the left. | No | On Linux, a message says that windows cannot be moved |
| `NextWindow` | None | None | Brings the next window to the front. The windows take turns in the order in which they were opened. | No | With tabs, moves to the next tab |
| `PrevWindow` | None | None | Brings the previous window to the front | No | With tabs, moves to the previous tab |
| `WindowList` | None | None | Shows the list of windows as a pop-up. The window that you choose comes to the front. | No | With a tab bar, it is the same list as the one of the ▼ button of the tab bar |
| `MaximizeV` | None | None | Makes the window as high as the work area | No | On Linux, a message says that windows cannot be moved |
| `MaximizeH` | None | None | Makes the window as wide as the work area | No | On Linux, a message says that windows cannot be moved |
| `MinimizeAll` | None | None | Minimizes all windows | No | None recorded |
| `ReDraw` | None | None | Draws the view again | Yes | None recorded |
| `ActivateWinOutput` | None | None | Shows the output panel, where the text that macros write with `TraceOut` appears | Yes | There is no window of its own as in SAKURA Editor. It shows the panel below the text, in the window that ran the macro. |
| `WindowTopMost` | Integer (0 switch, 1 on, 2 off) | None | Sets whether the window is always on top | Yes | It works on Windows and macOS. On Linux, a message says that it is not possible. Numbers other than 0 to 2 do nothing. |
| `GroupClose` | None | None | Closes all tabs of this window | No | A group is one window. Without a tab bar, it does nothing. |
| `NextGroup` | None | None | Brings the next group (window) to the front | No | A group is one window. They take turns in the order in which they were opened. |
| `PrevGroup` | None | None | Brings the previous group (window) to the front | No | Same as `NextGroup` |
| `TabMoveRight` | None | None | Moves the tab one place to the right. At the right end, does nothing. | No | Changes only the order of the tabs in the window |
| `TabMoveLeft` | None | None | Moves the tab one place to the left | No | Same as `TabMoveRight` |
| `TabSeparate` | None | None | Takes the tab out into a new window. The panes, the cursor and the undo history move along. | No | Only with tabs. The only tab of a window cannot be taken out. |
| `TabJointNext` | None | None | Moves the tab to the next window. The moved tab becomes the tab that this window shows. | No | A window that has no tab left closes |
| `TabJointPrev` | None | None | Moves the tab to the previous window | No | Same as `TabJointNext` |
| `TabCloseOther` | None | None | Closes all tabs except this one. Without tabs, closes the other windows. This window stays. | No | For a tab with unsaved changes, asks whether to save them. If you cancel, it stops there. |
| `TabCloseLeft` | None | None | Closes the tabs to the left of this tab | No | For a tab with unsaved changes, asks whether to save them. If you cancel, it stops there. |
| `TabCloseRight` | None | None | Closes the tabs to the right of this tab | No | Same as `TabCloseLeft` |


## Tabs and groups

- In MATSU Editor, a group is one window (ADR-0015).
- The functions with "Group" in their name work on whole windows when there is a tab bar.
- The functions that move windows (`CascadeWin`, `TileWinV`, `TileWinH`, `MaximizeV`, `MaximizeH`, `WindowTopMost`) use the functions of the OS. On Linux (Wayland), a program cannot decide the position of its windows or which one is on top, so a message says that it is not possible.
