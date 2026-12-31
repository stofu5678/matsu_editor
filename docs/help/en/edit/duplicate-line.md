<!-- ja: 9065b11c7477fa7b -->
# Duplicate Wrapped Line

Duplicates the line with the cursor and inserts the copy above it.

## How to run it

- Menu: Edit → Advanced Editing → Duplicate Wrapped Line
- Key: `Ctrl+I`, `Shift+F10`
- Macro: `DuplicateLine()`
- Function name: `F_DUPLICATELINE`

## Behavior

- The line on the screen that has the cursor is duplicated and inserted at the start of that line. A line break is included when it is the last screen line of a line of the document. For a screen line that ends at a wrap, only its characters are duplicated, without a line break.
- The cursor stays at the same position of the original line. In other words, it is now one line below the copy.
- For a last line without a line break, the copy gets the line break that Enter would insert.
- The selection is removed first.
- When the cursor is in the empty line after the last line break of a document, or the document is empty, there is no line to duplicate, so the warning sound is played (the selection is removed in this case too).
