<!-- ja: cd877249e4795097 -->
# Status Bar

The bar at the very bottom of the window. It has the following eight fields from left to right. The message field takes the remaining width. Each of the other fields is as wide as its longest content.

| Order | Field | Example | Double-click | Right-click |
|---|---|---|---|---|
| 1 | Message | `3 chars (1 lines) selected.` | - | - |
| 2 | Line and column | `    3 Ln   12 Col` | **Jump to Line...** (`F_JUMP_DIALOG`) | - |
| 3 | Line ending | `CRLF` | - | Menu for choosing the line ending to insert |
| 4 | Code of the character at the cursor | `U+3042` | Shows a box with the codes of the character | - |
| 5 | Encoding | `UTF-8 BOM` | **Select Encoding...** (`F_CHG_CHARSET`) | - |
| 6 | REC | `REC` | **Start/Stop Recording Key Macro** (`F_RECKEYMACRO`) | - |
| 7 | Input mode | `INS` / `OVR` | **Insert/Overwrite Mode Toggle** (`F_CHGMOD_INS`) | - |
| 8 | Zoom of the text | ` 100 %` | - | - |

To show or hide the status bar, use `Ctrl+3` (function `F_SHOWSTATUSBAR`).

## What the fields show

### Message

It shows the size of the selection and notices from the last function. When there are both, the size of the selection comes first, then two spaces, then the notice.

- While text is selected: `N chars (M lines) selected.`. Characters are counted in UTF-16 units (a surrogate pair is 2, a line break is its own length). The number of lines is the number of screen rows that the selection covers (when the selection ends at the beginning of a row, that row is not counted).
- When you switch to bytes with **Character Count Method** (`F_SELECT_COUNT_MODE`, in the **Options** menu), it becomes `N bytes (M lines) selected.`. The bytes are the length of the text written in the current encoding. The **Status Bar** page of the common settings has the same switch (counting bytes is heavy work, so it is slow with a large selection).
- With a box selection: `W col (Npx) * M lines selected.` (width in columns, width in pixels, number of lines).
- When you have begun a selection with **Begin Selection** (`F_BEGIN_SEL`) and the range is still empty: `selecting`. For a box, it is `box selecting`.
- Notices are, for example, the name of a function that failed and its error. During an Incremental Search, the text you are looking for is shown.

### Line and column

The position of the cursor, in the form `    3 Ln   12 Col`. Lines and columns are counted from 1.

- Lines are counted in the same way as the line numbers (lines of the document with **Whole Lines**, rows of the screen with **Wrapped Lines**).
- By default, columns are in the unit of the ruler (columns on the screen, where a half-width character is 1 and a full-width character is 2). If you turn on **Display Column by Character Count** on the **Status Bar** page of the common settings, it is the number of characters up to the cursor (in UTF-16 units).
- When a huge file is open and the search for its line breaks has not finished yet, the line has a `~` (about) before it.

### Line ending

The name of the line break that `Enter` inserts (`CRLF`, `LF`, `CR`). Right-click to choose the line ending to insert. This runs the same function as **Input Line Ending**. To be able to choose `NEL`, `LS` and `PS` too, turn on **Enable the line endings NEL, PS and LS** on the **Editing** page of the common settings.

### Code of the character at the cursor

The code of the character to the right of the cursor. How it is shown depends on the encoding.

- In UTF-16 and the like, it is the code point (in the form `U+3042`).
- In UTF-8 and CESU-8, it is the code point by default.
- In Shift_JIS, Latin1, EUC-JP and ISO-2022-JP, it is the bytes (hexadecimal) by default.
- When the cursor is at the end of a line, the name of the line break is shown. At the end of the file, the field is empty.
- A character that cannot be written in the encoding is shown as a code point. A byte that is not valid in the encoding is shown as `?` and the byte.

With the five check boxes under **Character Code** on the **Status Bar** page of the common settings, you choose for which encodings the code point is shown.

Double-click the field to see a box with the codes of the character in Shift_JIS, JIS, EUC, Latin1, UTF-16, UTF-8 and CESU-8. Where the character cannot be written, there is a `-`. This box shows bytes whatever the five settings of the status bar are (only UTF-16 is a code point).

### Encoding

The name of the encoding of the document. "BOM" is added when the document has one. To set another encoding, use **Select Encoding...**, which a double-click opens (the **Options** menu has the same item).

### REC

While a key macro is being recorded, this field is dark and bold. Otherwise it is gray. Double-click it to start recording, and double-click it again to stop (the same function as the key `Ctrl+Shift+M`).

### Input mode

`INS` (insert) or `OVR` (overwrite). The `Ins` key switches between them. A double-click does the same.

### Zoom of the text

The rate at which the font is enlarged or reduced. 100 % is normal. Turn the wheel while holding down `Ctrl` to change it (see [Moving and Selecting with the Mouse](mouse.md)). One decimal is shown only below 5 %.

## Differences from SAKURA Editor

- The texts and widths of the fields follow those of SAKURA Editor. The message about the size of the selection is in English (`chars`, `lines`, `selected.`) in every display language. No differences are recorded at present.
