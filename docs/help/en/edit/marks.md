<!-- ja: ee7fc188befe36d0 -->
# Function List Marks and Moving to Modified Lines

Four functions that go through the lines found by Outline Analysis or the lines you modified. They are in Edit → Cursor Movement.

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_FUNCLIST_NEXT` | Next Function List Mark | None | `FuncListNext()` |
| `F_FUNCLIST_PREV` | Prev Function List Mark | None | `FuncListPrev()` |
| `F_MODIFYLINE_NEXT` | Next Modified Line | None | `GoModifyLineNext()` |
| `F_MODIFYLINE_PREV` | Prev Modified Line | None | `GoModifyLinePrev()` |

## Function list marks

- The lines of the items (functions and so on) found by the last Outline Analysis get a mark. **Next Function List Mark** and **Prev Function List Mark** go to the start of the next (previous) line with a mark.
- They work like a normal movement. While the selection is locked with **Begin Selection**, the selection is extended.
- When the search setting **Restart search from beginning(end)** is on and nothing is found, the search continues from the other end of the document. In this case the line with the cursor can be found too.

## Modified lines

- Goes to the next (previous) edge of a block of modified lines.
- When the search continued from the other end, the Status Bar says so. When nothing is found, the Status Bar says that too. If **Display a message if not found** in the Find dialog is on, a message box appears as well.
- The jump history gets no entry.
- The **Selection** submenu has versions that extend the selection while moving ([Moving the Selection](selection-moves.md)).
