<!-- ja: 884645316e752d7f -->
# Jump to Line

Goes to the line with a given number.

## How to run it

- Menu: Edit → Cursor Movement → Jump to Line...
- Key: `Ctrl+J`
- Macro: `Jump(line number, options)` (there is no macro that opens the dialog)
- Function name: `F_JUMP_DIALOG` (opens the dialog), `F_JUMP` (goes to the line)

## The field for the line number (panel)

**Jump to Line** opens a small panel where you enter the line number. It then works like `F_JUMP` with that number.

- **Whole Lines** (the default) counts lines divided by line breaks, and **Wrapped Lines** counts the wrapped lines on the screen. The unit you choose is remembered when you press OK and is selected first the next time you open the panel (you can also choose with `Alt+R` and `Alt+W`).
- The PL/SQL fields of the dialog of SAKURA Editor are not available.

## Behavior (the macro `Jump`)

- A line number less than 1 goes to the first line, and one greater than the last line goes to the last line.
- The cursor goes to the start of the line. The position before the move is added to the [jump history](jump-history.md).
- While the selection is locked with **Begin Selection**, the selection follows the cursor. If it is not locked, the selection is removed.

### Options

`options` is the sum of the following values. If omitted, it is 1.

| Value | Meaning |
|---|---|
| `0x01` | Count line numbers as lines divided by line breaks. Without it, they are counted as the wrapped lines on the screen |
| `0x02` | Count as PL/SQL line numbers. Only valid lines are counted, from the top of the source |

The "valid lines" of `0x02` follow these rules.

- A `/* */` comment that starts on the first line is not counted.
- An empty line is not a valid line. This also holds for empty lines inside a `/* */` comment.
- Comment lines that start with `--` and lines that contain `/* */` are valid lines.
- Text inside quotes continues across the end of a line.
- The dialog of SAKURA Editor has a field for the line where counting starts. The panel of MATSU Editor does not have it, and a macro cannot choose it either. Counting starts at the first line.
