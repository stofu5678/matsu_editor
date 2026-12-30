<!-- ja: d94603dddbccffd2 -->
# File Type Settings: Regex Keyword

This page colors the text that matches a regex. With a regex you can write finer rules than with the keyword highlight (a list of words). Use it for text of a fixed form, such as "a comment line that starts with `TODO`" or "`#` and 6 hexadecimal digits".

| Item | Key | Behavior |
|---|---|---|
| Use Regex Keywords | `bUseRegexKeyword` | When on, the rules of the list color the text |
| Regex Keyword (list) | `RxKey[000]` to `RxKey[099]` | List of the rules. Up to 100 |

The screen shows the name of the regex engine that is used (Onigmo).

## List

Each row is one rule and has two columns, **Keyword** (the regex) and **Color**. The file has one line for each, in the form `RxKey[NNN]=color,keyword`. The list ends at the first line with an empty keyword.

### How to write a keyword

Enclose the regex in one of the following forms.

| Form | Meaning |
|---|---|
| `/regex/k` | Uppercase and lowercase are distinguished |
| `/regex/ki` | Uppercase and lowercase are not distinguished |
| `m/regex/k`, `m#regex#k` (and their forms with `ki`) | The regex can contain `/` |

- A keyword that is not enclosed cannot be registered. You see the message "A regex keyword should be enclosed in / and /k."
- A keyword that is the same as that of an existing row cannot be registered. You see the message "The same keyword is already registered."
- When the keyword cannot be used as a regex, you are asked "The format is incorrect, or the regex library cannot be found. Register anyway?" **No** is selected at first. Even when you register it, a rule that cannot be used is skipped when the text is colored.
- A keyword can have up to 999 characters.
- When the list is full (100), you see the message "Cannot register any further keywords."

### Color

Write the color with the name of an item of the [Color page](type-page-color.md) (for example "RegEx Keyword 1"). You can choose only items that have both a text color and a background color. When you write a name that is not in the list, it becomes "RegEx Keyword 1". When you choose "URL", the matched text becomes a link that you can open with a click.

In SAKURA Editor you choose the color from a drop-down list. In MATSU Editor you write it in the field.

### Buttons

The fields below the list show **Regex** and **Color** of the selected row. The following buttons change the list.

| Button | Behavior |
|---|---|
| Top, Bottom | Move the selected row to the beginning or to the end of the list |
| Up, Down | Move the selected row up or down by one |
| Insert | Put the contents of the fields before the selected row |
| Add | Add the contents of the fields at the end of the list |
| Update | Replace the selected row with the contents of the fields |
| Del | Delete the selected row |

The rules are tried in the order of the list.

## Import and export

| Button | Behavior |
|---|---|
| Import | Reads a `*.rkw` file and replaces the list. The settings file is not written until you press **OK** |
| Export | Writes the list to a `*.rkw` file |

The file is a text file. Its first line is `// 正規表現キーワード Ver1`, and lines of the form `RxKey[NNN]=name of the color,keyword` follow. The names of the colors, such as `TXT` and `RK1`, are the same as in `C[name]` of the Color page.

## Differences from SAKURA Editor

- For the check when a keyword is registered, SAKURA Editor examines the format with its regex library (bregonig). MATSU Editor examines it with its own regex engine (Onigmo).
- You write the color in the field (see above).
- The other rules are the same as in SAKURA Editor.
