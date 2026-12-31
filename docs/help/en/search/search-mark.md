<!-- ja: 85a8566cc54511cd -->
# Toggle Search Marker

Turns the search markers, which show the text you searched for in color, on and off.

- Menu: Search → Toggle Search Marker
- Default key: `Ctrl+F3`
- Macro: `SearchClearMark` (function name `F_SEARCH_CLEARMARK`)

## Behavior

- When text is selected: The selected text becomes the search text (even if several lines are selected, only the first line is used; of a box selection, the characters of its top line within the width of the box), and all matches in the document are marked. The search text remains, so you can go on to the next match with `F3` (this also uses the text of that first line).
- When nothing is selected: The markers are removed.
- A search sets the markers automatically. The incremental search removes the markers when the mode starts, and sets them again each time you type a character and it searches.
- In a search for whole words, when the search text has several words separated by spaces, each word gets one of the colors of the search text in turn (those that are shown, of the 5 colors in the color settings). In all other cases, the first color is used.
- Lines of more than 64 KiB are not marked.
