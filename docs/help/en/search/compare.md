<!-- ja: ea1c331e4e53c968 -->
<!-- not a name: 左右に並べて表示 -->
# File Compare

Compares the current document with another open document character by character from the cursor positions, and moves both cursors to the first difference.

- Menu: Search → File Compare...
- Default key: `Ctrl+Enter`
- Macro: `Compare` (function name `F_COMPARE`)

## Panel

You choose the document to compare with from the list of the other open documents. At first, the one whose file name is closest to that of the current document is selected (the first one if none is similar).

| Item | Meaning |
|---|---|
| Choose a file from below to use as comparison | The list of documents to compare with. The "Source file" line shows the name of the current document |
| Display side-by-side | Places the two windows side by side after the comparison (where the OS does not let a program decide the position of its windows, the documents are compared without this) |
| OK | Compares |
| Cancel | Does not compare |

## Behavior

- The two documents are compared character by character, each from its own cursor position. When fewer than two documents are open, the menu item is grayed out.
- When a difference is found, both cursors move to it, and then the message "Some differences were found." appears.
- The kind of line ending is compared too. When one document ends first, this is also a difference (the cursor moves to the start of the line after the last line of the shorter one).
- When the documents are the same to the end, the message "Did not find any differences." appears.
- When there is a huge file whose lines are still being counted, nothing is compared, and a message asks you to try again when the count is done.

To see the differences line by line with marks, use [DIFF Differences](diff.md).

## Access keys

**Display side-by-side(T)** is `Alt+T`, **Cancel(X)** is `Alt+X`, and **OK** is `Alt+O` (as in SAKURA Editor).
