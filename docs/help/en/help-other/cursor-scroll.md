<!-- ja: 68ed13d29c68d60b -->
# Basic Cursor Movement and Scrolling

These are the **Cursor related** functions that are not in the menus: the arrow keys, pages, scrolling and the wheel. The movements that extend a selection and the movements of a box selection are on the page [Selecting, Moving Box Selections, Selecting a Line, Canceling Modes](select-box-keys.md).

## List

| Function name | Shown name | Key | Macro (arguments) | Recorded in key macros |
|---|---|---|---|---|
| `F_UP` | Cursor Up | `↑` | `Up()` | Yes |
| `F_DOWN` | Cursor Down | `↓` | `Down()` | Yes |
| `F_LEFT` | Cursor Left | `←` | `Left()` | Yes |
| `F_RIGHT` | Cursor Right | `→` | `Right()` | Yes |
| `F_HalfPageUp` | Half Page Up | `Ctrl+PageUp` | `HalfPageUp(lines)` | Yes |
| `F_HalfPageDown` | Half Page Down | `Ctrl+PageDown` | `HalfPageDown(lines)` | Yes |
| `F_CURLINETOP` | Current Line to Top | None | `CurLineTop()` | Yes |
| `F_CURLINEBOTTOM` | Current Line to Bottom | None | `CurLineBottom()` | Yes |
| `F_WndScrollDown` | Scroll Text Down 1 Line | `Ctrl+↑` | `F_WndScrollDown()` | No |
| `F_WndScrollUp` | Scroll Text Up 1 Line | `Ctrl+↓` | `F_WndScrollUp()` | No |
| `F_AUTOSCROLL` | Auto Scroll | Click of the middle button | None | (None, because there is no macro) |
| `F_WHEELUP` `F_WHEELDOWN` | Wheel Up, Wheel Down | Wheel (table below) | `WheelUp(amount)` `WheelDown(amount)` | No |
| `F_WHEELLEFT` `F_WHEELRIGHT` | Wheel Left, Wheel Right | Horizontal wheel (table below) | `WheelLeft(amount)` `WheelRight(amount)` | No |
| `F_WHEELPAGEUP` `F_WHEELPAGEDOWN` | Wheel Page Up, Wheel Page Down | None | `WheelPageUp(amount)` `WheelPageDown(amount)` | No |
| `F_WHEELPAGELEFT` `F_WHEELPAGERIGHT` | Wheel Page Left, Wheel Page Right | None | `WheelPageLeft(amount)` `WheelPageRight(amount)` | No |

- On macOS, `Alt` is `Option` and `Ctrl` is `Control`.
- The macro names of `F_WndScrollDown` and `F_WndScrollUp` have `F_` (as in the table of SAKURA Editor).
- "Yes" and "No" tell whether the function is recorded in key macros (see the chapter "Using Macros" for key macros).

## Arrow keys

- `F_UP` `F_DOWN`: move up (down) by 1 line of the screen, to the display column that was remembered before the movement. The original column is remembered even when you pass a short line. Any other movement makes it forgotten. There is no movement up from the first line or down from the last line.
- `F_LEFT` `F_RIGHT`: move left (right) by 1 character. At the start (end) of a line, they move to the previous (next) line. When there is a selection, they clear it and move to its start (left) or its end (right).
- While the selection is locked with **Begin Selection** or **Begin Box Selection**, all of them extend the selection.
- While you hold down the up or down key (key repeat), the cursor moves 3 lines at a time. You can change this number in **Common Settings** → **General**, **Scroll**, **Number of lines** (`nRepeatedScrollLineNum` in `matsu.ini`). While a key macro is being recorded, it is 1 line even when the key repeats.
- While you hold down the left or right key (also with Shift or Alt for a selection or a box selection), the cursor moves 2 columns at a time. This number is a setting that is not on the screen: change `nRepeatedMoveCaretNum` in `matsu.ini`. While a key macro is being recorded, it is 1 column even when the key repeats.

## Half pages

- The cursor moves up (down) by half the number of the lines shown. The view follows afterwards, only as far as needed to show the cursor.
- The argument of the macro is the number of lines to move. When it is omitted, or 0 or less, it is half of the lines shown.

## Current line to top, to bottom

The cursor does not move. Only the view scrolls, so that the line with the cursor is at the top (bottom) of the window.

- "To Bottom" puts the line at the last line that is fully visible. SAKURA Editor puts it 1 line lower (outside the window).

## Scrolling the text by 1 line

- `Ctrl+↑` (`F_WndScrollDown`) moves the view down by 1 line, and `Ctrl+↓` (`F_WndScrollUp`) moves it up by 1 line.
- When there is no selection, the cursor moves along so that it does not come too close to the edge of the window. The limit is one twentieth of the number of lines shown (never less than 1 line). When there is a selection, the cursor does not move.

## Auto Scroll

Press and release the middle button, and the text scrolls by itself in the direction that you move the pointer, at a speed that depends on how far you move it.

- The farther the pointer is from the start position, the faster it scrolls. Every 200 milliseconds, it moves by the distance divided by 8, minus 1, in lines (columns).
- It moves vertically when the document is longer than the window, and horizontally when it is wider. When it can move in neither direction, it does not start.
- Any of these ends it: the middle button again, a click of the left or right button, a key, another function, or the window losing the focus.
- When you run this function from a key or a menu, it starts at the position of the pointer. When you run it while it is scrolling, it ends.
- The small window at the start position and the pointer shapes that show the direction do not exist yet.

## Wheel

| Function | Behavior |
|---|---|
| `F_WHEELUP` `F_WHEELDOWN` | Up (down) by 3 lines for 1 notch |
| `F_WHEELLEFT` `F_WHEELRIGHT` | Left (right) by the width of 3 columns for 1 notch |
| `F_WHEELPAGEUP` `F_WHEELPAGEDOWN` | Up (down) by 1 page for 1 notch (1 line less than the number of lines shown) |
| `F_WHEELPAGELEFT` `F_WHEELPAGERIGHT` | Left (right) by 1 page for 1 notch (1 column less than the number of columns shown) |

In the table of keys (default), these are assigned to the wheel.

| Action | Function |
|---|---|
| Wheel up | `F_WHEELUP`. With only `Ctrl` held down, `F_SETFONTSIZEUP` (combinations such as `Ctrl+Shift` and `Ctrl+Alt` stay `F_WHEELUP`; see [font size](settings-others.md)) |
| Wheel down | `F_WHEELDOWN`. With only `Ctrl` held down, `F_SETFONTSIZEDOWN` (combinations stay `F_WHEELDOWN`) |
| Horizontal wheel | `F_WHEELLEFT` `F_WHEELRIGHT` (with any modifier key) |

- By default, the 4 functions that move by pages are not assigned to anything.
- On the **General** page of **Common Settings**, you can choose to scroll by pages or horizontally when you turn the wheel while holding down a key or a button (see the page about the mouse in the chapter "Basics").
- The default number of lines for 1 notch is 3. On Windows, it follows the setting of the OS.
- With input that moves in small steps, such as a trackpad, the normal wheel functions (such as `F_WHEELUP`) scroll smoothly by the distance moved. For scrolling by pages, the distance is converted to notches.
- The amount in macros such as `WheelUp(amount)` is the rotation of the wheel, where 1 notch is 120. When it is omitted or 0, it is 1 notch. The function decides the direction, so only the size of the amount is used.
