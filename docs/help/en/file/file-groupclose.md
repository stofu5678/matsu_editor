<!-- ja: 4c160541d569a64c -->
# Close Group

Closes all tabs that are together in the same window.

- Function name: `F_GROUPCLOSE`
- Menu: File → Close Group
- Default key: none
- Macro: `GroupClose()`

## Behavior

This works only when the Tab Bar is shown and windows are grouped. In MATSU Editor, a group is one window. All tabs of that window are closed one after another.

- When **Confirm when closing multiple editor windows** on the **General** page of **Common Settings** is on and there is more than one document to close, you are first asked "Attempting to close multiple editor windows. Do you want to close them?". If you answer **No**, nothing is closed
- For each document with changes, you are asked "Save before closing?" (see [the start of the chapter](index.md))
- If you choose **Cancel**, it stops there. The tabs that were closed before that stay closed

When you do not use tabs, or windows are set not to be grouped, nothing happens.

## Differences from SAKURA Editor

The behavior is the same as in SAKURA Editor.
