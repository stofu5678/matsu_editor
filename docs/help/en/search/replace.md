<!-- ja: aacadcb687c110e8 -->
<!-- not a name: 該当行マーク, 選択範囲 -->
# Replace

Opens the panel where you enter the text to find and the text to replace it with.

- Menu: Search → Replace...
- Default key: `Ctrl+R`
- Macro: `ReplaceDialog` (function name `F_REPLACE_DIALOG`). The macros that replace without the panel are `Replace(find, replacement, flags)` and `ReplaceAll(find, replacement, flags)`

## Panel

The panel has the same options as [Find](search.md) (whole words, case, regex, the message when nothing is found, and restarting from the beginning or the end) and the following ones. The initial value of the input field is decided in the same way too.

| Item | Meaning |
|---|---|
| Find what / Replace with | The text to find and the text to replace it with. Each has a history |
| Replacement Method: Overwrite | Replaces the match with the replacement text |
| Replacement Method: Insert before | Keeps the match and inserts the replacement text before it |
| Replacement Method: Insert after | Keeps the match and inserts the replacement text after it |
| Replacement Method: Delete whole line | Deletes the whole line with the match. The replacement text is not used |
| Scope: Selected text / Whole Document | Replace All works only inside the selection when you choose **Selected text** and text is really selected. When nothing is selected, the whole document is replaced even with **Selected text** |
| Automatically close dialog | Closes the panel when **Replace All** is done (on by default). The panel does not close after Replace or a search. This setting is separate from **Automatically close the search dialog** of Find. It is written to `matsu.ini` when you replace and is kept for the next start (the key is `bAutoCloseDlgReplace`, as in SAKURA Editor) |
| 'Replace All' repeats Replace | After each replacement, looks for the next match in the document as it is then, from the end of the replaced text. The result can differ from replacing everything at once, because the text around has changed (the text that was put in is not replaced again). It can be selected only when **Regex** is on |

## Buttons

| Button | Behavior |
|---|---|
| Search Up / Search Down | Finds and selects the previous (next) match without replacing |
| Replace | Replaces the match that is selected (or at the cursor) and selects the next one. When there is no next match, a message box says "Replaced all occurrences to end of file." |
| Replace All | Replaces all matches in the scope. This is one undo step as a whole. At the end, a message box says "Replaced N occurrences." |
| Bookmark | Sets a bookmark on the lines with a match |
| Close | Closes the panel |

A letter like `(R)` after the name of a control is its access key, used together with `Alt`. Hold down `Alt` and press the letter to press the button, switch the check box or select the choice (the replacement method and the scope). The letters of **Find what(N)** and **Replace with(P)** move to the input field. Access keys also work while you are in an input field, and the letter is not typed. The letter of a grayed out control does nothing. **Automatically close dialog** is `Alt+L`, **Bookmark** is `Alt+B`, and **'Replace All' repeats Replace** is `Alt+I` (as in SAKURA Editor).

In View Mode (when editing is not allowed), **Replace...** in the menu and the replace functions are grayed out and cannot be used.

When the text to find is empty, a message box says "Please supply the text to replace first.", and nothing happens. The replace panel does not close after **Replace**. After **Replace All** it closes when **Automatically close dialog** is on (on by default).

When you replace with a regex, the replacement text can refer to parts of the match (such as `$1`). How to write this is explained in the chapter "Specifications and Regex". When the replacement text has a form that cannot be used (a `\` at the end), a message box says so, as with a regex that is not valid.

## Flags of the macros

The flags of `Replace` and `ReplaceAll` are those in the table of [Find Next and Find Previous](search-next-prev.md) and the following values.

| Value | Meaning |
|---|---|
| 0x040 | (Replace) Replaces with the content of the clipboard. It cannot be used from a macro yet (it is an error) |
| 0x080 | (Replace All) Only inside the selection |
| 0x100 / 0x200 | (Replace) Inserts before / after the match |
| 0x400 | (Replace All) Repeats the replacement |
