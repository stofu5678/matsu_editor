<!-- ja: 23ccf42cec528f87 -->
# Macro Functions (1): Scroll

Tables of the functions that move the cursor by pages, that put the line of the cursor at a fixed place on the screen, that scroll by one line, and that do the same as the mouse wheel. The common rules are at the [start of this chapter](index.md).

- The return value is "None" in all rows.
- The forms that extend the selection while moving (`PageUp_Sel` and others) and the forms for the box selection are in "Macro Functions (2)".

## Half a page and one page

The next 6 names (4 rows) read their argument in the same way.

- 1 number of lines (number; 0 if omitted). With 1 or more, moves by that number of lines. With 0 or less, or if omitted, moves by the default number of lines.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `HalfPageUp` | 1 number of lines (number) | None | Moves the cursor up by half of the wrapped lines that are shown. The screen follows the cursor only as far as needed. If you give a number of lines, moves by that number. | Yes | No difference |
| `HalfPageDown` | 1 number of lines (number) | None | Moves the cursor down by half of the wrapped lines that are shown | Yes | No difference |
| `PageUp` `1PageUp` | 1 number of lines (number) | None | Moves the cursor and the screen up by one less than the number of wrapped lines that are shown. The place of the cursor on the screen does not change. The screen moves even if the cursor cannot. | Yes | No difference. The two names are the same function. |
| `PageDown` `1PageDown` | 1 number of lines (number) | None | The opposite of the row above: moves down | Yes | No difference. The two names are the same function. |

## Putting the line of the cursor at a fixed place on the screen

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `CurLineCenter` | None | None | Scrolls so that the wrapped line of the cursor is in the middle of the screen. The cursor does not move. The top of the screen is the wrapped line of the cursor minus half of the screen (not less than 0). | Yes | No difference. Near the end of the document too, it scrolls past the scroll range and puts the wrapped line of the cursor in the middle. |
| `CurLineTop` | None | None | Puts the wrapped line of the cursor at the top of the screen | Yes | No difference |
| `CurLineBottom` | None | None | Puts the wrapped line of the cursor at the bottom of the screen | Yes | SAKURA Editor scrolls until the wrapped line of the cursor is just below the screen. MATSU Editor puts it at the last wrapped line that is completely visible. |

## Scrolling by one line

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `F_WndScrollDown` | None | None | Moves the text down 1 line (the top of the screen is then one wrapped line higher in the text). When the cursor gets into the margin at the edge of the screen, it moves along. With a selection, the cursor does not move. | No | No difference. The name starts with `F_` (it is not `WndScrollDown`). |
| `F_WndScrollUp` | None | None | Moves the text up 1 line. The rest is the same as above. | No | Same as above |

## Wheel

The next 8 functions scroll as if you turned the mouse wheel. The cursor does not move. The argument is the same for all 8.

- 1 rotation of the wheel (number; 120 if omitted or 0). 120 is one notch. Only the size of the number is used and the sign is ignored (the function decides the direction). 60 is half a notch, and what is left over is kept for the next call.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `WheelUp` | 1 rotation (number) | None | Scrolls up 3 lines for each notch | No | The number of lines for a notch is always 3. SAKURA Editor reads the setting of Windows (3 if there is none). |
| `WheelDown` | 1 rotation (number) | None | Scrolls down 3 lines for each notch | No | Same as above |
| `WheelLeft` | 1 rotation (number) | None | Scrolls left 3 columns for each notch | No | Same as above |
| `WheelRight` | 1 rotation (number) | None | Scrolls right 3 columns for each notch | No | Same as above |
| `WheelPageUp` | 1 rotation (number) | None | Scrolls up, for each notch, by one less than the number of wrapped lines that are shown | No | No difference |
| `WheelPageDown` | 1 rotation (number) | None | Scrolls down by the same number of lines | No | No difference |
| `WheelPageLeft` | 1 rotation (number) | None | Scrolls left, for each notch, by one less than the number of columns that are shown | No | No difference |
| `WheelPageRight` | 1 rotation (number) | None | Scrolls right by the same number of columns | No | No difference |
