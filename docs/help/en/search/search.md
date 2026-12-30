<!-- ja: a1db902a6b341228 -->
<!-- not a name: 該当行マーク -->
# Find

Opens the panel where you enter the text to find.

- Menu: Search → Find...
- Default key: `Ctrl+F`
- Macro: `SearchDialog` (function name `F_SEARCH_DIALOG`)

## Opening the panel

When the panel opens, the initial value of the input field is decided as follows.

1. If text is selected, its first line (of a long selection, a part from its start)
2. If nothing is selected, the word at the cursor. This is only when **Use word at cursor as default search text** on the **Search** page of **Common Settings** is on (on by default)
3. If there is neither, the latest search text of another window

The options are taken over from the latest search.

## Options

| Item | Meaning |
|---|---|
| Match Whole Word | Finds only matches that are words of their own. It cannot be used when **Regex** is on (it is grayed out) |
| Case Sensitive | When it is on, upper case and lower case are treated as different characters |
| Regex | Reads the search text as a regex |
| Display a message if not found | When nothing is found, shows a message box in addition to the status bar (on by default) |
| Restart search from beginning(end) | When nothing is found up to the end of the document, goes on from the other end (off by default) |
| Automatically close the search dialog | Closes the panel when a match is found (on by default). It is written to `bAutoCloseDlgFind` in `matsu.ini` when you search and is kept for the next start |

## Buttons

| Button | Behavior |
|---|---|
| Search Up | Searches backward from the cursor. When the search text is empty, a message box says "Please supply a search term first." |
| Search Down | Searches forward from the cursor |
| Bookmark | Sets a bookmark on every line with a match ([Bookmark](bookmark.md)). When the search text is empty, nothing happens |
| Close | Closes the panel |

`Esc` closes the panel too. You can also go on searching with `F3` and `Shift+F3` inside the panel.

A letter like `(D)` after the name of a control is its access key, used together with `Alt`. Hold down `Alt` and press the letter to press the button or switch the check box. Access keys also work while you are in an input field, and the letter is not typed. The letter of a grayed out control does nothing. **Bookmark** is `Alt+B` (as in SAKURA Editor). The input field for the search text has a history, which the ▼ button opens.

The match that is found is selected, and the cursor is placed at its start. When **Restart search from beginning(end)** made the search go on from the other end, the status bar shows "▼Restarted search from top" or "▲Restarted search from bottom".

When the regex is not valid, a message box gives the reason, and nothing is searched.

## Differences from SAKURA Editor

- **Next** and **Prev** take over the search conditions of other views when **Use search conditions of other views in Search Up/Down** on the **Search** page of **Common Settings** is on (on by default). The item that chooses a regex library has no meaning, because MATSU Editor uses its own implementation (`docs/sakura-gaps.md`).
