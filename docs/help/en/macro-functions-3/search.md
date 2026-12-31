<!-- ja: 7900d4047f5c0099 -->
# Search Functions

These are the functions for find, replace, Grep, jumps, Tag Jump, differences, bookmarks and the outline.

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `SearchDialog` | None | None | Opens the Find panel. The selection, or the word at the cursor, is the initial text to find. | No | None recorded |
| `SearchNext` | String (text to find), integer (flags, see "Arguments of find and replace" below) | None | Looks for the next match of the current search string from the cursor, and selects it. If there is no search string yet, opens the Find panel. Without arguments, uses the search settings that the window remembers. The rules for a call with arguments are in "Arguments of find and replace" below. | Yes | With arguments, each call sets the flags 0x08, 0x10 and 0x20 anew (0 if you do not add them) |
| `SearchPrev` | String (text to find), integer (flags, see "Arguments of find and replace" below) | None | The opposite direction of `SearchNext`. Looks for the previous match and selects it. | Yes | Same as `SearchNext` |
| `ReplaceDialog` | None | None | Opens the Replace panel | No | None recorded |
| `Replace` | String (text to find), string (text to replace it with), integer (flags, see "Arguments of find and replace" below) | None | Replaces the selected match with the text to replace it with, and selects the next match | Yes | An empty text to find is an error. A missing text to replace it with is an error too. The flag 0x40 (replace by pasting the clipboard) is an error (the Replace panel does not have this function yet). |
| `ReplaceAll` | String (text to find), string (text to replace it with), integer (flags, see "Arguments of find and replace" below) | None | Replaces all matches. One undo brings them all back. | Yes | Same as `Replace`. The flag 0x40 is an error. |
| `SearchClearMark` | None | None | With a selection, makes the selected text the search string and marks the matches. Without a selection, removes the marks. | Yes | None recorded |
| `SearchStartPos` | None | None | Goes back to the position where the last search from the panel started | Yes | None recorded |
| `Grep` | String (text to find), string (**Filters**: the files), string (folder), integer (flags, see "Flags of Grep" below), integer (number of the encoding) | None | Looks for the text in the given files, and writes the result to a new window | Yes | The text to find, **Filters** and the folder are required, and it is an error if one is missing. If the flags are omitted, they are 5 (look in subfolders too, case-sensitive). The flags and the 5th argument decide the encoding; without either, it is Shift_JIS. In **Filters**, the parts that start with `!` exclude files, and the parts that start with `#` exclude folders (a recorded Grep writes this form). A call without any argument runs with the settings that the dialog left. |
| `GrepReplace` | String (text to find), string (text to replace it with), string (**Filters**: the files), string (folder), integer (flags: the flags of `Grep`, and the two below can be added), integer (number of the encoding) | None | Replaces in the given files, and writes what was replaced to a new window. The files are changed. | No | The text to find cannot be empty, and the text to replace it with is required. The rest is the same as for `Grep` (**Filters** and the folder are required, the flags are 5 if omitted, and the encoding is Shift_JIS by default). When **Filters** is `:HWND:` and the number of a window, the text being edited in that window is replaced, not files (one undo brings it back, and no backup is made). A call without any argument runs with the settings that the dialog left. |
| `Jump` | Integer (line number), integer (option, see "Options of Jump" below) | None | Moves to the given line. The position before the move is put in the jump history. | Yes | A line less than 1 is the first line, and a line after the last one is the last line. If the option is omitted, it is 1. |
| `Outline` | Integer (action: 0 show, 1 show and analyze again, 2 switch) | None | Shows the outline pane with the kind of outline of the document type | No | If the argument is omitted, it is 0 (show) |
| `TagJump` | None | None | Moves to the file and the place that the line of the cursor points to | Yes | None recorded |
| `TagJumpBack` | None | None | Goes back to the window and the position where the last Tag Jump started | Yes | None recorded |
| `TagMake` | None | None | Runs ctags to make a tag file | No | ctags does not come with MATSU Editor. The one that you installed is run. |
| `DirectTagJump` | None | None | Uses the tag files to move to the tag that the word at the cursor points to. If there are several candidates, you choose one from a list. | No | None recorded |
| `KeywordTagJump` | String (keyword, optional) | None | Opens the dialog where you type a keyword, and moves to a tag in the tag files. The argument is the initial value in the dialog. | No | None recorded |
| `Compare` | None | None | Compares the document with the one in another window | No | None recorded |
| `DiffDialog` | None | None | Opens the dialog for showing differences. When you press OK, the lines of the document in this window that differ from the chosen file or window are marked. | No | None recorded |
| `Diff` | String (file to compare with), integer (flags, see "Flags of Diff" below) | None | Marks the lines that differ from the file, without opening the dialog | No | The file is required, and omitting it is an error. If the flags are omitted, they are 0. |
| `DiffNext` | None | None | Moves to the next line with a difference mark | No | None recorded |
| `DiffPrev` | None | None | Moves to the previous line with a difference mark | No | None recorded |
| `DiffReset` | None | None | Removes all difference marks | No | None recorded |
| `BracketPair` | None | None | Moves to the bracket that matches the one at the cursor (or, if there is none, the one just before it). Without a bracket, nothing happens, and it does not beep either. | Yes | None recorded |
| `BookmarkSet` | None | None | Sets or removes the bookmark of the line of the cursor. With a selection of several lines, does so for each line from the first to the last line of the selection. | Yes | Bookmarks are not part of undo, and do not make the document modified |
| `BookmarkNext` | None | None | Moves to the next line with a bookmark | Yes | The move is not put in the history. While the selection is locked, it extends the selection. |
| `BookmarkPrev` | None | None | Moves to the previous line with a bookmark | Yes | The move is not put in the history. While the selection is locked, it extends the selection. |
| `BookmarkReset` | None | None | Removes all bookmarks of the document | Yes | None recorded |
| `BookmarkView` | None | None | Shows the list of the bookmarks in the outline pane | No | None recorded |
| `BookmarkPattern` | String (text to find), integer (flags) | None | Sets a bookmark on all lines that match the current search string | Yes | The arguments are not read. If you give any, you get an error, so that the function does not silently work with other values. It uses the settings of the Find panel. |
| `FuncListNext` | None | None | Moves to the line of the next function that the last Outline Analysis found | Yes | Follows the setting **Restart search from beginning(end)** |
| `FuncListPrev` | None | None | Moves to the line of the previous function that the last Outline Analysis found | Yes | Follows the setting **Restart search from beginning(end)** |


