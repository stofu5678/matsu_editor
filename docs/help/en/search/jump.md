<!-- ja: 0a7e947f2b62edf8 -->
# Jump to Line

Moves to the line whose number you enter.

- Menu: Search → Jump to Line...
- Default key: `Ctrl+J`
- Macro: `Jump(line number, option)` (function name `F_JUMP`). The function name that opens the panel is `F_JUMP_DIALOG`

## Panel

The panel has the **Line Number** field, two radio buttons for the unit of the line number, and the **OK** button. The two radio buttons are one group: `Tab` stops at the selected one, and the arrow keys move to the other one and select it. If you press OK with something that is not a number, nothing happens. The panel closes after the jump (`Esc` closes it too).

Choose one of these two units for the line number.

- **Whole Lines** (default): Counts the lines that are separated by line breaks.
- **Wrapped Lines**: Counts the lines as you see them in the window, with wrapping. In a document without wrapping, this is the same as whole lines.

The unit is remembered when you press OK and is selected when the panel opens the next time (`bLineNumIsCRLF` in `[Other]` of the settings file, the same name as in SAKURA Editor; 1 means whole lines). It is not remembered when you leave with Close.

`Alt+N` (**Line Number(N)**) moves to the input field, `Alt+R` (**Wrapped Lines(R)**) and `Alt+W` (**Whole Lines(W)**) select the unit, and `Alt+X` (**Close(X)**) closes the panel.

## Behavior

- The cursor moves to the start of the line.
- A number larger than the last line means the last line. In the panel, 0 means the first line, and negative numbers are not accepted (nothing happens, and the panel does not close). The `Jump` macro takes a number smaller than 1 (also a negative one) as the first line.
- The position before the move remains in the jump history.
- While the selection is locked, the move extends the selection. Otherwise the selection is cleared.
- In a huge file whose lines are still being counted, the jump waits until the count is done, or the view shows the text from that part of the file.

## Option of the macro

The option of `Jump` is the sum of the following values. It is 1 when omitted.

| Value | Meaning |
|---|---|
| 0x01 | The line number counts the lines separated by line breaks. Without it, it counts the wrapped lines as displayed |
| 0x02 | PL/SQL: counts only the valid lines of the source from the beginning (blank lines are not counted) |

## Differences from SAKURA Editor

- The panel has no choice for counting in the PL/SQL way. The option of the `Jump` macro has it. In a macro, the line where the PL/SQL count starts is always the first line.
- A jump from the panel is recorded in key macros as `Jump` with the line number and the unit. As in SAKURA Editor, the `Jump` macro also changes the unit selected in the panel to the one that the macro used.
