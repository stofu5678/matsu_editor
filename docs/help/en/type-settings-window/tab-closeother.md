<!-- ja: 7f3c471008b58671 -->
# Close All Other Windows or Tabs

Closes all the other documents and keeps the current one.

| Item | Description |
|---|---|
| Menu | Window > Close All Other Windows or Tabs |
| Function name | `F_TAB_CLOSEOTHER` |
| Default key | None |
| Macro | `TabCloseOther` |
| Recorded in key macros | No |

## Behavior

- The question about saving, stopping with **Cancel**, and the confirmation before several documents are closed are the same as for **Close All**. The difference is that the document of the window that runs the command is not closed.
- This command does not ask about running shells.
- In tab mode (the tab bar is shown and the windows are set to be grouped; you choose this on the **Tab Bar** page of Common Settings), the other tabs are closed and the current tab stays. Otherwise, the other windows are closed.
- Windows without a document (windows with only a preview or a shell) are not closed by this command.

## Differences from SAKURA Editor

- It behaves as SAKURA Editor does (`RequestCloseEditor` is sent to each window except the current one).
