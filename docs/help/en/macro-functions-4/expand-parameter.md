<!-- ja: 84ebde2a881f5176 -->
# Macro Functions (4): ExpandParameter

This function returns a string in which the codes that start with `$` are replaced with the file name, the position of the cursor, a choice by a condition, and so on. The common rules are at the [start of this chapter](index.md).

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `ExpandParameter` | 1 format (string) | String | Replaces the codes in the format and returns the result. Characters that are not codes are copied as they are. | No | `$p` and `$P` are always the text for Print Preview (see "Pages of the print" below) |

## Length of the result

- The result has up to 2047 UTF-16 units. The rest is cut, but not in the middle of a character.
- When the format ends with a single `$`, that `$` stays in the result.
- The replacement is done by the same part of the program as for the title of the window, the tabs and the print header. The codes mean the same everywhere (see [Special Characters (ExpandParameter)](../specs-regex/expand-parameter.md)).

## Codes that can be used

### File

In a document without a file (untitled), the codes for the file become `(No Title)`. Only `$b` is empty.

| Code | Replaced with |
|---|---|
| `$F` | The full path of the file of the document |
| `$N` | The full path, shortened by the settings of **File Name Display** in Common Settings |
| `$f` | The file name (without the folder) |
| `$g` | The file name without its last extension. A name that starts with `.` and has no other `.`, such as `.bashrc`, stays as it is. |
| `$/` | The full path. On Windows, with `/` instead of `\` as the separator. |
| `$e` | The folder, including the last separator. Empty for a name without a folder (without a separator). |
| `$E` | The folder, shortened by the settings of **File Name Display** |
| `$b` | The extension (without `.`). Empty if there is no extension. |

- The separators of a path are `\` and `/` on Windows, and `/` on the other systems.

### Cursor and selection

| Code | Replaced with |
|---|---|
| `$C` | The selected text up to its first line break. Without a selection, the word at the cursor. Up to 259 characters. |
| `$x` | The position of the cursor in the whole line, counted in UTF-16 units from 1 |
| `$y` | The number of the whole line of the cursor, from 1 |

- For a box selection, `$C` is the part of the first line of the box that is inside the box.
- `$C` and `$x` read the document only when the format has these codes. Even with a long selection, only as much is read as the first line needs.

### Document and date

| Code | Replaced with |
|---|---|
| `$n` | The serial number of a document without a file (only in a normal window, otherwise empty) |
| `$B` | The name of the document type (empty for the basic type) |
| `$Q` | The name of the print settings of the document type |
| `$d` `$t` | The current date and time (in the form of **Format** in Common Settings) |
| `$D` `$T` | The date and the time when the file was modified. For a file that is not saved, `(Not Saved)`. |
| `$h` | The search text of Grep (up to the first 32 characters, only in a Grep window) |

### Product and macro

| Code | Replaced with |
|---|---|
| `$$` | `$` |
| `$A` | The name of the product, `MATSU Editor` |
| `$V` | The version of MATSU Editor |
| `$S` | The full path of the program file of the running editor |
| `$M` | The path of the file of the running macro. Empty if the macro has no file. |
| `$I` | The path of the settings file (`matsu.ini`) |
| `$<profile>` | The name of the profile (empty for the default profile) |

### Conditions

The form is `${R?A$:B$:C$}`. The 1 character before `?` is the kind of the condition, and its result chooses one of the parts separated by `$:`. `$}` is the end. Conditions can be nested.

| Condition | Part 1 | Part 2 | Part 3 |
|---|---|---|---|
| `${R?` | View Mode | Overwriting is not allowed (the file cannot be written) | Neither |
| `${w?` | Grep window | Output Window | Normal window |
| `${M?` | A key macro is being recorded | Not recording | - |
| `${U?` | The document is modified | Not modified | - |
| `${N?` | Untitled | There is a file | - |
| `${I?` | (not used) | Always this one (not minimized) | - |

- The parts are counted from the first one. "Part 1" in the table is the part directly after `?`.
- When the part is missing, nothing is put in.
- When the kind of the condition is not in the table above, part 1 is used.

## Pages of the print

`$p` and `$P` become `(Available only in Print Preview)`, because macros do not run inside Print Preview.

## Without a window

When there is no window, `$B` `$Q` `$n` `$h` `$I` `$<profile>` are empty, `$D` `$T` are `(Not Saved)`, `${R?}` is part 3, and `${w?}` is part 3.

- "Overwriting is not allowed" of `${R?}` is whether the file could be written when the macro started.
