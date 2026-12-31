<!-- ja: 603d6d3fd68fc124 -->
# Half-Width Alphanumeric → Full-Width Alphanumeric

Turns half-width letters, digits and symbols into full-width ones.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Half-Width Alphanumeric → Full-Width Alphanumeric** |
| Function name | `F_TOZENEI` |
| Macro | `ToZenEi` |
| Default key | None |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

Half-width letters, digits and symbols become full-width. A space becomes a full-width space. Half-width katakana (Japanese syllable letters) stay as they are. The number of characters does not change.


## Table of symbols

In the conversions of letters and digits, the symbols are treated as the following pairs. The half-width and the full-width symbols are listed in the same order.

```text
Half-width:  (space) , . + - * / % = | & ^ \ @ ; : " ` ' < > ( ) { } [ ] ! ? # $ ~ _
Full-width:  (full-width space) ， ． ＋ － ＊ ／ ％ ＝ ｜ ＆ ＾ ￥ ＠ ； ： ” ‘ ’ ＜ ＞ （ ） ｛ ｝ ［ ］ ！ ？ ＃ ＄ ￣ ＿
```

Symbols that are not in the table (such as `〜`) do not change.

## Example

```text
Az0 !ｱ   ->   Ａｚ０　！ｱ
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
