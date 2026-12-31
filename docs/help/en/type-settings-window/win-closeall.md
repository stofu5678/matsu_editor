<!-- ja: b9a8aeb4e2e884a8 -->
# Close All

Closes all the open documents, one by one.

| Item | Description |
|---|---|
| Menu | Window > Close All |
| Function name | `F_WIN_CLOSEALL` |
| Default key | None |
| Macro | `WinCloseAll` |
| Recorded in key macros | No |

## Behavior

- For a document with unsaved changes, you are asked whether to save it. When you choose **Cancel**, the command stops there. The documents that were closed before stay closed, and the rest stay open.
- The document of the window that runs the command is closed last. If it were closed first, the command would end with it.
- Before windows with running shells are closed, you are asked to confirm, with one question for all of them together.
- When **Confirm when closing multiple editor windows** on the **General** page of Common Settings (`bCloseAllConfirm`, off by default) is on and two or more documents would be closed, you are first asked "Attempting to close multiple editor windows. Do you want to close them?"
- When the last window is closed, MATSU Editor ends.

In tab mode (the tab bar is shown and the windows are set to be grouped; you choose this on the **Tab Bar** page of Common Settings), the command is for the tabs of the grouped window. Otherwise, it is for the documents of all the windows.

## Differences from SAKURA Editor

- In SAKURA Editor, the resident process in the task tray carries on with the closing. MATSU Editor has no resident process and ends when the last window is closed.
