<!-- ja: a5ce5ab079be52cf -->
# Half-Width Katakana → Full-Width Hiragana

Turns half-width katakana into full-width hiragana (katakana and hiragana are the two sets of Japanese syllable letters).

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Half-Width Katakana → Full-Width Hiragana** |
| Function name | `F_HANKATATOZENHIRA` |
| Macro | `HanKataToZenHira` |
| Default key | `Ctrl+F12` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

- The text is read in the same way as in [Half-Width Katakana → Full-Width Katakana](hankata-to-zenkata.md) and made full-width, and then turned into hiragana
- Katakana that were full-width from the start stay katakana
- `ﾜ` and `ｦ` are not combined with a voiced sound mark that follows them. The mark becomes a separate `゛`. `ﾜﾞ` becomes `わ゛`
- Full-width characters, letters and digits do not change

## Example

```text
ｶﾞｱ ab カ   ->   があ ab カ
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
