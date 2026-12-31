<!-- ja: 9571f7f4230d01bf -->
# Running External Commands from a Macro (ExecCommand)

Runs an external command from a macro without showing the dialog. It works in the same way as [Run External Command](exec-command.md). The difference is that the options are passed as one number, the sum of their values, not with the check boxes of the dialog.

- Macro name: `ExecCommand`
- Function: `F_EXECMD`
- Key macros: recorded. Running a command from the dialog is recorded as this call too
- Menu and key: none (the menu has `F_EXECMD_DIALOG`, the dialog)

## Arguments

```text
ExecCommand(command, option, folder)
```

| Argument | Type | Meaning |
|---|---|---|
| command | String | The command line to run. It is required. `$F`, `$$` and so on are replaced as in the dialog |
| option | Number | The sum of the option values. When left out, it is 0 (see the table below) |
| folder | String | The folder to run in. It is used only when `option` contains 0x200. It can be left out |

How to write this in each language is in the chapter "Using Macros".

Without `command`, the macro stops with an error. It is also an error when `option` is not a number, or does not fit into a 32-bit number.

## Sum of the option values

| Value | Meaning |
|---|---|
| 0x01 | Receives the standard output and the standard error. Without it, the command is only started and the macro goes on |
| 0x02 | Puts the output into the document that you are editing. Without it, the output goes to the Output Window (also when the document is read-only) |
| 0x04 | Sends the selected text (the whole document when nothing is selected) to the standard input |
| 0x08 | Reads the output as Unicode (UTF-16 LE) |
| 0x10 | Sends the input as Unicode (UTF-16 LE) |
| 0x20 | Inserts the information before and after the output (the `#====` lines, date and time, command line, exit code) |
| 0x40 | Does not insert the information before and after the output. When given together with 0x20, 0x40 wins |
| 0x80 | Reads the output as UTF-8 |
| 0x100 | Sends the input as UTF-8 |
| 0x200 | Runs in the folder given as `folder` |

### Rules for the encoding

- The output is Unicode with 0x08, otherwise UTF-8 with 0x80, and Shift_JIS with neither.
- The input is Unicode with 0x10, otherwise UTF-8 with 0x100, and Shift_JIS with neither.

### Rules for the information before and after

- When the output goes to the Output Window, the information is inserted.
- When the output goes into the document, it is not inserted.
- 0x20 inserts it in both cases, and 0x40 leaves it out in both cases.

### 0x400, only in MATSU Editor

With 0x400 added, the output is read line by line. A line that is valid UTF-8 is read as UTF-8, and any other line as Shift_JIS. This is for output that mixes a UTF-8 client with messages in Shift_JIS.

It cannot be chosen in the dialog. The database functions use it. When 0x08 or 0x80 is given, that one wins. SAKURA Editor does not have this value.

## Examples

| option | Behavior |
|---|---|
| 0 | Only starts the command and goes on. The output is not received |
| 1 | Shows the output in the Output Window, with the information before and after |
| 0x41 (65) | Shows the output in the Output Window, without the information before and after |
| 3 | Inserts the output at the cursor in the document |
| 7 | Passes the selection (the whole document when nothing is selected) through the command and replaces it with the output |
| 0x187 (391) | The same as 7, with both input and output in UTF-8 |

## More about the behavior

- The macro does not go on to the next line until the command ends (when the output is received). Without 0x01, it does not wait.
- Commands whose output is received run one at a time in one window.
- The history does not change. Only commands run from the dialog go into it.
- The rest of the behavior (the selection, stopping, undo, the standard input) is as described on the page [Run External Command](exec-command.md).

## Differences from SAKURA Editor

- 0x400 is only in MATSU Editor.
- The other differences are those in "Differences from SAKURA Editor" on the page [Run External Command](exec-command.md).
