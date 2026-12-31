<!-- ja: 18d0626202190831 -->
# Support Functions

These are the functions for Input Completion, Keyword Help, the help, the Command List and About MATSU Editor.

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Complete` | None | None | Input Completion. Shows the words of the document that start with the word before the cursor as candidates. If there is one candidate, it is filled in at once. If there is none, it only says so. | No | None recorded |
| `ToggleKeyHelpSearch` | Integer (0 switch, 1 on, 2 off) | None | Sets whether the word at the cursor is looked up in Keyword Help | No | It works for all windows. It is not written to the settings file. Numbers other than 0 to 2 do nothing. |
| `HelpContents` | None | None | Shows the contents of the help | No | Opens the start page of the help that comes with the program in the browser. If the program has no help with it, opens the same help on the web (made from `docs` of the project). |
| `HelpSearch` | None | None | Opens the help for searching by keyword | No | Opens the one-page version of the help that comes with the program, where you search with the find function of the browser. If the program has no such page with it, opens the search page of the help on the web, with the selection or the word at the cursor. |
| `CommandList` | None | None | Shows the Command List as a menu by groups. The function that you choose runs. | No | None recorded |
| `ExtHelp1` | None | None | Opens the external help file at the word at the cursor (or at the selection if there is one) | No | The file is the one of the document type, or if there is none, the one on the **Support** page of Common Settings. If there is neither, it asks whether to set one. On macOS and Linux, an HTML Help file cannot be opened at a word: the file is opened in the default way of the OS, and a message says that the word could not be looked up. |
| `ExtHtmlHelp` | String (file, optional), string (keyword, optional) | None | Opens the external HTML Help file at a word | No | If the file is omitted, the one in the settings is used. If the keyword is omitted, the word at the cursor (or the selection if there is one) is used. An empty string is the same as omitting it. On macOS and Linux, the file cannot be opened at a word: it is opened in the default way of the OS, and a message says that the word could not be looked up. |
| `About` | None | None | Shows the About MATSU Editor dialog, with the name, the version, the license and the repository | No | None recorded |
