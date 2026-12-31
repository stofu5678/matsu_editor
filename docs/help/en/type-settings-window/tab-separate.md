<!-- ja: 24b2b128c8f4647f -->
# New Tab Group

Moves the current tab to a new window.

| Item | Description |
|---|---|
| Menu | Window > Tab Control > New Tab Group |
| Function name | `F_TAB_SEPARATE` |
| Default key | None |
| Macro | `TabSeparate` |
| Recorded in key macros | No |

## Behavior

- It works only in tab mode (the tab bar is shown and the windows are set to be grouped; you choose this on the **Tab Bar** page of Common Settings).
- Nothing happens when the window has only one tab (there is nothing to separate it from).
- Nothing happens in a window that is reading a file (the reading belongs to that window).
- The tab moves to the new window together with its split panes, its cursor and its undo history.
- When the new window cannot be opened, the tab goes back to where it was.

## Differences from SAKURA Editor

- A group of SAKURA Editor corresponds to one window in MATSU Editor.
