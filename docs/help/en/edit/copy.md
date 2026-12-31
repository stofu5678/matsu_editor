<!-- ja: c48691168be27816 -->
# Copy

Copies the selected text to the clipboard.

## How to run it

- Menu: Edit → Copy
- Key: `Ctrl+C`, `F8`, `Ctrl+Ins`. On macOS, `Cmd+C` works as well
- Macro: `Copy()`
- Function name: `F_COPY`

## Behavior

- When there is a selection, that range is copied.
- When there is no selection, the line with the cursor is copied and marked as a "line copy" (when **Selectionless copy copies current line** and **Pasting a Line pastes at start of line** on the **Editing** page of **Common Settings** are on; both are on by default). Pasting a line copy puts it at the start of a line ([Paste](paste.md)).
- The selection stays after copying (when **Cancel selection after copying** is off, which is the default). However, the selection is no longer locked, so the next cursor movement removes it.
- With a box selection, the range of the box is copied. Pasting it inserts it as a box ([Paste](paste.md)).

## Related copy functions that choose the line endings

- [Copy with a Chosen Line Ending](copy-eol.md)
- [Copy Adding Line Breaks at Wraps](copy-add-crlf.md)
- [Copy Selected Lines](copy-lines.md)

## Related pages

[Cut](cut.md), [Paste](paste.md)
