<!-- ja: a549961c54e7a61d -->
# Half-Width + Hiragana → Full-Width/Katakana

Turns every character that can be full-width katakana (Japanese syllable letters) into full-width katakana, and letters and digits into full-width ones.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Half-Width + Hiragana → Full-Width/Katakana** |
| Function name | `F_TOZENKAKUKATA` |
| Macro | `ToZenKata` |
| Default key | `Ctrl+F9` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

The text is converted in this order:

1. Half-width katakana become full-width katakana. A voiced or semi-voiced sound mark is combined with the character before it into one character
2. Hiragana become katakana (`ぁ` to `ゖ`, `ゝ`, `ゞ`)
3. Half-width letters, digits and symbols become full-width. A space becomes a full-width space ([Table of symbols](to-hankaku-eisu.md))

## Example

```text
ｶﾞ ひ a   ->   ガ　ヒ　ａ
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
