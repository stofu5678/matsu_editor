<!-- ja: 066d1372004f0399 -->
# Next Window

Brings the next window to the front. From the last window, it goes back to the first.

| Item | Description |
|---|---|
| Menu | Window > Next Window |
| Function name | `F_NEXTWINDOW` |
| Default key | `Ctrl+Tab` |
| Macro | `NextWindow` |
| Recorded in key macros | No |

## Behavior

- The order is the one in which the windows were opened.
- Minimized windows are part of the order too.
- In tab mode (the tab bar is shown and the windows are set to be grouped; you choose this on the **Tab Bar** page of Common Settings), it moves one tab to the right inside the window (from the last tab to the first).
- Windows without a document (windows with only a shell) are part of the order too.
- When there is only one window, that window is brought to the front again.

## Differences from SAKURA Editor

- In SAKURA Editor, when the window is split, the command first moves to the next pane, and goes to another window only after the last pane. MATSU Editor does not move between panes and goes straight to the next window (or tab).
