<!-- ja: ba924eb1352f3340 -->
# Upper Case

Turns the lower case letters in the selected text into upper case.

## How to run it

| Item | Description |
|---|---|
| Menu | **Convert** → **Upper Case** |
| Function name | `F_TOUPPER` |
| Macro | `ToUpper` |
| Default key | `Ctrl+F7`, `Ctrl+Alt+Shift+L` |
| Key macro | Recorded |

The function works on the selected text. When nothing is selected, the menu item is grayed out, and running the function does nothing. For the other common behavior (what stays selected, box selection, View Mode, undo), see [Common behavior](index.md#common-behavior).

## Behavior

Lower case letters in the same ranges as in [Lower Case](to-lower.md) become the corresponding upper case letters. Characters outside these ranges and the number of characters do not change.

- `ß` stays as it is.
- `ÿ` becomes `Ÿ`.
- `ı` without a dot becomes `I`.
- The standard mapping table is not used.

## Example

```text
abc XYZ ａｂｃ ０   ->   ABC XYZ ＡＢＣ ０
```

## Differences from SAKURA Editor

- The only differences are those given in the section on the common behavior.
