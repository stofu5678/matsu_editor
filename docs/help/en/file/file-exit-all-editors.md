<!-- ja: 923fac339bda23d3 -->
# Quit All Editors

Closes all open windows and exits.

- Function name: `F_EXITALLEDITORS`
- Menu: File → Quit All Editors
- Default key: `Alt+Shift+F4`
- Macro: `ExitAllEditors()`

## Behavior

1. When several windows are open and **Confirm when closing multiple editor windows** on the **General** page of **Common Settings** is on, you are asked "Attempting to close multiple editor windows. Do you want to close them?". If you answer **No**, nothing is closed
2. For each document with changes, you are asked "Save before closing?" (see [the start of the chapter](index.md))
3. If you choose **Cancel**, everything stops. Nothing is closed
4. If shells are running, you are asked once to confirm, because exiting ends the shells too
5. When everything has been answered, the `DocumentClose` and `EditorEnd` events of the plugins are called, and then the windows close and the program exits

When **Do not ask to save when exiting** on the **File** page of **Common Settings** is on, "Save before closing?" is not asked for a document whose latest content is kept in a copy. That document is closed as it is and comes back at the next start. For documents that cannot have a copy (windows with Grep results, files that are too large and so on), you are asked as usual.

You can use the other windows while a question is open. If a document changes or a window is added after its question, you are asked again before anything is closed. Changes that you have not answered for are never discarded.

The only difference from [Exit MATSU Editor Completely](file-exit-all.md) is the setting for the question in step 1.

## Differences from SAKURA Editor

SAKURA Editor has a process that stays resident in the task tray, separate from the windows. Its Quit All Editors closes only the windows and leaves the tray process running. MATSU Editor has no tray process, so closing the windows also ends the application.
