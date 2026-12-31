<!-- ja: ef4b596db61a7d67 -->
# Tag Jump

Moves to the file and line number written on the line of the cursor. Use it to open the place of a compiler error or of a line in Grep results. **Tag Jump Back** returns from there.

- Menu: Search → Tag Jump / Tag Jump Back
- Default key: `F12`, `Ctrl+T` (Tag Jump), `Shift+F12`, `Ctrl+Shift+T` (Tag Jump Back)
- Macro: `TagJump`, `TagJumpBack` (function names `F_TAGJUMP`, `F_TAGJUMPBACK`). There is also the function `F_TAGJUMP_CLOSE`, which closes the original window after the jump (it is not in the menu)

## How Tag Jump works

1. The file name and the line number (and the column) are read from the line. These forms can be read:
   - A line of Grep results: `path(line,column): text`, `path(line,column)  [UTF-8]: text`, `path(line): text`
   - The **Each file** format of Grep: `・path(line,column): ...` and `・(  line,column   ): ...` (the headings `■"folder"`, `◆"file"` and `◎"base"` are the base of relative paths)
   - Others: the first name of an existing file on the line, followed by `(line,column)`, `:line`, ` line N` and the like (messages of compilers). Of the numbers, the first is the line, and the one after the comma is the column
   - A line of the results of a Grep in a document that is not saved (`:HWND:`) goes to the window of that document
2. When they can be read, the current position is remembered, and then the file is shown. If it is already open, its window comes to the front. Otherwise it opens in a new window (the encoding is detected automatically). Without a line number, the cursor does not move.
3. When nothing can be read from the line, the selected text (or the word at the cursor) is looked up in the tag files (`tags`), as in [Direct Tag Jump](direct-tag-jump.md).
4. When this finds nothing either, the status bar shows "Tag Jump is not possible".

## Tag Jump Back

Returns to the position before the last jump (the window and the cursor). The positions are put on one stack that all windows share, and up to 100 are remembered (when it is full, the oldest are dropped). When there is nowhere to return to, the status bar shows "Tag Jump Back is not possible".

## From Grep results

In a Grep window, `Enter` and a double-click are a tag jump too. **Tag Jump using Enter key** and **Tag Jump using double-click** on the **Search** page of **Common Settings** switch this (both are on by default).
