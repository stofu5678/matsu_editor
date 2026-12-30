<!-- ja: ec6b7ca44460d805 -->
# Special Characters (ExpandParameter)

Symbols that start with `$`, such as `$F` and `${U?(Update)$}`, are replaced with file names and states. This is the `ExpandParameter` of SAKURA Editor.

## Where they are used

| Place | Description |
|---|---|
| Title of the window | **When Active** and **When Inactive** in **Title Bar** on the **Window** page of Common Settings (`szWinCaptionActive`, `szWinCaptionInactive`) |
| Caption of a tab | The text of the tabs on the **Tab Bar** page of Common Settings (`szTabWndCaption`) |
| Header and footer of a printout | Left, center and right of the header and the footer in Page Setup |
| The macro function `ExpandParameter` | Expands the string of the argument and returns it |
| The command of Run External Command | The string of the command is expanded before it is run |
| The macro function `TraceOut` | The string is expanded only when the second argument has the bit `0x01` (`TraceOut("$F")` writes `$F` as it is, and `TraceOut("$F", 1)` expands it) |

One part of the program does the expansion (`expand_parameter` of `matsu-print`). SAKURA Editor also has one `ExpandParameter` for all places. Only the state that is passed (the file, the document type and so on) and the limit for the length of the result differ from place to place.

## List of the symbols

| Symbol | Meaning | Differences by place |
|---|---|---|
| `$$` | One `$` | None |
| `$A` | The name of the application (`MATSU Editor`) | None |
| `$F` | The full path of the file. `(No Title)` for a document without a file | None |
| `$f` | The file name (without the folder). `(No Title)` if there is no file | None |
| `$g` | The file name without the extension. A `.` at the start is not taken as an extension (`.bashrc` stays as it is) | None |
| `$/` | `$F` with `/` instead of `\` | `\` is replaced only on Windows |
| `$N` | The shortened full path | Shortened with the settings of **File Name Display** in Common Settings. Without a window, the same as `$F` |
| `$e` | The folder of the file (with the last separator) | None |
| `$E` | The shortened folder | Shortened with the settings of **File Name Display**. Without a window, the same as `$e` |
| `$n` | The serial number of a document without a file | Only for a document without a file in a normal window. Empty elsewhere |
| `$B` | The name of the document type | The name, unless it is the basic type |
| `$b` | The extension (without `.`) | None |
| `$Q` | The name of the print settings | When printing, the settings of that page. Otherwise, the print settings of the document type |
| `$C` | The first line of the selected text. Without a selection, the word at the cursor | Up to 259 characters in macros and so on |
| `$x` `$y` | The column and the line of the cursor (both from 1). The column is counted in UTF-16 units | None |
| `$d` `$t` | The current date and time | In the format of **Format** in Common Settings |
| `$D` `$T` | The date and the time when the file was modified. `(Not Saved)` for a file that is not saved | In the format of **Format** |
| `$p` `$P` | The page number and the number of all pages | When printing and in the preview, the number of each page. In the titles of windows and tabs, a number only while the print preview is open. In other places (macros, external commands, `TraceOut`, when the preview is not open), `(Available only in Print Preview)` |
| `$V` | The version of MATSU Editor | None |
| `$h` | The search condition of Grep (up to the first 32 characters; `...` when it was cut) | Has a value in a Grep window. Empty elsewhere |
| `$S` | The path of the program file | None |
| `$I` | The path of the settings file (`matsu.ini`) | None |
| `$M` | The file of the running macro. Empty if no macro is running | None |
| `$<profile>` | The name of the profile (empty for the default profile) | None |

- Any other combination of `$` and a character stays as it is.
- When there is a single `$` at the end of the string, the `$` stays.
- `ExpandParameter` of a macro, Run External Command and `TraceOut` expand with the state of the window that is running now. They have the state after a macro changed the document or the cursor. Where there is no window (a run without a screen), the symbols of the document type, the serial number, Grep, the settings file, the profile and the print settings are empty or have their default values.

## Conditions

In the form `${condition?A$:B$:C$}`, one of up to 3 parts is chosen by a condition. The parts that are not chosen are not written. When there are too few parts, the missing ones are empty. Conditions can be nested.

| Condition | 1st | 2nd | 3rd |
|---|---|---|---|
| `R` | View mode | Read only | Neither |
| `w` | Grep window | Output window | Normal window |
| `M` | A key macro is being recorded | Not being recorded | - |
| `U` | Modified | Not modified | - |
| `N` | Document without a file | Document with a file | - |
| `I` | Minimized | Not minimized | - |

An unknown condition chooses the 1st. `I` is always the 2nd (a window is not minimized even while a macro runs).

Example: `${U?(Update)$:$}$f` is `(Update)a.txt` in a modified document and `a.txt` otherwise.

## Initial formats

These are the initial values of the formats that the screen uses.

- Title (when active): `${w?$h$:Output$:${I?$f$n$:$N$n$}$}${U?(Update)$} - $A $V ${R?(View mode)$:(Read only)$}${M?  [REC Key macro]$} $<profile>`
- Title (when inactive): `${w?$h$:Output$:$f$n$}${U?(Update)$} - $A $V ${R?(View mode)$:(Read only)$}${M?  [REC Key macro]$} $<profile>`
- Tab: `${w?[Grep]$h$:[Output]$:$f$n$}${U?(Update)$}${R?(View mode)$:(Read only)$}${M?[REC Key macro]$}`

## Limits of the length

- The results for titles, tabs, headers and footers are cut at 1024 UTF-16 units. They are not cut inside a character.
- The result of `ExpandParameter` in a macro is cut at 2047 UTF-16 units.
- Run External Command cuts the command at 1024 UTF-16 units after the expansion.

## Differences from SAKURA Editor

- As in SAKURA Editor, there is one part that does the expansion. The limits of the length match the buffers of the callers in SAKURA Editor.
- `$A` is `MATSU Editor`.
- Symbols that split a path, such as `$f` `$g` `$e` `$b`, take `\` and `/` as separators on Windows, and only `/` on other systems (also in macros and so on).
- "Read only" of `${R?...}` is chosen when the file cannot be written (because of its attributes and so on). If this state changes while a macro runs, the value is still the one from the start of the macro.
