<!-- ja: 3e73129910d2a5df -->
# Drag and Drop

There are two kinds of drag and drop in MATSU Editor: moving selected text inside the view, and dropping files from Explorer and the like to open them.

## Moving and copying selected text

Within the same view, you can move selected text to another place with the mouse.

1. Select the text.
2. Press the mouse button on the selection and move the mouse with the button held down.
3. The line of a cursor shows where the text will be dropped. The selection stays as it is.
4. At the place you want, release the button.

- If you release it without holding down a key, the text is **moved**. The moved text stays selected.
- If you release it while holding down `Ctrl`, the text is **copied**. The copied text is selected.
- Undo (`Ctrl+Z`) takes back one move or copy as one step.
- If you drop it on the selection itself, nothing changes.
- If you release the button outside the visible view (outside the window), nothing changes either.
- If you release the button without moving, it is just a click. The selection is cleared and the cursor goes there.
- You can move a box selection in the same way.

Under **Drag'n'Drop** on the **Editing** page of the common settings, there are two items to choose from.

| Item | Description |
|---|---|
| Drag'n'Drop editing | When it is off, pressing on the selection and dragging does not move the text but changes the selection |
| Allow dragging text from here | Has the same effect when it is off |

## Dropping files to open them

Drag a file from Explorer or the like onto the window and release it to open the file. You can drop it anywhere on the window.

- There is a limit on how many files are opened at once. The default is 8. You can change it from 1 to 99 with **Drop at most** ... **files at once** on the **File** page of the common settings. Files beyond the limit are not opened.
- A file that is already open is not opened again. Its tab (window) comes to the front.
- Other files open in tabs of this window or in new windows. The rules are the same as when you open a file (see [Several Documents: Tabs and Windows](tabs-windows.md)).
- If you turn on **Close existing file when a new one is dropped** on the **File** page of the common settings, the behavior changes. Only the first file is taken: the current document is closed, and the file opens in its place. If the document has unsaved changes, you are first asked whether to save them.

## Differences from SAKURA Editor

The following is not possible yet.

- Dragging and dropping text between windows.
- Dragging text to other apps, and dropping text from other apps.
- The menu after dragging and dropping with the right button.
- The menu of the right button when dropping files, and the limit on the number of editor windows.

The reason is that GPUI, the library that draws the screen, does not pass on drags between windows or which button was pressed (`docs/sakura-gaps.md`).
