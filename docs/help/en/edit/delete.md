<!-- ja: 30cbdfad441e8a4b -->
# Delete and Delete Back

The two basic operations that delete characters.

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_DELETE` | Edit → Delete | `Del` | `Delete()` |
| `F_DELETE_BACK` | Edit → Delete Back | `Backspace` | `DeleteBack()` |

## Delete (`F_DELETE`)

- When there is a selection, the selected range is deleted. With a box selection, the range of the box is deleted in each line.
- When there is no selection, the character after the cursor is deleted.
- At the end of a line, the line break is deleted and the next line is joined.
- At the end of the document, nothing happens (no warning sound either).
- With **Free Cursor** (the setting that lets the cursor go to the right of the end of a line), when the cursor is to the right of the end of the line, the gap is first filled with spaces. Then the line break is deleted and the next line is joined. The last line has no line break, so only the spaces remain and nothing is deleted.

## Delete Back (`F_DELETE_BACK`)

- When there is a selection, the selected range is deleted (with a box selection, the range of the box in each line).
- When there is no selection, the character before the cursor is deleted.
- At the start of a line, the line break of the previous line is deleted and the lines are joined.
- At the start of the document, nothing happens.
- With **Free Cursor**, when the cursor is to the right of the end of the line, it only moves one column to the left and nothing is deleted.

## In wrapped lines

The behavior is the same in the middle of a wrapped line. The place of the wrap is treated as the start of the next line.

With **Free Cursor**, when the cursor is to the right of the edge of the wrap, the behavior is the same as to the right of the end of the line. `F_DELETE` fills the gap with spaces and then deletes the character after it (the first character of the next line on the screen). `F_DELETE_BACK` only moves one column to the left and deletes nothing (once the cursor is back at the edge of the wrap, the next `F_DELETE_BACK` deletes the character before it).

## Related pages

[Deleting and Cutting Words](word-delete.md), [Cutting and Deleting Lines](line-cut-delete.md)
