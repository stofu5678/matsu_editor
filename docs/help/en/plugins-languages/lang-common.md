<!-- ja: dcd487ff4fc912db -->
<!-- not a name: 中止 -->
# What All Languages Have in Common

Before the pages of the languages, this page explains what is the same in every language. Which extension belongs to which language is in the chapter "Using Macros".

## How scripts run

A script runs in a process separate from MATSU Editor. If it hangs or loops forever, only that process is affected.

- The bundled languages (Lua, QuickJS, MicroPython, mruby) are run by `matsu-script`, which is next to the program file of MATSU Editor. If it is not there, it is looked for in `PATH`.
- For the external languages, the interpreter that you installed is looked for in `PATH` and started.

| Language | Name that is started |
|---|---|
| JavaScript (Node.js), TypeScript | `node` |
| Python | `python` on Windows, `python3` elsewhere |
| Ruby | `ruby` |
| PHP | `php` |
| PowerShell | `pwsh`. On Windows, `powershell` (Windows PowerShell 5.1) when `pwsh.exe` is not in `PATH` |
| Perl | `perl` |
| Emacs Lisp | `emacs` |
| AppleScript | `osascript` |

At present there is no setting that changes the place of an interpreter. The one found in `PATH` is used. On macOS, when you start MATSU Editor from the Finder or the Dock, the `PATH` of your login shell is used (right after the start, while it has not been read yet, the `PATH` at the start).

On Windows, no console window of the interpreter appears.

When the interpreter cannot be started, the output panel and the status bar show "Cannot start `<language>`" and the reason. When `python` on Windows is only the pointer to the Microsoft Store (exit code 9009), you also see "Python was not found: check that it is installed".

## Encoding

- Save script files as UTF-8.
  - For the bundled languages, PowerShell, Perl, Emacs Lisp and AppleScript, MATSU Editor reads the file and passes its contents to the interpreter. If the file is not UTF-8, "Cannot read `<file>` (save it as UTF-8)" is shown and the script does not run. A BOM at the beginning is removed.
  - For Node.js, Python, Ruby and PHP, the interpreter reads the file. Save it as UTF-8.
- The output of a script is read as UTF-8. Bytes that are not UTF-8 become `U+FFFD` (�). The settings that make the output of an interpreter UTF-8 are on the page of the language.
- Lines and columns are counted from 1. Columns are in UTF-16 units (the chapter "Using Macros").

## Output and errors

The output panel shows the following.

- The standard output of the script, as plain lines.
- The standard error, as errors.
- Notices of the start and the end. The end is one of "Ended normally (exit code 0)", "Ended with an error (exit code N)", "Stopped: the time limit was reached (30 seconds)" and "Stopped".

Output without a line break does not appear in the output panel until a line break comes or the script ends. If you call a function of the editor after such output, the line is not cut: it stays on the same line as the output that follows (in a plugin, the output that is left is shown when the call ends).

An uncaught error goes to standard error with its line number, and the script ends with exit code 1 or another code. In every language the line number is that of the script file. The form of the error text differs between the languages.

When a function of `Editor` fails, it raises an exception in the form described on the page of the language (`EditorError`).

## Time limit and how to stop

- A macro stops after 30 seconds. The time is fixed. MATSU Editor ends the process.
- The time spent waiting in dialogs (`MessageBox`, the dialogs that select a file) and in `Sleep` does not count.
- You can stop a macro at any time with **Stop** in the output panel. It simply ends the process, so it works even in the middle of a loop.
- When the time of **Ask to cancel after** on the **Macro** page of **Common Settings** (10 seconds by default) has passed, a box asks whether to stop (the chapter "Using Macros").
- When a script called from a key macro fails, reaches the time limit or is stopped, the rest of the key macro stops too.

Plugins do not use this limit of 30 seconds. The limit of each moment and how failures are treated are in [Time Limits and Failures](plugin-limits.md). The languages that can run plugins are QuickJS (`.js`), Lua (`.lua`), MicroPython (`.upy`), mruby (`.mruby`), Node.js (`.cjs`, `.mjs`, `.ts`), Python (`.py`), Ruby (`.rb`), PHP (`.php`), PowerShell (`.ps1`), Perl (`.pl`), Emacs Lisp (`.el`) and AppleScript (`.applescript`, macOS only).

## The functions of `Editor`

In every language, the functions of `Editor` are made from the same list (the macro functions of SAKURA Editor and those that only MATSU Editor has). Upper and lower case in the names are distinguished. In some languages a name that begins with a digit (such as `1PageUp`) cannot be written as a method. In those languages, use the form of call that takes the name as a string.

In the bundled languages, a `nil`, `undefined` or `None` at the end of the arguments counts as omitted.
