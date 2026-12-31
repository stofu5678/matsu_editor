<!-- ja: cb39301abeee7910 -->
# Half-Width + Katakana → Full-Width/Hiragana

Turns every character that can be full-width hiragana (Japanese syllable letters) into full-width hiragana, and letters and digits into full-width ones.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Half-Width + Katakana → Full-Width/Hiragana** |
| Function name | `F_TOZENKAKUHIRA` |
| Macro | `ToZenHira` |
| Default key | `Ctrl+F10` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

The text is converted in this order:

1. Half-width katakana become full-width katakana
2. Full-width katakana become hiragana (`ァ` to `ヴ`, `ヽ`, `ヾ`). `ヵ` and `ヶ` stay as they are
3. Half-width letters, digits and symbols become full-width. A space becomes a full-width space ([Table of symbols](to-hankaku-eisu.md))

## Example

```text
ｶﾞ ヒ a   ->   が　ひ　ａ
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
