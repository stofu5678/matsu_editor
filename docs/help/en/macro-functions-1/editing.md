<!-- ja: ffb9d2a843ca868e -->
<!-- not a name: 行 -->
# Macro Functions (1): Editing

Tables of the functions that type characters, delete, undo, work on lines, indent and format. The common rules are at the [start of this chapter](index.md).

- Key macros record all 26 functions of these tables.
- The return value is "None" in all rows.
- "Selection" means a selection that is not a box selection. What happens with a box selection is only what the rows say.
- In View Mode, edits that change the document are refused. The editor beeps and the document does not change, but the macro gets no error and goes on (see the row of `ViewMode`).

## Typing characters

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Char` | 1 character (number, a Unicode code point; required) | None | Types 1 character. 13 (CR) or 10 (LF) types a line break. A selection is replaced. In overwrite mode, the character at the cursor is replaced (at the end of a line the character is inserted; when **Don't overwrite existing line breaks** in Common Settings is off, the line break at the end of the line is deleted and the next line is joined). A line break is typed with the line ending of the document, and the indent of the line before it is copied (not when **Auto-Indent** in File Type Settings is off). | Yes | Key macros record a code point as one `Char`. SAKURA Editor records UTF-16 units, so a character outside the BMP becomes 2 lines there. A number in the range of surrogates (0xD800 to 0xDFFF) and a number that is not in Unicode are errors of the arguments. |
| `CharIme` | 1 character from the IME (number; required; only the lower 16 bits are used) | None | Types 1 character that the IME has confirmed. A value less than 0x100 is the same as `Char`. | Yes | A value that is only one half of a UTF-16 surrogate pair is refused (SAKURA Editor puts it in as one unit, and the two halves one after the other become 1 character). The IME of MATSU Editor hands over the confirmed text in one piece, so pairs do not go through this function. |

## Undo and redo

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Undo` | None | None | Undoes the last edit step. If there is nothing to undo, it does nothing (and does not beep). | Yes | The cursor and the selection also go back to what they were before the edit (SAKURA Editor puts the cursor where the edit started and clears the selection). After you undo the deletion of a selection, the range is selected again. |
| `Redo` | None | None | Does the undone edit again. If there is nothing to redo, it does nothing. | Yes | No difference |

## Deleting characters and words

