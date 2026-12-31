<!-- ja: ed8cbaae593db329 -->
# Clipboard Functions

These functions cut, copy and paste, and put a string from the macro into the document.

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Cut` | None | None | Puts the selection on the clipboard and deletes it from the document. Without a selection, cuts the line of the cursor (default setting). | Yes | None recorded |
| `Copy` | None | None | Copies the selection to the clipboard. Without a selection, copies the line of the cursor and marks it as a line copy. When a copy with this mark is pasted, it goes to the start of the line. The selection stays (the setting to clear the selection after copying is off by default), but the selection lock goes off, so the next normal move clears the selection. | Yes | None recorded |
| `Paste` | Integer (paste options, see "Options of Paste" below) | None | Pastes the text of the clipboard in place of the selection. A line copy goes to the start of the line, and the cursor stays on the same character. A box copy is pasted as a box. With a box selection, the 1st line of the text is put into each line of the box. If there is no text on the clipboard, it beeps. | Yes | None recorded |
| `CopyAddCRLF` | None | None | Same as `Copy`, but the line ending of the document is added at the end of each line that is cut by wrapping (and at the end of the last line). A box copy does not change. | Yes | None recorded |
| `CopyCRLF` | None | None | Same as `Copy`, but all line endings of the copied text become CRLF | Yes | None recorded |
| `CopyLF` | None | None | Same as `Copy`, but all line endings of the copied text become LF | Yes | A function only in MATSU Editor. SAKURA Editor does not have it. A box copy has LF after each line. |
| `CopyCR` | None | None | Same as `Copy`, but all line endings of the copied text become CR | Yes | A function only in MATSU Editor. SAKURA Editor does not have it. A box copy has CR after each line. |
| `PasteBox` | Integer (not read) | None | Pastes the text of the clipboard as a box. Each line of the text goes to the display column of the cursor, one line below the other. Short lines are filled with spaces. A copy that is not a box is pasted as a box too. If there is no text on the clipboard, it beeps. | Yes | The argument is not read |
| `InsBoxText` | String (text to paste) | None | Puts in the text of the argument as a box, in the same way as `PasteBox`. One text is required. Without it, there is an error. | No | None recorded |
| `InsText` | String (text to insert) | None | Puts in the text in place of the selection, and puts the cursor after the inserted text. With a box selection, the 1st line of the text is put into each line of the box. Line endings are not converted. Without a text, there is an error. | Yes | None recorded |
| `AddTail` | String (text to add) | None | Goes to the end of the document (the selection is cleared, not replaced) and adds the text. The cursor is put after the added text. Without a text, there is an error. | No | None recorded |
| `CopyLines` | None | None | Extends the selection to complete wrapped lines, and copies it | Yes | None recorded |
| `CopyLinesAsPassage` | None | None | Same as `CopyLines`, with the quotation mark at the start of each line. The default quotation mark is `> ` (change it with `SetMsgQuoteStr`). | Yes | None recorded |
| `CopyLinesWithLineNumber` | None | None | Same as `CopyLines`, with the line number (in the form ` 12:`) at the start of each line | Yes | The numbers are the ones of the whole lines of the document (from line break to line break). SAKURA Editor numbers the wrapped lines. In a document without wrapping, both are the same. |
| `CopyColorHtml` | None | None | Copies the selection as HTML (`<pre>`) with the colors and the font style of the document type. The clipboard gets the source of the HTML as a string. On Windows and macOS, it also gets the HTML format of the OS. On Linux, it gets only the string with the source and not the HTML format. | Yes | None recorded |
| `CopyColorHtmlWithLineNumber` | None | None | Same as `CopyColorHtml`, with the line number at the start of each line | Yes | None recorded |
| `CopyPath` | None | None | Copies the full path of the file of the document. In a document without a file, it only beeps. | Yes | None recorded |
| `CopyDirPath` | None | None | Copies the path of the folder of the document. There is no `\` at the end (directly on a drive, it is `C:`). In a document without a file, it only beeps. | Yes | None recorded |
| `CopyFilename` | None | None | Copies the file name of the document. In a document without a file, it only beeps. | Yes | None recorded |
| `CopyTag` | None | None | Copies the path of the file and the position of the cursor in the form `path (line,column): `. The line and the column are counted from 1. The column is counted in UTF-16 units. In a document without a file, it only beeps. | Yes | None recorded |
| `CopyKeyBindList` | None | None | Copies the list of the key assignments as text. The names of the functions are the ones that Common Settings shows. | Yes | None recorded |

## Options of Paste

The argument of `Paste` is the sum of these values. For a pair that you do not give, the setting is used.

| Value | Meaning |
|---|---|
| 1 | Converts the line endings to the line ending of the document |
| 2 | Does not convert the line endings |
| 4 | Pastes a line copy at the start of the line |
| 8 | Pastes a line copy at the cursor |
| 16 (0x10) | Pastes a box copy as a box |
| 32 (0x20) | Pastes a box copy as normal text |

By default, the settings paste a line copy at the start of the line (on) and do not convert the line endings (off). There is no setting for pasting a box copy as a box: it is always on.
