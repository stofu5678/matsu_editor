<!-- ja: b7fea15e4ba72422 -->
# File Properties

Shows information about the current document and its file as a list.

- Function name: `F_PROPERTY_FILE`
- Menu: File → File Properties
- Default key: `Alt+Enter`
- Macro: `PropertyFile()`

## Behavior

A message box with the heading "File Properties" shows the following information. **OK** closes it.

| Item | Description |
|---|---|
| File Name | The path of the file (empty for a document without a name) |
| Encoding | The name of the encoding, followed by "with BOM" if there is a BOM |
| Line Ending | The line ending that the document writes (such as CRLF) |
| Total Lines | The number of lines of the document |
| Total including wrapped lines | The number of lines on the screen (with wraps). It is not shown while a large file is still being read |
| View mode | "Opened in View Mode." is shown only when the document is open in view mode |
| Changes | "Changed since last save" or "Not changed since last save" |

When the file is on the disk, the following is shown too, below the separator "--File Information--".

| Item | Description |
|---|---|
| Lock | The kind of lock (exclusive control) that this editor holds on the file |
| File Attributes | "/Read Only" if the file is read-only |
| Created, Modified, Accessed | In the form `2026/10/16 09:05:03`. A time that the OS does not give is not shown |
| File Size | The number of bytes |

## Differences from SAKURA Editor

- The line **Line Ending** is an addition of MATSU Editor. The dialog of SAKURA Editor has the encoding but not the line ending
- The lines of SAKURA Editor for the type of the settings, the number of commands run and the MS-DOS name are not shown
- File attributes other than read-only (archive, hidden, system) are not shown, because only Windows has them
- The text is shown in a message box, not in a dialog
