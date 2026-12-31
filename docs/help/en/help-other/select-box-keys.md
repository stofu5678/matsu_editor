<!-- ja: 4e2a6721ff9348b8 -->
# Selecting, Moving Box Selections, Selecting a Line, Canceling Modes

These are the functions for selections and box selections that are not in the menus. Most of them are the movements of [Basic Cursor Movement and Scrolling](cursor-scroll.md) that also extend a selection or a box selection.

## Movements that extend the selection

These are the functions that start with "(Sel.)". They extend the selection by the movement. The selection starts at the position of the cursor before the movement. When there is already a selection, its start stays where it is and the end at the cursor moves.

| Function name | Shown name | Key | Macro (arguments) |
|---|---|---|---|
| `F_UP_SEL` | (Sel.) Cursor Up | `Shift+↑` | `Up_Sel()` |
| `F_DOWN_SEL` | (Sel.) Cursor Down | `Shift+↓` | `Down_Sel()` |
| `F_LEFT_SEL` | (Sel.) Cursor Left | `Shift+←` | `Left_Sel()` |
| `F_RIGHT_SEL` | (Sel.) Cursor Right | `Shift+→` | `Right_Sel()` |
| `F_HalfPageUp_Sel` | (Sel.) Half Page Up | `Ctrl+Shift+PageUp` | `HalfPageUp_Sel(lines)` |
| `F_HalfPageDown_Sel` | (Sel.) Half Page Down | `Ctrl+Shift+PageDown` | `HalfPageDown_Sel(lines)` |

- The direction and the distance are the same as for the movements without a selection. The display column is also remembered when you move up and down.
- While you hold down the up or down key, the cursor moves by more lines at a time (**Number of lines** in **Scroll** on the **General** page of **Common Settings**; 1 line while a key macro is being recorded).
- All of them are recorded in key macros.

## Movements that extend the box selection

These are the functions that start with "(Box Sel.)". When there is no box selection yet, they begin one at the cursor and extend the box by moving from there.

| Function name | Shown name | Key | Macro (arguments) |
|---|---|---|---|
| `F_UP_BOX` | (Box Sel.) Cursor Up | `Alt+↑` | `Up_BoxSel(number)` |
| `F_DOWN_BOX` | (Box Sel.) Cursor Down | `Alt+↓` | `Down_BoxSel(number)` |
| `F_LEFT_BOX` | (Box Sel.) Cursor Left | `Alt+←` | `Left_BoxSel(number)` |
| `F_RIGHT_BOX` | (Box Sel.) Cursor Right | `Alt+→` | `Right_BoxSel(number)` |
| `F_HalfPageUp_BOX` | (Box Sel.) Half Page Up | `Ctrl+Alt+PageUp` | `HalfPageUp_BoxSel(lines, number)` |
| `F_HalfPageDown_BOX` | (Box Sel.) Half Page Down | `Ctrl+Alt+PageDown` | `HalfPageDown_BoxSel(lines, number)` |

- On macOS, `Alt` is `Option`.
- The columns of the box are counted in display columns. A full-width character and a TAB are also one step to the left or right.
- A box selection begins even when you move up in the first line.
- The "number" of the macros in the table says whether the box selection that starts is locked: 0 or omitted follows **Lock the selection in box select moves** in Common Settings, 1 locks, and 2 does not lock. The "lines" of the half pages is the number of lines to move. When it is omitted, or 0 or less, it is half of the number of lines shown.
- All of them are recorded in key macros.
- How to begin a box selection and how to edit with a box are on the page about box selection in the chapter "Basics" and the page about box selection in the chapter "Commands: Edit".

## Select Complete Line

`F_SELECTLINE` (shown name "Select Complete Line")

- Key: triple-click (with any of `Shift` `Ctrl` `Alt` held down or not). There is no key on the keyboard.
- Macro: `SelectLine(number)`. It is recorded in key macros. The argument is not used.
- Selects the line with the cursor, including its line break. A line that is wrapped and looks like several lines is also selected as a whole.
- When the last line has no line break, it is selected to its end.
- In the empty last line after the last line break, there is nothing to select, so the selection is cleared.

## Cancel Mode

`F_CANCEL_MODE` (shown name "Cancel Mode")

- Key: `Esc`
- Macro: `CancelMode()`. It is recorded in key macros.
- Ends the selection, the lock of the selection (the state of **Begin Selection**) and the box selection. The cursor stays where it is.
- When there is nothing to cancel, there is no error and no beep.
- It also cancels a lock when nothing is selected, and a box selection that encloses nothing.
