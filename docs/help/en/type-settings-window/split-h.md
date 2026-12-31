<!-- ja: 38cfddc02dd4a938 -->
# Toggle Vertical Split

Splits the text of the window into two panes, side by side. When the window is already split that way, this split is removed.

| Item | Description |
|---|---|
| Menu | Window > Toggle Vertical Split |
| Function name | `F_SPLIT_H` |
| Default key | `Shift+F4`, `Ctrl+Shift+\` |
| Macro | `SplitWinH` |
| Recorded in key macros | No |

## Behavior

Each press changes the window like this.

| State now | State after the press |
|---|---|
| Not split | Split into left and right (the divider is at half the width) |
| Split into left and right | Not split |
| Split into top and bottom | Split into four (the divider between top and bottom stays) |
| Split into four | Split only into top and bottom (the divider between left and right goes away) |

The four panes of a split window have numbers: top left is 0, top right is 1, bottom left is 2 and bottom right is 3. Pane 0 is always there. A new pane starts like this.

- When a window that is not split is split: the cursor position, the selection and the scroll position of pane 0 are copied (for a split into four, pane 0 is copied to panes 1, 2 and 3). The lower pane 2 is scrolled so that it starts right after the lines that the upper pane 0 shows, but only when the window is split into top and bottom.
- When a window that is split only into top and bottom (or only into left and right) becomes four panes: each new pane is a copy of the pane in the same row or the same column (from top and bottom, 0 is copied to 1 and 2 to 3; from left and right, 0 is copied to 2 and 1 to 3). The pane you are using is not copied to all the new panes.

When a macro is running in a pane that would go away, the split is not removed, and you see the message "This split cannot be removed while a macro is running in it".

## Differences from SAKURA Editor

- The rules are the same as those of **Toggle Horizontal Split**. Only the direction is different.
