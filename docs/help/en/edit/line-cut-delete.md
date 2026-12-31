<!-- ja: bfc717238a701b99 -->
<!-- not a name: 行削除 -->
# Cutting and Deleting Lines

Six operations that cut or delete by lines. They are in the menu Edit → Advanced Editing.

| Function name | Menu | Key | Macro | Unit |
|---|---|---|---|---|
| `F_LineCutToStart` | Cut to Start of Whole Line | `Ctrl+U` | `LineCutToStart()` | Up to the line break |
| `F_LineCutToEnd` | Cut to End of Whole Line | `Ctrl+K` | `LineCutToEnd()` | Up to the line break |
| `F_LineDeleteToStart` | Delete to Start of Whole Line | `Ctrl+Shift+U` | `LineDeleteToStart()` | Up to the line break |
| `F_LineDeleteToEnd` | Delete to End of Whole Line | `Ctrl+Shift+K` | `LineDeleteToEnd()` | Up to the line break |
| `F_CUT_LINE` | Cut Entire Wrapped Line | `Ctrl+E` | `CutLine()` | One line on the screen |
| `F_DELETE_LINE` | Delete Entire Wrapped Line | `Ctrl+Shift+E` | `DeleteLine()` | One line on the screen |

Whole lines are the lines of the document (up to the next line break). Even when the line is wrapped, its start is the start of the first line on the screen and its end is the end of the last one. Wrapped lines are the single lines you see on the screen.

## To the start and to the end of the line (cut / delete)

- "To Start" goes from the start of the line to the cursor, and "to End" from the cursor to the end of the line (before the line break). The line break stays.
- When there is a selection, only that selection is cut (or deleted).
- "To Start" at the start of a line and "to End" at the end of a line play the warning sound. **Delete to Start of Whole Line** and **Delete to End of Whole Line** also play the warning sound in the empty line after the last line break of a document.
- The cut functions copy the range to the clipboard. The delete functions do not.

## Cut Entire Wrapped Line and Delete Entire Wrapped Line

- The line on the screen that has the cursor is cut together with its line break (Delete Entire Wrapped Line only deletes it, and the clipboard does not change).
- A line cut with **Cut Entire Wrapped Line** is remembered as a "line copy". Pasting puts it at the start of a line ([Paste](paste.md)).
- When there is a selection, or when the cursor is in the empty line after the last line break of a document, only the warning sound is played.
- After a line is deleted, the cursor goes to the same display column of the line that moved up into its place. If that line is too short, the cursor goes to its end.

## Differences from SAKURA Editor

When **Delete Entire Wrapped Line** deletes a last line that has no line break, SAKURA Editor puts the cursor one position before the end of the line. MATSU Editor puts it at the end of the line.
