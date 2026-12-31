<!-- ja: e05af45ae881b479 -->
<!-- not a name: 上 -->
# Grep

Finds text in several files in a folder. The result appears as a document in another window (or in the Grep window).

- Menu: Search → Grep... (opens the panel)
- Default key: `Ctrl+G`
- Macro: `Grep(pattern, files, folder, flags, encoding)` (function name `F_GREP`). The function name that opens the panel is `F_GREP_DIALOG`

## Panel

When the panel opens, **Find what** has the selected text (or the word at the cursor, depending on the item for this on the **Search** page of **Common Settings**). If the **Folder** field is empty, it gets the folder of the open file.

| Item | Meaning |
|---|---|
| Find what | The text to find. It has a history |
| Filters | The names of the files to search. The default is `*.*` |
| Folder | The folder to search. You can give several, separated with `;`. **Browse** chooses a folder, **Up** moves the last folder one level up, and **Curr. Folder** sets the folder of the open file (the folder of the program if there is no file) |
| Exclude file / Exclude folder | The names not to search. The default is `*.msi;*.exe;*.obj;*.pdb;*.ilk;*.res;*.pch;*.iobj;*.ipdb` for files and `.git;.svn;.vs` for folders |
| Current text | Searches the document of the current window (including changes that are not saved) instead of files. The fields for files and folders are not used then |
| Include subfolders | Searches the folders below too (on by default) |
| Case Sensitive / Match Whole Word / Regex | The same as in [Find](search.md). When Regex is on, Match Whole Word cannot be used |
| Exclude file is a regex | Reads the Exclude file field as a regex |
| Set current folder as default | When it is on, the Folder field is set to the folder of the open file each time the panel opens. When it is off, this happens only if the field is empty (the folder used last stays). In a document without a file, the field does not change in either case |
| Encoding | The encoding used to read the files. The default is **Auto-Detect**. Each press of the button changes to the next encoding |

### How the result is shown

| Item | Choices |
|---|---|
| Result output | Matched line (default): the whole line with the match / Matched part: only the part that matches / Non-matching line: the lines that do not match |
| Output format | Normal (default): the file name on every line / Each file: the lines below a heading for the file / Result only: only the text |
| Show only first match per file | Shows only the first match in each file |
| Output with relative path | Shows the folder where the search starts in a heading, and the file names relative to it |
| Output by folder | Shows a heading for each folder |

### How to specify the files

In the **Filters** field, you can give several names, separated with spaces, `;` or `,` (text in quotation marks is not separated). The following are not searched.

- An element that starts with `!`: files to exclude (for example `!*.bak`)
- An element that starts with `#`: folders to exclude (for example `#.git`)

Upper case and lower case in file names are not distinguished on any OS.

## Buttons

| Button | Behavior |
|---|---|
| Find | Starts Grep |
| Cancel | Closes the panel |

A letter like `(N)` after the name of a control is its access key, used together with `Alt`. Hold down `Alt` and press the letter to press the button, switch the check box or select the choice. The letters of **Find what(N)**, **Filters(I)**, **Folder(L)**, **Exclude file(J)** and **Exclude folder(K)** move to the input field. Access keys also work while you are in an input field, and the letter is not typed. The letter of a grayed out control does nothing. The letters are the same as in the Grep dialog of SAKURA Editor (Result output is `1` to `3`, Output format is `4` to `6`, and **Show only first match per file**, **Output by folder** and **Output with relative path** are `7` to `9`).

When the files are not specified correctly or the regex is not valid, a message box says so, and Grep does not start. You can start with an empty **Find what**. Then only the names of the files that would be searched are listed.

## Result window

The result appears as a document. If the current window is a Grep window that is not searching, the result is written there. It is also written into a window without a name and without changes. Otherwise a new window opens.

- The name of the window is `[Grep]` followed by the search text (up to 32 characters of it).
- The result starts with headings such as "□Search Conditions", "Search Target" and "Folder", and ends with "N items were found." If you stopped the search, "Stopped." is added.
- During the search, a small display shows "Grep running  N found  file name", and **Stop** stops the search. **Real Time View** can be switched there too. The window cannot be closed during the search.
- The document with the result is not marked as modified, and closing it does not ask you to save (it does if you turn on **Confirm saving when closing Grep results** on the **Search** page of **Common Settings**).
- When **Display Results in real time** on the **Search** page of **Common Settings** is on, the results appear during the search (off by default: everything is written at the end).
- On a line of the result, `Enter` or a double-click jumps to the place ([Tag Jump](tag-jump.md)). **Tag Jump using Enter key** and **Tag Jump using double-click** in **Tag Jump using Grep results** on the **Search** page of **Common Settings** turn each of them off (both are on by default).
- When the encoding is **Auto-Detect**, the encoding of each file is detected with the settings of the type that its name decides. The settings used are **Default Encoding** (the encoding when nothing decides it) and **Give Priority to CESU-8 at Auto-Detection** ([File Type Settings: Window](../type-settings-window/type-page-window.md)). The same holds for the name of the encoding shown when only file names are searched.
- Binary files are not skipped but searched like other files.
- Huge files are not read as a whole but from the beginning in order. A line of more than 64 MiB is not searched. The result shows "Line N is too long (... MB, the limit is 64 MB) and was not searched. [path]", and the search goes on with the next line (this does not count as a hit).

## Differences from SAKURA Editor

- The setting that writes to standard output (`-GOPT=U` on the command line) works on every OS ([Command Line Options](../specs-regex/command-line.md)). On Windows, the folder to search is turned into an absolute path with long names (`Program Files`, not `PROGRA~1`), as `GetLongFileName` of SAKURA Editor does. On other OSes, the path is not changed.
- The search compares one line at a time, together with its line break. A match can therefore include the line break at the end of the line, but it cannot reach into the next line (a search over two lines like `foo\nbar` is not possible). For how this works when replacing, see [Grep Replace](grep-replace.md).
- The files are listed in the order of their names.
