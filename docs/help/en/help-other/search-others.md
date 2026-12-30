<!-- ja: 48b6ce87f9496e5d -->
# Running a Replace, the Search Box, and Other Search Functions

These are the search functions that are not in the menus.

| Function name | Shown name | Key | Macro (arguments) | Recorded in key macros |
|---|---|---|---|---|
| `F_REPLACE` | Replace | None | `Replace(before, after, flags)` | Yes |
| `F_REPLACE_ALL` | Replace All | None | `ReplaceAll(before, after, flags)` | Yes |
| `F_SEARCH_BOX` | Search (Box) | None | None | |

These functions are not in the menus either. They have pages in the chapter "Commands: Search".

| Function name | Page |
|---|---|
| `F_GREP` | Grep |
| `F_GREP_REPLACE` | Grep Replace |
| `F_JUMP` | Jump to Line |
| `F_OUTLINE_TOGGLE` | Outline Analysis |
| `F_TAGJUMP_LIST` | Tag Jump by Keyword |
| `F_TAGJUMP_CLOSE` | Tag Jump |
| `F_BOOKMARK_PATTERN` | Bookmark |
| `F_DIFF` | DIFF Differences |

## Replace

`F_REPLACE`: does the same as the **Replace** button of the replace panel. With the current search settings, it replaces the match in the selection (or at the cursor if there is no selection) and selects the next match.

- When there is no next match, it ends after the replacement and a message box shows "Replaced all occurrences to end of file."
- When there is no text to find yet, it opens the replace panel.
- When the regex is not correct, a message box tells you and nothing is done.

With arguments, a macro can run it with a given text to find, a replacement and options.

- Without arguments, it uses the settings of the panel.
- When the text to find is empty, or the replacement is missing, the macro stops with an error.
- The flag `0x40` (replace with the contents of the clipboard) cannot be used yet. It gives an error.

`F_REPLACE_ALL`: does the same as the **Replace All** button of the replace panel. It replaces all matches. All of it is one step of **Undo**.

- The rules for the arguments are the same as for `F_REPLACE`.
- Without arguments, and when there is no text to find yet, it opens the replace panel.

For the items of the panel and the values of the flags, see the page "Replace" in the chapter "Commands: Search".

## Search (Box)

`F_SEARCH_BOX`: moves the focus to the search box of the toolbar.

- It works only when the toolbar is shown and has the search box. If not, nothing happens.
- It has no macro name. Run it from a key assignment or the custom menu.
