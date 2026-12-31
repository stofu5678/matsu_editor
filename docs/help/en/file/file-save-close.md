<!-- ja: b0a3e67018b3b1dc -->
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

A document whose text has no changes is closed without being saved. This includes a document where only the encoding or the BOM was changed: it is not saved, and that change is lost.

Nothing is closed while Grep is running. The document is also not closed when the save did not finish, for example because the destination file is open in another window.

## Differences from SAKURA Editor

The behavior is the same as in SAKURA Editor.
