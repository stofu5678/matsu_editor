<!-- ja: a509401120e52774 -->
# Save As

Lets you choose the name of the destination and saves the document.

- Function name: `F_FILESAVEAS_DIALOG`
- Menu: File → Save As...
- Default key: `Ctrl+Shift+S`
- Macro: `FileSaveAsDialog(file name, encoding, line ending)`

## Behavior

1. The save dialog appears. It starts in the folder of the current file and suggests the name of the current file. For a document without a file, it suggests a name of the form "Untitled_date_time"
2. When you have chosen the name, the document is saved. The questions during the save are the same as for [Save](file-save.md)

The dialog has fields for the encoding, the BOM and the line ending. Where the dialog cannot show those fields (the dialog of GPUI), a small dialog asks the same things after you have chosen the name.

## Arguments of the macro

| Argument | Meaning |
|---|---|
| 1st | The file name to suggest. If it includes a folder and that folder exists, the dialog starts there. Empty: no name |
| 2nd | The number of the encoding. 99 or omitted: unchanged |
| 3rd | The line ending. 0 or omitted: unchanged. 1 is CRLF, 2 is LF, 3 is CR |

If you pass the number of an encoding (other than 99) as the 2nd argument, or a line ending (other than 0) as the 3rd, the dialog that asks for the encoding and the line ending does not appear. 99 and 0 mean "not specified", so with them it still appears.

## Differences from SAKURA Editor

- The old-style file dialog of Windows is not available (only the new style)
