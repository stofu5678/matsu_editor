<!-- ja: 1e85dbb586b62401 -->
# Begin Selection

Turns the lock of the selection on and off. While it is locked, moving the cursor extends the selection.

## How to run it

- Menu: Edit → Selection → Begin Selection
- Key: `F6`
- Macro: `BeginSelect()`
- Function name: `F_BEGIN_SEL`

## Behavior

- The first time, the lock is turned on. If there is no selection, the cursor position becomes the start of the selection. If there is already a selection, its start stays and only the lock is turned on.
- While the selection is locked, the normal movements (up, down, left, right, by word, to the start and end of the line, by page, jumps and so on) extend the selection.
- Using it once more turns the lock off. The selection at that time stays.
- The lock is also turned off by operations that remove the selection (a movement without the lock, typing characters, or `Esc`, which cancels the modes).

For the same with a box selection, use [Begin Box Selection](box-select.md).
