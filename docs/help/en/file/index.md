<!-- ja: b150705b27c7ce6d -->
# Commands: File

This chapter describes the functions of the **File** menu. They create, open, save, close, re-open and print files, and exit the program.

## List of functions

The functions are in the order of the menu.

| Menu item | Function name | Default key | Page |
|---|---|---|---|
| New | `F_FILENEW` | `Ctrl+N` | [New](file-new.md) |
| Open New Window | `F_FILENEW_NEWWINDOW` | None | [Open New Window](file-new-newwindow.md) |
| Open... | `F_FILEOPEN` | `Ctrl+O` | [Open](file-open.md) |
| Save | `F_FILESAVE` | `Ctrl+S` | [Save](file-save.md) |
| Save As... | `F_FILESAVEAS_DIALOG` | `Ctrl+Shift+S` | [Save As](file-save-as.md) |
| Save All | `F_FILESAVEALL` | None | [Save All](file-save-all.md) |
| Save & Close | `F_FILESAVECLOSE` | None | [Save & Close](file-save-close.md) |
| Close | `F_WINCLOSE` | None | [Close](file-win-close.md) |
| Close and Open Untitled | `F_FILECLOSE` | None | [Close and Open Untitled](file-close.md) |
| Close and Open... | `F_FILECLOSE_OPEN` | `Ctrl+Shift+F4` | [Close and Open](file-close-open.md) |
| Re-Open with Encoding (submenu) | `F_FILE_REOPEN` and 9 more, one for each encoding | Depends on the encoding: `Ctrl+Alt+F7` to `Ctrl+Alt+F12`, or none | [Re-Open](file-reopen.md) |
| Print... | `F_PRINT` | `Ctrl+P` | [Print](file-print.md) |
| Print Preview | `F_PRINT_PREVIEW` | `Ctrl+Shift+P` | [Print Preview](file-print-preview.md) |
| Page Setup... | `F_PRINT_PAGESETUP` | `Ctrl+Alt+P` | [Page Setup](file-print-pagesetup.md) |
| File Properties | `F_PROPERTY_FILE` | `Alt+Enter` | [File Properties](file-property.md) |
| Open with Default Program | `F_BROWSE` | `Ctrl+B` | [Open with Default Program](file-browse.md) |
| Recently Used Files | `F_FILE_USED_RECENTLY` (list in the menu) | None | [Recently Used Files](file-recent-files.md) |
| Recently Used Folders | `F_FOLDER_USED_RECENTLY` (list in the menu) | None | [Recently Used Folders](file-recent-folders.md) |
| Close Group | `F_GROUPCLOSE` | None | [Close Group](file-groupclose.md) |
| Quit All Editors | `F_EXITALLEDITORS` | `Alt+Shift+F4` | [Quit All Editors](file-exit-all-editors.md) |
| Exit MATSU Editor Completely | `F_EXITALL` | `Ctrl+Alt+F4` | [Exit MATSU Editor Completely](file-exit-all.md) |

- The default keys are the default assignment of SAKURA Editor. If you have changed the key assignment, your keys can differ
- The function names are the same as in SAKURA Editor. The names to call from a macro are on each page
- The items of the **Re-Open with Encoding** submenu behave in the same way, so they share one page
- `FileSaveAs` (saves without a dialog) and `FileOpen` (opens a given file) can be used only from macros. They are described in the macro sections of [Save](file-save.md) and [Open](file-open.md)

## Closing a document with unsaved changes

Most functions that close a document first ask "Save before closing?" when the document has changes. There are three answers.

- **Save(Y)**: saves the document, then closes it. If the save is stopped on the way, the document is not closed
- **Don't save(N)**: discards the changes and closes the document
- **Cancel**: the document is not closed. A function that closes several documents stops there

When **Do not ask to save when exiting** on the **File** page of **Common Settings** is on, closing the last window and exiting the whole program do not ask about documents whose latest content is kept in a copy. Those documents come back at the next start.

Nothing can be closed while Grep is running. The window shows "Grep is running."

There are two special cases. A document whose text is unchanged, but whose encoding or BOM was changed, is asked about with a different message that says so. A window with Grep results is asked about only when **Confirm saving when closing Grep results** in **Common Settings** is on, and then even when it has no changes.
