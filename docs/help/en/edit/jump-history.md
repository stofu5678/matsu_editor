<!-- ja: 8f32a87e6acb39db -->
# Move History and Search Start Position

Three functions that follow the history of the positions you visited, and one that returns to the position where a search started. All of them are in Edit → Cursor Movement.

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_JUMPHIST_PREV` | Jump History: Previous | `Alt+P` | `MoveHistPrev()` |
| `F_JUMPHIST_NEXT` | Jump History: Next | `Alt+N` | `MoveHistNext()` |
| `F_JUMPHIST_SET` | Add Current Location to Jump History | None | `MoveHistSet()` |
| `F_JUMP_SRCHSTARTPOS` | Jump to Initial Search Start Position | `Ctrl+Shift+F3` | `SearchStartPos()` |

## Jump history

- **Add Current Location to Jump History** adds the current cursor position to the history.
- **Jump History: Previous** goes back to the previous position in the history. If the history has nothing after the current position, the current position is added first, so that you can return to it later with **Jump History: Next**.
- **Jump History: Next** goes forward by one in the history. If there is nothing to go forward to, nothing happens.
- The history is not updated when you edit the document. If a position is now outside the document, the cursor goes to the nearest position.
- While the selection is locked with **Begin Selection**, the selection is extended to the place you move to.
- **Jump to Line** automatically adds the position to the history before it moves ([Jump to Line](jump.md)).

## Jump to Initial Search Start Position

Returns the cursor to the position where you last started a search in the search panel.
