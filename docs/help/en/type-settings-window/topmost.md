<!-- ja: 42249ae8ed53c0c2 -->
# Always on Top

Keeps the current window in front of the other windows. Use it again to go back to normal.

| Item | Description |
|---|---|
| Menu | Window > Always on Top |
| Function name | `F_TOPMOST` |
| Default key | None |
| Macro | `WindowTopMost(n)` |
| Recorded in key macros | Yes |

## Behavior

The menu shows a check mark while the window is kept in front. In a macro, the argument `n` says what to do.

| `n` | Behavior |
|---|---|
| 0 | Switch (what the menu does) |
| 1 | Keep the window in front |
| 2 | Stop keeping the window in front |
| Other | Do nothing |

On Windows, the window becomes a topmost window (`HWND_TOPMOST`). On macOS, it gets the "floating" window level. On Linux, the system (Wayland) does not let a program keep its window in front. The command reports that it is not available, and nothing changes.

## Differences from SAKURA Editor

- It is not available on Linux. The argument has the same meaning as in `WindowTopMost` of SAKURA Editor.
