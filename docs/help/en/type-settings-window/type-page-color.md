<!-- ja: 252fd6f014bc2ab6 -->
# File Type Settings: Color

On this page you set the colors and the decoration of the text, the choice of the keyword sets, how comments and strings are written, and the positions of the vertical lines.

## Colors

Choose an item in the list at the top left, and set its display, bold, underline, text color and background color. Settings that an item does not have are gray and cannot be changed (for example, **Enable highlight** of "Text" is always on).

| Item | Behavior |
|---|---|
| Enable highlight | Show the item in its colors (for some items, this is always on) |
| Bold | Make it bold |
| Underline | Underline it |
| Text | Color of the characters. Press the color field to choose |
| Background | Color of the background |
| Unify Text Color... | Give other items the same text color (see "Unifying colors" below) |
| Unify Background Color... | Give other items the same background color |
| Import... | Read the colors from a color file (`*.col`) |
| Export... | Write the current colors to a color file |

The list has the following 57 items, in this order.

| Kind | Items |
|---|---|
| Text and parts of the display | Text, Ruler, Cursor, Cursor(IME ON), CursorLine Background, CursorLine Underline, Cursor pos VertLine, Note Line, Line No., Line No.(edited), Even Line Background, TAB Mark, ASCII Space, Japanese Space, Control Code, Newline Mark, Wrapping Point, Specific pos VertLine, EOF Mark |
| Kinds of characters | HalfWidth Numerals, Parenthesis highlight, Selected Area, Search string (1 to 5), Comment, Single Quote String, Double Quote String, Here Document, URL |
| Keywords | Keyword Highlight 1 to 10, RegEx Keyword 1 to 10 |
| Others | DIFF area (added), DIFF area (changed), DIFF area (deleted), Bookmark, View Range(Minimap) |

Each item has one key, `C[name]` (`C[TXT]`, `C[CAR]`, `C[KW1]`, `C[RK1]` and so on). The value is `highlight,bold,text color,background color,underline` in this order, and a color is 6 hexadecimal digits.

### Unifying colors

**Unify Text Color...** and **Unify Background Color...** open a small dialog. The color of the chosen item becomes **Color**, the unified color, and the colors of other items of the same type are changed to it together.

- The dialog lists the colors that the other items use, with check boxes. The field for the selected color shows the names of the items that use that color.
- When you press **OK**, all the items that have a checked color get the unified color.
- You can use the page that opened the dialog while the dialog is shown. When you press the button a second time, the open dialog comes to the front.

### Importing and exporting color files

- **Import**: reads a `*.col` file. The colors are put over those of the page, and colors that are not in the file do not change. The first line of the file is `; テキストエディタ色設定 Ver3`, and the section `[SakuraColor]` has the keys `C[name]`. The old format cannot be read, and a message says so. The settings file is not written until you press **OK**.
- **Export**: writes the colors that the page shows now. As in SAKURA Editor, no file name is suggested.

## Keyword Highlight

A type can have up to 10 keyword sets. Each set goes into a slot with a number from 1 to 10, and each slot has its color, "Keyword Highlight 1" to "Keyword Highlight 10".

| Item | Key | Behavior |
|---|---|---|
| List (the first set) | 5th of `nInts` | Chooses the first set |
| Set 2-10... | 6th of `nInts`, `nKeywordSelect3` to `nKeywordSelect10` | Opens the dialog that chooses the 2nd to the 10th set |
| Common Settings... | | Opens the **Keyword Highlight** page of Common Settings (to edit the sets themselves) |

- The value is the number of the set. -1 is **None**.
- When you close the dialog for 2 to 10, empty slots are closed up. The sets behind them move to the slots before, and their colors (highlight, bold, underline, text color, background color) move with them. A set is always drawn in the color of the slot it is in.
- In SAKURA Editor, **Common Settings...** is another dialog. In MATSU Editor, the dialog of the common settings opens at its **Keyword Highlight** page.

## Comments

| Item | Key | Behavior |
|---|---|---|
| Block (2 pairs) | `szBlockCommentFrom` and `szBlockCommentTo`, `szBlockCommentFrom2` and `szBlockCommentTo2` | The marks of the start and the end. What is between them is a comment |
| Line (3) | `szLineComment`, `szLineComment2`, `szLineComment3` | From the mark to the end of the line is a comment |
| Col | `nLineCommentColumn`, `nLineCommentColumn2`, `nLineCommentColumn3` | When you turn **Col** on and enter a number, it is a comment only when the mark starts at that column |

- On the page, columns are counted from 1. In the settings file, they are saved as counted from 0. For a line with **Col** off, the file has -1 (any column).
- Fields with an empty mark are not used. A mark entered on this page (block or line) that is longer than 15 units of UTF-16 is cut to its first 15 units when you save with **OK**.
- For the marks of line comments, uppercase and lowercase ASCII letters are the same. Other characters are compared as they are.

## Escape

| Item | Key | Behavior |
|---|---|---|
| Escape | 7th of `nInts` | How a quotation mark is written inside a string. Choose one of the 5 kinds below |
| Single line | `bStringLineOnly` | A string ends within its line |
| Highlight to line end if no end mark | `bStringEndLine` | When **Single line** is on, a string without a closing quotation mark has the color of a string up to the end of the line. Cannot be used when **Single line** is off |

The kinds of escape are `\"` for C/C++, `""` for PL/SQL, `=""` for HTML/XML, `@""` for C# and `"""` for Python.

## Vertical Line

| Item | Key | Behavior |
|---|---|---|
| Vertical Line | `nVertLineIdx1` to `nVertLineIdx200` | The columns where vertical lines are drawn, separated with commas |

- There are two ways to write it. `10,20` draws lines at column 10 and column 20. `5(10,50)` draws lines from column 10 to column 50, every 5 columns.
- The color of the vertical lines is **Specific pos VertLine** in the list of the colors.
- The text is read up to the first character that cannot be read, and ends there. There is room for 200 numbers in all (a range such as `5(10,50)` takes 3 of them). In the file, the list ends where there is a 0.

## Differences from SAKURA Editor

- The dialogs of **Unify Text Color** and **Unify Background Color** fix bugs of SAKURA Editor. In the list for the text color, SAKURA Editor shows the names of items that have no color, or leaves out some items (because it mixes up the position in the list and the number of the item). With **OK**, it also gives the unified color to items that were not shown (and have no color). MATSU Editor looks at the attributes of the items themselves and changes only the items that were shown.
- The dialogs (unifying colors, 2 to 10) are not modal.
