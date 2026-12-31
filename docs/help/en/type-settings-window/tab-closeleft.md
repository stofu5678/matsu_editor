<!-- ja: 6b50d6ee71ac60ef -->
# Close All Tabs to the Left

Closes all the tabs to the left of the current tab. The current tab is not closed.

| Item | Description |
|---|---|
| Menu | Window > Tab Control > Close All Tabs to the Left |
| Function name | `F_TAB_CLOSELEFT` |
| Default key | None |
| Macro | `TabCloseLeft` |
| Recorded in key macros | No |

## Behavior

- It works only while the tab bar is shown (nothing happens while it is hidden).
- For a document with unsaved changes, you are asked whether to save it. When you choose **Cancel**, the command stops there. The tabs that were closed before stay closed.
- When you use it from the tab of a preview, the position of that tab counts. Preview tabs to the left are not closed.
- When the tab bar is shown but the windows are not grouped (the bar of each window lists all the documents), it closes the documents to the left in the order of the windows.
- When two or more documents would be closed and **Confirm when closing multiple editor windows** on the **General** page of Common Settings is on (it is off by default), you are asked to confirm first.

## Differences from SAKURA Editor

- It behaves as SAKURA Editor does (which sends a request to close to the windows on the left).
