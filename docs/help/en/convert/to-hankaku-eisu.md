<!-- ja: 4a226282cdc24a78 -->
# Full-Width Alphanumeric → Half-Width Alphanumeric

Turns full-width letters, digits and symbols into half-width ones.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Full-Width Alphanumeric → Half-Width Alphanumeric** |
| Function name | `F_TOHANEI` |
| Macro | `ToHanEi` |
| Default key | None |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

Full-width letters, digits and symbols become half-width. A full-width space becomes a half-width space. Full-width katakana and half-width katakana (Japanese syllable letters) stay as they are. The number of characters does not change.


## Table of symbols

In the conversions of letters and digits, the symbols are treated as the following pairs. The half-width and the full-width symbols are listed in the same order.

```text
Half-width:  (space) , . + - * / % = | & ^ \ @ ; : " ` ' < > ( ) { } [ ] ! ? # $ ~ _
Full-width:  (full-width space) ， ． ＋ － ＊ ／ ％ ＝ ｜ ＆ ＾ ￥ ＠ ； ： ” ‘ ’ ＜ ＞ （ ） ｛ ｝ ［ ］ ！ ？ ＃ ＄ ￣ ＿
```

Symbols that are not in the table (such as `〜`) do not change.

## Example

```text
Ａｚ０　！ｱ   ->   Az0 !ｱ
```

## Note

To make hiragana and katakana half-width too, use [Full-Width → Half-Width](to-hankaku.md).

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
