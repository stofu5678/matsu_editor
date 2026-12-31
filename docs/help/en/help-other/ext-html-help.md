<!-- ja: 6ef874fe45ffd0b3 -->
# External HTML Help

Opens an HTML Help file that you have set and looks up a word in it.

- Function name: `F_EXTHTMLHELP`
- Menu: Help → External HTML Help
- Default key: `F1`
- Macro: `ExtHtmlHelp(file, word)` (not recorded in key macros)

## Arguments (macro)

| Argument | Meaning |
|---|---|
| file | The HTML Help file to open. When it is omitted or empty, the file given in the settings is used |
| word | The word to look up. When it is omitted or empty, the first line of the selection is used, or the word at the cursor if there is no selection |

When you run the function from a menu or a key, there are no arguments. The file is the one given in the settings, and the word comes from the document.

## The file that is used

When there is no file argument, the first of these that is not empty is used.

1. **External HTML Help Settings** on the **Support** page of **File Type Settings** for the type of the document
2. **External HTML Help Settings** on the **Support** page of **Common Settings** (`szExtHtmlHelp` in `matsu.ini`)

When both are empty, you are asked "External HTML Help is not set. Set it now?" **Yes(Y)** opens **Common Settings** at the **Support** page, and this function ends. After you set the file, run the function again. **No(N)** and **Cancel** do nothing.

A file with a relative path is looked for in the folder of `matsu.ini` and then in the folder of the program file.

## How it opens

- The extension of the file is not looked at. The word is looked up in any file as HTML Help.
- A word that is taken from the document has up to 259 characters.
- A word can be looked up only on Windows. On other systems, and when the lookup fails, the file is opened with the application of the OS, and the status bar shows "The help cannot be searched for a keyword on this system, so the file was opened".
- The setting **Don't open multiple viewers** (`bHtmlHelpIsSingle`) is not used now. There is always only one viewer.

[External Help 1](ext-help1.md) behaves differently depending on the extension of the file.
