<!-- ja: 9cfc13073a021c0c -->
# Commands: Edit

This chapter describes the functions of the **Edit** menu in the menu bar. The menu has the order of the default menu of SAKURA Editor, plus the items that MATSU Editor added (**Copy Using LF** and **Copy Using CR**). You can change the content of the menu on the **Main Menu** page of **Common Settings**. The descriptions here follow the default menu.

There are many small functions, so similar ones share one page and are listed in tables.

## About the keys

The keys on these pages are the default assignment on Windows and Linux. On macOS, `Control` stands for the `Ctrl` of SAKURA Editor and `Option` for `Alt`. `Cmd+C`, `Cmd+V`, `Cmd+X`, `Cmd+Z`, `Cmd+A` and `Cmd+Shift+Z` (Redo) work too. For details see `docs/adr/0008-commands-and-keybindings.md`. You can change the keys on the **Key Assignment** page of **Common Settings**.

## What holds for all functions

- In view mode (read-only), a function that changes the document only plays the warning sound and does nothing. This includes **Undo** and **Redo**. Functions that do not change the document, such as copying, work.
- A function that does not support box selection plays the warning sound and does nothing when a box selects something (or when a corner of the box is to the right of the end of a line). What each function does with a box selection is described on its page.

## The menus and their pages

### Directly in Edit

| Menu | Page |
|---|---|
| Undo | [Undo](undo.md) |
| Redo | [Redo](redo.md) |
| Cut | [Cut](cut.md) |
| Copy | [Copy](copy.md) |
| Paste | [Paste](paste.md) |
| Delete, Delete Back | [Delete and Delete Back](delete.md) |
| Select All | [Select All](select-all.md) |
| Reconvert | [Reconvert](reconvert.md) |
| Copy Using CRLF, Copy Using LF, Copy Using CR | [Copy with a Chosen Line Ending](copy-eol.md) |
| Copy Adding Line Breaks at Wraps | [Copy Adding Line Breaks at Wraps](copy-add-crlf.md) |
| Paste Box | [Paste Box](paste-box.md) |

### Insert

| Menu | Page |
|---|---|
| Ins. Date, Ins. Time | [Insert Date and Insert Time](insert-date-time.md) |
| Control Code Input... | [Control Code Input](ctrl-code.md) |
| Ins. Recently Used File, Ins. Recently Used Folder | [Insert Recently Used File and Insert Recently Used Folder](insert-recent.md) |

### Advanced Editing

| Menu | Page |
|---|---|
| Delete to Start of Word, Delete to Next Word, Cut Entire Word, Delete Entire Word | [Deleting and Cutting Words](word-delete.md) |
| Select Word at Cursor | [Select Word at Cursor](select-word.md) |
| Cut and delete to the start or the end of the whole line, Cut Entire Wrapped Line, Delete Entire Wrapped Line | [Cutting and Deleting Lines](line-cut-delete.md) |
| Duplicate Wrapped Line | [Duplicate Line](duplicate-line.md) |
| Tab Indent, Reverse Tab Indent, Space Indent, Reverse Space Indent | [Indent](indent.md) |
| Copy Selected Lines, Copy Selected Lines as Quotation, Copy Selected Lines with Line Numbers | [Copy Selected Lines](copy-lines.md) |
| Copy Selection as Colored HTML, Copy Selection as Colored HTML with Line Numbers | [Copy Selection as Colored HTML](copy-html.md) |
| Copy This File's Name, Copy This File's Path, Copy File Path and Cursor Location | [Copying File Names and Paths](copy-file-info.md) |

### Cursor Movement

| Menu | Page |
|---|---|
| Moving up and down, by word, by paragraph, to the start and end of the line, by page, to the start and end of the file, current line to the center of the window | [Cursor Movement](cursor-moves.md) |
| Jump to Line... | [Jump to Line](jump.md) |
| Jump to Initial Search Start Position, Jump History: Previous and Next, Add Current Location to Jump History | [Move History and Search Start Position](jump-history.md) |
| Next and Prev Function List Mark, Next and Prev Modified Line | [Function List Marks and Moving to Modified Lines](marks.md) |

### Selection

| Menu | Page |
|---|---|
| Select Word at Cursor | [Select Word at Cursor](select-word.md) |
| Select All | [Select All](select-all.md) |
| Begin Selection | [Begin Selection](begin-select.md) |
| The movements that extend the selection (Select 2 Lines Above and so on) | [Moving the Selection](selection-moves.md) |

### Box Selection

| Menu | Page |
|---|---|
| Begin Box Selection, the movements that start with (Box Sel.) | [Box Selection](box-select.md) |

### Formatting

| Menu | Page |
|---|---|
| Left Trim Whitespace, Right Trim Whitespace | [Deleting Whitespace on the Left and Right](trim.md) |
| Sort Selected Lines Ascending, Sort Selected Lines Descending | [Sorting the Selected Lines](sort.md) |
| Delete Consecutive Duplicate Lines | [Delete Consecutive Duplicate Lines](uniq.md) |
