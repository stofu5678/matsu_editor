<!-- ja: 41aadf046a0c6639 -->
# Macro Functions (1): Cursor Movement

Tables of the functions that move the cursor (the place where characters are typed). The functions that move by pages and the ones for the position on the screen are in [Scroll](scroll.md). The common rules are at the [start of this chapter](index.md).

- The return value is "None" in all rows.
- After `BeginSelect` or `BeginBoxSelect` has started a selection (while the selection is locked), the moves of these tables extend the selection. The functions that only extend the selection (`Up_Sel` and others) are in "Macro Functions (2)".
- The functions that move vertically remember the display column where the cursor was before the first vertical move, and try to go to that column.

## Characters, words, lines and the file

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Up` | None | None | Moves up 1 line (one wrapped line on the screen) | Yes | No difference |
| `Down` | None | None | Moves down 1 line | Yes | No difference |
| `Left` | None | None | Moves left 1 character. With a selection, moves to the start of the selection. | Yes | No difference |
| `Right` | None | None | Moves right 1 character. With a selection, moves to the end of the selection. | Yes | No difference |
| `Up2` | None | None | Moves up 2 lines. Near the top, moves as far as it can. | Yes | No difference |
| `Down2` | None | None | Moves down 2 lines. Near the bottom, moves as far as it can. The empty line after the last line break also counts as a line. | Yes | No difference |
| `WordLeft` | None | None | Moves to the start of the previous word. Spaces and tabs are skipped. At the start of a line, moves left 1 character (to the end of the previous line). The selection is cleared, and the move starts from the cursor. When **When moving between words stop at each boundary** in Common Settings is on, it also stops at the end of the previous word (in `foo bar`, from the start of `bar` to the end of `foo`). | Yes | No difference |
| `WordRight` | None | None | Moves to the start of the next word. Spaces and tabs are skipped. From the last word, it stops at the end of the line (before the line break). At the end of a line, moves right 1 character (to the start of the next line), and if that line starts with spaces or tabs, goes past them too. The selection is cleared, and the move starts from the cursor. When **When moving between words stop at each boundary** in Common Settings is on, it also stops at the end of a word (in `foo bar`, it stops after `foo`). | Yes | No difference |
| `GoLineTop` | 1 flags (number; 0 if omitted). Bit 1: always go to the start of the line. Bit 4: extend the selection. Bit 8: move by the whole line of the document, not by one wrapped line. Other bits are ignored. | None | Moves to the first character after the indent. If the cursor is already there, moves to the start of the wrapped line. | Yes | No difference |
| `GoLineEnd` | 1 flags (number; 0 if omitted). Bit 4: extend the selection. Bit 8: go to the end of the last wrapped line of the whole line. Other bits are ignored. | None | Moves to the end of the wrapped line (before the line break) | Yes | No difference |
| `GoFileTop` | None | None | Moves to the start of the document. The old position is put in the jump history. | Yes | No difference |
| `GoFileEnd` | None | None | Moves to the end of the document. The old position is put in the jump history. | Yes | No difference |

Bit 1 of `GoLineTop` means that the cursor does not stop at the first character after the indent but always goes to the start of the wrapped line. `GoLineTop(5)` goes to the start and extends the selection (1 + 4).

## Paragraphs and modified lines

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `GoNextParagraph` | None | None | Moves to the next paragraph. From a line with text, goes past the first empty line to the next line with text. From an empty line, goes to the next line with text. When the setting to stop at the boundaries of paragraphs is on, it stops at the empty line. Lines with only spaces and tabs also count as empty lines. | No | No difference |
| `GoPrevParagraph` | None | None | Moves to the start of the previous paragraph. When **When moving between paragraphs stop on each boundary** in Common Settings is on and the line directly above is empty, it stops at the start of the block of empty lines. Otherwise, if the line directly above has text, it goes to the first line of that block of text. If the line directly above is empty, it skips the empty lines and goes to the first line of the block of text above them. If it would go above the first line, it does nothing. | No | No difference |
| `GoModifyLineNext` | None | None | Moves to the next modified line (an end of a block of modified lines). If there is none, the status bar says so. If **Display a message if not found** is on, a message box is shown too. The position before the move is not put in the jump history. | Yes | No difference |
| `GoModifyLinePrev` | None | None | Moves to the previous modified line. The rest is the same as for `GoModifyLineNext`. | Yes | Same as `GoModifyLineNext` |

## Jump history

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `MoveHistPrev` | None | None | Goes back one step in the jump history | Yes | No difference |
| `MoveHistNext` | None | None | Goes forward one step in the jump history | Yes | No difference |
| `MoveHistSet` | None | None | Puts the position of the cursor in the jump history | Yes | No difference |

## Moving to a given position

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `MoveCursor` | 1 line (number, from 1; required), 2 column (number, from 1; required), 3 option (number; required). The option is made of bits: 1 selects from the old position, 2 makes it a box selection. 0 does not select. | None | Moves to a line and a column of the document. The column is counted in UTF-16 units. A line after the last one means the end of the document. A column greater than the length of the line means the end of that line. | No | It is an error if any of the 3 arguments is missing. If the line or the column is less than 1, it beeps and does nothing. |
| `MoveCursorLayout` | 1 wrapped line (number, from 1; required), 2 display column (number, from 1; required), 3 option (number, the same as for `MoveCursor`; required) | None | Moves to a wrapped line and a display column of the screen (a tab and a full-width character count as more than one column). The display column is given in layout units, where one half-width character is `GetDefaultCharLength` wide. A wrapped line after the last one means the end of the document. | No | It is an error if any of the 3 arguments is missing. If the wrapped line or the column is less than 1, it beeps and does nothing. Only a box selection can go to the empty space to the right of a short wrapped line. Otherwise the cursor stops at the end of the wrapped line. |

`MoveCursor` and `MoveCursorLayout` differ in how they count wrapping. With wrapping, one line of `MoveCursor` can be several wrapped lines of `MoveCursorLayout`.
