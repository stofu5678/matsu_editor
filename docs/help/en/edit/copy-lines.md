<!-- ja: 07973dea3110a885 -->
# Copy Selected Lines

Extends the selection to whole lines and copies them. The three operations in **Advanced Editing** differ only in how they copy.

| Function name | Menu | Key | Macro | How it copies |
|---|---|---|---|---|
| `F_COPYLINES` | Copy Selected Lines | `Ctrl+@` (the backquote key on an English keyboard) | `CopyLines()` | As they are |
| `F_COPYLINESASPASSAGE` | Copy Selected Lines as Quotation | `Ctrl+.` | `CopyLinesAsPassage()` | Puts the quotation character at the start of each line |
| `F_COPYLINESWITHLINENUMBER` | Copy Selected Lines with Line Numbers | `Ctrl+:` | `CopyLinesWithLineNumber()` | Puts the line number at the start of each line |

## Behavior

- Everything from the start of the screen line where the selection starts to the end of the screen line where it ends is copied as full lines. When lines are wrapped, the unit is one wrapped line.
- When the selection ends at the start of its last line, that line is not included (if you select from the middle of `ab` to the start of the next line `cd`, only the line `ab` is copied).
- When there is no selection, nothing happens.
- The quotation character is set in **Quotation Character** on the **Format** page of **Common Settings**. The initial value is `> `.
- Line numbers look like ` 12:`.

## Differences from SAKURA Editor

When copying with line numbers, SAKURA Editor numbers each line on the screen, as divided by the wraps. MATSU Editor numbers the lines of the document (divided by line breaks). The two differ only for text that is wrapped.
