<!-- ja: 4e63b563b2bc6d27 -->
# Text Area: Line Numbers, Ruler and Minimap

Around the place where you write, there are line numbers, a ruler, scroll bars and a minimap. This page explains what each of them is for and how to show and hide them.

## Line numbers

The numbers to the left of the text. They are shown by default.

- You choose how lines are numbered with **Line Number Display** on the **Window** page of **File Type Settings**.
  - **Whole Lines** (default): each line of the document, from one line break to the next, has one number. The continued rows of a wrapped line have no number.
  - **Wrapped Lines**: each row that you see on the screen has a number.
- **Digits** sets how many digits the number column has. With **Line Number Delimiter** you can put a vertical line or a character of your choice between the numbers and the text.
- The color, and whether the numbers are shown, are set by the item **Line No.** on the **Color** page of **File Type Settings**. The numbers of modified lines can have another color (**Line No.(edited)**).
- The space between the numbers and the text is set under **Ruler / Line Numbers** on the **Window** page of the common settings.
- Click a line number to select its line. Drag to extend the selection line by line. See [Moving and Selecting with the Mouse](mouse.md) for the details.

The status bar counts lines in the same way as the line numbers (lines of the document with **Whole Lines**, rows of the screen with **Wrapped Lines**).

## Ruler

The scale of columns above the text. It is shown by default.

- There is a longer line every 5 columns, and a line with a number every 10 columns.
- The column where lines wrap is marked.
- The column of the cursor is marked too.
- Clicking the ruler does nothing.
- Its height is set with **Ruler Height** on the **Window** page of the common settings (2 to 32 pixels, 13 by default). The space between the ruler and the text is set there too.
- Whether it is shown is set with **Enable highlight** of the item **Ruler** on the **Color** page of **File Type Settings**.

## Scroll bars

- The vertical scroll bar is to the right of the text. Its arrows scroll 3 lines at a time (the same value as the number of lines scrolled while a key is held down, on the **General** page of the common settings). Pressing the empty part of the bar scrolls one page. When you move the thumb, the line at its position comes to the top. The arrows and the empty part keep scrolling while you hold the button down.
- You show or hide the horizontal scroll bar with **Horizontal Scrollbar** on the **Window** page of the common settings (shown by default). Its arrows scroll 4 columns, and the empty part scrolls one page. When everything is visible, the bar has no thumb.
- A small box for splitting the view can appear at the end of a bar. See [Split View](split-view.md) for the details.

Scrolling with the wheel or with special mouse buttons is described in [Moving and Selecting with the Mouse](mouse.md).

## Minimap

A column to the right of the text that shows the whole document in tiny letters. It is hidden by default.

- Show or hide it with **Hide/Show Minimap** in the **Options** menu (function `F_SHOWMINIMAP`). No key is assigned.
- The lines now visible in the text are shown as a colored range on the minimap. This color is set with **View Range(Minimap)** on the **Color** page of **File Type Settings**.
- Click the minimap to move the cursor to the beginning of that line. The text scrolls to show the line. Click while holding down `Shift` to select from the current position to there.
- If you hold the button down and move the pointer near the top or bottom edge, the minimap scrolls.
- The minimap does not draw line numbers, the ruler, the underline of the cursor line or the marks at the ends of lines.
- The size of the letters and the width are set with `nMiniMapFontSize` (default -2) and `nMiniMapWidth` (default 150) in `[Common]` of the settings file. The common settings have no items for them (the same as in SAKURA Editor). `nMiniMapQuality` (default 3) is also read and written, but it changes nothing at present (the drawing is the same).

## Differences from SAKURA Editor

- The background image is not drawn on the minimap.
- With a font whose characters do not all fit the width of the columns, rare sequences of characters can look slightly different from SAKURA Editor ("Display and editing" in `docs/sakura-gaps.md`).
