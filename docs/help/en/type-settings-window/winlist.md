<!-- ja: 9d25b121fc2c92aa -->
# Window List...

Shows a list of the open windows as a popup. The window you choose comes to the front.

| Item | Description |
|---|---|
| Menu | Window > Window List... |
| Function name | `F_WINLIST` |
| Default key | None |
| Macro | `WindowList` |
| Recorded in key macros | No |

## Behavior

- The list is in the order in which the windows were opened. Each row starts with an access key: 1 to 9, then A to Z, then 0, and then again from 1.
- A row shows the file name ("(No Title)" for a document without a name), ` *` when there are changes, and the encoding. The encoding is not shown when it is Shift_JIS. How the file name is shown follows the **File Name Display** page of Common Settings.
- The window you are using has a check mark.
- The keys are the access keys, `↑` `↓`, `Enter` and `Esc`. When you use the command again while the list is open, the list closes.
- While the tab bar is shown, you get the list of the tabs instead of this popup, the same one as with the "▼" button of the tab bar.

The popup is not a menu of the OS: MATSU Editor draws it over the text (because GPUI has no popup menu that can be shown at any place).

## Differences from SAKURA Editor

- The list of SAKURA Editor is a popup menu of the OS. The list of MATSU Editor is drawn over the text.
