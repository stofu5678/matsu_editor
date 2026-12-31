<!-- ja: 086503113e178861 -->
<!-- not a name: 等幅 -->
# Font Settings

Chooses the font of the text. The font that you choose becomes the common font of all windows.

- Function name: `F_FONT`
- Menu: Options → Font Settings...
- Default key: `Ctrl+7`
- Macro: `SelectFont()` (no arguments; not recorded in key macros)

## Behavior

1. A dialog for choosing a font opens. You can also choose fonts that are not fixed-width (proportional fonts)
2. When you choose one, its name and size are written to the `[Font]` section of `matsu.ini` at once, and all windows are drawn again with the new font
3. With **Cancel**, nothing changes

- On Windows, the dialog is the standard font dialog of the OS (`ChooseFont`). On macOS and Linux, it is a window of MATSU Editor (font family, style, size and sample)
- Windows whose file type has a font of its own in the file type settings keep that font

## Fonts that are not fixed-width

A fixed-width font is one in which characters such as `0`, `i` and `W` have the same width. MATSU Editor checks whether the font that you chose is fixed-width, and draws the text accordingly.

- Fixed-width fonts: the characters are placed on a grid, 1 column for a half-width character and 2 columns for a full-width one. The text looks the same as before
- Fonts that are not fixed-width: the characters are placed one by one with the widths of the font (`m` is wide and `i` is narrow). Wrapping, tabs, the highlight of search matches, the highlight of brackets, box selection, the position of a click, horizontal scrolling, the position of the IME, the minimap and the positions given to screen readers follow these widths too. A tab goes on to the next tab position (number of columns × width of 1 column)
- The width of 1 column is the width of a half-width `0`. The wrap width, the tab width, the marks of the ruler and the vertical lines are counted in columns. **Wrap at Window Edge** also counts in columns when the font is not fixed-width (as SAKURA Editor does), so a line with many narrow characters may wrap before it reaches the right edge
- Ligatures (such as `fi`) and kerning do not work, because the characters are placed one by one (this is the same in SAKURA Editor)
- Copying as colored HTML writes tabs as they are and does not name a font (this is the same in SAKURA Editor). The widths of the characters and the lengths of the tabs in the HTML depend on the font of the browser that opens it
- Shell tabs are drawn with a fixed-width font even when the font of the editor is not fixed-width, to keep the grid of the terminal
- Printing still places the characters on the grid of columns. When you print with a font that is not fixed-width, the positions of the characters differ from those on the screen

## Differences from SAKURA Editor

- SAKURA Editor writes the font to the file when all windows are closed. MATSU Editor writes it as soon as you choose it (the file is locked while it is written, so that what other windows wrote is not lost)
- `bFontIs_FIXED_PITCH` in `[Font]` of `matsu.ini` is always written as 1 (fixed-width), whichever font you choose, as before. How the text is drawn does not depend on this value but on a check of the font (see "Fonts that are not fixed-width" above)

## Related pages

- To change only the size, there are functions such as `F_SETFONTSIZE` (Ctrl and the wheel)
- The font of the tab bar is chosen on the [Tab Bar](page-tab.md) page
