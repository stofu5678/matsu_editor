<!-- ja: 75760302561704b4 -->
# Save

Saves the document to its current file.

- Function name: `F_FILESAVE`
- Menu: File → Save
- Default key: `Ctrl+S`
- Macro: `FileSave()`

## Behavior

1. If the document has no file (it is untitled), a dialog asks where to save it. This is the same as [Save As](file-save-as.md)
2. If the file is on the disk, the text has no changes, and the encoding and the BOM are still as they were read, nothing is written. "Not saved: there are no changes" is shown. A document that has a name but no file on the disk (for example a file that did not exist when you tried to open it) is written even without changes, so that the file is created
3. If the line endings are mixed, you are asked whether to unify them to the current line ending for input
4. If the current encoding cannot write some of the characters, the first place is shown and you are asked whether to continue. If you continue, those characters become `?` or a similar character
5. If the destination file is open in another window, or cannot be written (for example because another program is using it), the reason is shown and nothing is saved. When you save to the current file, other windows are not checked
6. If **Common Settings** say that backups are made, the backup is made before writing
7. The file is written. If this fails, the reason is shown and the original file stays as it was. There is one exception: a file with hard links, or a file in a folder where no temporary file can be made (except huge files), is written directly. If that fails and the original content cannot be put back either, the message says that the file may be damaged and where the copy of the original content is

A document that is open in view mode cannot be saved to the same file. "Cannot overwrite file in view-mode." is shown. You can save it under another name.

### Settings that change the behavior

| Setting | Behavior |
|---|---|
| **Save even if there are no changes** on the **File** page of **Common Settings** | When on, the file is written even if there are no changes (default: off) |
| **Warn about mixed line endings when saving** on the **Support** page of **File Type Settings** | When off, the question of step 3 is not asked (the macro `FileSaveAs` never asks it, whatever this setting is) |

## Macro `FileSaveAs`

This macro function saves under a given name without a dialog (function name `F_FILESAVEAS`).

| Argument | Meaning |
|---|---|
| 1st | The file to save to (required) |
| 2nd | The number of the encoding. 99 or omitted: unchanged |
| 3rd | The line ending. 0 or omitted: unchanged. 1 is CRLF, 2 is LF, 3 is CR |

A macro cannot answer questions, so the questions about mixed line endings and about characters that cannot be written are not asked. Mixed lines are written as they are, and characters that cannot be written become `?` or a similar character.

When you save in a different encoding, whether a BOM is written follows the default of the encoding before the change. For example, a UTF-16 file saved as UTF-8 gets a BOM. It was confirmed that the real SAKURA Editor gives the same result.

## Differences from SAKURA Editor

- The behavior is the same as in SAKURA Editor
- While a large document (8 MiB or more) is saved, the status bar shows the progress, and `Esc` stops the save. The differences that remain are listed in `docs/sakura-gaps.md`
