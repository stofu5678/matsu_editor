<!-- ja: 604d3ef290c979ab -->
# Macro Functions (1)

This chapter has tables of 99 functions that macros can call: the ones for files, editing, cursor movement and scrolling. The functions are divided into 4 chapters.

- Macro Functions (1): this chapter. Files, editing, cursor movement, scrolling
- Macro Functions (2): selection, box selection, clipboard, insert, convert
- Macro Functions (3): search, modes, settings, macros, windows, support, custom menus, functions only in MATSU Editor
- Macro Functions (4): functions that return a value

How to write macros, how to call the functions in each language, and how to record key macros are in the chapter "Using Macros". They are not repeated here.

## How to read the table

All tables have these columns.

| Column | Description |
|---|---|
| Macro name | The name that the macro calls. Other names of the same function are in the same row. |
| Arguments | The types and the meaning of the arguments. "Number" is an integer, and "string" is a string of characters. |
| Return value | The functions of this chapter return no value. The functions that return a value are in "Macro Functions (4)". |
| Behavior | A short description |
| Recorded in key macros | Whether the function is recorded when you run it while a key macro is being recorded |
| Difference in MATSU Editor | What is different from SAKURA Editor, and what to be careful about |

How to use the functions from the menus and the keys is in chapters such as "Commands: File" and "Commands: Edit".

## Common rules

These rules are not written in each row.

### Names

- Names are case-sensitive. `down` is not another name of `Down`.
- A name with `S_` in front of it is the same function (because old macros have `S_Down`).
- When a function has two names, both are in the same row. When a key macro is saved, the name that is written first is used (for example `PageUp` of `PageUp` and `1PageUp`).

### Arguments

- You cannot give more arguments than the table has. Too many are an error of the arguments.
- You can omit arguments from the end. The rows say what happens then. When an argument that cannot be omitted is missing, that is an error of the arguments too.
- A wrong type is an error of the arguments: a string for a number, or a number for a string.
- The encoding arguments are the numbers of SAKURA Editor: 0 is Shift_JIS, 1 is JIS, 2 is EUC, 3 is UTF-16 (little endian), 4 is UTF-8, 5 is UTF-7, 6 is UTF-16 (big endian), 7 is CESU-8, 8 is Latin1, and 99 is automatic detection (when saving: "keep the current encoding"). The numbers of Windows code pages (such as 936) can be used too, if MATSU Editor knows them. Any other number means automatic detection for `FileOpen` and Shift_JIS for `InsFile`, and is an error for `FileSaveAs`, `FileSaveAsDialog` and `PutFile`.

### Waiting

The functions that open a dialog or a panel, and the functions that read a file into another window, make the macro wait until that is over. The next line runs after the dialog is closed or the file is read. But a message box that only tells a result, such as the one of `Merge`, does not make the macro wait: the next line may run before the box is closed. The wait ends whether you close the dialog with OK or with Cancel. SAKURA Editor does not wait for a file that is read into another window, but MATSU Editor does (decided on 2026-10-17).

### When something fails

- In a script, a wrong argument is an error that says that the arguments are invalid.
- What happens when a function cannot run in the current situation depends on the function. In View Mode, the functions that edit beep and change nothing, but the macro gets no error and goes on.
- For the functions that beep and do nothing, the row says "beeps". A beep is not an error.

## Pages

- [Files](files.md): from `FileNew` to `InsFile` (33 functions)
- [Editing](editing.md): from `Char` to `Merge` (26 functions)
- [Cursor Movement](cursor.md): moves by characters, words and lines and in the file, paragraphs, modified lines, the jump history, moves to a given position (21 functions)
- [Scroll](scroll.md): moves by pages, the position on the screen, the wheel (19 functions)
