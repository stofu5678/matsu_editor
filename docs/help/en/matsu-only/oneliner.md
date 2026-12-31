<!-- ja: 3cb14f21a6bdd289 -->
# One-liner

You register a command of one line for the shell and pass the selected text through it. For example, if you register `sort -u`, you can sort the selected lines and remove duplicates.

## Behavior

1. The selected text is sent to the standard input of the command. If nothing is selected, the whole document is sent.
2. The standard output of the command is put into the place that you chose.

The text is passed only through the standard input. It is not put on the command line or in an environment variable. There are no replacements such as `$F` of Run External Command either.

## Place of the result

For each one-liner, choose one of three.

| Place | Behavior |
|---|---|
| Replace (default) | Replaces the selection (or the whole document if there is none) with the output. The new text is selected. One undo brings the old text back |
| On the next line | Inserts the output as lines, from the line after the one with the end of the input. The input does not change. The new lines are selected |
| Output window | Shows the output in the Output Window. The document does not change |

- The line breaks of the output are changed to the line ending of the document.
- With **Replace**, when the input has no line break at its end and the output has one, that one line break is removed. This is because `sort` and PowerShell add a line break at the end.
- With **On the next line**, a line break is added at the end of the output if there is none.
- When the document cannot be edited (in View Mode, for example), **Replace** and **On the next line** do not run. The status bar shows "This window cannot be edited, so the one-liner is not run." You can use only **Output window**.
- A box selection works as in Run External Command. The text in the box (line by line) is sent. With **Replace**, the box is deleted and the result is put in once at the cursor. With **On the next line**, it goes after the last line of the box.

## During the run, and when it fails

While the command runs, the same box "Running a command" as for Run External Command is shown. **Cancel** or `Esc` stops the command and what it started. The document does not change.

| Result | Document | Message |
|---|---|---|
| Exit code 0 | Changes according to the place of the result | If there is standard error, it is shown in the Output Window |
| Exit code other than 0 | Does not change | The exit code and the standard error are shown in the Output Window |
| Cancel | Does not change | "The one-liner was stopped." in the status bar |
| The command cannot start, or the input cannot be read | Does not change | A message box |
| The output went over 128 MiB | Does not change | "The output went over 128 MiB, so the run was stopped." |

- The standard error does not go into the document. It is received separately from the standard output.
- The output is collected until the end and then put into the document, so that the document does not change after a failure.
- If the document changes during the run, the result is not put in, and the Output Window tells you so.
- While another command runs, the one-liner does not run.

## Which shell runs it

