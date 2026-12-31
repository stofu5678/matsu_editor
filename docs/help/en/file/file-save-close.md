<!-- ja: 7498f06f0720da35 -->
# Save & Close

Saves this document, then closes it.

- Function name: `F_FILESAVECLOSE`
- Menu: File → Save & Close
- Default key: none
- Macro name: none (it is not in the table of `macro_functions.rs`)

## Behavior

1. The document is saved in the same way as with [Save](file-save.md). If it has no file, you are asked for a name
2. When it has been saved, it is closed. If there are other tabs, only this tab is closed. If it is the last one, the following happens
   - When you use tabs (the Tab Bar is shown and windows are grouped) and **After closing last document, open a new blank document** on the **Tab Bar** page of **Common Settings** is on (the default), closing the last one does not close the window: a document without a name stays. This holds only when there is just one window. When there are two or more windows, closing the last document of any window closes that window. The window also closes when you do not use tabs.
3. If you stop the save (for example by canceling the dialog), the document is not closed

A document whose text has no changes is not saved. It is closed in the same way as with **Close**. If only the encoding or the BOM was changed, you are asked "Save before closing?". **Save** saves the document and then closes it, **Don't save** closes it and the change is lost, and **Cancel** does not close it. When **Save even if there are no changes** on the **File** page of **Common Settings** is on, both kinds of documents are saved without this question and then closed.

Nothing is closed while Grep is running. The document is also not closed when the save did not finish, for example because the destination file is open in another window.

## Differences from SAKURA Editor

The behavior is the same as in SAKURA Editor.
