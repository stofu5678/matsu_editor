<!-- ja: 037344311873e55b -->
<!-- not a name: 行 -->
# Selection Functions

These functions select words, lines and everything, and move while extending the selection. The box selection is in [Box Selection](box-selection.md).

A "move that extends" moves in the same way as the normal move, and selects from the position before the move (the starting point of the selection) to the new position. If there is already a selection, its starting point stays. While the selection lock (`BeginSelect`) is on, the normal moves extend the selection in the same way.

During a box selection, the moves that extend make the box larger. When lines are wrapped, a "line" is one line on the screen (a wrapped line).

MATSU Editor keeps a selection as two positions, the starting point and the cursor. The functions that make a selection put the cursor at the end of the selection. SAKURA Editor keeps the range of the selection and the cursor separately, so with some functions the position of the cursor is different (see "Difference in MATSU Editor" in the table).

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `SelectWord` | None | None | Selects the word at the cursor. A run of spaces or of symbols is also selected as one word. Where there is no word, such as at the end of a line or on the empty line at the end, selects nothing and only clears the old selection (it does not beep). | Yes | The cursor is put at the end of the word |
| `SelectAll` | None | None | Selects the whole document. The position before the selection is put in the jump history. In an empty document, selects nothing. | Yes | The cursor is put at the end of the document |
| `SelectLine` | Integer (not read) | None | Selects the line of the cursor together with its line break. A wrapped line is selected as a whole line. If the last line has no line break, selects up to the end of the line. On the empty line after the last line break, selects nothing and clears the selection. | Yes | The argument is not read (SAKURA Editor does not use it either). The cursor is put at the start of the next line. |
| `BeginSelect` | None | None | Turns the selection lock on or off. While it is on, the normal moves extend the selection. If you call it again, only the lock goes off and the selection stays. Operations that clear the selection (moves without the lock, typing and others) also turn the lock off. | Yes | None recorded |
| `Up_Sel` | None | None | Moves up 1 line and extends the selection | Yes | None recorded |
| `Down_Sel` | None | None | Moves down 1 line and extends the selection | Yes | None recorded |
| `Left_Sel` | None | None | Moves left 1 character and extends the selection | Yes | None recorded |
| `Right_Sel` | None | None | Moves right 1 character and extends the selection | Yes | None recorded |
| `Up2_Sel` | None | None | Moves up 2 lines and extends the selection | Yes | None recorded |
| `Down2_Sel` | None | None | Moves down 2 lines and extends the selection | Yes | None recorded |
| `WordLeft_Sel` | None | None | Moves to the start of the previous word and extends the selection | Yes | None recorded |
| `WordRight_Sel` | None | None | Moves to the start of the next word and extends the selection | Yes | None recorded |
| `GoLineTop_Sel` | Integer (flags of the move to the start of the line) | None | Moves to the start of the wrapped line and extends the selection. Without flags (0), it first stops at the first character after the indent, and the next call goes to the start of the line. For the flags, see "Flags" below. | Yes | None recorded |
| `GoLineEnd_Sel` | Integer (flags of the move to the end of the line) | None | Moves to the end of the wrapped line and extends the selection. For the flags, see "Flags" below. | Yes | None recorded |
| `HalfPageUp_Sel` | Integer (number of lines to move) | None | Moves up half a page and extends the selection | Yes | No difference |
| `HalfPageDown_Sel` | Integer (number of lines to move) | None | Moves down half a page and extends the selection | Yes | No difference |
| `PageUp_Sel`, `1PageUp_Sel` | Integer (number of lines to move) | None | Moves up 1 page and extends the selection. The cursor and the view move by the number of lines of the page minus 1. | Yes | Same as above |
| `PageDown_Sel`, `1PageDown_Sel` | Integer (number of lines to move) | None | Moves down 1 page and extends the selection | Yes | Same as above |
| `GoFileTop_Sel` | None | None | Moves to the start of the document and extends the selection | Yes | None recorded |
| `GoFileEnd_Sel` | None | None | Moves to the end of the document and extends the selection | Yes | None recorded |
| `GoNextParagraph_Sel` | None | None | Moves to the next paragraph and extends the selection | No | None recorded |
| `GoPrevParagraph_Sel` | None | None | Moves to the previous paragraph and extends the selection | No | None recorded |
| `GoModifyLineNext_Sel` | None | None | Moves to the next modified line and extends the selection. The jump history does not get the position. | Yes | None recorded |
| `GoModifyLinePrev_Sel` | None | None | Moves to the previous modified line and extends the selection. The jump history does not get the position. | Yes | None recorded |

## Flags

The argument of `GoLineTop_Sel` and `GoLineEnd_Sel` is the sum of these values. Other bits are ignored.

| Value | `GoLineTop_Sel` | `GoLineEnd_Sel` |
|---|---|---|
| 1 | Goes to the start of the line (its left edge) without stopping at the first character after the indent | Not used |
| 4 | Extends the selection (this function always extends it) | Same |
| 8 | Works on the whole line (from line break to line break), not on the wrapped line | Same. Goes to the end of the last wrapped line of the whole line. |

## The argument of the moves by pages

The argument of `HalfPageUp_Sel` and the others is the number of lines to move. With 0 or less, or if omitted, the default is used (half a page, or 1 page minus 1 line). A number too large for an `int` is cut to its range.

The number of lines also works when a script calls the function with the argument (test: `a_script_gives_the_row_count_to_the_paging_functions`).
