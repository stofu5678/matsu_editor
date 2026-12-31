<!-- ja: 2d54ea3fb21310ee -->
# Move to Next Group

Moves the current tab to the next window. The moved tab becomes the active tab of that window, and that window comes to the front.

| Item | Description |
|---|---|
| Menu | Window > Tab Control > Move to Next Group |
| Function name | `F_TAB_JOINTNEXT` |
| Default key | None |
| Macro | `TabJointNext` |
| Recorded in key macros | No |

## Behavior

- It works only in tab mode (the tab bar is shown and the windows are set to be grouped; you choose this on the **Tab Bar** page of Common Settings). Nothing happens when there is no other window.
- "Next" follows the order in which the windows were opened. From the last window, the tab moves to the first window.
- When the window has only one tab, that tab moves and the window, now empty, is closed.
- Nothing happens in a window that is reading a file.

## Differences from SAKURA Editor

- It behaves the same as `JoinNext` of SAKURA Editor.
