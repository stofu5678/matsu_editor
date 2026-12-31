<!-- ja: 8fc48701c91e55dc -->
# Tile Vertically

Arranges all the windows in the work area of the screen from left to right, without overlapping.

| Item | Description |
|---|---|
| Menu | Window > Tile Vertically |
| Function name | `F_TILE_H` |
| Default key | `Ctrl+Alt+T` |
| Macro | `TileWinH` |
| Recorded in key macros | No |

## Behavior

- Minimized windows are not moved.
- Each window is as high as the work area, and the width is divided equally.
- The current window comes to the far left. The window that was at the far left goes to the place where the current window was (the two are swapped). The others are in the order in which they were opened.
- After the windows are arranged, the current window has the focus.

On Linux, the system (Wayland) does not let a program change the position of its windows. The command reports that it is not available, and the windows do not move. It works on Windows and macOS.

## Differences from SAKURA Editor

- It is not available on Linux.
