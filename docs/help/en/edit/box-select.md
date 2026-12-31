<!-- ja: 65475441068bfcf8 -->
# Box Selection

Selects a rectangular range between two display columns and two lines. These are the functions of the submenu Edit → Box Selection.

## Starting a box selection

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_BEGIN_BOX` | Begin Box Selection | `Shift+F6` | `BeginBoxSelect()` |

- Starts a box selection at the cursor. An existing selection is removed.
- Nothing is selected until you move the cursor.
- The selection is locked, so the normal movements extend the box too (this is the box version of [Begin Selection](begin-select.md)).
- The corners of the box can also be to the right of the end of a line (where there are no characters).
- With the mouse, dragging while holding `Alt` also makes a box selection.

## Movements that extend the box

If there is no box selection, the following functions first start one at the cursor, and then move and extend the box. A normal selection is removed.

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_UP2_BOX` | (Box Sel.) 2 Lines Above | `Ctrl+Alt+↑` | `Up2_BoxSel()` |
| `F_DOWN2_BOX` | (Box Sel.) 2 Lines Below | `Ctrl+Alt+↓` | `Down2_BoxSel()` |
| `F_WORDLEFT_BOX` | (Box Sel.) To Left Side of Word | `Ctrl+Alt+←` | `WordLeft_BoxSel()` |
| `F_WORDRIGHT_BOX` | (Box Sel.) To Next Word | `Ctrl+Alt+→` | `WordRight_BoxSel()` |
| `F_GOLOGICALLINETOP_BOX` | (Box Sel.) To Start of Whole Line | None | `GoLogicalLineTop_BoxSel()` |
| `F_GOLINETOP_BOX` | (Box Sel.) To Start of Wrapped Line | `Alt+Home` | `GoLineTop_BoxSel()` |
| `F_GOLINEEND_BOX` | (Box Sel.) To End of Wrapped Line | `Alt+End` | `GoLineEnd_BoxSel()` |
| `F_1PageUp_BOX` | (Box Sel.) 1 Page Up | `Alt+PageUp` | `PageUp_BoxSel()`, `1PageUp_BoxSel()` |
| `F_1PageDown_BOX` | (Box Sel.) 1 Page Down | `Alt+PageDown` | `PageDown_BoxSel()`, `1PageDown_BoxSel()` |
| `F_GOFILETOP_BOX` | (Box Sel.) To Top of File | `Ctrl+Alt+Home` | `GoFileTop_BoxSel()` |
| `F_GOFILEEND_BOX` | (Box Sel.) To End of File | `Ctrl+Alt+End` | `GoFileEnd_BoxSel()` |

- Most of them go to the same places as the normal movements ([Cursor Movement](cursor-moves.md)). The exceptions are as follows.
  - The movements to the top and the end of the file keep the display column and go to the first and the last line (not to column 0 or the end of the document). Even in a document that ends with a line break, "end" is the last line that has text, not the empty line after it.
  - In a wrapped line, the movement to the end of the line stops on the last character of that line on the screen.
- The movements by one, up, down, left and right (`F_UP_BOX` and so on), work in the same way. They are not in the menu but are assigned to keys (`Alt+↑` and so on).
- The two movements to the start of the line switch between the first character after the indent and the very start of the line. The one for the whole line works on the line of the document, even when it is wrapped.
- On macOS, `Alt` is the `Option` key.

### Arguments of the macros (the lock)

The macros of the movements in the table above take an argument that sets the lock used when a box selection is started.

- For a movement with one argument, such as `Up_BoxSel(lock)`, that argument is the lock.
- For a movement with two arguments, such as `GoLogicalLineTop_BoxSel(flags, lock)`, `GoLineTop_BoxSel(flags, lock)`, `GoLineEnd_BoxSel(flags, lock)`, `PageUp_BoxSel(rows, lock)` and `HalfPageUp_BoxSel(rows, lock)`, the 2nd is the lock (the 1st sets the movement to the start or end of the line, or the number of lines to move).
- `1` locks and `2` does not lock. If it is `0` or omitted, the setting **Lock the selection in box select moves** on the **Editing** page of **Common Settings** applies. Any other value does not lock.
- If there is already a box selection, the argument is ignored and the lock of that box stays as it is.
- When a key macro is recorded, `0` (omitted) is written as `1` or `2`, according to the setting at that time. The macro then works in the same way even if you change the setting later. SAKURA Editor also writes the number of lines on the screen in place of the `0` lines of a page movement, but MATSU Editor writes `0` as it is (it moves by the number of lines on the screen when the macro is played).

## Editing with a box selection

What other functions do during a box selection is described on their pages.

- [Paste](paste.md), [Paste Box](paste-box.md)
- [Indent](indent.md) (inserts at the left edge of the box)
- [Deleting Whitespace on the Left and Right](trim.md), [Sorting the Selected Lines](sort.md) (work on the columns of the box)
- [Delete Consecutive Duplicate Lines](uniq.md) does nothing with a box selection (no warning sound either)

## What is not possible yet

- SAKURA Editor does not start a box selection with a proportional font, but MATSU Editor can. The four corners of the box are kept as horizontal positions, counted in the widths of the characters.
