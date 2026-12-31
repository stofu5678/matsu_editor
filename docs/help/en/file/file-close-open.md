<!-- ja: aa3617861b9e6c2c -->
# Close and Open

Closes the current file and opens the file you choose in the same window.

- Function name: `F_FILECLOSE_OPEN`
- Menu: File → Close and Open...
- Default key: `Ctrl+Shift+F4`
- Macro: `FileCloseOpen()`

## Behavior

1. If the document has changes, you are asked "Save before closing?" (see [the start of the chapter](index.md)). If you choose **Cancel**, the document stays open. However, if the text was unchanged and only the encoding or the BOM had been changed, that change is undone (the message you see is then also the one about the change of the encoding)
2. The **Open** dialog appears
3. If you cancel the dialog, the current file stays as it is
4. The first file opens in this window. If it is already open in another window, that window only comes to the front, and the current document is not replaced
5. The remaining files are opened by the same rules as in [Open](file-open.md). A file that is already open only comes to the front. The first file that is not open yet opens in this window if this window has a document "without a name and without changes". The others open in new windows (in new tabs when you use tabs)

The difference from [Open](file-open.md) is that the current document is closed first.

## Differences from SAKURA Editor

The behavior is the same as in SAKURA Editor.
