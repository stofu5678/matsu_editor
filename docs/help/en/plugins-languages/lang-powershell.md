<!-- ja: 9df759b69be5cc87 -->
# PowerShell

The extension is `.ps1`. Scripts run with the PowerShell that you installed.

## Interpreter

| Item | Description |
|---|---|
| Name that is started | `pwsh` (PowerShell 7). On Windows, `powershell` (Windows PowerShell 5.1) when `pwsh.exe` is not in `PATH` |
| Version | Both 7 and 5.1 work |
| Time to start | An order of magnitude slower than the other external languages (690 to 980 milliseconds measured with PowerShell 7 on Linux ARM64) |
| Plugins | Can run. See "Running as a plugin" below |

## Behavior

- PowerShell is started with `-NoLogo -NoProfile -NonInteractive -Command`. Your profile is not loaded. It could change the output or wait for input.
- The script file is not passed to PowerShell. MATSU Editor reads it and passes its contents. This way neither the execution policy (the default on Windows clients is Restricted) nor the fact that Windows PowerShell 5.1 reads a file without a BOM as ANSI has any effect.
- The contents are made a script block and run in the global scope. Variables and functions stay global, as if you had typed them in the console.
- `$Editor` and `Get-EditorErrorCode`, which reads the number of an error, can be used from the start. A call is written `$Editor.InsText("text")`.
- There is no file, so `$PSScriptRoot` and `$PSCommandPath` are empty. Read the path of the script with `$MacroPath` and its folder with `$MacroDir`.
- The output of `Write-Host`, `Write-Output` and the like is UTF-8. It has no color codes (PowerShell 7.2 or later). Output in the form of a table is also written before the script ends.

## Standard library

The cmdlets and modules of your PowerShell can be used as they are.

## Encoding

- Save scripts as UTF-8 (a BOM is removed).
- Output is UTF-8, whatever the encoding of the console is.

## Errors

When a call of `Editor` fails, it is an exception. PowerShell wraps an exception that a method throws, so read its number with `Get-EditorErrorCode $_`. If it is not an error of `Editor`, the result is `$null`.

```powershell
try {
  $Editor.GetLineStr('not a number')   # a bad argument
} catch {
  Write-Output ("code: " + (Get-EditorErrorCode $_))
}
```

An uncaught error goes to standard error in the form `SCRIPT:LINE: MESSAGE`. Syntax errors have the same form. The script ends with exit code 1.

## Running as a plugin

When the extension of the handler is `.ps1`, your PowerShell runs it. The PowerShell used is the same as for a macro (`pwsh`; on Windows, `powershell` when `pwsh.exe` is not in `PATH`).

- MATSU Editor passes the text of the handler at every call (the text that was checked when you agreed). No file is passed to PowerShell, so the execution policy does not stop it. The text is made a script block and runs in a new scope that belongs to that call only.
- `$Editor`, `$Plugin`, `$Outline`, `$Complement` and `$Indent` exist from the start. Call them with methods (`$Plugin.GetOption('section', 'key')`; the name of the jack is `$Plugin.Jack`, the arguments are `$Plugin.Args`, the ID of the plugin is `$Plugin.Id`, the folder is `$Plugin.Dir`). `$Indent.GetChar()` returns the typed character only for `SmartIndent` (elsewhere it is an empty string) ([What a Handler Can Use](plugin-api.md)).
- The variables and functions of the handler belong to that call only. The variables of MATSU Editor cannot be changed (a variable of the same name is a separate one inside the handler). While the process is kept (`UseCache=1` or `Resident=1`), read and write values that you want to carry over to the next call with `$global:`, as in `$global:count = [int]$global:count + 1`.
- `return` only ends the handler. `exit` also only ends the handler and is not a failure (the handler runs in a nested pipeline of PowerShell, and `exit` ends only that pipeline; if it has an argument, as in `exit (Get-Code)`, that expression runs first). The output of the handler appears all together after the handler has ended (`Write-Host` and warnings appear at once). Even if the handler fails, the output written until then appears before the failure message. An error that does not stop the handler (one written by `Write-Error` with `-ErrorAction Continue`) goes to standard error in the same short form as a failure (`KIND: REASON` and `  at HANDLER:LINE`), and the call still succeeds. A failure while the output is being written (such as an object whose `ToString()` throws an exception) is a failure of the call.
- To read another file, use `.` as in `. (Join-Path $Plugin.Dir 'lib/word.ps1')`. `Import-Module` can be used too. Such files are read from the disk right after the editor has checked the folder (the same as files that Python, Ruby and PHP import). Functions read with `.` belong to that call only.
- When an error is raised, the call fails. The message is the kind (such as `RuntimeException`; `ParseError` for a syntax error, `EditorError NUMBER:` for a failure of `Editor`), the reason and `HANDLER:LINE`. The line is that of the handler file. The process stays and takes the next call.
- The functions of the objects, such as `$Plugin.GetOption('section', 'key')`, are functions with the same spelling. A `$null` at the end of the arguments counts as omitted.
- The output of each call is written before its answer.
