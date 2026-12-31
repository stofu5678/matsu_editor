<!-- ja: e90c57ef069235d8 -->
# Macro Functions (4): State of the Document and the Selection

Tables of the functions that return the file name of the document, the text of a line, the position of the selection, the input mode, the line ending and the encoding, whether undo is possible, and the attributes of a line. The common rules are at the [start of this chapter](index.md).

- "Recorded in key macros" is "No" in all rows.
- These are the words for counting positions.
  - Lines: a line from line break to line break is called a "whole line". One line on the screen, made by wrapping, is called a "wrapped line".
  - Columns: a column that counts a full-width character as 2 and a tab as the width up to the tab stop is called a "display column". A position counted in UTF-16 units is called a "character position" (a character that is a surrogate pair counts as 2).
  - All of them are counted from 1.

## File name

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `GetFilename` | None | String | The full path of the file of the document. An empty string for a document without a file. | No | No difference |
| `GetSaveFilename` | None | String | The full path of the file that a save writes. An empty string for a document without a file. | No | Normally the same as `GetFilename`. In the registered macro that runs before saving (**Before saving** on the **Macro** page of Common Settings), it is the path of the file that is about to be saved. In SAKURA Editor, it differs only when the file was opened from a shortcut (`.lnk`). MATSU Editor has nothing like that. |

## Text of lines and number of lines

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `GetLineCount` | 1 reserved (number; give 0) | Number | The number of whole lines. The empty position after the last line break does not count as a line. An empty document has 0. | No | Anything other than 0 is an error |
| `GetLineStr` | 1 line number (number) | String | The text of a whole line. If the line ends with a line break, the line break is included. The line number is counted from 1. 0 is the line of the cursor. After the last line, it is an empty string. | No | The line break is always the one character `\n`, also when the line ending of the document is CR LF or CR. A negative number is an error. |
| `GetSelectedString` | 1 reserved (number; not read) | String | The selected text. Without a selection, an empty string. For a box selection, the text of each line inside the box (with a line break between the lines). | No | All line endings of the document (CR LF, CR, LF) become `\n`. A selection that is not a box and has 256 MiB or more (in bytes of the original) is not read and is an error (the error for "not available here"). |

MATSU Editor does not read the value of a "reserved" argument. But `GetLineCount` gives an error for anything other than 0.

## Position of the selection

Of the "start" and the "end" of the selection, the start is the smaller position. Whichever direction you selected in, the start comes first. Without a selection, all these functions return 0.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `IsTextSelected` | None | Number | The kind of the selection: 0 is no selection, 1 is a normal selection, 2 is a box selection | No | No difference. For a box selection, it is 2 when the box encloses something. |
| `GetSelectLineFrom` | None | Number | The number of the wrapped line at the start of the selection (from 1) | No | When lines are wrapped, it differs from the number of the whole line |
| `GetSelectColmFrom` `GetSelectColumnFrom` | None | Number | The display column of the start of the selection (from 1, in layout units; divide it by `GetDefaultCharLength` to get the number of columns) | No | The two names are the same function. The indent of a wrapped line is included in the column. |
| `GetSelectLineTo` | None | Number | The number of the wrapped line at the end of the selection | No | Same as `GetSelectLineFrom` |
| `GetSelectColmTo` `GetSelectColumnTo` | None | Number | The display column of the end of the selection | No | The two names are the same function |

- For a box selection, they return the positions of two corners of the box. The corners are ordered as positions, not as a box (the "start" is the one with the smaller line, or with the smaller column if the lines are the same).
- The spelling of `GetSelectColmFrom` is the old name in SAKURA Editor. It returns the same value as `GetSelectColumnFrom`, the new spelling.

## Input mode, line ending, encoding

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `IsInsMode` | None | Number | 1 is insert mode, 0 is overwrite mode | No | No difference |
| `GetCharCode` | None | Number | The encoding of the document (the numbers are in the table below) | No | For an encoding that is not in the table of SAKURA Editor (such as GBK), returns the number that `matsu.ini` uses for it. Without a window, it is an error. |
| `GetLineCode` | None | Number | The type of the line ending that Enter types (the numbers are in the table below) | No | 3 to 5 are values that SAKURA Editor does not have (the extended line endings). It starts as the first line ending of the document. |
| `IsTextSelectingLock` | None | Number | The kind of the selection lock (the state in which moves extend the selection): 0 is off, 1 is on, 2 is on with a box selection | No | No difference |

These are the numbers of `GetCharCode`.

| Number | Encoding |
|---|---|
| 0 | Shift_JIS |
| 1 | JIS |
| 2 | EUC-JP |
| 3 | UTF-16 (little endian) |
| 4 | UTF-8 |
| 5 | UTF-7 |
| 6 | UTF-16 (big endian) |
| 7 | CESU-8 |
| 8 | Latin1 |

These are the numbers of `GetLineCode`.

| Number | Line ending |
|---|---|
| 0 | CR LF |
| 1 | CR |
| 2 | LF |
| 3 | NEL (U+0085) |
| 4 | LS (U+2028) |
| 5 | PS (U+2029) |

## Undo and attributes of lines

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `IsPossibleUndo` | None | Number | 1 if there is an operation to undo, 0 if not | No | No difference |
| `IsPossibleRedo` | None | Number | 1 if there is an operation to redo, 0 if not | No | No difference |
| `GetLineAttribute` | 1 line number (number), 2 kind (number) | Number | Returns an attribute of a whole line. The line number is counted from 1. 0 is the line of the cursor. The kinds are in the table below. | No | See the notes below |

These are the kinds of `GetLineAttribute`.

| Kind | Returned value |
|---|---|
| 0 | 1 if the line was changed after the last save, 0 if not |
| 1 | The serial number of the undo step that last changed the line |
| 2 | 1 if the line has a bookmark, 0 if not |
| 3 | The difference mark: 0 is no mark, 1 is added, 2 is changed, 3 is deleted, 4 is deleted after the end |
| 4 | 1 if the outline analysis found an item in the line, 0 if not |

- A negative line number, a line number greater than the number of whole lines, and a kind other than 0 to 4 are errors. The empty position after the last line break is not a line, so it is an error too.
- Kinds 3 and 4 return the marks that are there after you have used the display of differences and the outline. If you have not used them, it is 0.
