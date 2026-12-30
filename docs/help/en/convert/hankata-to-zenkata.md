<!-- ja: 6efc9d7d1c2656cb -->
# Half-Width Katakana → Full-Width Katakana

Turns half-width katakana (Japanese syllable letters) into full-width katakana.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Half-Width Katakana → Full-Width Katakana** |
| Function name | `F_HANKATATOZENKATA` |
| Macro | `HanKataToZenKata` |
| Default key | `Ctrl+F11` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

- Half-width katakana and `ｰ`, `ﾞ` `ﾟ`, `｡` `､` `｢` `｣` `･` become full-width
- When a character is followed by `ﾞ` or `ﾟ` (the voiced and the semi-voiced sound mark) and there is a combined character, the two become one character (`ｶﾞ` becomes `ガ`). The number of characters can go down
- A sound mark that cannot be combined becomes `゛` or `゜`
- Full-width characters, letters and digits do not change

## Example

```text
ｶﾞｱ ab ひ   ->   ガア ab ひ
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
