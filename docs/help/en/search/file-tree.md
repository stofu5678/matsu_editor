<!-- ja: 2fec5824b668643d -->
# File Tree

Shows the folders and files chosen in the settings as a tree in the outline pane ([Outline Analysis](outline.md)). Double-click a file, or select it and press `Enter` or the Space key, to open it. A single click only selects the item and does not open it.

- Menu: Search → File Tree
- Default key: none
- Macro: none (function name `F_FILETREE`)

## What the tree shows

The items of the tree are set in **File Tree Settings**. There are three types of items.

| Type | How it appears in the tree |
|---|---|
| Folder | A branch. The items one level deeper hang below it |
| File | A leaf. A double-click, `Enter` or the Space key opens the file (a single click only selects it) |
| Grep | Lists the files and subfolders of a folder. The contents of a subfolder are listed when you open it |

You specify the files of a Grep item with the same syntax as in the **Filters** field of [Grep](grep.md) (`*.rs;*.toml`, `!*.bak` to exclude files, `#target` to exclude folders). Subfolders are listed first, then files. The list is made in the background, so the window does not stop even for a large folder.

## Where the items are read from

This is decided in the following order.

1. Whether the common settings or the settings of the file type are used. If `nOutlineDockSet` in `[Common]` is 0, the common settings are used, otherwise the settings of the type of the document. You switch this value with **Inherit Docking Position from Common Settings** and **Inherit Docking Position from File Type Settings** in **Window Position** in the right-click menu of the outline pane
2. If the setting `bFileTreeProject` is on, the project file `_sakurafiletree.ini` is looked for in the folder of the document and the folders above it. The items of the nearest one are used
3. If the setting `szFileTreeProjectIni` has the name of a file and the file can be read, the items of this file are used (a relative name is looked for in the folder of the settings file and then in the folder of the program)
4. If there is none of these, the items in the settings are used

## Changing the settings

The pane has a **Settings** button only while it shows the file tree. The button opens the **File Tree Settings** panel. OK writes the settings and reads the tree again. Cancel changes nothing. The panel appears over the text, and you cannot do anything else until it is closed.

In the **File Tree Settings** dialog, the letter after the name of a control is its access key, used together with `Alt`. Access keys also work while you are in an input field, and the letter is not typed.

## Differences from SAKURA Editor

- The help button of **File Tree Settings** is grayed out and does nothing.
- When the pane floats over the text, it is not a separate window but lies on top of the text (as with the outline).
