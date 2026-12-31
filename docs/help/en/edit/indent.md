<!-- ja: 68f6eecd0e318f76 -->
# Indent (Tab and Space)

Four operations that add tabs or spaces at the start of lines or remove them. They are in the menu Edit → Advanced Editing.

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_INDENT_TAB` | Tab Indent | `Tab` | `IndentTab()` |
| `F_UNINDENT_TAB` | Reverse Tab Indent | `Shift+Tab` | `UnindentTab()` |
| `F_INDENT_SPACE` | Space Indent | `Space` | `IndentSpace()` |
| `F_UNINDENT_SPACE` | Reverse Space Indent | `Shift+Space` | `UnindentSpace()` |

In the default key assignment, `Space` is `F_INDENT_SPACE` and `Shift+Space` is `F_UNINDENT_SPACE`. Without a selection, `Space` just types one space.

## Tab Indent / Space Indent

- When there is no selection, or the selection is within one line on the screen (one wrapped line when lines are wrapped), one tab (or space) is typed in place of the selection.
- When the selection covers several lines on the screen, a tab (or space) is added at the start of each line that has characters. Nothing is added to a line that continues after a wrap. Afterwards, all of the affected lines are selected, from the start of the first to the start of the line after the last.
- With a box selection, a tab (or space) is inserted at the left edge of the box. Lines that have no characters at the box get nothing.
- With a box of width 0, **Tab Indent** and **Space Indent** first only extend the box to the right edge and insert nothing. Use them once more to insert.
- To keep the columns aligned, some lines are skipped. This happens only when the left edge of the box is at a tab position (for **Tab Indent**) or when the box is one column wide (for **Space Indent**). The skipped lines are those where the left side of a character is exactly at the column of the left edge of the box, and those where the character at that position is a space or a tab. When lines were skipped, the box does not move. When all lines would be skipped, this check is dropped and the insertion is done again.
- With soft tabs (the setting **Insert SPACE** in **File Type Settings**, which inserts spaces instead of a tab), spaces up to the next tab position are inserted instead of a tab. Columns are display columns (a full-width character is 2 columns). The number of spaces is counted separately for each place of insertion. In overwrite mode, the character at the cursor is replaced, as with typed characters.

## Reverse Tab Indent / Reverse Space Indent

| Function | Without a selection | With a selection | Box selection |
|---|---|---|---|
| Reverse Tab Indent | Types one tab (a message appears in the Status Bar) | Removes one tab at the start of the line. If there is no tab, removes spaces at the start of the line, up to the width of a tab | Only plays the warning sound |
| Reverse Space Indent | Types one space (the same message appears) | Removes one space from the lines that start with a space | If the box contains something, only plays the warning sound |

- A selection within one line also counts as "with a selection".
- Nothing is removed from a line that continues after a wrap.
