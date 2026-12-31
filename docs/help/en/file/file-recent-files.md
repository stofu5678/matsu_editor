<!-- ja: 50645517dc3570e0 -->
# Recently Used Files

Opens a file from the list of the files you opened recently.

- Function name: `F_FILE_USED_RECENTLY` (it marks the place of the list in the menu and is not a command of its own)
- Menu: the submenu File → Recently Used Files
- Default key: none
- Macro: none

## Behavior

The submenu lists the recent files, one on each line. A line looks like this.

```text
1 C:\work\memo.txt
2 ★ C:\work\notes.txt[UTF-8]
```

- The digit or letter at the start of the line is used to choose it (1 to 9, A to Z, then 0)
- A file in the favorites has a star (★)
- A file whose encoding is not Shift_JIS has the encoding at the end, such as `[UTF-8]`
- How the path is shown follows **File Name Display** in **Common Settings**

Choosing a line opens the file. It is opened with the encoding in the history (if no encoding is recorded, it is detected automatically). If the file no longer exists, you get a new empty document with that path (saving it creates the file). If **Alert if file does not Exist** in **Common Settings** is on, that message appears first. Files are opened in the same way as with [Open](file-open.md).

### The type of the file

The history also remembers the type the document had when it was closed (the ID in File Type Settings). When you open the file again and the history has a type, that type is used before the type given by the file name (so a type you chose in **File Type List** or with a command comes back too). If the command line has `-TYPE=`, that comes first. If the type with the remembered ID does not exist, for example because you deleted it, the type given by the file name is used. The default encoding of the type, which is used for detecting the encoding, is also the one of the type found in this order.

### What goes into the history

- When you close a file, it goes to the top of the history, together with the position of the cursor and the bookmarks at that time
- When you exit the application, all open files go into the history

The history remembers up to 36 files. **Maximum File History** under **History** on the **General** page of **Common Settings** sets how many of them the menu shows. If you set it to 0, the history is not deleted but no longer appears in the menu. If you raise the number, the remembered files appear again.

## Differences from SAKURA Editor

- The menu items have no access keys made with `&` (the menus of GPUI have no access keys)
