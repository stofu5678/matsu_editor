<!-- ja: e58ddcfe7a48d0cc -->
# SJIS→UTF-8 Code

Writes the selected text as bytes of UTF-8 and shows them as Shift_JIS characters.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Change Encoding** → **SJIS→UTF-8 Code** |
| Function name | `F_CODECNV_SJIS2UTF8` |
| Macro | `SJIStoUTF8` |
| Default key | `Alt+Shift+F8` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [How Encoding Conversion Works](code-basics.md).

## Behavior

The selected text is written as bytes of UTF-8, and these bytes are shown as Shift_JIS characters. This is the reverse of the conversion [UTF-8→SJIS](code-basics.md#reverse-conversion).

1. The selected text is written as bytes of UTF-8
2. These bytes are read as Shift_JIS
3. The selection is replaced with the text read in this way

UTF-8 can write every character, so no character is replaced with a substitute.

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
