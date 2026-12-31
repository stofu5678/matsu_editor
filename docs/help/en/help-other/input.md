<!-- ja: 2aa049dbc4c300ca -->
# Typing Characters, Inserting Text, Copying the Folder Name

These are the functions for typing, inserting and the clipboard that are not in the menus. They include what happens inside when you type a character, and the functions that insert text from a macro.

| Function name | Shown name | Key | Macro (arguments) | Recorded in key macros |
|---|---|---|---|---|
| `F_WCHAR` | Character Input | None (what character keys and Enter do) | `Char(character)` | Yes |
| `F_IME_CHAR` | Full-Width Character Input | None | `CharIme(number)` | Yes |
| `F_INSTEXT_W` | Paste Text | None | `InsText(string)` | Yes |
| `F_ADDTAIL_W` | (no name) | None | `AddTail(string)` | No |
| `F_COPYDIRPATH` | Copy This File's Folder Path | None | `CopyDirPath()` | Yes |

`F_CTRL_CODE` (macro `CtrlCode`), which inserts a control code, is in the chapter "Commands: Edit".

## Character Input

`F_WCHAR`: types one character. This is the function that actually runs when you press a character key or Enter.

- The argument is one character, or the code of the character (a number).
- When the character is CR or LF, a line break is inserted. Its kind is the **Input Line Ending** of the document. When auto-indent is on, the indent of the line before is copied to the start of the new line (on by default).
- When there is a selection, it is replaced with the character.
- In overwrite mode without a selection, the one character at the cursor (a TAB, a full-width character and a surrogate pair are also one character) is replaced with the character. At the end of a line, the line break is not deleted and the character is inserted (with the default settings). At the end of the document, it is also inserted.
- When there is a box selection, the character is inserted before the box in each line, and the box moves to the right. With Enter, the box is deleted first.
- Details such as auto-indent change with the indent settings on the **Screen** page of **File Type Settings**.

## Full-Width Character Input

`F_IME_CHAR`: types one character that the IME passed. In a macro, it is `CharIme(number)`.

- Only the low 16 bits of the numeric argument are used. A number smaller than 0x100 is handled in the same way as by `F_WCHAR`.
- When the number is one half of a surrogate pair (0xD800 to 0xDFFF), it is an error. MATSU Editor keeps characters in UTF-8, so half a character cannot be inserted.
- SAKURA Editor receives the characters of the IME one by one (in overwrite mode), but the IME input of MATSU Editor passes the whole string at once.

## Paste Text

`F_INSTEXT_W`: inserts the string of the argument at the cursor. It does not use the clipboard.

- When there is a selection, it is replaced. After that, the cursor is behind the string.
- When there is a box selection, the first line of the string is inserted into each line of the box.
- Line breaks are not converted. They are inserted as they are in the string.
- Without an argument, the macro stops with an error.

## Adding to the end

`F_ADDTAIL_W`: adds the string of the argument to the end of the document.

- First it moves to the end of the document. A selection (also a box selection) is not replaced. It is cleared, and its text stays. If the selection is locked (the state of **Begin Selection**), it is unlocked.
- After the string is inserted, the cursor is behind it.
- Without an argument, the macro stops with an error.

## Copy This File's Folder Path

`F_COPYDIRPATH`: puts the name of the folder of the document's file on the clipboard.

- It has no `\` at the end (directly below a drive, it is `C:`).
- In a document without a file, it only beeps and copies nothing.

The functions that copy the name or the path of the file are in the chapter "Commands: Edit".
