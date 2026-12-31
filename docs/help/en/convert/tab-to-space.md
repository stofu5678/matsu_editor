<!-- ja: 3e9a2bb17d3435f0 -->
# TAB→Spaces

Turns the tabs in the selected text into spaces.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **TAB→Spaces** |
| Function name | `F_TABTOSPACE` |
| Macro | `TABToSPACE` |
| Default key | `Ctrl+Alt+F5` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

A tab becomes the spaces up to the next tab stop.

- The distance between tab stops is the tab width of the layout on the screen
- Counting starts at the column where the selection starts. From the second line on, it starts at column 0
- A full-width character (such as a Japanese one) counts as 2 columns, any other character as 1
- Line breaks (CR, LF, CRLF) stay as they are

## Examples (when the tab width is 4)

```text
a<TAB>b          ->   a   b     (3 spaces)
ab<TAB>c         ->   ab  c     (2 spaces)
```

## Differences from SAKURA Editor

- The width of full-width characters is an approximation based on the kind of the character, not on the font. SAKURA Editor asks the font, so in rare cases the columns of a character do not match (`char_width` in `crates/matsu-commands/src/convert/tabs.rs`).
