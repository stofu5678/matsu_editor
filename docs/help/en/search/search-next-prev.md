<!-- ja: 3bec3fba107421f8 -->
# Find Next and Find Previous

Finds and selects the next match after (or before) the cursor with the latest search conditions.

- Menu: Search → Next / Prev
- Default key: `F3` (Next), `Shift+F3` (Prev)
- Macro: `SearchNext(text, flags)`, `SearchPrev(text, flags)` (function names `F_SEARCH_NEXT`, `F_SEARCH_PREV`)

## Behavior

- **Next** and **Prev** in the menu are grayed out while there is no search text yet. If you use the key (`F3`), the panel opens.
- While there is no search text yet, the panel of [Find](search.md) opens.
- When there is a selection, it is cleared before the search. Next moves the cursor to the end of the selection, and Prev to its start. This means that no selection is left when nothing is found. A macro can check whether something was found by whether text is selected.
- When a match is found, it is selected, and the cursor is placed at its start.
- When the cursor is on a match of length 0 (such as the regex `^`), Next moves one character forward before it searches.
- While the selection is locked (it is being extended with `BeginSelect` or a similar function), the selection is not cleared, and the text from its starting point to the match is selected.
- When nothing is found, the status bar shows "▽Not Found" ("△" for Prev). When the option **Display a message if not found** is on, a message box appears too.
- When **Restart search from beginning(end)** is on, the search goes on from the other side at the end of the document.

## Arguments of the macros

When you pass a text and flags to `SearchNext` and `SearchPrev`, they set these conditions and then search. Without arguments, they use the conditions that the window remembers. The flags are the sum of the following values.

| Value | Meaning |
|---|---|
| 0x001 | Whole words |
| 0x002 | Case sensitive |
| 0x004 | Regex |
| 0x008 | Tells you when nothing is found |
| 0x010 | Closes the search panel |
| 0x020 | Restarts from the beginning (end) |
| 0x800 | Does not add the text to the history |
| 0x1000 | Restores the previous conditions after the call |

While a macro runs, there is nobody to answer a message box, so the "Not found" box does not appear without 0x008. 0x008, 0x010 and 0x020 are set at each call and become 0 when they are not given.
