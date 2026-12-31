<!-- ja: 0b1183d39ec3d0e0 -->
# Close

Closes this document.

- Function name: `F_WINCLOSE`
- Menu: File → Close
- Default key: none (it is not in the default assignment of `key_bindings.rs`)
- Macro: `WinClose()`

## Behavior

1. If the document has changes, you are asked "Save before closing?" (see [the start of the chapter](index.md))
2. If it may be closed, it is closed. If there are other tabs, only this tab is closed. If it is the last one, the following happens
   - When you use tabs (the Tab Bar is shown and windows are grouped) and **After closing last document, open a new blank document** on the **Tab Bar** page of **Common Settings** is on (the default), closing the last one does not close the window: a document without a name stays. This holds only when there is just one window. When there are two or more windows, closing the last document of any window closes that window. The window also closes when you do not use tabs.
3. When **Do not ask to save when exiting** on the **File** page of **Common Settings** is on and this is the last tab of the last window (closing it ends the application), "Save before closing?" is not asked for a document whose latest content is kept in a copy. That document comes back at the next start
4. If you choose **Cancel** or stop the save, nothing is closed

To keep a document without a name in the window, use [Close and Open Untitled](file-close.md).

## Differences from SAKURA Editor

The behavior is the same as in SAKURA Editor.
