<!-- ja: 21be449afa468c20 -->
# Limits and Restrictions

These are the limits of numbers and sizes that the code of MATSU Editor sets. Many of them match the limits of SAKURA Editor. The unit for the length of a string is given in each row. "UTF-16" means that it is counted in UTF-16 units (one emoji is 2). Only "characters" means that the unit was not checked in the code, or that it is the number of characters.

## Sizes without a limit

- Size of a file: there is no limit. The real limit is the memory (ADR-0012). A file that does not fit into memory fails to load. Where `usize` has 32 bits, files larger than 4 GiB cannot be opened. How to read a huge file in ranges is in the chapter "Features Only in MATSU Editor".
- Regex matching: there is no limit for the number of matches or for the stack ([How Search Works, and Its Limits](search-rules.md)).

## Document types and display

| Item | Limit |
|---|---|
| Number of document types | 60 |
| Name of a document type, list of extensions | Up to 63 characters each |
| Wrap Width | 10 to 10240 |
| TAB width | Up to 64 |
| Letter spacing | 0 to 64 |
| Line spacing | -128 to 128 |
| Width of the line numbers | 2 to 11 |
| Vertical lines (lines at given columns) | 200 |
| Regex keywords | 100 |
| Keyword sets | 100 sets. A name has up to 32 characters and a word up to 63 |
| Total of all keywords | 15000 words |
| Lines examined to detect the indent | The first 256 lines |

## History and lists

| Item | Limit |
|---|---|
| Recently used files | 36 |
| Recently used folders | 36 |
| Files to exclude (not kept in the history) | 36 |
| Search conditions, replacements | 30 each (an entry is shorter than 260 UTF-16 units) |
| Files, folders, files to exclude and folders to exclude of Grep | 30 each (an entry is shorter than 512 UTF-16 units) |
| Keywords of Tag Jump | 30 |
| History of external commands, history of folders | 32 each (a command is shorter than 1024 UTF-16 units, a folder shorter than 260 UTF-16 units) |
| Move history (`F_JUMPHIST_*`) | 30 |
| History of one-liners | 20 |

## What you can register

| Item | Limit |
|---|---|
| Registered macros | 50. A name has up to 63 characters, the path of a file up to 260 characters |
| One-liners | 50. A name has up to 63 UTF-16 units, a command up to 1023 UTF-16 units |
| Custom menus | 25 (including the right-click menu). A name has up to 32 UTF-16 units, and one menu up to 48 items |
| Main menu | 500 rows in all, 20 at the top level of the menu bar, a name has up to 40 characters |
| Plugins | 40. An ID has up to 63 characters (number of characters) |
| Commands and options of a plugin | Up to 49 for one jack, up to 99 options |
| Print settings | 8 sets. A name has up to 32 characters, a font name up to 31. One part of the header or footer has up to 99 characters |
| Items of the file tree | 20 in the settings, 10000 from a project file |

## Running and completion

| Item | Limit |
|---|---|
| Run External Command | The command has up to 1024 UTF-16 units after the expansion |
| Candidates of input completion | Up to 1024 from the document. A word has up to 1020 characters (number of characters) |
| Output panel of macros | 5000 lines (the oldest lines go first). Only the last 300 lines are drawn |
| Scrollback of a shell tab | 5000 lines by default, 50000 lines at most |
| Comparison of differences | Each side up to the smaller of the size set for huge files and 256 MiB |
| Background image | Up to 8192 pixels in width and in height. The file up to 256 MiB |
| Passing on one start | Up to 4 MiB (what a second start passes to the running process) |
