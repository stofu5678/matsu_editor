<!-- ja: 3a7d4e4ca489f19d -->
# Group Windows

Switches between gathering the documents as tabs in one window and giving each document a window of its own.

| Item | Description |
|---|---|
| Menu | Window > Tab Control > Group Windows |
| Function name | `F_BIND_WINDOW` |
| Default key | None |
| Macro | None (it has no macro name) |
| Recorded in key macros | No |

## Behavior

- It works only while the tab bar is shown. Nothing happens while the tab bar is hidden.
- It switches **Group windows into a tab group** in Common Settings and saves it to the settings file (as `bDispTabWndMultiWin` in `[Common]`, which has the opposite value: it is on when the windows are not grouped).
- When you switch to grouping, the documents of all the windows are gathered as tabs in the current window. When you switch grouping off, every tab gets a window of its own.
- While a window is reading a file, nothing is switched, and you see the message "The tab bar cannot be changed while a file is being read". A window that is reading a file and a window with a running shell stay where they are, both when you group and when you ungroup.

In SAKURA Editor, a group is a set of windows that share a frame. In MATSU Editor, one window corresponds to one group (ADR-0015).

## Differences from SAKURA Editor

- SAKURA Editor shows separate windows together in one frame. MATSU Editor has tabs inside a window (because GPUI has no way to take in another window, see ADR-0015).
