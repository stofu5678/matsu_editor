<!-- ja: 8e3ca89329d4448c -->
# Redo

Does an edit again that you undid with **Undo**.

## How to run it

- Menu: Edit → Redo
- Key: `Ctrl+Y`. On macOS, `Cmd+Shift+Z` works as well
- Macro: `Redo()`
- Function name: `F_REDO`

## Behavior

- The unit that the last **Undo** undid is applied again.
- The cursor goes to the position it had when the redone operation ended.
- When there is nothing to redo, nothing happens.
- If you make a new edit after undoing, what could be redone is gone.

## Related pages

[Undo](undo.md)
