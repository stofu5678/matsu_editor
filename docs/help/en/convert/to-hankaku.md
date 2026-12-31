<!-- ja: 9ac696602f6b6cff -->
# Full-Width → Half-Width

Makes every character half-width that can be half-width.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Full-Width → Half-Width** |
| Function name | `F_TOHANKAKU` |
| Macro | `ToHankaku` |
| Default key | `Ctrl+F8` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

These characters become half-width:

- Full-width letters, digits and symbols (for the pairs, see "Table of symbols" in [Full-Width Alphanumeric → Half-Width Alphanumeric](to-hankaku-eisu.md))
- Hiragana and katakana (Japanese syllable letters). Hiragana become half-width katakana
- The kana symbols (`。` `、` `「` `」` `・` `ー` `゛` `゜`)

A character with a voiced or semi-voiced sound mark becomes 2 characters (the character and `ﾞ` or `ﾟ`). For this reason, the number of characters can go up.

These characters have no half-width form and do not change: `ゝ` `ゞ` `ゟ`, and the unassigned `U+3097` and `U+3098`.

## Example

```text
ＡＢ１　ガひ   ->   AB1 ｶﾞﾋ
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
