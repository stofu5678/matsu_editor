<!-- ja: dfb7cdfb90cd1487 -->
# Select Word at Cursor

Selects the word at the cursor.

## How to run it

- Menu: Edit → Advanced Editing → Select Word at Cursor (the **Selection** submenu has the same item)
- Key: `Ctrl+W`
- Mouse: double-click (also while you hold Shift, Ctrl or Alt)
- Macro: `SelectWord()`
- Function name: `F_SELECTWORD`

## Behavior

- The existing selection is removed first.
- A word is a run of characters of the same kind at the cursor. If the cursor is on whitespace, the run of whitespace is selected.
- There is no word on a line break, to the right of the end of a line, or in the empty line after the last line break of a document. Nothing is selected, and no warning sound is played.
- The selection starts at the start of the word, and the cursor is at the end of the word.

## Differences from SAKURA Editor

SAKURA Editor sets the range of the selection and puts the cursor at its end. In MATSU Editor the cursor is one end of the selection, so the result looks the same.
