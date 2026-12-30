<!-- ja: e5acdf07ec9ab732 -->
# Automatic → SJIS Code

Detects the encoding of the selected text and turns the text into the original characters.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Change Encoding** → **Automatic → SJIS Code** |
| Function name | `F_CODECNV_AUTO2SJIS` |
| Macro | `AutoToSJIS` |
| Default key | `Alt+F12` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [How Encoding Conversion Works](code-basics.md).

## Behavior

The selected text is turned back into Shift_JIS bytes, the encoding of these bytes is detected, and the bytes are read again in that encoding. These encodings can be detected:

- ISO-2022-JP (the JIS encoding of e-mail)
- EUC-JP
- UTF-16 (little endian and big endian)
- UTF-8
- UTF-7

When the result of the detection is another encoding (for example Shift_JIS itself), the text cannot be converted. The text does not change, and a warning sound is played.

The detection uses the settings of the type of the current document. **Default Encoding** gives the encoding when nothing decides it, and **Give Priority to CESU-8 at Auto-Detection** decides when UTF-8 and CESU-8 are equally likely ([File Type Settings: Window](../type-settings-window/type-page-window.md)). Without these settings, the encoding is UTF-8, and CESU-8 has no priority. When CESU-8 is detected, the text cannot be converted. When ISO-2022-JP is detected, `=?ISO-2022-JP?B?...?=` in the headers of e-mail (B and Q) is decoded too.

A box selection is converted line by line. Even if some lines cannot be converted, the lines that can be are changed.

## Differences from SAKURA Editor

- The detection is not `uchardet` but the one of MATSU Editor (`matsu_core::encoding::detect`). For some texts the result differs.
- When the text cannot be converted, SAKURA Editor shows a message that an error occurred in the conversion, and replaces the selection with the same text. MATSU Editor only plays a warning sound and does not change the document.
