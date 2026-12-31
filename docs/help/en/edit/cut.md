<!-- ja: 24055345a3741593 -->
# Cut

Copies the selected text to the clipboard and deletes it from the document.

## How to run it

- Menu: Edit → Cut
- Key: `Ctrl+X`, `F7`, `Shift+Del`. On macOS, `Cmd+X` works as well
- Macro: `Cut()`
- Function name: `F_CUT`

## Behavior

- When there is a selection, that range is copied and deleted.
- When there is no selection, the line with the cursor is cut (the same as **Cut Entire Wrapped Line**). This is the behavior when **Selectionless copy copies current line** on the **Editing** page of **Common Settings** is on (the default). The cut line is remembered as a "line copy", and pasting puts it at the start of a line ([Paste](paste.md)).

## Related pages

[Copy](copy.md), [Paste](paste.md), [Cutting and Deleting Lines](line-cut-delete.md)
