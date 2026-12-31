<!-- ja: 52aeb83c774e1a6a -->
# SJIS→JIS Code

Writes the selected text as bytes of ISO-2022-JP and shows them as Shift_JIS characters.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Change Encoding** → **SJIS→JIS Code** |
| Function name | `F_CODECNV_SJIS2JIS` |
| Macro | `SJIStoJIS` |
| Default key | `Alt+Shift+F11` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [How Encoding Conversion Works](code-basics.md).

## Behavior

The selected text is written as bytes of ISO-2022-JP, and these bytes are shown as Shift_JIS characters. This is the reverse of the conversion [ISO-2022-JP→SJIS](code-basics.md#reverse-conversion).

1. The selected text is written as bytes of ISO-2022-JP
2. These bytes are read as Shift_JIS
3. The selection is replaced with the text read in this way

Characters that ISO-2022-JP does not have are written in a substitute form of ISO-2022-JP.

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
