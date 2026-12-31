<!-- ja: 5afc8b28ddee8135 -->
# Huge Files

MATSU Editor opens files of several GB without loading all of them. The beginning is visible as soon as you open the file, and the positions of the line breaks are found in the background.

There is no command for this. When you open a file of a set size or larger, it is opened this way automatically.

## From which size

By default, files of 256 MB or more are opened this way.

You can change this on the **File** page of **Common Settings**.

- Item: **MB or larger files are opened by reading them in parts** (name: Size of the files to read in parts (MB))
- Value: 1 to 1000000
- Place in `matsu.ini`: `nHugeFileSizeMB` in `[Common]`

**Alert if file is overly large** (`nAlertFileSize`), which SAKURA Editor also has, is a different setting. It is still there as it was.

## What happens after you open a file

1. When you open the file, its beginning is shown at once. The whole file is not loaded into memory. Only the part near what you see is read, each time it is needed.
2. In the background, the line breaks of the file are found from the beginning. Meanwhile the status bar shows the progress and the estimated number of lines, such as "Finding line breaks 35% (about 120,000 lines)".
3. During this time you cannot edit or save. If you try to, you see "Cannot edit while the line breaks are being found".
4. When this is done, it is an ordinary document. You can edit and save it.

The number of lines is an estimate while the line breaks are being found, so it has "about" in front.

### Moving ahead before it is done

With `Ctrl+End`, with a jump to a line that has not been reached yet, or when you drag the thumb of the scroll bar, only the part around that place (about 1 MiB) is read and shown at once.

- What is shown in this state is read-only.
- The line numbers have a `~` in front, such as `~70000`. The line in the status bar is shown like "~70000 Ln".
- When the line breaks have been found, the line numbers become exact, and the whole document takes the place of the part.
- Bookmarks that you set while the part is shown disappear when the line breaks have been found.
- A search in the part and **Select All** cover only the part.

## Long lines

A long line of 1 MiB or more is shown wrapped at every 4096 bytes, only on the screen. The lines and line numbers of the document stay as they are in the file. This width is used whatever the wrap settings are.

This holds not only for files that are read in parts but for **all documents** (an ordinary file with one line of a few MB to a few hundred MB is treated in the same way). Lines shorter than 1 MiB wrap at the number of columns in the wrap settings, as before.

- One key press reads only the part around the cursor and the rows that are visible (4096 bytes each). Even in a single line of 200 MiB, a key takes only about 0.02 seconds.
- Columns in a long line are shown as a number of bytes (with only half-width ASCII characters, this is the same as the number of characters; with full-width characters, the column in the status bar is a little off).
- The same holds for encodings other than UTF-8. To find a place in the middle of a long line, marks are made for every 64 KiB when they are first needed (only for the long line, and only once).
- Syntax coloring looks only at the part that is visible. In a long line, the colors can be different when the start of a comment or a string is before the visible part. A comment that starts on the screen keeps its color in the following rows (the wraps at 4096 bytes). A comment that is opened in a long line and not closed does not go on in the next line. The same holds for the minimap.

## Functions that cannot be used or work differently

