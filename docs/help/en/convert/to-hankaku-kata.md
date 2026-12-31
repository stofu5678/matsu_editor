<!-- ja: 6a9ca48b08b0762d -->
# Full-Width Katakana → Half-Width Katakana

Turns full-width katakana (Japanese syllable letters) into half-width katakana.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Full-Width Katakana → Half-Width Katakana** |
| Function name | `F_TOHANKATA` |
| Macro | `ToHankata` |
| Default key | None |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

- Full-width katakana and the kana symbols (`。` `、` `「` `」` `・`, `ー`, `゛` `゜`) become half-width
- A character with a voiced or semi-voiced sound mark becomes 2 characters (the character and `ﾞ` or `ﾟ`). The number of characters goes up
- `ー` (the long vowel mark) becomes half-width (`ｰ`) only when the character before it was converted as katakana (including one with a sound mark). Otherwise it stays as it is
- A separate voiced or semi-voiced sound mark (`゛` `゜`) becomes half-width (`ﾞ` `ﾟ`) only when the character before it is an ordinary katakana without a sound mark. `ガ゛` becomes `ｶﾞ゛`, not `ｶﾞﾞ`
- Hiragana, letters and digits do not change
- `ヰ` `ヱ` `ヮ` `ヵ` `ヶ` have no half-width forms of their own, so they become `ｲ` `ｴ` `ﾜ` `ｶ` `ｹ`. The reverse conversion does not bring them back

## Example

```text
ガー。ひ   ->   ｶﾞｰ｡ひ
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
