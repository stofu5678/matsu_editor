<!-- ja: b8979367376c1776 -->
# Insert Functions

These functions put the date, the time, control codes, and recently used files and folders into the document. `InsText` and the others that put in a string from the macro are in [Clipboard](clipboard.md).

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `InsertDate` | None | None | Puts today's date at the cursor, in place of the selection. The type of the date format in Common Settings decides the format. | Yes | Type 0 uses the default format of SAKURA Editor in the display language, in English `M'/'d'/'yyyy dddd` (for example `10/15/2026 Thursday`). Type 0 of SAKURA Editor is the format of the region of the OS, and MATSU Editor has nothing like that. Type 1 uses the format written in Common Settings. With a box selection, the text of the date is put in each line of the box, in front of the box. The box moves to the right by the width of the inserted text and stays selected. |
| `InsertTime` | None | None | Puts the current time at the cursor, in place of the selection. The type of the time format in Common Settings decides the format. | Yes | Type 0 uses the default format of SAKURA Editor in the display language, in English `hh':'mm':'ss' 'tt` (for example `09:05:07 AM`). Type 1 uses the format written in Common Settings. With a box selection, the text of the time is put in each line of the box, in front of the box. The box moves to the right by the width of the inserted text and stays selected. |
| `CtrlCodeDialog` | None | None | Opens the dialog for typing control codes. The code that you choose is typed with `CtrlCode`. | No | None recorded |
| `CtrlCode` | Integer (character code, a Unicode code point) | None | Types 1 control code. It is the same as typing a character, but CR and LF are put in as they are and are not changed to the line ending of the document. After that, the indent at the start of the line is carried over as with Enter (auto-indent). If the code is not a character, there is an error. | Yes | None recorded |
| `InsertFileUsedRecently` | None | None | Puts the paths of the recently used files at the cursor, newest first, one on each line. Each line ends with the line ending of the document. | Yes | The history belongs to the whole program, so the function works as a command of the window |
| `InsertFolderUsedRecently` | None | None | Puts the paths of the recently used folders at the cursor, newest first, one on each line. Each line ends with the line ending of the document. | Yes | Same as above |
