<!-- ja: df67038d9dbf6abb -->
# UTF-7→SJIS Code

Reads the selected text again as bytes of UTF-7.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Change Encoding** → **UTF-7→SJIS Code** |
| Function name | `F_CODECNV_UTF72SJIS` |
| Macro | `UTF7toSJIS` |
| Default key | `Alt+F7` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [How Encoding Conversion Works](code-basics.md).

## Behavior

The selected text is taken as the text that appears when bytes of UTF-7 are read as Shift_JIS, and it is turned into the original characters.

1. The selected text is turned back into Shift_JIS bytes (characters that Shift_JIS does not have become `?`)
2. These bytes are read again as UTF-7
3. The selection is replaced with the text read in this way

Bytes that cannot be read as UTF-7 are kept as stand-in characters. The reverse conversion does not always give the same bytes back ([Reverse conversion](code-basics.md#reverse-conversion)).

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
