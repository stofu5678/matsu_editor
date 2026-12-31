<!-- ja: 6bc22fa9b1faae0b -->
# AppleScript

The extension is `.applescript`. It runs only on macOS. It uses `osascript`, which is part of the OS, so there is nothing to install.

On other operating systems it does not run. "AppleScript macros run only on macOS (they need osascript)" is shown. The file types of the dialog that selects a macro do not have it either.

## Interpreter

| Item | Description |
|---|---|
| Name that is started | `osascript` |
| Version | The one that macOS has |
| Plugins | Can run. See "Running as a plugin" below |

## Behavior

- MATSU Editor joins the boot part, your script and an `on run` part into one script, puts it in a temporary folder and runs it with `osascript`. Your script goes inside `script UserMacro ... end script`.
- AppleScript cannot read and write standard input and output by itself. The boot part therefore talks to MATSU Editor with AppleScriptObjC (`NSFileHandle` and `NSJSONSerialization` of Foundation).
- Write the script as ordinary statements. It may have an `on run` of its own, which runs too.
- The line breaks of old Mac files (CR) are treated as LF. Line numbers are those after this change.
- A call is written `editorCall("InsText", {"text"})`. The name is that of the macro function of SAKURA Editor.
- Read the values that MATSU Editor passed with `editorInfo("editor.name")`, `editorInfo("document.path")` and `editorInfo("processId")`. If there is none, it is `missing value`.
- To write to the output panel, use `editorPrint("text")`. `log` goes to standard error. The value of the last expression of the script is not written.

## Standard library

The standard features of AppleScript, and the parts of macOS that can be used through AppleScriptObjC, can be used.

## Encoding

- Save scripts as UTF-8 (a BOM is removed).
- Output is UTF-8. It is written as it is, not turned into ASCII as in the other languages (because standard output on macOS is UTF-8).

## Errors

When a function of `Editor` fails, it is an AppleScript error. The number of the error is the number of the editor, and the text is "EditorError NUMBER: REASON". You can catch it with `try ... on error` and read the number and the text.

`osascript` reports the position of an error as a range of characters. MATSU Editor turns it into `NAME:LINE` of your script and shows it in the output panel. For a range outside your script (the boot part), only the name is shown.

## Running as a plugin

When the extension of the handler is `.applescript`, `osascript` of macOS runs it. This is only on macOS.

- On Windows and Linux it cannot run. You can add and enable the plugin. When the moment to run the handler comes, choosing the command shows "`<handler>` cannot run. The handler of a plugin must be one of .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript (only on macOS), .lua, .mruby and .upy" in the status bar. Where the call is automatic, such as an event, it is skipped without a message.
- MATSU Editor passes the text of the handler at every call (the text that was checked when you agreed). A handler cannot be compiled as a part of the program that waits for calls. The process that waits for calls therefore joins the boot part, the handler (inside `script UserMacro ... end script`) and an `on run` into one script, compiles it with `NSAppleScript` and runs it. The line numbers of the handler are the lines of its text.
- The handler is a script separate from the program that waits for calls, and does not see its variables. The compiled script is remembered by the name of the handler, and while the text is the same, the next call runs the same one. A value put in a `property` therefore stays while the process is kept (`UseCache=1` or `Resident=1`) (`property n : 0` and `set n to n + 1`). When the text has changed, or after a failure, the script is compiled again and the values start from the beginning. Put values that you want to keep after the process has ended in the options of the plugin (`editorCall("Plugin.SetOption", {"section", "key", "value"})`).
- Call the objects such as `Plugin` with `editorCall`, with `Plugin.`, `Outline.` or `Complement.` in front of the name (`editorCall("Plugin.GetOption", {"section", "key"})`, `editorCall("Outline.SetTitle", {"Headings"})`, `editorCall("Complement.AddList", {"word"})`). The functions of `Editor` are the same as in a macro (`editorCall("InsText", {"text"})`).

| What you read | AppleScript |
|---|---|
| The name of the jack | `pluginJack()` |
| The ID and the folder of the plugin | `pluginId()`, `pluginDir()` |
| One of the arguments (text or a number; `missing value` if there is none) | `pluginArg("n")` |
| `Complement.GetCurrentWord`, `GetOption` | `complementGetCurrentWord()`, `complementGetOption()` |
| `Indent.GetChar` | `indentGetChar()` (returns the typed character only for `SmartIndent`; elsewhere it is `""`) |

- `return` only ends the handler. `error number -128` (the number with which a script says "stop quietly") also only ends the handler and is not a failure. Any other `error` makes the call fail.
- You can read the text of a file in the folder of the plugin and run it in a form like `run script (read ((pluginDir() & "/lib/word.applescript") as POSIX file) as «class utf8»)`. A handler is compiled inside a script that uses AppleScriptObjC (`use framework "Foundation"`), so `POSIX file (expression)` is read as an item of `current application` and fails with "Can’t make current application into type file" (-1700). Write `(expression) as POSIX file`. Even for a string literal, as in `POSIX file "/fixed text"`, it is safer to write `"/fixed text" as POSIX file`. Such files are read from the disk right after the editor has checked the folder (unlike the text of the handler, they are not the checked text).
- The text of a failure is the kind of the error, the reason, the number and the place. The line `execution error: REASON (NUMBER)` (`script error: ...` for a compile error) is followed by a line `  at HANDLER:LINE`. For a failure of `Editor`, the reason is `EditorError NUMBER: REASON` and the place is `  at HANDLER (in an editor call)`. When an error happens inside a function of the boot part (such as `editorCall` or `editorInfo`), the line of the handler is not known, because AppleScript has no call history. For such errors other than `EditorError`, the place is `(in a MATSU Editor helper)`. The text of the handler does not appear in the text of a failure. Output written before the call failed (`editorPrint`) is not lost. After a failure the process ends, and the next call starts a new one.
- If you write output without a line break (`editorWrite("text")`) and then call `editorCall`, that output stays on one line.
- When the handler exceeds the time limit ([Time Limits and Failures](plugin-limits.md)), the process is ended.
