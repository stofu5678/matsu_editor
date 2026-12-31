<!-- ja: b8f8fe633cb03468 -->
# Split View

Splitting the view shows the same document in two or four panes inside one window. Use it to write while you look at distant parts of the document at the same time.

## Splitting

| Function | Key | Behavior |
|---|---|---|
| Toggle Horizontal Split (`F_SPLIT_V`) | `F4`, `Ctrl+Shift+-` | Splits the view into top and bottom |
| Toggle Vertical Split (`F_SPLIT_H`) | `Shift+F4`, `Ctrl+Shift+\` | Splits the view into left and right |
| Toggle 4-way Split (`F_SPLIT_VH`) | `Ctrl+Shift+;` | Splits the view into four |

The functions are also at the top of the **Window** menu. If the view is already split, calling the same function again undoes that split.

On a macOS keyboard, you may need the `fn` key for `F4`. On a US keyboard, the symbol keys are in other places than on a Japanese keyboard (see [Moving and Selecting with the Keyboard](keys.md)).

### Splitting with the mouse

There are small "split boxes" at the ends of the scroll bars. Drag the box above the vertical bar to split the view into top and bottom, and the box to the left of the horizontal bar to split it into left and right. When the view is split, you can drag the line between the panes to move it.

- If you drag the line to the edge of the window (closer than 32 pixels) and release it, that split is undone.
- Double-clicking the line also undoes its split.

## Behavior of the panes

- All panes show the same document. What you edit in one pane appears in the others at once.
- Each pane has its own cursor, selection and scroll position.
- Only one pane is active (the one that receives what you type). The title, the status bar and the functions you run refer to the active pane.
- When you scroll one pane, the pane beside it scrolls too. You can switch this separately for the two directions with **Sync vertical scroll** and **Sync horizontal scroll** on the **Window** page of the common settings (both are on by default). Vertical scrolling is shared by panes that are side by side, and horizontal scrolling by panes that are one above the other.
- The panes are numbered: top left is 0, top right is 1, bottom left is 2 and bottom right is 3. A split into top and bottom has 0 and 2, a split into left and right has 0 and 1, and a split into four has 0 to 3.

## Restrictions

- When a split function runs in a key macro, the next function of the macro waits until the split is done and works with the new size of the pane. What is still missing or different is listed in `docs/sakura-gaps.md`.
