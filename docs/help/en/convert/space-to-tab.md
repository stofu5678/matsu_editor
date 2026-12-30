<!-- ja: dfec498acb9517c1 -->
# Spaces→TAB

Replaces runs of spaces in the selected text with tabs.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Spaces→TAB** |
| Function name | `F_SPACETOTAB` |
| Macro | `SPACEToTAB` |
| Default key | `Ctrl+Alt+Shift+F5` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

In a run of spaces and tabs, the part that reaches a tab stop becomes tabs, and the rest becomes spaces.

- The distance between tab stops and the column where counting starts are the same as in [TAB→Spaces](tab-to-space.md)
- A space of only one column between two characters stays a space
- Spaces that do not reach a tab stop stay as they are
- Line breaks stay as they are

## Examples (when the tab width is 4)

```text
(4 spaces)x       ->   <TAB>x
a b(2 spaces)c    ->   a b<TAB> c
```

## Differences from SAKURA Editor

- The approximation of the width of full-width characters, and with it the differences in tab widths, are the same as in [TAB→Spaces](tab-to-space.md).
