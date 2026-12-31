<!-- ja: 8c12d28aa9901021 -->
# Close and Open Untitled

Closes the current file and leaves a new document without a name in the same window.

- Function name: `F_FILECLOSE`
- Menu: File → Close and Open Untitled
- Default key: none
- Macro: `FileClose()`

## Behavior

1. If the document has changes, you are asked "Save before closing?" (see [the start of the chapter](index.md)). If you choose **Cancel**, the document stays open. However, if the text was unchanged and only the encoding or the BOM had been changed, that change is undone (the message you see is then also the one about the change of the encoding)
2. The current document is closed, and a document without a name is created in the same window. The window is not closed
3. The macro set in **After new/open file** in **Common Settings** runs on this document without a name

The difference from [Close](file-win-close.md) is that the window or tab stays.

## Differences from SAKURA Editor

The behavior is the same as in SAKURA Editor.
