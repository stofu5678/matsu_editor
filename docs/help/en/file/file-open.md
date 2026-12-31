<!-- ja: b80e54a8a465ce15 -->
# Open

Lets you choose files and opens them.

- Function name: `F_FILEOPEN`
- Menu: File → Open...
- Default key: `Ctrl+O`
- Macro: `FileOpen(file, encoding, view mode, initial location)` (its function name is `F_FILEOPEN2`)

## Behavior

1. The **Open** dialog appears. You can choose several files
2. The files you chose are opened

They are opened as follows.

- A file that is already open in some window is not opened again. That window comes to the front. This also holds when you open the file through a hard link (another name of the same file): it counts as the same file, and the window that has it open comes to the front (SAKURA Editor compares the text of the paths, so it opens it as a different file). In the same way, when you choose in Save As a hard link of a file that another window has open, it cannot be saved, just as with the same path. Where the file system gives no file numbers (FAT, for example), files with different paths count as different files
- The first file that is not already open opens in this window if this window has a document "without a name and without changes"
- The remaining files open in new windows (in new tabs when you use tabs)
- If a file cannot be read, the reason is shown
- Unless an encoding is given, it is detected automatically. However, for a file that you have opened before (a file in the history), you are asked whether to use the previous encoding when the detected one differs from it. If **Ask if the encoding differs from the last time** on the **File** page of **Common Settings** is off, the previous encoding is used without asking. So when a file is opened without an encoding (also when the second argument of the macro is 99), the detected encoding is not always the one that is used

## Macro

`FileOpen` is the macro function that opens a given file.

| Argument | Meaning |
|---|---|
| 1st | The file to open. If it is empty, the dialog appears |
| 2nd | The number of the encoding. 99 or omitted: automatic detection |
| 3rd | Not 0: open in view mode |
| 4th | The folder where the dialog starts, or a file |

The macro waits until the file has been read. It only waits: the document that the macro works on does not change. If the file opened in a new window or tab, the next lines still work on the original document. If it opened in this window, the next lines work on the document of the opened file.

`F_FILEOPEN`, called from a key or a menu, reads the 1st (file) and 2nd (encoding) arguments. The arrow of the **Open** button on the Toolbar (`F_FILEOPEN_DROPDOWN`) does the same but reads only the file argument.

## Differences from SAKURA Editor

- The behavior is the same as in SAKURA Editor
- The fields at the bottom of the open dialog (the encoding, "open as read-only" and so on) depend on the dialog of each OS. They may not be the same as in the dialog of SAKURA Editor (see the entry on the fields at the bottom of the dialog in `docs/sakura-gaps.md`; this has not been checked)
