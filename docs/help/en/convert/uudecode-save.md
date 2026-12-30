<!-- ja: a9a1b8e7dc5b3c41 -->
# uudecode and Save

Reads the selected text as uuencoded data and saves the resulting bytes in a file. The document does not change.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Change Encoding** → **uudecode and Save** |
| Function name | `F_UUDECODE` |
| Macro | `Uudecode` |
| Default key | `Alt+F5` |
| Key macro | Not recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [How Encoding Conversion Works](code-basics.md).

## Behavior

1. The selected text is read as uuencoded data
2. The save dialog opens. The suggested file name is the name in the `begin` line
3. The bytes are written as they are to the place you choose

The document, its name and its modified mark do not change. If you cancel the dialog, nothing is written. If writing fails, an error is shown.

Text of this form can be read:

- A `begin` line first (`begin`, 3 octal digits and the file name, separated by spaces or tabs). The file name is only the third word, so a name with spaces is cut at the first space
- The lines of the body. Every line ends with CR LF
- A line with only one character (a space, `` ` `` or `~`)
- An `end` line

Text that does not have this form cannot be read. Nothing happens (no sound and no message). Nothing happens either when nothing is selected. With a box selection, the function does nothing yet.

## Differences from SAKURA Editor

- A line of the body that is shorter than its length character says (some gateways drop the spaces at the end) is filled up with spaces. SAKURA Editor reads on into the characters after that line.
- With a box selection, the function does nothing yet.
