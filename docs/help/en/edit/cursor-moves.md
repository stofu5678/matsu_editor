<!-- ja: 84d8f7c335d4471d -->
# Cursor Movement

These are the functions of the submenu Edit → Cursor Movement that move the cursor. There are many small functions, so they are together in one table. The functions for jumps and the history are on other pages ([Jump to Line](jump.md), [Move History and Search Start Position](jump-history.md), [Function List Marks and Moving to Modified Lines](marks.md)).

## List

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_UP2` | Move Cursor Up - 2 Lines | None | `Up2()` |
| `F_DOWN2` | Move Cursor Down - 2 Lines | None | `Down2()` |
| `F_WORDLEFT` | Move Cursor to Left of Word | `Ctrl+←` | `WordLeft()` |
| `F_WORDRIGHT` | Move Cursor to Next Word | `Ctrl+→` | `WordRight()` |
| `F_GOPREVPARAGRAPH` | Prev Paragraph | None | `GoPrevParagraph()` |
| `F_GONEXTPARAGRAPH` | Next Paragraph | None | `GoNextParagraph()` |
| `F_GOLINETOP` | Move to Start of Wrapped Line | `Home` | `GoLineTop(flags)` |
| `F_GOLINEEND` | Move to End of Wrapped Line | `End` | `GoLineEnd()` |
| `F_1PageUp` | 1 Page Up | `PageUp` | `PageUp(lines)`, `1PageUp(lines)` |
| `F_1PageDown` | 1 Page Down | `PageDown` | `PageDown(lines)`, `1PageDown(lines)` |
| `F_GOFILETOP` | Start of File | `Ctrl+Home` | `GoFileTop()` |
| `F_GOFILEEND` | End of File | `Ctrl+End` | `GoFileEnd()` |
| `F_CURLINECENTER` | Current Line to Center | `Ctrl+H` | `CurLineCenter()` |

**Prev Paragraph** and **Next Paragraph** can be called as macro functions, but they are not recorded in key macros.

On macOS, `Cmd+←` and `Cmd+→` go to the start and the end of the line, and `Cmd+↑` and `Cmd+↓` to the start and the end of the file (add Shift to select).

## Moving by 2 lines

- Moves the cursor 2 lines up (or down). It goes to the display column that was remembered before the vertical movement.
- Near the edge of the document, it moves as far as it can. From the second line, it goes up only one line.

## Left of word and next word

- **Move Cursor to Left of Word** goes to the start of the word before the cursor. Spaces and tabs in between are skipped. When there is no word to go to, as at the start of a line, the cursor moves one character to the left, to the end of the previous line.
- **Move Cursor to Next Word** goes to the start of the next word. Spaces and tabs are skipped. From the last word, it stops at the end of the line (before the line break). At the end of a line, it moves one character to the right, to the start of the next line, and if that line starts with a space or a tab, it moves once more.
- When there is a selection that is not locked, the selection is removed and the movement starts from the cursor.

## Moving by paragraph

- **Prev Paragraph**: when the line above has text, the cursor goes to the first line of that block of text. When the line above is empty (a line with only spaces and tabs counts as empty), the empty lines are skipped and the cursor goes to the block of text above them. From an empty line, it goes to the first line of the block of text above.
- **Next Paragraph** does the same downwards.
- The display column is kept after the movement.
- On the first line, **Prev Paragraph** does not move.

## Start and end of the line

- **Move to Start of Wrapped Line** goes to the first character after the indent at the start of the line. If the cursor is already there, it goes to the very start of the line. Repeating it switches between these two places.
- **Move to End of Wrapped Line** goes to the end of the line (before the line break).
- When lines are wrapped, both work on one line on the screen.
- The flags of the macro `GoLineTop(flags)` are added together.

| Flag | Meaning |
|---|---|
| 1 | Always go to the very start of the line, without stopping after the indent |
| 4 | Extend the selection |
| 8 | Work on the line of the document (up to the line break) instead of one line on the screen |

## Moving by page

- **1 Page Up** and **1 Page Down** move the cursor and the display by one line less than a page.
- The argument of the macros, as in `PageUp(lines)`, is the number of lines to move. If it is omitted, or 0 or less, this default behavior applies.

## Start and end of the file

Goes to the start or the end of the document. The position before the move is added to the jump history ([Move History](jump-history.md)). In a document that ends with a line break, the end is the empty line after it.

## Current Line to Center

Scrolls only the display, so that the line with the cursor is in the middle of the window. The cursor does not move. This works near the end of the document too (there is empty space below the end).

## With a locked selection

While the selection is locked with **Begin Selection** (`F_BEGIN_SEL`), most of the movements above extend the selection. For details see [Begin Selection](begin-select.md).
