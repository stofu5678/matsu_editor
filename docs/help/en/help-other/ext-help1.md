<!-- ja: d81e4258914c37df -->
# External Help 1

Opens a help file that you have set, at the word at the cursor.

- Function name: `F_EXTHELP1`
- Menu: Help → External Help 1
- Default key: `Ctrl+F1`
- Macro: `ExtHelp1()` (no arguments; not recorded in key macros)

## The file that is used

The first of these that is not empty is used.

1. **External Help Settings** on the **Support** page of **File Type Settings** for the type of the document
2. **External Help Settings** on the **Support** page of **Common Settings** (`szExtHelp` in `matsu.ini`)

When both are empty, you are asked "External Help 1 is not set. Set it now?"

- **Yes(Y)**: opens **Common Settings** at the **Support** page, and this function ends. After you set the file, run this function again.
- **No(N)** and **Cancel**: do nothing.

When the file name is a relative path, the file is looked for first in the folder of `matsu.ini`. If it is not there, it is looked for in the folder of the program file of MATSU Editor. If it is in neither, it is treated as a file in the folder of `matsu.ini`.

## How it opens

The word to look up is the first line of the selection, if there is one. If not, it is the word at the cursor. If there is neither, the file opens without a word.

| Extension of the file | Behavior |
|---|---|
| `.chm` `.chi` `.col` (upper and lower case are the same) | Opens as HTML Help and looks up the word |
| Others (such as `.hlp`) | Opens the file with the application that the OS has for it. The word is not passed |

A word can be looked up in HTML Help only on Windows. On other systems, the file is opened with the application of the OS, and the status bar shows "The help cannot be searched for a keyword on this system, so the file was opened". When the lookup fails on Windows, the file is opened and this message is shown in the same way.

The setting **Don't open multiple viewers** (`bHtmlHelpIsSingle`) is not used now. The windows of MATSU Editor are one process, so there is only one help viewer.

## Difference from External HTML Help

[External HTML Help](ext-html-help.md) does not look at the extension and always looks up the word as HTML Help. Its default key is `F1`.
