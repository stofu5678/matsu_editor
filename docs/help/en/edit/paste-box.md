<!-- ja: 6f06e7d068298853 -->
# Paste Box

Pastes the text of the clipboard as a box (a rectangular range).

## How to run it

- Menu: Edit → Paste Box
- Key: `Shift+F9`
- Macro: `PasteBox(option)`
- Function name: `F_PASTEBOX`

## Behavior

- The first line of the text goes to the cursor, the second line to the same display column in the line below, and so on.
- Lines that are too short are first filled with spaces up to the column.
- Text that was not copied with a box selection is also inserted as a box.
- When the clipboard has no text, the warning sound is played.

## Related pages

[Paste](paste.md), [Box Selection](box-select.md)
