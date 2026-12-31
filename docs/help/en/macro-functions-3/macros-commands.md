<!-- ja: 0ae01500b1252732 -->
# Macro and External Command Functions

These are the functions that run macros and external commands, and the helper functions that only macros use (output, status bar, undo, scrolling).

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `ExecExternalMacro` | String (macro file; if omitted, you choose it in a dialog), string (language, written as a file extension; if given, the 1st argument is code and not a file) | None | Runs a macro file. You can also choose the file in the dialog. | Yes | An empty string for the language counts as no language. If a running script calls it with a file or with code, it is an error ("A macro is running"). |
| `ExecCommand` | String (command line), integer (option, see "Options of ExecCommand" below), string (folder, used with 0x200 of the option) | None | Runs an external command | Yes | `$F` and `$$` in the command line are expanded. A call from a macro does not change the settings that the dialog remembers. The macro waits until the command ends. |
| `ExecCommandDialog` | None | None | Opens the Run External Command dialog, and runs what you ask for there | No | None recorded |
| `TraceOut` | String (text to write), integer (option: 0x01 passes the text through `ExpandParameter`, 0x02 adds no line break at the end) | None | Writes a text to the output panel of the macro. The panel opens by itself. A line break is added unless 0x02 is given. | No | SAKURA Editor writes to a window of its own. MATSU Editor adds the text to the panel at the bottom of the window. With 0x01, up to 2047 characters can be used for the expansion. |
| `StatusMsg` | String (text to show), integer (option; the lower 2 bits are how to show it, 0 to 3) | None | Shows a message in the status bar | No | The next edit or cursor move clears it. When the status bar is hidden, option 0 has no place to show the message, and only the message box of option 1 can be seen. |
| `MsgBeep` | Integer (type: -1, 0 to 4) | None | Plays the warning sound of the OS | No | The types are not told apart, and only the one warning sound of the OS is played |
| `CommitUndoBuffer` | None | None | Ends the undo step that is being made and starts a new one. The depth of the blocks does not change. | No | None recorded |
| `AddRefUndoBuffer` | None | None | Puts the commands after it into one undo step, until `SetUndoBuffer` closes it | No | If the macro forgets to close it, the undo block that is still open is closed at the end of the macro |
| `SetUndoBuffer` | None | None | Leaves one undo block. When you have called it as many times as `AddRefUndoBuffer`, the step is complete. | No | Without a block, does nothing |
| `AppendUndoBufferCursor` | None | None | Adds the position of the cursor to the undo step that is being made | No | This step does not make the document modified |
| `ClipboardEmpty` | None | None | Empties the clipboard. If you paste after that, there is no text, and it beeps. | No | None recorded |
| `SetViewTop` | Integer (line, counted from 1) | None | Scrolls so that the line is at the top of the view. The cursor does not move. | No | 0 is the same as 1. A negative value is an error, and the macro stops. The other panes follow automatically. |
| `SetViewLeft` | Integer (column, counted from 1) | None | Scrolls so that the column is at the left edge of the view. The cursor does not move. | No | 0 is the same as 1. A negative value is an error, and the macro stops. It can scroll up to the right end of the widest line when the view was last drawn. |


## Options of ExecCommand {#execcommand-options}

The 2nd argument is the sum of these values. If omitted, it is 0, and the output of the command is not captured.

| Value | Meaning |
|---|---|
| 0x01 | Captures the standard output (and the standard error) |
| 0x02 | Puts the captured output into the window that you are editing (**Editor Window** in the dialog). Without this value, the output goes to the output panel. |
| 0x04 | Sends the selection (or the whole document if there is none) to the standard input |
| 0x08 | The output is Unicode. 0x80 is UTF-8. Without either, it is Shift_JIS. |
| 0x10 | The input is Unicode. 0x100 is UTF-8. Without either, it is Shift_JIS. |
| 0x20 | Writes the command line, the date and the exit code |
| 0x40 | Does not write them |
| 0x200 | Runs in the folder of the 3rd argument |

## The output panel and the view

- The output of `TraceOut` appears in the panel below the text, in the window that ran the macro. `ActivateWinOutput` shows that panel.
- The undo functions are used in pairs. Start with `AddRefUndoBuffer` and end with `SetUndoBuffer`, and the edits between them are one undo step.
