<!-- ja: 6c78bda44811b408 -->
# Box Selection Functions

These functions start a box selection, and move while extending the box. How to edit with a box selection and how to use it on the screen are in the chapter "Basics".

## Rules of the moves that extend the box

- If no box selection has been started, one starts at the cursor before the move. A normal selection is cleared.
- Whether the box selection that starts is locked depends on the lock option below. A locked box grows with every move, until an operation clears the box selection (such as a move without the lock). If you type characters with a box selection, the box and its lock stay (the box moves to the right by the width of the typed characters). But if you type right after `BeginBoxSelect`, before any move, the lock is released.
- The last integer argument is the "lock option": 0 or omitted follows **Lock the selection in box select moves** in Common Settings (on by default), 1 locks, and 2 does not lock. MATSU Editor reads it as SAKURA Editor does. It has an effect only when the move starts the box: a box that has already been started keeps its lock.
- SAKURA Editor cannot use the box selection when the text is not shown in a fixed-pitch font. MATSU Editor can use it with other fonts too (the width of the box is a horizontal position counted in character widths).

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `BeginBoxSelect` | None | None | Starts a box selection at the cursor. A selection is cleared. Nothing is selected until the cursor moves. After that, the normal moves extend the box. | Yes | None recorded |
| `Up_BoxSel` | Integer (lock option) | None | Moves up 1 line and extends the box | Yes | No difference |
| `Down_BoxSel` | Integer (lock option) | None | Moves down 1 line and extends the box | Yes | Same as above |
| `Left_BoxSel` | Integer (lock option) | None | Moves left 1 character and extends the box | Yes | Same as above |
| `Right_BoxSel` | Integer (lock option) | None | Moves right 1 character and extends the box | Yes | Same as above |
| `Up2_BoxSel` | Integer (lock option) | None | Moves up 2 lines and extends the box | Yes | Same as above |
| `Down2_BoxSel` | Integer (lock option) | None | Moves down 2 lines and extends the box | Yes | Same as above |
| `WordLeft_BoxSel` | Integer (lock option) | None | Moves to the start of the previous word and extends the box | Yes | Same as above |
| `WordRight_BoxSel` | Integer (lock option) | None | Moves to the start of the next word and extends the box | Yes | Same as above |
| `GoLogicalLineTop_BoxSel` | Integer (flags of the move to the start of the line), integer (lock option) | None | Moves to the start of the whole line (from line break to line break) and extends the box. It first stops at the first character after the indent. | Yes | 8 (work on the whole line) is added to the 1st argument. The 2nd is the lock option. |
| `GoLineTop_BoxSel` | Integer (flags of the move to the start of the line), integer (lock option) | None | Moves to the start of the line and extends the box | Yes | The 1st argument is passed on. The 2nd is the lock option. |
| `GoLineEnd_BoxSel` | Integer (flags of the move to the end of the line), integer (lock option) | None | Moves to the end of the line and extends the box | Yes | The 1st argument is passed on. The 2nd is the lock option. |
| `HalfPageUp_BoxSel` | Integer (number of lines to move), integer (lock option) | None | Moves up half a page and extends the box | Yes | No difference. A script can give the lock option too. |
| `HalfPageDown_BoxSel` | Integer (number of lines to move), integer (lock option) | None | Moves down half a page and extends the box | Yes | Same as above |
| `PageUp_BoxSel`, `1PageUp_BoxSel` | Integer (number of lines to move), integer (lock option) | None | Moves up 1 page and extends the box | Yes | Same as above |
| `PageDown_BoxSel`, `1PageDown_BoxSel` | Integer (number of lines to move), integer (lock option) | None | Moves down 1 page and extends the box | Yes | Same as above |
| `GoFileTop_BoxSel` | Integer (lock option) | None | Moves to the first line in the same display column and extends the box | Yes | No difference |
| `GoFileEnd_BoxSel` | Integer (lock option) | None | Moves to the last line in the same display column and extends the box | Yes | Same as above |

The flags of the moves to the start and the end of the line are the same as in "Flags" of [Selection](selection.md).

## The argument of the moves by pages

The first argument of `HalfPageUp_BoxSel` and the others is the number of lines to move. With 0 or less, or if omitted, the default number of lines is used.

The number of lines also works when a script calls the function with the argument. The 2nd argument (the lock option) works from a script too: it can be 0, 1 or 2.
