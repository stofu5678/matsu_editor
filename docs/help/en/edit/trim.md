<!-- ja: 353dd11cd50661a0 -->
# Deleting Whitespace on the Left and Right

Removes the whitespace at the start or at the end of the selected lines. The functions are in Edit → Formatting.

| Function name | Menu | Key | Macro | What is removed |
|---|---|---|---|---|
| `F_LTRIM` | Left Trim Whitespace | `Alt+L` | `LTrim()` | Whitespace at the start of the line |
| `F_RTRIM` | Right Trim Whitespace | `Alt+R` | `RTrim()` | Whitespace at the end of the line |

## Behavior

- Whitespace here means half-width spaces, tabs and full-width spaces (U+3000).
- In the first and the last line of the selection, only the selected part is affected. So if the selection starts in the middle of a line, **Left Trim Whitespace** removes the whitespace where the selection starts (**Right Trim Whitespace**, where it ends).
- When there is no selection, the line with the cursor is affected. Afterwards the cursor goes to the end of that line.
- When there is a selection, the text that remains is selected afterwards, and the cursor goes to its end.
- When there is nothing to remove, nothing is edited (the selection and the cursor move as if something had been removed).

## With a box selection

In each line of the box, the whitespace at the start (or end) of the part inside the box is removed. Afterwards the box is removed, and the cursor goes to the top left corner of the box.

## Differences from SAKURA Editor

When there is nothing to remove, SAKURA Editor still makes an edit that replaces the text, but MATSU Editor does not (the selection and the cursor move in the same way).
