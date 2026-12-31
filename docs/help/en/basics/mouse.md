<!-- ja: cb0fc087e68f938f -->
# Moving and Selecting with the Mouse

What the mouse does depends on the button, on how many times in a row you press it, and on the keys you hold down (`Shift`, `Ctrl`, `Alt`). On macOS, `Alt` is the `Option` key.

## Clicking and dragging on the text

| Operation | Behavior |
|---|---|
| Left click | Moves the cursor to the clicked position. The selection is cleared |
| `Shift` + left click | Selects from the current cursor position to the clicked position |
| `Ctrl` + left click | Selects the clicked word. Keep dragging to extend the selection by words |
| `Alt` + left drag | Selects a box (see [Box Selection and Editing Boxes](box-select.md)) |
| Left drag | Selects from the position where you pressed to the position you dragged to |
| Press on the selection and drag | Moves the selected text (copies it if you hold down `Ctrl`; see [Drag and Drop](drag-and-drop.md)) |
| Double-click | Selects the word. Keep dragging to extend the selection by words |
| Triple-click | Selects the line. Keep dragging to extend the selection by lines |
| Quadruple-click (4 times) | Selects everything |
| Fifth click | Same as the first (it is again a click that only moves the cursor) |
| Right click | Shows the right-click menu (see [Right-Click Menu and Custom Menu](right-click-menu.md)) |
| Middle button | Auto scroll |

What several clicks in a row do is set by the rows **Double-Click**, **Triple-Click** and **Quadruple-Click** in the table of **Key Assignment**. By default, they are `F_SELECTWORD`, `F_SELECTLINE` and `F_SELECTALL`. Change these rows to assign another function to a double-click and so on.

The rows for the right click, the middle click and the left and right side buttons are in the same table. The right click is the right-click menu (`F_MENU_RBUTTON`) by default, also while you hold down `Shift` or `Ctrl`. Nothing is assigned to the right click with `Alt`. The middle click is `F_AUTOSCROLL` by default, and the side buttons have no assignment.

### `Shift` + click after a box

If you click while holding down `Shift` when a box is selected, the box is cleared, and the text from the cursor to the clicked position is selected as a normal range.

### URL

Click a URL or an e-mail address in the text to select all of it (when **Clicking selects whole URL** is on, on the **Editing** page of the common settings). Double-click it to open it in the default app. An e-mail address is opened as `mailto:`. URLs are colored when the coloring of URLs is enabled on the **Color** page of **File Type Settings**.

### Clicking to the right of a line

If you click to the right of the end of a line, the cursor goes to the end of the line. When **Free Cursor** is on, on the **General** page of the common settings, you can put the cursor at the clicked position (in the empty space). If you type there, the gap from the end of the line is filled with spaces. The same holds to the right of the point where a wrapped line is folded.

### Line number column

Press in the line number column to select that line. Keep dragging to extend the selection line by line. If you press while holding down `Shift`, it counts as a click at the beginning of that line and selects from the current cursor position to there. Clicking the ruler does nothing.

## Wheel and scrolling

| Operation | Behavior | Function |
|---|---|---|
| Wheel | Scrolls up and down | `F_WHEELUP` `F_WHEELDOWN` |
| `Ctrl` + wheel | Enlarges or reduces the font | `F_SETFONTSIZEUP` `F_SETFONTSIZEDOWN` |
| Horizontal wheel (on devices that have one) | Scrolls left and right | `F_WHEELLEFT` `F_WHEELRIGHT` |

The number of lines scrolled by one notch is the setting of the OS.

On the **General** page of the common settings, you can choose a key or button to combine with the wheel.

- **Scroll by pages when the wheel is turned together with**: if you turn the wheel while holding down what you chose, the text scrolls page by page.
- **Scroll sideways when the wheel is turned together with**: if you turn the wheel while holding down what you chose, the text scrolls left and right.

You can choose **Not used**, the middle button, side button 1, side button 2, `Ctrl` or `Shift`.

## Auto scroll

Press and release the middle button, and the text scrolls by itself in the direction in which you move the pointer from that position. The farther you move the pointer, the faster it scrolls. It stops when you press the button again or do anything else (press a key, click, run another function).

- It does not scroll in a direction in which the text is too short to scroll. If there is nothing to scroll in either direction, it does not start.
- Every 200 milliseconds, it scrolls by a number of lines and columns that depends on the distance from the starting position.

## Clicks that activate the window

You can make the click with which you switch from another window only activate the window, without moving the cursor. Turn on **Clicking on the window to gain focus does not move the cursor** on the **General** page of the common settings.

## Differences from SAKURA Editor

- Dragging and dropping between windows, exchanging text with other apps, and dropping with the right button are not possible yet (see [Drag and Drop](drag-and-drop.md)).
- The pointer is a hand on a URL and an arrow on the selection. GPUI cannot load pictures for the pointer, so the line number column has a plain arrow instead of one that points to the right.
- You can cancel a drag of the selected text with `Esc`, and the text scrolls by itself when you drag it to an edge, as in SAKURA Editor.
- The amount scrolled by the wheel is the setting of the OS, the same as in SAKURA Editor.
- On Windows, GPUI does not report the first click that activates a window. MATSU Editor therefore treats a press within 150 milliseconds after the window became active as that first click. On macOS and Wayland, it uses the information from the OS.
