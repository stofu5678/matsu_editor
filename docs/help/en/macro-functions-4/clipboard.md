<!-- ja: 5fcb81ae58364e70 -->
# Macro Functions (4): Clipboard

A table of the functions that read and write the text of the clipboard. The common rules are at the [start of this chapter](index.md).

- "Recorded in key macros" is "No" in all rows.
- MATSU Editor handles only the text of the clipboard. It does not see formats that are not text, such as pictures.
- The commands for cut, copy and paste are in "Macro Functions (2)".

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `GetClipboard` | 1 reserved? (number) | String | Returns the text of the clipboard as it is. If there is no text, an empty string. | No | The argument is not read. The line endings stay as they were copied. |
| `SetClipboard` | 1 option? (number; 0 if omitted), 2 string? (empty if omitted) | Number | Puts the string on the clipboard. 1 if that worked, 0 if not. | No | The options are in the table below. The marks for a box and for a line cannot be set together. |
| `IsIncludeClipboardFormat` | 1 format (string) | Number | 1 if the clipboard has that format, 0 if not | No | Only text formats are known (see "Formats" below) |
| `GetClipboardByFormat` | 1 format (string), 2 mode (number), 3 end mode? (number) | String | Returns the text of the clipboard in a text format. The line endings become the one of the document. | No | A format or a mode that cannot be used is an error. The end mode is not read. |
| `SetClipboardByFormat` | 1 string, 2 format (string), 3 mode (number), 4 end mode? (number) | Number | Puts the string on the clipboard in a text format. 1 if that worked. | No | Only the formats and modes of `GetClipboardByFormat` can be used |

## Options of SetClipboard

| Bit | Value | Meaning |
|---|---|---|
| 0 | 1 | Puts it in as a box copy. When it is pasted, it goes in as a box. |
| 1 | 2 | Puts it in as a line copy. When it is pasted, it goes in before the line of the cursor. |

- When both bits are set, it is a box copy.
- When neither is set, it is normal text.

## Formats

Give the format as the name or the number of a clipboard format of Windows. The names are not case-sensitive.

| Name | Number | Treated as |
|---|---|---|
| `CF_TEXT` | 1 | Text format |
| `CF_OEMTEXT` | 7 | Text format |
| `CF_UNICODETEXT` | 13 | Text format |
| Any other | - | Cannot be used |

- For a text format, `IsIncludeClipboardFormat` returns 1 when there is text on the clipboard. For a format that cannot be used, it is always 0.
- `GetClipboardByFormat` and `SetClipboardByFormat` give an error for a format that cannot be used (the error for "not supported").

### Modes

| Mode | Meaning | Can be used |
|---|---|---|
| -2 | Normal handling | Yes |
| 3 | UTF-16 (the text of `CF_UNICODETEXT` as it is) | Yes |
| Any other | Binary or another encoding | Error (not supported) |

### Line endings

- `GetClipboardByFormat` changes CR LF, CR and LF of the clipboard to the line ending of the document (the type that `GetLineCode` returns). NEL, LS and PS are not treated as line endings and stay as they are.
- `GetClipboard` does not change the line endings.