The functions that use the moves by words (`WordDeleteToStart`, `WordDeleteToEnd`) follow the setting **When moving between words stop at each boundary** in Common Settings, as `WordLeft` and `WordRight` do.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Delete` | None | None | Deletes the selection. Without a selection, deletes the character after the cursor. At the end of a line, deletes the line break and joins the next line. At the end of the document, does nothing. | Yes | No difference |
| `DeleteBack` | None | None | Deletes the selection. Without a selection, deletes the character before the cursor. At the start of a line, deletes the line break of the previous line. At the start of the document, does nothing. | Yes | No difference |
| `WordDeleteToStart` | None | None | Deletes from the start of the word before the cursor to the cursor. With a selection, extends it from its starting point to the start of the word before the cursor, and deletes it. When nothing can be selected at the start of the document, and when there is a box selection, it beeps and does nothing. | Yes | No difference |
| `WordDeleteToEnd` | None | None | Deletes from the cursor to the start of the next word. The spaces after the word are deleted too. At the end of a line, deletes the line break. When nothing can be selected at the end of the document, and when there is a box selection, it beeps and does nothing. | Yes | No difference |
| `WordCut` | None | None | Cuts the selection. Without a selection, cuts the word at the cursor. If there is no word, cuts the next character (at the end of a line, the line break). At the end of the document, it does the same as a cut without a selection. | Yes | No difference |
| `WordDelete` | None | None | Deletes the selection. Without a selection, deletes the word at the cursor. If there is no word, it is the same as `Delete`. | Yes | No difference |

## Deleting and duplicating lines

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `LineCutToStart` | None | None | Cuts from the start of the line to the cursor (the line is a whole line of the document, not a wrapped line). With a selection, cuts the selection. At the start of a line, it beeps. | Yes | No difference |
| `LineCutToEnd` | None | None | Cuts from the cursor to the end of the line (before the line break). With a selection, cuts the selection. At the end of a line, it beeps. | Yes | No difference |
| `LineDeleteToStart` | None | None | Deletes from the start of the line to the cursor (the line is a whole line of the document). With a selection, deletes the selection. At the start of a line and on the empty line after the last line break, it beeps. | Yes | No difference |
| `LineDeleteToEnd` | None | None | Deletes from the cursor to the end of the line (before the line break). With a selection, deletes the selection. At the end of a line and on the empty line after the last line break, it beeps. | Yes | No difference |
| `CutLine` | None | None | Puts the line of the cursor on the clipboard as a line copy, and deletes it. With a selection, and on the empty line after the last line break, it beeps. | Yes | No difference |
| `DeleteLine` | None | None | Deletes the line of the cursor together with its line break. With a selection, and on the empty line after the last line break, it beeps. The cursor goes to the same display column of the line that follows. | Yes | When the last line has no line break and is deleted, SAKURA Editor puts the cursor one position before the end of the line that is now the last. MATSU Editor puts it at the end of the line. |
| `DuplicateLine` | None | None | Duplicates the line of the cursor and puts the copy before it. The cursor stays at the same position in the original line (below the copy). | Yes | A selection is cleared first (also when it beeps). A last line without a line break is duplicated with the line break that Enter types. On the empty line after the last line break and in an empty document, it beeps. |

For `CutLine`, `DeleteLine` and `DuplicateLine`, a "line" is one wrapped line (not a whole line of the document).

## Indenting and formatting

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `IndentTab` | None | None | Without a selection, or with a selection inside one wrapped line, types a tab (a selection over several wrapped lines of one line is treated as several lines). With a selection of several lines, adds a tab at the start of the lines. With a box selection, adds a tab at the left edge of the box. When **Insert SPACE** in File Type Settings is on, puts in spaces up to the next tab stop instead of a tab. | Yes | No difference |
| `UnindentTab` | None | None | Removes a tab, or spaces up to the tab width, from the start of the selected lines. Without a selection, types a tab, and the status bar tells you so. With a box selection, it beeps and does nothing. | Yes | No difference |
| `IndentSpace` | None | None | Does the same as `IndentTab` (one wrapped line also decides whether the selection is inside one line), with one space instead of a tab. A box of width 0 is first only extended to the right edge and not indented (the next call indents it). | Yes | No difference |
| `UnindentSpace` | None | None | Removes one space from the start of the selected lines. Without a selection, types a space, and the status bar tells you so. With a box selection, it beeps and does nothing. | Yes | No difference |
| `LTrim` | None | None | Removes the whitespace (spaces, tabs, full-width spaces) at the start of the selected lines. In the first and the last line of the selection, only the selected part is processed. With a box selection, only the part of each line inside the box is processed. Without a selection, processes the wrapped line of the cursor, and puts the cursor at its end. | Yes | When there is nothing to remove, no edit is made (SAKURA Editor replaces the text with the same characters) |
| `RTrim` | None | None | Removes the whitespace at the end of the selected lines. The rest is the same as for `LTrim`. | Yes | Same as `LTrim` |
| `SortAsc` | None | None | Sorts the selected lines in ascending order. They are compared by their UTF-16 units, including the line breaks. The order of equal lines does not change. Without a selection, and when there is no line in the range, does nothing. With a selection that is not a box, a last line without a line break is not sorted. With a box selection, the lines are sorted by the characters in the columns of the box, and a last line without a line break is sorted too. | Yes | When the order does not change, no edit is made |
| `SortDesc` | None | None | Sorts in descending order. The rest is the same as for `SortAsc`. | Yes | Same as `SortAsc` |
| `Merge` | None | None | Removes from the selected lines each line that is the same as the line before it (the same including the line break). A message box shows the number of removed lines (or says that there were none). Without a selection, and when there is no line in the range, does nothing. A last line without a line break is not included. | Yes | No difference |
