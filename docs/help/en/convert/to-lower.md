<!-- ja: 672872768c71ea72 -->
# Lower Case

Turns the upper case letters in the selected text into lower case.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Lower Case** |
| Function name | `F_TOLOWER` |
| Macro | `ToLower` |
| Default key | `Ctrl+F6`, `Ctrl+Alt+L` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

Upper case letters in these ranges become the corresponding lower case letters:

- ASCII letters (`A` to `Z`) and full-width letters (`Ａ` to `Ｚ`)
- Greek and Cyrillic letters
- Extended Latin letters (`À` to `Þ` of Latin-1 Supplement, except `×`, and Latin Extended-A, Extended-B and Extended Additional)

Characters outside these ranges stay as they are. Among them are `ß` and the characters outside the BMP (such as Deseret letters). The conversion does not change the number of characters.

The case mapping table of Unicode is not used. For this reason, the results for some characters differ from those of standard libraries and other editors. For example, `İ` with a dot becomes `i`.

## Example

```text
ABC xyz ＡＢＣ ０   ->   abc xyz ａｂｃ ０
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
