<!-- ja: 1d561004b544631e -->
<!-- not a name: 中止 -->
# Using Macros

A macro is a file that carries out operations of the editor on a document, one after the other. It turns repeated work into a single run. MATSU Editor has two forms of macros.

- **Key macros** (`.mac`). You record operations and play them back later. You do not have to write a program. They are described in [Key Macros](key-macro.md).
- **Scripts**. You write the operations in a language such as Lua, JavaScript or Python. You can use conditions and loops.

Both call the macro functions of SAKURA Editor (`InsText`, `GoFileTop` and so on) by the same names. The functions are listed in the "Macro Functions" chapters.

## Languages

The extension decides the language and how the macro runs.

| Extension | Language | How it runs | What you install |
|---|---|---|---|
| `.mac` | Key macro | MATSU Editor itself | Nothing |
| `.lua` | Lua | The bundled `matsu-script` | Nothing |
| `.js` | JavaScript (QuickJS) | The bundled `matsu-script` | Nothing |
| `.upy` | MicroPython | The bundled `matsu-script` | Nothing |
| `.mruby` | mruby | The bundled `matsu-script` | Nothing |
| `.mjs` `.cjs` | JavaScript (Node.js) | External | Node.js |
| `.ts` | TypeScript | External (Node.js removes the types) | Node.js: 22.18 or later in the 22 series, 23.6 or later in the 23 series, any version from 24 on (23.0 to 23.5 and versions before 22.18 give an error) |
| `.py` | Python | External | Python |
| `.rb` | Ruby | External | Ruby |
| `.php` | PHP | External | PHP |
| `.ps1` | PowerShell | External | PowerShell |
| `.pl` | Perl | External | Perl |
| `.el` | Emacs Lisp | External | Emacs 30 or later |
| `.applescript` | AppleScript | External (macOS only) | Nothing (`osascript` is part of the system) |

- The "bundled" languages run without installing anything. A separate program next to MATSU Editor, `matsu-script`, runs them.
- The "external" languages use the interpreter that you installed. It is looked for in `PATH` (Python is `python` on Windows and `python3` on the other systems; Node.js is `node`).
- `.js` runs on the bundled QuickJS. To run a macro on Node.js, use the extension `.mjs`.
- Only the lower-case extension `.ts` is TypeScript. `.TS` is not treated as a TypeScript macro.
- VBScript (`.vbs`) does not run. [Moving from VBScript](from-vbscript.md) tells how to rewrite it.
- An external interpreter starts as a separate process each time a macro runs. If a macro does not stop, it is enough to end that process.

## How to run a macro

Run a macro in one of these ways.

- **Run a Macro by Name...** in the **Tool** menu. Choose a file, and it runs. The field for the file type lists only the languages that run on this system.
- Register it on the **Macro** page of **Common Settings**, and call it with a key, from a menu or from the toolbar. You can register up to 50 macros. On this page you can also choose macros that run by themselves after a file is opened, after the type is changed, and before a file is saved.
- Use `-M=` on the command line to run it after the start. `-MTYPE=` tells whether what you pass to `-M=` is the code of the macro itself or a file.

While a script runs, the output panel at the bottom of the window shows the output of the script and the messages of the editor (start, end, errors). You can stop the script with **Stop** in the panel. When the time in **Ask to cancel after** on the **Macro** page of **Common Settings** (default: 10 seconds) has passed, a box also asks whether to stop it.

Errors come with a line number.

## Writing a script

In a script, the name `Editor` is there from the start. You do not write `require` or `import`. The functions of `Editor` have the same names and arguments as the macro functions of SAKURA Editor.

| Language | Example of a call |
|---|---|
| Lua, JavaScript, TypeScript, Python, MicroPython | `Editor.InsText("text")` |
| Ruby, mruby | `Editor.InsText("text")` (you can leave out the parentheses) |
| PHP | `Editor::InsText("text");` |
| Perl | `Editor->InsText("text");` |
| PowerShell | `$Editor.InsText("text")` |
| Emacs Lisp | `(editor-ins-text "text")`. The names are in kebab case, with `editor-` in front. When the name is not fixed, call `(editor-call "name" ...)` |
| AppleScript | `editorCall("InsText", {"text"})` |

- Line numbers and columns count from 1. Columns are counted in UTF-16 units, so an emoji and the like count as 2.
- A function that returns a value gives you that value directly. The result of a function that returns none is an empty value.
- When the editor refuses a call, for example because an argument is wrong, you get an error in the form of the language.
  - Lua, JavaScript, TypeScript, Python, MicroPython, Ruby, mruby, PHP, Perl: the exception `EditorError` is raised. It has `code` (the number) and `message` (the reason). In Lua, catch it with `pcall` and read `code` and `message`
  - PowerShell: read the number with `Get-EditorErrorCode $_`
  - Emacs Lisp: the signal `editor-error` is raised. Its data is a list of two items, the number and the reason (catch it with `condition-case` and read the data)
  - AppleScript: an AppleScript error is raised. The error number is the number of the editor, and the text has the form `EditorError number: reason`
- The standard output of the language, such as `print` or `console.log`, goes to the output panel.

A short example in Lua. It adds a title in line 1 and prints the number of lines.

```lua
Editor.GoFileTop()
Editor.InsText("# memo\n")
print("lines:", Editor.GetLineCount(0))
```

[Sample Macros](samples.md) has somewhat longer examples for each language.

## Differences from SAKURA Editor

- The languages of the scripts differ. SAKURA Editor leaves them to the script engines of Windows (JScript, VBScript and so on). MATSU Editor runs the languages in the table above in a separate process.
- PPA macros (`.ppa`) do not run.
- You can type in the document while a macro runs. SAKURA Editor blocks the window during a macro.
- You can stop a macro (**Stop** in the panel). SAKURA Editor has no way to stop its macros.
- Functions that open a dialog or a panel wait until it is closed. This wait does not count toward the time limit.
- The parts of SAKURA Editor macros that depend on the script system of Windows, such as `WScript.*` and `ActiveXObject`, do not work.
