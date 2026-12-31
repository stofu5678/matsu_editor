<!-- ja: 4f057a26f1dd54d3 -->
# Macro Functions (3): Search, Modes, Settings, Windows and Others

Tables of the commands that macros can call for search, modes and settings, macros and external commands, windows and tabs, custom menus, the functions only in MATSU Editor, and support. The names are in the order of `MACRO_COMMANDS`, the table in MATSU Editor, from the row of `SearchDialog` to the end.

The other functions are in the other groups of the same series.

- Macro Functions (1): files, editing, cursor movement
- Macro Functions (2): selection, clipboard, insert, convert
- Macro Functions (4): functions that return a value

How to call the functions in each language is in the chapter "Using Macros", not here.

## Pages

| Page | Description | Rows of the table |
|---|---|---|
| [Search](search.md) | Find, replace, Grep, jumps, Tag Jump, differences, bookmarks, outline | 32 |
| [Modes and Settings](modes-settings.md) | Insert and overwrite, encoding and line ending, showing the bars, document type, font, wrapping | 20 |
| [Macros and External Commands](macros-commands.md) | Running macros and external commands, output, status bar, undo, scrolling | 13 |
| [Windows and Tabs](windows.md) | Splitting, size, arranging, switching, closing, tabs | 31 |
| [Custom Menus](custom-menus.md) | Right-click menu, custom menus 1 to 24 | 2 |
| [Functions Only in MATSU Editor](matsu-own.md) | Preview tab, shell tab, one-liners, sending to a generative AI | 6 |
| [Support](support.md) | Input Completion, Keyword Help, help, Command List, About MATSU Editor | 8 |

These functions have names in a series, which are in one row. If you count them as rows of their own, the original table has 233 rows.

- `CustMenu1` to `CustMenu24` (24 rows in one row)
- `OneLiner0` to `OneLiner49` (50 rows in one row)
- `AiPrompt0` to `AiPrompt49` (50 rows in one row)

## How to read the table

- **Macro name**: the name that the macro calls. The old form with `S_` in front (such as `S_SearchNext`) works too. Names are case-sensitive.
- **Arguments**: there are two types, "integer" and "string". You can omit arguments from the end. More arguments than the table has are an error. A wrong type is an error too.
- **Return value**: the functions of this group return no value. The functions that return a value are in Macro Functions (4).
- **Recorded in key macros**: "Yes" means that the operation is recorded when you record your key operations (a key macro). "No" means that it is not.
- **Difference in MATSU Editor**: only the differences from SAKURA Editor that are written in the comments of the code or in the tests. "None recorded" means that no difference is recorded.

## What holds for all functions

- When a script calls a function that opens a dialog or a panel, or a function that works in the background, the script waits until it is closed (or ends), and the clock of the script stops meanwhile. There is an exception: with the status bar hidden, `StatusMsg` with option 1 opens a message box, but the script goes on without waiting.
- When the number or the types of the arguments are wrong, the macro gets an error.
- The functions that need a window (dialogs, operations on windows and others) work in a MATSU Editor with a screen.
