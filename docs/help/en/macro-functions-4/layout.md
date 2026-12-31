<!-- ja: dbfb24775ca524b8 -->
# Macro Functions (4): Column and Line Conversion, and State of the View

Tables of the functions that convert between wrapped lines and whole lines, that return the width of a string, the size of the text area and whether the status bar is shown, and that read and change the tab width, the wrap column, whether the Tab key inserts spaces, and the drawing switch. The common rules are at the [start of this chapter](index.md).

- "Recorded in key macros" is "No" in all rows.
- The words are the same as at the start of [State of the Document and the Selection](document.md). A line is a "whole line" or a "wrapped line", and a column is a "display column" or a "character position". All of them are counted from 1.
- When lines are not wrapped, wrapped lines and whole lines are the same.
- The functions that take or return a display column (`LineColumnToIndex`, `LineIndexToColumn`, `GetStrLayoutLength`, `GetSelectColumnFrom`, `GetSelectColumnTo`, `MoveCursorLayout`) count in layout units, as in SAKURA Editor. `GetDefaultCharLength` is the width of one half-width character, and dividing by it gives the number of columns. MATSU Editor counts one half-width character as 64 (for a type with letter spacing, the spacing is added to 64). For example, the display width of 3 half-width characters is 192. `GetStrWidth`, `GetViewColumns`, the tab width and the wrap column are numbers of columns (as in SAKURA Editor).

## Conversion between wrapped lines and whole lines

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `LayoutToLogicLineNum` | 1 wrapped line (number) | Number | The number of the whole line that has the wrapped line | No | For the line after the last wrapped line, returns the number after the last whole line. Any other line out of range is an error. |
| `LogicToLayoutLineNum` | 1 whole line (number), 2 character position (number) | Number | The number of the wrapped line that has the character position of the whole line | No | For a line after the last one, returns the number after the last wrapped line. The character position is not checked. |
| `LineColumnToIndex` | 1 wrapped line (number), 2 display column (number) | Number | The character position, in the whole line, of the character at the display column of the wrapped line | No | When the display column is past the end of the line, returns the position of the end of the text of that wrapped line (SAKURA Editor returns a position after the line break). The display column is not checked. |
| `LineIndexToColumn` | 1 whole line (number), 2 character position (number) | Number | The display column of the character position of the whole line | No | When the character position is past the end of the line, returns the column of the end of the text. If the line has a line break, the width of 1 column for the line break mark is added (not for a last line without a line break). Positions inside CR LF are not told apart. |

- For all 4, the line must be 1 or more. 0 and negative numbers are errors (`LayoutToLogicLineNum` treats lines out of range as in the table above).
- Character positions are counted in UTF-16 units. A character outside the BMP (such as an emoji) moves the position by 2, and the display column by 2 columns with a fixed-pitch font, or by the width of the character with other fonts.

## Width of a string

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `GetStrWidth` | 1 string, 2 start column? (number; 1 if omitted) | Number | The width of the string (number of cells). The start column is used to decide the width of tabs. | No | CR LF at the end counts as CR only |
| `GetStrLayoutLength` | 1 string, 2 start column? (number; 1 if omitted) | Number | The width of the string counted as a line of the document (in layout units). A line ending at the end (CR LF, CR, LF, NEL, LS, PS) is 1 column wide, whatever its type. | No | No difference |
| `GetDefaultCharLength` | None | Number | The width of one half-width character (in layout units) | No | It is 64 now (with letter spacing, the spacing is added). SAKURA Editor answers with the width of the font + the letter spacing (in pixels). MATSU Editor uses 1/64 of the half-width width as its layout unit (ADR-0034). |

- A tab has the width from the start column to the next tab stop. The tab width is the current setting of the window.
- A full-width character is 2, and a half-width character is 1.

## Text area

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `GetViewLines` | None | Number | The number of wrapped lines that the text area shows (1 or more) | No | Without a window, it is an error |
| `GetViewColumns` | None | Number | The number of columns that the text area shows (1 or more) | No | Same as above |
| `GetViewTop` | None | Number | The number of the wrapped line at the top of the text area | No | Same as above |
| `IsShownStatus` | None | Number | 1 if the status bar is shown, 0 if it is hidden | No | No difference |

## Tab width, wrap column, spaces of the Tab key

With all 3, a new value in the argument changes the setting of this window only. The changed value is not saved. When the value is out of range, nothing changes, and only the current value is returned.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `ChangeTabWidth` | 1 width (number) | Number | Returns the tab width before the change. 1 to 64 changes it to that width. 0 and others only read it. | No | As a statement in a `.mac` file, it only makes the change, and the returned value is thrown away |
| `ChangeWrapColm` `ChangeWrapColumn` | 1 column (number) | Number | Returns the wrap column before the change. 10 to 10240 sets the window to wrap at that column (the wrap mode becomes **Wrap at Set Column**). A value out of range only reads it. | No | The two names are the same function. It can be a statement in a `.mac` file too. |
| `ChangeInsertSpace` | 1 value (number) | Number | Returns the setting "the Tab key inserts spaces" before the change (1 inserts them, 0 does not). 0 turns it off, and 1 turns it on. Any other value only reads it. | No | Only the lower 16 bits of the value are used (65536 is 0 and 65537 is 1, as in SAKURA Editor). It is a setting of the document only, and is not saved. It can be a statement in a `.mac` file. |

## Drawing switch

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `SetDrawSwitch` | 1 switch (number) | Number | Turns the switch on (other than 0) or off (0). Returns the state before the change (1 or 0). | No | The switch is remembered only to answer `GetDrawSwitch`. The text is still drawn when the switch is off (because no drawing comes in between while a macro runs). As a statement in a `.mac` file, only the lower 16 bits of the number are used. |
| `GetDrawSwitch` | None | Number | 1 if the switch is on (initial value), 0 if a macro has turned it off | No | No difference |
