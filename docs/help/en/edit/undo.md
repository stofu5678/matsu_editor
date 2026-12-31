<!-- ja: e567c4d0aeb93811 -->
# Undo

Undoes the last edit.

## How to run it

- Menu: Edit → Undo
- Key: `Ctrl+Z` (`Ctrl+_` is assigned too). On macOS, `Cmd+Z` works as well
- Macro: `Undo()`
- Function name: `F_UNDO`

## Behavior

- Each operation is recorded as one unit (a block). **Undo** goes back through these units and undoes them one at a time.
- Undoing brings back the text and the cursor position from before the operation. When you undo the deletion of a selection, that range is selected again.
- When there is nothing to undo, nothing happens. No warning sound is played.

## Differences from SAKURA Editor

SAKURA Editor puts the cursor where the edit started and removes the selection. MATSU Editor returns the cursor to its state before the operation (including the selection).

## Related pages

[Redo](redo.md)
