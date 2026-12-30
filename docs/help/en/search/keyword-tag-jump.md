<!-- ja: 1e58d38298fba8e8 -->
# Tag Jump by Keyword

Looks for tags in the tag files by a keyword that you enter, and moves to the one you choose from the list.

- Menu: Search → Tag Jump by Keyword...
- Default key: none
- Macro: `KeywordTagJump(keyword)` (function name `F_TAGJUMP_KEYWORD`; the keyword is optional and becomes the initial value of the input field). The function name `F_TAGJUMP_LIST`, which opens the tag jump list, does the same (it is not in the menu)

In a document without a name, the current folder of the program is taken as the folder of the document, and the tag files are looked for from there (in a window with Grep results the function does not work, and "Tag Jump is not possible" is shown). Without a keyword argument, the initial value of the input field is the keyword used last.

## Panel

The panel is the list of candidates of [Direct Tag Jump](direct-tag-jump.md) with a field for the keyword and two check boxes.

| Item | Meaning |
|---|---|
| Keyword | The word to look for. The list is updated 0.7 seconds after the last key you type (0.05 seconds right after the panel opens or a check box is switched) |
| Case Insensitive | Does not distinguish upper case and lower case (ASCII letters only) |
| Match inside string | The keyword also matches in the middle of the name of a tag |

The list is read as in Direct Tag Jump, and `Enter`, a double-click, **Jump** and `Esc` work as there. The two check boxes and the recent keywords are remembered. **Search Tag file by Keyword** on the **Search** page of **Common Settings** sets whether one tag file after another is searched (the default is **Search next file**; there is also **If exact match, don't search next file**).

## Access keys

A letter like `(K)` after the name of a control is its access key, used together with `Alt`. **Keyword(K)** moves to the input field, **Case Insensitive(F)** and **Match inside string(A)** are switched, and **Previous(P)**, **Next(N)**, **Jump(J)** and **Cancel(X)** are pressed. Access keys also work while you are in the input field, and the letter is not typed. The letter of a button that cannot be used does nothing.
