<!-- ja: 0a60705343d7a698 -->
<!-- not a name: 中断 -->
# Run External Command

Enter a command line and run it. The output of the command can go into the Output Window or into the document that you are editing. You can also pass the selected text (the whole document when nothing is selected) to the standard input of the command. This works well with commands that process text, such as `sort` and `grep`.

- Menu: Tool → Run External Command...
- Default key: `Ctrl+F5`
- Function: `F_EXECMD_DIALOG`
- The macro that runs a command without the dialog is described in [Running External Commands from a Macro (ExecCommand)](exec-command-macro.md)

## How to use it

1. Choose **Run External Command...** from the **Tool** menu. The dialog opens.
2. Enter the command line to run in **Name**. The previous command is already there.
3. Change the options below it if you need to.
4. Press **Run(E)**.

**Cancel(X)** or `Esc` closes the dialog without running anything.

## Items of the dialog

| Item | What it does |
|---|---|
| Name | The command line to run. **History** on the right opens a list of the commands that you ran. With `...` you can choose a program file (a name with spaces is put in `"`) |
| Capture Standard Output(S) | When checked, MATSU Editor receives the output of the command and waits until the command ends. The button on the right is the encoding of the output. Each press changes it: SJIS, UTF-16, UTF-8 |
| Send Standard Output To | Where the output goes: **Output Window(O)** or **Editor Window(C)**. When **Capture Standard Output** is off, neither can be chosen |
| Send to Standard Input(I) | When checked, the selected text is sent to the standard input. When nothing is selected, the whole document is sent. The button on the right is the encoding in which it is sent |
| Current Directory(R) | When checked, the command runs in the folder of the field below. **History** and `...` (choosing a folder) can be used only when this is checked |

The letters such as `(S)` after the names are access keys, which you press together with `Alt`. They switch the check boxes, choose the options and press the buttons. The letter of **Name(N)** moves to the input field of the command. The keys also work while you are in an input field, and the letter is not typed. The letters of gray items do nothing. **Cancel(X)** in the box that appears while a command runs can be pressed with `Alt+X` too.

At first, only **Capture Standard Output** is checked. From the second time on, the dialog opens with the options that you chose last.

The default encoding is Shift_JIS (`SJIS` on the button) for both the output and the input. When you use commands that write UTF-8, on macOS or Linux, change it to UTF-8.

When the document is read-only (view mode), **Editor Window** cannot be chosen. The output goes to the Output Window.

### The `$` symbols in the command line

Before the command runs, `$F` in the command line is replaced with the name of the file that you are editing, and `$$` becomes one `$`. The note in the dialog shows these two. Other symbols are replaced too, in the same way as in `ExpandParameter` of macros. The list is in the chapter "Specifications and Regex".

After the replacement, the command line can have up to 1024 characters (UTF-16 units). Anything beyond that is cut off.

## Behavior

### Where the command runs

- When you do not set a folder, the command runs in the folder of the file that you are editing. For a document without a file, it is the folder in which MATSU Editor was started.
- The command is first started directly as a program.
  - On Windows, when it cannot be started directly, it is passed to `cmd.exe /C`.
  - On macOS and Linux, when the line has even one character that means something to a shell, such as `|` `>` `&` `;` `$` or a quotation mark, it is passed to `/bin/sh -c` from the start. Otherwise the line is split at the spaces, and the program is started directly.
- The standard output and the standard error arrive as one stream, in the order in which they were written.

### When Capture Standard Output is off

MATSU Editor starts the command and returns at once. It does not wait for the end and does not receive the output. On Windows, the command runs in a console of its own (`cmd.exe /K`).

### When the output goes to the Output Window

- The output is added as it is received.
- A small box saying that the command is running appears at the bottom right of the screen. **Cancel(X)** in the box stops the command and the child processes that it started.
- This information is put before and after the output.

  ```text
  #============================================================
  #DateTime : (date) (time)
  #CmdLine  : (the command line that was run)
  #============================================================
  (output)
  Program's Exit Code: 0
  ```

  When you stopped the command, there is also the line "Stopped."

