<!-- ja: fbd015aefed128a4 -->
# Box Selection and Editing Boxes

A box selection selects a rectangular area between two columns and two lines. Use it, for example, to select and delete a single column of a table, or to insert the same characters at the beginning of several lines.

## Selecting a box

| Method | Behavior |
|---|---|
| Left drag while holding down `Alt` | Selects the box whose corners are the two points of the drag |
| `Alt` + a moving key (`←` `→` `↑` `↓`, `Home` `End`, `PgUp` `PgDn`) | Moves the cursor and extends the box |
| `Shift+F6` (`F_BEGIN_BOX`) | Begins a box selection (a new box starts at the cursor, and the earlier selection is discarded). After that, the moving keys extend the box without `Alt` |

On macOS, `Alt` is the `Option` key.

- The width of the box is counted in columns of the screen (a half-width character is 1, a full-width character is 2, a tab is as wide as it is shown). If the edge of the box falls inside a full-width character or a tab, the selection is adjusted to the columns of that character.
- A corner of the box can also be to the right of the end of a line, where there is no text. On short lines, that part counts as empty.
- If you go back to the position where you pressed and release the button there, the box is empty and the box selection is canceled.
- If you click while holding down `Shift` with a box selected, the box is cleared and becomes a normal selection.
- Press on the selected box and drag it to move it to another place.
- While a box is selected, the message field of the status bar shows its width in columns, its width in pixels and its number of lines (see [Status Bar](status-bar.md)).

## Copying, cutting and deleting a box

- When you copy, the characters of each line in the box go to the clipboard as one line each. Every line ends with CRLF (even if the line ending of the document is LF). The line breaks of the document themselves are not copied. Lines that end before the box or have no characters become empty lines. The clipboard also gets a mark that says that this is a box.
- Cutting copies the box and then deletes what is in it. One undo brings it back.
- `Del` and `Backspace` delete the characters in the box. The line breaks at the ends of the lines remain. On short lines, only the part inside the box is deleted.
- **Delete to Start of Word** and **Delete to Next Word** only make a sound during a box selection and do nothing.

## Typing into a box

If you type while a box is selected, the same characters are inserted on each line at the left edge of the box (at that column). The box moves right by the width of what you typed, so you can go on typing.

- On lines that are shorter than the box, spaces are added up to the column first.
- When you type a full-width character, the box moves by 2 columns.
- When you type a tab, the box moves by the smallest number of columns that the tab advances on any of the lines.
- One undo takes back what you typed, and the box returns to where it was.
- The contents of the box are not deleted, not even in overwrite mode. If you turn on **Delete the box selection when typing over it** on the **Editing** page of the common settings, the contents of the box are deleted before the text is inserted (off by default).
- `Enter` deletes the contents of the box and inserts a line break at that position.
- When you paste (`Ctrl+V`), the first line of the pasted text is inserted at the left of the box on each line.

Indenting (`Tab`, `Space`) inserts a tab or a space at the left edge of the box, only on lines that have text at that column. If the width of the box is 0, the first press only extends the box to the right edge and does not indent. Unindenting a box is not possible, the same as in SAKURA Editor.

## Pasting as a box

**Paste Box** (`Shift+F9`, `F_PASTEBOX`) inserts the lines of the clipboard text one below the other at the column of the cursor.

- The first line goes to the line of the cursor, the second to the next line, and so on.
- If there are not enough lines, lines are added. Short lines are filled with spaces up to the column.
- With the normal paste (`Ctrl+V`) too, text that was copied as a box is pasted as a box. This corresponds to the setting `bAutoColmnPaste` of SAKURA Editor (spelled like this, not `bAutoColumnPaste`) and is on by default. MATSU Editor has no item for it in its settings dialogs.

## Converting a box

With a box selected, the conversion functions (upper and lower case, full-width and half-width, tabs and spaces, deleting whitespace at the beginning and end of lines, and so on) work only on the characters in the box. If the box contains no characters, they do nothing. **Delete Consecutive Duplicate Lines** (`F_MERGE`) does nothing with a box.

## Differences from SAKURA Editor

- When a box is copied, SAKURA Editor cuts off one character at the end of a line. MATSU Editor takes only the characters of each line without the line break and then adds CRLF. For this reason, no CR remains at the ends of the lines, even in a CRLF document.
- When a box is sorted in a view with wrapped lines, the columns used can differ from SAKURA Editor (this does not matter in normal use).
