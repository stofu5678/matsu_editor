<!-- ja: 473111f55c6a9ae7 -->
# Switching the Wrap Mode

Changes the wrap method or the wrap width of the current view only, for the time being. The settings in the file do not change.

## Line Wrap Method

There are three items below Options → Line Wrap Method.

| Menu item | Function name | Default key | Behavior |
|---|---|---|---|
| Don't Wrap | `F_TMPWRAPNOWRAP` | `Ctrl+Alt+X` | Does not wrap |
| Wrap at Set Column | `F_TMPWRAPSETTING` | `Ctrl+Alt+S` | Wraps at the column set in the file type settings |
| Wrap at Window Edge | `F_TMPWRAPWINDOW` | `Ctrl+Alt+W` | Wraps at the right edge of the window |

The menu **Line Wrap Method** itself is the function `F_TEXTWRAPMETHOD` (macro `TextWrapMethod(method)`). Pass one of these numbers as `method`.

| Number | Method |
|---|---|
| 0 | Don't Wrap |
| 1 | Wrap at Set Column |
| 2 | Wrap at Window Edge |

Leaving out the argument is the same as 0. Numbers other than 0 to 2 do nothing. Nothing happens either when the method is already in use. It is recorded in key macros.

## Wrap Width

- Function name: `F_WRAPWINDOWWIDTH`
- Menu: Options → Wrap Width
- Default key: `Ctrl+Alt+U`
- Macro: `WrapWindowWidth()` (no arguments; not recorded in key macros)

Each time you run it, the wrap column changes.

| Current column | Column after you run it |
|---|---|
| Width of the window | Largest column |
| Largest column | Column of the file type settings (width of the window when that column is the largest one too) |
| Any other column | Width of the window |

When the window is too narrow to wrap at, the width of the window is skipped.

The new column stays as it is. It does not follow when you change the size of the window. The method becomes **Wrap at Set Column**.
