<!-- ja: a846286de293bb5b -->
# Incremental Search

Searches again each time you type a character, without opening a panel.

- Menu: Search → Incremental Search
- Default key: none (run it from the menu or with a key assignment)
- Macro: none

## Functions

| Function | Function name | Search |
|---|---|---|
| Incremental Search Forward | `F_ISEARCH_NEXT` | Text, forward |
| Incremental Search Backward | `F_ISEARCH_PREV` | Text, backward |
| Regex Incremental Search Forward | `F_ISEARCH_REGEXP_NEXT` | Regex, forward |
| Regex Incremental Search Backward | `F_ISEARCH_REGEXP_PREV` | Regex, backward |
| MIGEMO Incremental Search Forward | `F_ISEARCH_MIGEMO_NEXT` | Migemo, forward |
| MIGEMO Incremental Search Backward | `F_ISEARCH_MIGEMO_PREV` | Migemo, backward |

The two MIGEMO functions pass the letters you type (romaji, Japanese in Latin letters) to the Migemo library and search with the regex that it returns. The library and its dictionary do not come with MATSU Editor. You set their places in **migemo settings** on the [Support](../common-settings/page-support.md) page. When the library or the dictionary cannot be used, the mode does not start, and the status bar shows "MIGEMO.DLL cannot be loaded, or was not found." (library) or "MIGEMO is not available." (dictionary).

## How to use it

1. Start it from the menu. The status bar shows `I-Search:` (`[RegExp] I-Search:` for regex, `[Migemo] I-Search:` for Migemo, `I-Search Backward:` for backward).
2. Type characters. Each one is added to the search text, and the search starts again from the current match.
3. When there is no match, " (No Matches)" is added after the text in the status bar.
4. Run the same function again to move to the next match (run the forward or the backward one to change the direction). If you run it again when nothing was found, the search starts again from the other end of the document.
5. `Backspace` returns to the state before (the text and the selection).
6. Anything other than typing characters and `Backspace` (moving the cursor, editing, another command and so on) ends the mode.

## Details

- During the mode, upper case and lower case are not distinguished. In the text search, matching whole words is off too.
- When the mode starts, the selection is cleared.
- `Tab` and `Space` are added to the search text and not typed into the document. Characters confirmed in the IME are added too.
- After the mode ends, the search text and the options remain, so you can go on searching with `F3`. If you ended the mode without searching for even one character, no search text is kept from it.
- The search start position is the position where the mode first started ([Jump to Initial Search Start Position](search-start-pos.md)).
- When the regex is not valid, no message box appears, and it is treated as not found.
- `Backspace` can go back about 256 steps at most. When this is full, the oldest 100 steps are dropped.

## Differences from SAKURA Editor

- Characters that are still being composed in the IME do not appear on the screen during the mode. Only confirmed characters are added to the search text.
- The mouse pointer does not change to a shape for incremental search.
- When the Migemo library cannot be used, SAKURA Editor plays a warning sound. MATSU Editor only shows it in the status bar.
- Only the Migemo dictionaries in the `utf-8` folder are used (SAKURA Editor also uses those in the `cp932` folder).
