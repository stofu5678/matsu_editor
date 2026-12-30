<!-- ja: a86bd642a1a6cb57 -->
# Cascade

Stacks all the windows, each a little offset from the one before.

| Item | Description |
|---|---|
| Menu | Window > Cascade |
| Function name | `F_CASCADE` |
| Default key | `Ctrl+Alt+E` |
| Macro | `CascadeWin` |
| Recorded in key macros | No |

## Behavior

- Minimized windows are not moved.
- The width and the height of the windows are four fifths of those of the work area (the screen without the taskbar, the menu bar and the Dock) of the screen that has the current window.
- Each window is placed further down and to the right by about the height of a title bar. When a window would stick out at the right or at the bottom, the next ones start again at the top, a little further to the right. When there is no room on the right either, they start again at the top left.
- The current window comes last (in front of all). The other windows are stacked from the bottom in the order in which they were opened.

On Linux, the system (Wayland) does not let a program change the position of its windows. The command reports that it is not available, and the windows do not move. It works on Windows and macOS.

## Differences from SAKURA Editor

- It is not available on Linux (see above). Apart from that, the windows are arranged as in SAKURA Editor.
