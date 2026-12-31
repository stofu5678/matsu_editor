<!-- ja: 4d5de4d54fcbbe00 -->
# Modes, Encoding and Line Ending

These functions are in the lower part of the **Options** menu. They set the input mode, and the encoding and line ending for saving.

| Menu item | Function name | Macro | Default key |
|---|---|---|---|
| Insert/Overwrite Mode Toggle | `F_CHGMOD_INS` | `ChgmodINS()` | `Insert` |
| View Mode | `F_VIEWMODE` | `ViewMode()`, `ReadOnly()` | None |
| Auto-display Keyword Help | `F_TOGGLE_KEY_SEARCH` | `ToggleKeyHelpSearch(mode)` | None |
| Select Encoding... | `F_CHG_CHARSET` | `ChgCharSet(code, bom)` | None |
| Input Line Ending | `F_CHGMOD_EOL_CRLF` `F_CHGMOD_EOL_LF` `F_CHGMOD_EOL_CR` | `ChgmodEOL(type)` | None |

`ChgmodINS`, `ChgCharSet` and `ChgmodEOL` are recorded in key macros.

## Insert/Overwrite Mode Toggle

Switches between insert mode and overwrite mode. Each document has its own mode and starts in insert mode. The shape of the cursor and the status bar change with the mode. The mode part of the status bar also runs this function.

The detailed settings of overwrite mode are on the [Editing](page-edit.md) page.

## View Mode

In view mode, all edits of the document are refused. Use the function again to go back.

- The mode belongs to the document. It does not affect the other tabs of the same window
- "(View mode)" is added to the title
- Saving the document over its file is refused
- Typing, deleting, cutting, pasting, undo and redo, case conversion, replacing and so on are not possible
- When exclusive file control is in use, the lock is released when the mode is turned on. When the mode is turned off, MATSU Editor checks again whether the file can be written and locks it again

## Auto-display Keyword Help

Turns on or off looking up the word at the cursor in the keyword help. `mode` of the macro `ToggleKeyHelpSearch(mode)` is 0 (switch; the same when left out), 1 (turn on) or 2 (turn off). Other numbers change nothing.

This setting works in all windows and is not written to the settings file. In the menu, a check mark shows the current state. The settings behind the help are on the [Support](page-support.md) page.

## Select Encoding

Sets the encoding and the BOM for the next save. The characters of the text are not converted, and the document does not count as changed.

- Without arguments (or with an empty one, `-1` or `99`), a dialog asks. The dialog is the same as the encoding part of **Save As**. When you cancel it, nothing changes
- When you pass an encoding with `ChgCharSet(code, bom)`, it is set at once. A BOM is added only when `bom` is not 0 and the encoding can have a BOM
- Double-clicking the encoding part of the status bar runs this function too

## Input Line Ending

Chooses CRLF, LF or CR as the line break that Enter inserts. Each document has its own setting.

- The line ending on the status bar changes. Enter, and the line breaks that the editor makes, use this line ending
- When the line endings are mixed, saving asks whether to unify them to this line ending. A normal save does not convert the lines
- The numbers of the macro `ChgmodEOL(type)` are 1 for CRLF, 3 for LF and 4 for CR, and 5 for NEL, 6 for LS and 7 for PS. Other numbers (0, 2 and those out of range) do nothing
- The functions for NEL, PS and LS (`F_CHGMOD_EOL_NEL`, `F_CHGMOD_EOL_PS`, `F_CHGMOD_EOL_LS`) are not in the menu
