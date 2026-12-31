<!-- ja: 816677b5967b0797 -->
# Exit MATSU Editor Completely

Closes all open windows and exits the application.

- Function name: `F_EXITALL`
- Menu: File → Exit MATSU Editor Completely (in SAKURA Editor the item has the name of SAKURA Editor)
- Default key: `Ctrl+Alt+F4`
- Macro: `ExitAll()`

## Behavior

1. When **When closing all MATSU Editors, confirm closing editor windows** on the **General** page of **Common Settings** is on and a window is open, you are asked "Close all open editor windows and exit?". If you answer **No**, nothing is closed. This function does not ask the question about the number of windows (**Confirm when closing multiple editor windows**)
2. For each document with changes, you are asked "Save before closing?" (see [the start of the chapter](index.md))
3. If you choose **Cancel**, everything stops. Nothing is closed
4. If shells are running, you are asked once to confirm
5. When everything has been answered, the events of the plugins are called, and then the windows close and the program exits

When **Do not ask to save when exiting** on the **File** page of **Common Settings** is on, "Save before closing?" is not asked for a document whose latest content is kept in a copy. That document is closed as it is and comes back at the next start. For documents that cannot have a copy (windows with Grep results, files that are too large and so on), you are asked as usual.

From step 2 on, it is the same as [Quit All Editors](file-exit-all-editors.md).

## Differences from SAKURA Editor

The same as for [Quit All Editors](file-exit-all-editors.md). In SAKURA Editor this function also ends the resident tray process. MATSU Editor has no such process, so the setting for the question is the only difference between the two functions.