### When the output goes into the document

- The output is inserted at the cursor.
- A box with "Running a command..." covers the whole screen, and keys do not reach the document until the command ends. You can stop it with `Esc` or **Cancel(X)**.
- One **Undo** takes back the whole inserted output.
- The information before and after the output (the `#====` lines and the exit code above) is not inserted by default. The options of the macro can insert it ([Running External Commands from a Macro](exec-command-macro.md)).
- The selection is treated like this.

  | State | Behavior |
  |---|---|
  | Something is selected, and it is sent to the standard input | The selection is sent and replaced with the output. The inserted output is then selected |
  | Nothing is selected, and the document is sent to the standard input | The whole document is sent. It is deleted before the output arrives, so the document becomes empty when the output is empty (unlike when something is selected) |
  | Something is selected, and nothing is sent to the standard input | The selection is replaced with the output. When the output is empty, the selected text stays as it is (only a whole document and a box selection are deleted first; a normal selection is replaced by the first output that is not empty) |
  | Nothing is selected, and nothing is sent to the standard input | The output is inserted at the cursor |
  | Box selection | The box is always deleted before the output goes into the document. Its contents are sent to the standard input only when **Send to Standard Input** is checked. The output is inserted at the cursor in one go |

### Text sent to the standard input

- The document is read line by line and sent in small pieces. Even a huge document is not made into one string.
- Characters that the chosen encoding cannot write become `?`.
- When the document has a BOM, a BOM is sent first for UTF-8 and Unicode.
- A BOM at the start of the output is not inserted as a character.

### Only one command at a time

One window runs one command at a time when the output is received. When you try to run another one meanwhile, "Another command is running. Wait until it has ended, and then run this." is shown and the command is not run.

### When the command could not be run

When the command cannot be started, a box shows "Failed to run the command." with the command line and the reason that the OS returned. When the shell says that the command was not found, that text is inserted as the output.

## What is remembered

The commands that you ran, and the folders that you ran them in, go into the history.

- There are up to 32 of each, newest first. The same entry is kept only once.
- A command can have up to 1023 characters (UTF-16 units) and a folder up to 259. Longer ones are not remembered. Empty ones are not remembered either.
- The options at the time you pressed **Run(E)** (encodings, where the output goes, the state of the check boxes) are remembered too and are the initial values the next time the dialog opens.
- They are saved in the `[Cmd]` section (`szCmdArr[00]`, `nCmdArrNum`, `szCurDirArr[00]`, `nCurDirArrNum`) and in `nExecFlgOpt` of the `[Other]` section of `matsu.ini`. The meaning of the number is in the table on the page about the macro.

Running a command from a macro does not change the history. Only commands run from the dialog are remembered.

## Relation to key macros

When you run a command from the dialog, the key macro records not what you did in the dialog but the command and the options, as a call of `ExecCommand`. Playing it back runs the same command without showing the dialog.

## Differences from SAKURA Editor

The behavior follows SAKURA Editor, except for these points.

- Commands run in the background. The window keeps drawing and can be used while a command runs. Only when the output goes into the document does a box cover the screen and hold back the keys.
- The standard input is not made into a temporary file. The document is sent while it is read line by line.
- One **Undo** takes back the whole output. SAKURA Editor inserts each piece that it receives separately.
- The line breaks of the information before and after the output follow the line ending of the document when the output goes into the document (in SAKURA Editor they are always CR LF). In the Output Window they are always LF.
- Stopping a command also stops the child processes that it started. SAKURA Editor stops only the first process.
- Two commands do not run at the same time (see "Only one command at a time" above). In SAKURA Editor they cannot either, because the box shown while a command runs blocks everything else.
- On macOS and Linux, commands are passed to `/bin/sh -c` (which corresponds to `cmd.exe /C` on Windows).
- In place of the two combo boxes of the dialog, MATSU Editor has text fields with a **History** button. The encodings are switched in turn with a button.
- The **Help** button of the dialog opens this page.
