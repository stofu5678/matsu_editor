<!-- ja: 67a345f509b1fd36 -->
# Select All

Selects the whole document.

## How to run it

- Menu: Edit → Select All (the **Selection** submenu has the same item)
- Key: `Ctrl+A`. On macOS, `Cmd+A` works as well
- Mouse: quadruple-click (click 4 times in a row)
- Macro: `SelectAll()`
- Function name: `F_SELECTALL`

## Behavior

- The selection goes from the start of the document to its end. In a document that ends with a line break, it includes the empty line after it.
- The cursor goes to the end of the selection (the end of the document).

## Differences from SAKURA Editor

SAKURA Editor only sets the range of the selection and leaves the cursor where it was. In MATSU Editor the cursor is one end of the selection, so the cursor moves to the end of the document and the selection starts at the start of the document.
