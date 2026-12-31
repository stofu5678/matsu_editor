<!-- ja: 197a7cdd21964c8b -->
# Save All

Saves all open windows, one after another.

- Function name: `F_FILESAVEALL`
- Menu: File → Save All
- Default key: none
- Macro: `FileSaveAll()`

## Behavior

Every window gets a "quiet save". A quiet save is almost the same as [Save](file-save.md), with these differences.

- For a document without a file (untitled), it does not ask for a name and does nothing
- A document in view mode cannot be written over its own file, and "Cannot overwrite file in view-mode." is shown

Documents without changes are treated as in Save. If the file is on the disk and there are no changes, nothing is written. However, when **Save even if there are no changes** on the **File** page of **Common Settings** is on, the file is written even without changes. A document that has a name but no file on the disk (for example a file that did not exist when you tried to open it) is written even without changes, so that the file is created.

When a window needs a question about mixed line endings or characters that cannot be written, the question is asked in that window.

## Differences from SAKURA Editor

The behavior is the same as in SAKURA Editor.
