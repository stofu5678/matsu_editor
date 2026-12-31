<!-- ja: 48401247e583ae4d -->
# Copying File Names and Paths

Copies the name or the location of the open file to the clipboard. The functions are in Edit → Advanced Editing.

| Function name | Menu | Key | Macro | What is copied |
|---|---|---|---|---|
| `F_COPYFNAME` | Copy This File's Name | `Ctrl+-` | `CopyFilename()` | The file name |
| `F_COPYPATH` | Copy This File's Path | `Ctrl+\` | `CopyPath()` | The full path of the file |
| `F_COPYTAG` | Copy File Path and Cursor Location | `Ctrl+^` (the apostrophe key on an English keyboard) | `CopyTag()` | The form `path (line,column): ` |

## Behavior

- For a document that has not been saved to a file (untitled), only the warning sound is played and nothing is copied.
- The path and the cursor location are copied in the form `path (line,column): `. The line and the column of the cursor are counted from 1. Columns are counted in UTF-16 units (to match `wchar_t` in SAKURA Editor).