| Function | Behavior |
|---|---|
| Outline Analysis | You see "Outline Analysis cannot be used because the file is huge" |
| Syntax coloring | In a file that is read in parts, lines of 64 KiB or more have no color. If a block comment or the like starts more than 200 lines above the screen, it may have no color. Lines of 1 MiB or more in a file that is not read in parts are colored in the visible part, as described in "Long lines" above |
| Grep | A file that is read in parts is searched by reading 1 MiB at a time. A file that cannot be opened in parts is skipped, with `file open error [path]` and the reason in the results. A line over 64 MiB is not loaded. The results show "Line N is too long (... MB, the limit is 64 MB) and was not searched. [path]", and the search goes on with the next line |
| Grep Replace | A file that is read in parts is not loaded as a whole. It is read line by line, and the replacement is done while writing to a new file (the memory needed is that of the longest line). Nothing is written for files without a hit. A line over 64 MiB is not replaced but copied to the new file as it is, and the results show "Line N is too long (... MB, the limit is 64 MB): it was neither searched nor replaced, and stays as it is. [path]". A file that cannot be opened in parts is skipped with the reason in the results, as with Grep |
| Showing differences | When either file is at least as large as the smaller of the size for reading in parts and 256 MiB, the comparison is refused without reading |
| Macros | While the line breaks are being found, `GetLineCount` is an error, and so is `GetLineStr` for a line that has not been reached. The selection of `GetSelectedString` and the line of `GetLineStr` are refused at 256 MiB or more |
| Copy and cut | When the selection (for a box selection, the text inside the box, all its lines together) is 256 MiB or more, you see "The selection is too large (... MB, the limit is 256 MB) to copy.", and the clipboard does not change. Cut is refused without deleting any text. The same holds for copying with line numbers, copying the selection as colored HTML, and copying a line without a selection. Colored HTML is also refused when the HTML that is made reaches 256 MiB. In a document that is not open in parts, it is also refused for a selection that touches a line of 1 MiB or more (also when the selection ends at the start of that line, because the layout of that line is needed), because the colors of a line are made for the whole line at once. You see "The selection has a line that is too long (... MB, the limit is 1 MB), so the colored HTML cannot be copied." |
| File Compare | Long lines of 1 MiB or more are compared by reading 1 MiB at a time. The reading stops at the first difference |
| The text put into the search dialog | In a long line without a selection, the word at the cursor is taken from only 4 KiB before and after the cursor (a word cut at the edge becomes shorter) |
| Pasting a box selection | The line break at the end of a long line is found only in the index of the lines (the line is not loaded) |
| `$x` (header, title, `ExpandParameter`) | In a long line, the column in bytes is taken as the column in UTF-16 units (with full-width characters it is a little off, the same as the column in the status bar) |
| ISO-2022-JP and UTF-7 | They cannot be read in parts, so the whole file is loaded. This takes time and memory |
| Exclusive | For a file that is read in parts, **Deny Read-Write Access Mode** is treated as **Deny Write Access Mode**, because the file is still read after it is opened |

## Saving

A save writes to a temporary file and then exchanges it with the original file.

- Before the writing starts, the free space at the destination is checked. If it is not enough, nothing is written, and you see "There is not enough free space on the disk (up to ... MiB needed, ... MiB free)". The original file does not change. This check is done for every save, not only for huge files.
- For a huge file, nothing is ever written directly into the original file (only the way with a temporary file and the exchange is used). If no temporary file can be made in the folder of the destination, the save is refused. You see "Cannot save, because no temporary file can be made in the folder of this file", so save under another name. The original file does not change. If the file has two or more hard links, it is saved by the exchange. After the save you see "the other hard links of the file keep the old content". Grep Replace and writing out to a file (the whole document and the selection with PutFile, and the saves of Base64 and uudecode) work in the same way for files that are not huge too (they do not write in place).
- Only a save in the editor of a file that is not huge (that was loaded as a whole) can write into the original file. When no temporary file can be made, or when the file has two or more hard links, a copy of the original content is first put into the temporary folder of the system (with hard links, into the same folder), and then the original file is written. The copy is deleted when the writing is done. If the writing fails or is stopped, the original content is put back from the copy (if that is not possible, the copy is left, and you are told where it is).
- On Windows, saving an ordinary file keeps the creation time of the original file, its named streams (such as `Zone.Identifier`, the mark of a download) and its ACL if it was set by hand. Saving a huge file does not keep the named streams and an ACL set by hand (they are lost). There is no guarantee that the creation time stays either (it can become the time of the save; when a file of the same name is made again, Windows sometimes carries over the old creation time, and then it stays). The reason is that a huge file keeps the original file open during the save, so it cannot be replaced in the way that keeps them. This is done without telling you. When an ordinary file could not be saved in the way that keeps them, and only the exchange was used, you see "Creation time, named streams and ACL could not be carried over" after the save.
- You can still undo after a save. However, this holds only when the save does not change the encoding or the line endings and the encoding is UTF-8 or Latin1. Otherwise the saved file is read again, so the undo history is lost.

## What is not there yet

The following is not done yet (it is in the additions to ADR-0020).

- What treats a long line of 1 MiB or more as a single string (IME input, commands that work on lines (sorting, indenting, paragraphs, editing boxes, pasting and so on) and the like) takes time and memory.
- Making **Replace All** in the document on the screen write to a new file. Now it replaces within the document (Grep Replace writes to a new file).

## Differences from SAKURA Editor

SAKURA Editor cannot open a file by reading it in parts. This feature is only in MATSU Editor.
