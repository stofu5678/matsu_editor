<!-- ja: 7a91697fbd77f46a -->
# Macro Functions (4)

This chapter has the 62 functions that macros can call and that return a value, on one page for each kind. The functions are divided into 4 chapters.

- Macro Functions (1): files, editing, cursor movement, scrolling
- Macro Functions (2): selection, box selection, clipboard, insert, convert
- Macro Functions (3): search, modes, settings, macros, windows, support, custom menus, functions only in MATSU Editor
- Macro Functions (4): this chapter. Functions that return a value

How to write macros, how to call the functions in each language (and get the returned value), and how to record key macros are in the chapter "Using Macros". They are not repeated here.

## Pages

| Page | Functions | Number |
|---|---|---|
| [State of the Document and the Selection](document.md) | File name, text of a line, position of the selection, modes, line ending and encoding, whether undo is possible, attributes of a line | 19 |
| [Column and Line Conversion, and State of the View](layout.md) | Conversion between wrapped lines and whole lines, width of a string, text area, changing the tab width and the wrap column, drawing switch | 17 |
| [ExpandParameter](expand-parameter.md) | The function that replaces the codes that start with `$` | 1 |
| [Dialogs and Waiting](dialogs.md) | Message boxes, input box, choosing files and folders, pop-up menu, `Sleep` | 12 |
| [Clipboard](clipboard.md) | Getting and setting the text of the clipboard | 5 |
| [Cookies](cookies.md) | Keeping strings from one macro to another | 5 |
| [Other](other.md) | Comparing versions, checking the document type | 3 |

## How to read the table

All tables have these columns.

| Column | Description |
|---|---|
| Macro name | The name that the macro calls. Other names of the same function are in the same row. |
| Arguments | The types and the meaning of the arguments. "Number" is an integer, and "string" is a string of characters. You can omit an argument with `?`. |
| Return value | The type and the meaning of the returned value |
| Behavior | A one-line description |
| Recorded in key macros | Whether the function is recorded when you call it while a key macro is being recorded |
| Difference in MATSU Editor | What is different from SAKURA Editor, and what to be careful about |

The operations that you use from the menus and the keys are in chapters such as "Commands: File" and "Commands: Edit".

## Common rules

### Return values

- The type of a return value is either a number or a string. It is in the column "Return value" of the tables.
- Functions that answer yes or no also return a number: 1 is "Yes" and 0 is "No".
- The functions that return no value are in "Macro Functions (1)" to "Macro Functions (3)".

### Arguments

- You cannot give more arguments than the table has. It is an error of the arguments when there are too many, and when an argument that cannot be omitted is missing.
- A wrong type is an error of the arguments too: a string for a number, or a number for a string.
- A number too large for a 64-bit integer is also an error of the arguments (it does not become 0).

### Key macros

- None of the functions that return a value are recorded in key macros.
- You can write them as statements in the file of a key macro (`.mac`). But only calls of the following 12 names (11 functions) work there. The returned value is thrown away.
  - `ChangeTabWidth`
  - `ChangeWrapColm`, `ChangeWrapColumn`
  - `ChangeInsertSpace`
  - `SetDrawSwitch`
  - `Sleep`
  - `MessageBox`, `ErrorMsg`, `WarnMsg`, `InfoMsg`, `OkCancelBox`, `YesNoBox`
- If you write any other of these functions as a statement, nothing happens (there is no error either).

### Without a window

When a macro runs without a screen, the functions that open a dialog, `Sleep`, the functions that read the size of the text area, the ones that read the encoding and some others return an error that says that they are not available here. The tables do not mark which functions need a window. As long as you run macros from an editor with a window, this does not happen.

### Huge files

In a huge document whose wrapping is still being calculated in the background, the layout is calculated to the end before a function that counts wrapped lines runs (the position of the selection, the conversion of lines and columns). The call takes that much longer.