It uses the same shell as the shell tab. Only the program is taken from **Command line** on the **Shell** page of **Common Settings** (`Shell` in `[Terminal]`). The arguments are not used (they may contain `-NoExit` or `/K`). If the setting is empty, it is the same as the [default of the shell tab](shell.md#which-shell-runs).

MATSU Editor decides the arguments for "run one line" from the name of the program.

| Program | How it runs | Encoding |
|---|---|---|
| `pwsh`, `powershell` | Runs the line as a PowerShell script, without reading the profile | UTF-8 |
| `cmd` | `/D /S /C "line"` | The OEM code page (CP932 on Japanese Windows) |
| Others (`sh`, `bash`, `zsh`, `fish` and so on) | `-c line` | UTF-8 |

- Startup files (the profile of PowerShell, `.zshrc`) are not read. So you cannot use aliases or functions that you wrote in `.zshrc`. zsh reads `.zshenv` even with `-c`.
- On macOS, the `PATH` of the login shell is passed.
- The working folder is the folder of the document. For a document without a file, it is the home folder.
- The environment variables are those of MATSU Editor as they are. Nothing is added.

### Writing for PowerShell

You can read the standard input as a sequence of lines with `$input`.

```powershell
$input | Sort-Object -Unique
```

- When the first command of the line only filters or formats its input (`ForEach-Object` (`%`, `foreach`), `Where-Object` (`?`, `where`), `Sort-Object` (`sort`), `Select-Object` (`select`), `Select-String` (`sls`), `Group-Object` (`group`), `Measure-Object` (`measure`), `Get-Unique` (`gu`), `Format-Table` (`ft`), `Format-List` (`fl`), `Format-Wide` (`fw`), `Format-Custom` (`fc`), `Out-String`, `ConvertTo-Json`, `ConvertTo-Csv`, `ConvertFrom-Json`, `ConvertFrom-Csv`), the line is taken as if it had `$input | ` at its start, and the selection goes to that command. You can write just `ForEach-Object { $_.ToUpper() }`. Upper and lower case are not distinguished, and spaces at the start of the line are skipped.
- Whether this happens is decided with the parser of PowerShell itself. It happens only when the first statement of the line is a pipeline and its first element is a command in the list above. Comments, strings, here-strings and the statements after the first are not looked at.
- It does not happen in the following cases. The variable `$input` is used anywhere in the line. The first command is not in the list above (this keeps the selection from reaching `Get-Content`, `Remove-Item` and the like as a path or an order). The first statement is not a pipeline, such as `foreach ($x in ...) { }`. The first command takes its input (`InputObject`) or a file (`Path`, `LiteralPath`) itself. This is checked with the way PowerShell itself binds arguments (including aliases, abbreviations and arguments by position). For example, it does not happen for `Sort-Object -InputObject 3,2,1`, `ConvertTo-Json 1,2` and `Select-String pattern file`. It does not happen either for lines whose arguments cannot be bound (unknown arguments, ambiguous abbreviations) and for lines that expand arguments, such as `@args`. In these cases, pass the text yourself with `$input`. When `trap { }` or the like comes before the first statement, `$input | ` is put right before the first statement.
- For a line that cannot be parsed, nothing is passed. The error of the parser goes to the standard error, and the run ends with exit code 1.
- The line shown on the screen (the log, **Macro output**) is as you wrote it. `$input | ` is added only for the run.
- When a line that does not use `$input` fails, the standard error gets the line "The selection can be read with $input (example: $input | ForEach-Object { $_.ToUpper() })". Even when the place of the result is **Replace**, it does not go into the document (it is shown in the Output Window).

- The line break at the end of the input does not become an empty line. Empty lines within the input stay.
- Only the exit code of the external program that ran last counts as the exit code. When you chain several external programs and one in the middle fails, the run counts as a success if the last one succeeds, and the result goes into the document. Do not expect a failure in the middle to protect the document.
- An error of a cmdlet (a cmdlet that failed, `Write-Error`, `throw`) counts as a failure with exit code 1, even if a later command succeeds, and the document does not change.

### Using cmd

When the input has characters that CP932 cannot represent (such as emoji), you see "The input has characters (such as emoji) that the encoding of the shell (cmd) cannot represent. The one-liner was not run.", and nothing runs.

## Registering

You can register up to 50 one-liners. The numbers are 0 to 49.

### The One-liner page of Common Settings

It is built like the page for registered macros.

- Choose a number in the list, or enter it in **Id**.
- Fill in **Name**, **Command** and **Place of the result** and press **Apply**, and the list changes.
- When you press OK, it is written to the file. With **Cancel**, nothing changes.
- A name can have up to 63 and a command up to 1023 (both counted in UTF-16 units). Write the command in one line. A number without a command is not registered. You cannot register only a name.

The destinations for sending to a generative AI are registered on another page, **Generative AI** ([Sending to Generative AI](ai-send.md)).

### Enter a One-liner and Run

This is **Enter a One-liner and Run...** under **One-liner** in the **Tool** menu. The function name is `F_ONELINER_DIALOG` and the macro is `OneLinerDialog()`.

- Write the command in the field of one line. You can choose from the history (the latest line is there from the start).
- Choose the place of the result and press **Run**, and it runs. The line goes into the history. The history has up to 20 lines and is separate from the history of Run External Command.
- **Register...** asks for a name. It registers the current line and place under the first free number. The dialog shows which number it was. If all 50 are in use, you are told so. The dialog stays open after the registration.
- With `Alt` and the letter after the name of a button or a choice (**Run(E)**, **Register...(T)**, **Cancel(X)**, **Replace(R)**, **On the next line(N)**, **Output window(O)**), you can press that button or choose that place. This also works while you are in the field of one line, and the letter is not typed.
- In a document that cannot be edited, the only place is **Output window**.
- For an empty line, you see "Enter a one-liner.", and nothing runs.

## Running

These are the ways to run the registered one-liner n.

- Open **One-liner** in the **Tool** menu. The registered one-liners are listed by name (by command if there is no name). Choose one, and it runs at once.
- **One-liner** in the right-click menu has the same list.
- Assign the functions `F_ONELINER_0` to `F_ONELINER_49` to a key, a custom menu or the toolbar.
- The macros `OneLiner0()` to `OneLiner49()`. They are recorded in key macros.

If you run a number that is not registered, the status bar shows "One-liner n is not registered."

Below the registered one-liners, the **One-liner** menu has **Enter a One-liner and Run...** and **One-liner Settings...** (opens the **One-liner** page of **Common Settings**; function name `F_ONELINER_SETTINGS`). **Show AI Log**, which was here before, has moved to the submenu **Generative AI** ([Sending to Generative AI](ai-send.md#menu)). Slots of registered one-liners that still have the mark to send to a generative AI (`AI[nnn]=1`) are listed grayed out and do not run ([The move at the start](ai-send.md#move)).

**One-liner** is also added to a right-click menu that was saved before (version 3 of the menu). Its access key is `7`.

Macros and plugins can run registered one-liners. They have no function to register or change one. One-liners do not run by themselves (when a file is opened, before a save, and so on). The input and the output are not kept in a file either.

There is no confirmation at each run, because you registered the one-liner and you choose to run it.

## In matsu.ini

They are written to `[OneLiner]` in `matsu.ini`, a section that SAKURA Editor does not use.

```ini
[OneLiner]
Name[000]=Sort without duplicates
Command[000]=sort -u
Output[000]=0
Recent[00]=tr a-z A-Z
```

| Key | Meaning |
|---|---|
| `Name[000]` to `Name[049]` | The name |
| `Command[000]` to `Command[049]` | The command. If it is empty, the number is not registered |
| `Output[000]` to `Output[049]` | 0 replaces, 1 puts it on the next line, 2 shows it in the Output Window. Any other value is read as 0 |
| `Recent[00]` to `Recent[19]` | The history of **Enter a One-liner and Run**, newest first |

Unknown keys are kept when the file is written. `AI[nnn]` and `AskBeforeSend[nnn]`, which old versions wrote, are only read. A slot with `AI[nnn]=1` does not run until it is moved to `[AI]` ([Sending to Generative AI](ai-send.md)).

## Differences from SAKURA Editor

SAKURA Editor has no one-liners. This feature is only in MATSU Editor.

The closest is Run External Command (`F_EXECMD`). The differences are as follows.

| | Run External Command | One-liner |
|---|---|---|
| Standard error | Joined with the standard output | Received separately and not put into the document |
| Shell | `cmd.exe` (Windows) or `/bin/sh` (macOS and Linux) | The same as the shell tab |
