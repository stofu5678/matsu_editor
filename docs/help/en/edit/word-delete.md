<!-- ja: a775c74ae95d6d80 -->
# Deleting and Cutting Words

Four operations that delete or cut the word around the cursor. They are in the menu Edit → Advanced Editing.

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_WordDeleteToStart` | Delete to Start of Word | `Ctrl+Backspace` | `WordDeleteToStart()` |
| `F_WordDeleteToEnd` | Delete to Next Word | `Ctrl+Del` | `WordDeleteToEnd()` |
| `F_WordCut` | Cut Entire Word | `Ctrl+D` | `WordCut()` |
| `F_WordDelete` | Delete Entire Word | `Ctrl+Shift+D` | `WordDelete()` |

## Delete to Start of Word

Deletes from the start of the word before the cursor up to the cursor (to the position where [Move Cursor to Left of Word](cursor-moves.md) goes).

- At the start of a line, the cursor moves one character to the left, so the line break of the previous line is deleted.
- When nothing could be selected, for example at the start of the document, the warning sound is played.
- When there is a selection, it is extended to where the cursor moves, and then deleted.

## Delete to Next Word

Deletes from the cursor to the start of the next word. The function name says "to end", but the target is the start of the next word, so the whitespace after the word is deleted too.

- At the end of a line, the cursor moves one character to the right, so the line break is deleted.
- At the end of the document, the warning sound is played.

## Cut Entire Word

- When there is a selection, it is the same as [Cut](cut.md).
- When there is no selection, the word at the cursor is selected and cut.
- Where there is no word (such as at the end of a line), the next character (at the end of a line, the line break) is selected and cut.
- At the end of the document nothing can be selected, so it works like **Cut** without a selection (it cuts that line).

## Delete Entire Word

- When there is a selection, that range is deleted.
- When there is no selection, the word at the cursor is deleted.
- Where there is no word (such as at the end of a line), the next character is deleted, as with [Delete](delete.md). At the end of a line, the next line is joined.

## With a box selection

With a box selection that contains something, **Delete to Start of Word** and **Delete to Next Word** only play the warning sound and change nothing.
