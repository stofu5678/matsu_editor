<!-- ja: 613f0148eaf199e8 -->
# Window List (Dialog)...

Shows the open windows in a dialog, as a list with check boxes. Use it to save or close several windows at once.

| Item | Description |
|---|---|
| Menu | Window > Window List (Dialog)... |
| Function name | `F_DLGWINLIST` |
| Default key | None |
| Macro | None (it has no macro name) |
| Recorded in key macros | No |

## Behavior

| Button | Behavior |
|---|---|
| Save | Runs **Save** (`F_FILESAVE`) in the checked windows |
| Close Window | Closes the checked windows. The questions about saving and the like are the same as when you close a window in the usual way. |
| OK | Only closes the dialog |
| Help | Opens this page (`F1` and `Alt+H` do the same) |

- The text and the order of the rows are the same as in **Window List...** (except for the access keys).
- When windows are opened or closed while the dialog is open, the list follows (it is checked about every 0.3 seconds).
- `Enter` or a double click on a row brings that window to the front.
- When you use the command again while the dialog is open, no second dialog opens: the dialog closes.

The dialog is drawn over the text (the dialog of SAKURA Editor is a separate window that belongs to the process in the task tray).

## Differences from SAKURA Editor

- Bringing a window to the front (`Enter`, double click) is an addition of MATSU Editor. The dialog of SAKURA Editor does not bring windows to the front.
