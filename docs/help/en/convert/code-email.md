<!-- ja: 7cfc1af1bee17917 -->
# E-Mail (JIS→SJIS) Code

Reads the selected text again as bytes of ISO-2022-JP (the JIS encoding of e-mail). It also decodes the headers of e-mail.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Change Encoding** → **E-Mail (JIS→SJIS) Code** |
| Function name | `F_CODECNV_EMAIL` |
| Macro | `JIStoSJIS` |
| Default key | `Alt+F11` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [How Encoding Conversion Works](code-basics.md).

## Behavior

The selected text is taken as the text that appears when bytes of ISO-2022-JP are read as Shift_JIS, and it is turned into the original characters. `=?ISO-2022-JP?B?...?=` in the headers of e-mail (B, which is Base64, and Q) is decoded into characters before the text is read again.

1. The selected text is turned back into Shift_JIS bytes (characters that Shift_JIS does not have become `?`)
2. These bytes are read again as ISO-2022-JP
3. The selection is replaced with the text read in this way

Bytes that cannot be read as ISO-2022-JP are kept as stand-in characters. The reverse conversion does not always give the same bytes back ([Reverse conversion](code-basics.md#reverse-conversion)).

## Differences from SAKURA Editor

- The decoding of the headers is the MIME header processing of `CodeBase` in SAKURA Editor, rewritten as `matsu_core::encoding::mime` in MATSU Editor.
