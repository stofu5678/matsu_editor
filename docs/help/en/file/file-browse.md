<!-- ja: 7e7ab9d5a306f426 -->
<!-- not a name: ファイルを開く -->
# Open with Default Program

Opens the current file with the default program of the OS.

- Function name: `F_BROWSE`
- Menu: File → Open with Default Program
- Default key: `Ctrl+B`
- Macro: `Browse()`

## Behavior

It does what the OS does when you open the current file. For example, an HTML file opens in the browser. It is the same as `ShellExecute` on Windows, `open` on macOS and `xdg-open` on Linux.

For a document without a file (untitled), "Not available: the document has no file" is shown and nothing is opened.

What you are editing can differ from what is saved on the disk. This function opens the file on the disk. Save the content you want to see before you use it.

## Differences from SAKURA Editor

For a document without a file, SAKURA Editor plays a sound. MATSU Editor shows a message.
