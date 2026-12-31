<!-- ja: e31dd5a91e5df067 -->
# Macro Functions (2): Selection, Clipboard, Insert and Convert

Tables of the commands for selection, box selection, clipboard, insert and convert that macros can call. The names are in the order of `MACRO_COMMANDS`, the table in MATSU Editor.

The other functions are in the other groups of the same series.

- Macro Functions (1): files, editing, cursor movement
- Macro Functions (3): search, modes, settings, macros, windows and others
- Macro Functions (4): functions that return a value

How to call the functions in each language is in the chapter "Using Macros", not here.

## Pages

| Page | Description | Rows of the table |
|---|---|---|
| [Selection](selection.md) | Selecting words, lines and everything, moves that extend the selection | 24 |
| [Box Selection](box-selection.md) | Moves that start and extend a box selection | 18 |
| [Clipboard](clipboard.md) | Cut, copy and paste, inserting text | 21 |
| [Insert](insert.md) | Inserting the date, the time, control codes, and recently used files and folders | 6 |
| [Convert](convert.md) | Upper and lower case, full-width and half-width, encodings, decoding | 31 |

Names of the same function (4 pairs, such as `PageUp_Sel` and `1PageUp_Sel`) are in one row. If you count the other names as rows of their own, the original table has 104 rows.

## How to read the table

- **Macro name**: the name that the macro calls. The old form with `S_` in front (such as `S_Down`) works too. Names are case-sensitive.
- **Other names**: when a function has several names, they are in the same row. The name that is written first is the one that key macros record.
- **Arguments**: there are two types, "integer" and "string". You can omit arguments from the end. More arguments than the table has are an error. A wrong type is an error too.
- **Return value**: the functions of this group return no value. The functions that return a value are in Macro Functions (4).
- **Recorded in key macros**: "Yes" means that the operation is recorded when you record your key operations (a key macro). "No" means that it is not.
- **Difference in MATSU Editor**: only the differences from SAKURA Editor that are written in the comments of the code or in the tests. "None recorded" means that no difference is recorded.

## What holds for all functions

- A document in View Mode does not change. If you call a function that changes it, the editor beeps. The macro does not stop and goes on with the next line.
- With a box selection, an edit that does not support boxes does not change the document and beeps.
- When the number or the types of the arguments are wrong, or when a function that needs a text gets none, the macro gets an error.
- The functions that need a window (the ones that open a dialog, the moves by pages, the copy as colored HTML and others) work in a MATSU Editor with a screen.
