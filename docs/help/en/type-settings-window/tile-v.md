<!-- ja: affdb30e036a229c -->
# Tile Horizontally

Arranges all the windows in the work area of the screen from top to bottom, without overlapping.

| Item | Description |
|---|---|
| Menu | Window > Tile Horizontally |
| Function name | `F_TILE_V` |
| Default key | `Ctrl+Alt+H` |
| Macro | `TileWinV` |
| Recorded in key macros | No |

## Behavior

- Minimized windows are not moved.
- Each window is as wide as the work area, and the height is divided equally.
- The current window comes to the top. The window that was at the top goes to the place where the current window was (the two are swapped). The others are in the order in which they were opened.
- After the windows are arranged, the current window has the focus.

On Linux, the system (Wayland) does not let a program change the position of its windows. The command reports that it is not available, and the windows do not move. It works on Windows and macOS.

## Differences from SAKURA Editor

- It is not available on Linux.
