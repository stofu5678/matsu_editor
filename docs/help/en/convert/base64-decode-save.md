<!-- ja: 52647f700ddc3d20 -->
# Base64 Decode and Save

Reads the selected text as Base64 and saves the resulting bytes in a file. The document does not change.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Change Encoding** → **Base64 Decode and Save** |
| Function name | `F_BASE64DECODE` |
| Macro | `Base64Decode` |
| Default key | `Alt+F6` |
| Key macro | Not recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [How Encoding Conversion Works](code-basics.md).

## Behavior

1. The selected text is read as Base64
2. The save dialog opens. No file name is suggested
3. The bytes are written as they are to the place you choose

The document, its name and its modified mark do not change. If you cancel the dialog, nothing is written. If writing fails, an error is shown.

The text is read by these rules:

- Line breaks, spaces and tabs are skipped
- The first `=` ends the data
- If there is a character that does not belong to Base64, the text cannot be read. Nothing happens (no sound and no message)

Nothing happens either when nothing is selected. With a box selection, the function does nothing yet.

To turn text into Base64, or Base64 back into text, see "Encoding and Decoding" in the chapter "Features Only in MATSU Editor".

## Differences from SAKURA Editor

- With a box selection, the function does nothing yet (this differs from SAKURA Editor).