## Arguments of find and replace {#search-args}

The last argument of `SearchNext`, `SearchPrev`, `Replace` and `ReplaceAll` is the sum of these values.

| Value | Meaning |
|---|---|
| 0x001 | Match whole words |
| 0x002 | Case-sensitive |
| 0x004 | Regex |
| 0x008 | Tell when nothing is found |
| 0x010 | Close the find dialog after the search |
| 0x020 | Search again from the beginning (the end) |
| 0x040 | (Replace) Replace by pasting the clipboard. This is an error. |
| 0x080 | (Replace all) Only in the selection |
| 0x100 | (Replace) Insert before the match |
| 0x200 | (Replace) Insert after the match |
| 0x300 | (Replace) Delete the line with the match |
| 0x400 | (Replace all) Repeat the replacement |
| 0x800 | Do not put the strings in the history |
| 0x1000 | Put the search settings back after the call |

- 0x001, 0x002 and 0x004 are set only when there is a text to find. If it is empty, the settings stay as they were.
- 0x008, 0x010 and 0x020 are set by every call with arguments. If you do not add them, they are off.
- A macro has nobody to answer, so a message says that nothing was found only when you add 0x008.
- If the regex is not correct, a message is shown, nothing is searched or replaced, and the macro goes on.
- The two bits 0x100 and 0x200 decide how to replace. Without them, the match is replaced. 0x100 inserts before it, 0x200 inserts after it, and both delete the line.
- Only strings shorter than 260 characters are put in the history. With 0x1000, they are not put in the history.
- A single replacement (`Replace`) does not use the selection as its range.

## Flags of Grep {#grep-flags}

This is the 4th argument of `Grep`. If omitted, it is 5.

| Value | Meaning |
|---|---|
| 0x01 | Look in subfolders too |
| 0x04 | Case-sensitive |
| 0x08 | Regex |
| 0x10 | Detect the encoding automatically (for old macros) |
| 0x20 | Show the matching line |
| 0x40 | Show the result file by file |
| 0x80 | Show only the result |
| 0x100 to 0xff00 | The number of the encoding times 0x100 |
| 0x10000 | Match whole words |
| 0x20000 | Show only the first match in each file |
| 0x40000 | Show paths relative to the base folder |
| 0x80000 | Show the result folder by folder |
| 0x400000 | Show the lines that do not match |
| 0x800000 | The files to exclude are a regex |

For `GrepReplace`, you can also add these two.

| Value | Meaning |
|---|---|
| 0x100000 | Paste from the clipboard |
| 0x200000 | Make a backup |

The numbers of the encodings are the ones of SAKURA Editor. 99 is automatic detection. The 5th argument is that number as it is.

## Options of Jump {#jump-options}

| Value | Meaning |
|---|---|
| 0x01 | Counts whole lines (up to a line break). Without it, counts wrapped lines. |
| 0x02 | PL/SQL. Counts only the lines that are valid as source, from the beginning. |

- If omitted, it is 0x01.
- The count for PL/SQL leaves out empty lines, and empty lines inside `/* */`. Lines with a `--` comment count. A macro cannot choose the line where the count starts, as you can in the dialog. The count starts at the first line.

## Flags of Diff {#diff-flags}

| Value | Meaning |
|---|---|
| 0x01 | Ignore differences of case |
| 0x02 | Ignore all differences of whitespace |
| 0x04 | Ignore differences in the amount of whitespace |
| 0x08 | **Ignore Blank Lines** |
| 0x10 | Compare with tabs expanded |
| 0x20 | This window is the older one |
| 0x40 | Tell when there is no difference |

The flags are an integer. A string is an error.
