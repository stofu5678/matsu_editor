<!-- ja: 10bd6cae88b84064 -->
# Jump to Initial Search Start Position

Returns to the cursor position where the latest search started.

- Menu: Search → Jump to Initial Search Start Position
- Default key: `Ctrl+Shift+F3`
- Macro: `SearchStartPos` (function name `F_JUMP_SRCHSTARTPOS`)

## Behavior

- The cursor position at the time when the search panel or the replace panel was opened is remembered as the search start position once you search or replace in the panel. A search in the search box of the toolbar remembers the cursor position of that time too. This command moves the cursor there. The selection is cleared.
- In the incremental search, the search start position is where the mode first started.
- While there is no search start position yet, the menu item is grayed out. If you use the key, the status bar shows "No search has started yet", and nothing moves.
