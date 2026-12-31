<!-- ja: bcd86aaee8fb581d -->
# What Is a Plugin

A plugin is one folder. It contains the definition file `plugin.def` and script files (handlers). When a moment that the definition file declares comes, MATSU Editor runs its handler.

A macro runs once when you run it, and then ends. A plugin is called each time its moment comes, even when you do not run it yourself. Such a moment is called a "jack".

The plugin feature is off by default. Nothing runs until you turn it on on the **Plugin** page of **Common Settings** and enable each plugin ([Installing a Plugin](plugin-install.md)).

## List of jacks

There are 11 jacks. In `[Plug]` of the definition file you write the name of the jack and the handler.

| Jack | When it is called | Page |
|---|---|---|
| `Command` | When you choose a command of the plugin | [Commands](plugin-commands.md) |
| `EditorStart` | When a window has been made | [Events](plugin-events.md) |
| `EditorEnd` | When a window closes | [Events](plugin-events.md) |
| `DocumentOpen` | After a file is opened | [Events](plugin-events.md) |
| `DocumentClose` | Before a file is closed | [Events](plugin-events.md) |
| `DocumentBeforeSave` | Before saving | [Events](plugin-events.md) |
| `DocumentAfterSave` | After saving | [Events](plugin-events.md) |
| `Outline` | When the outline analysis is made | [Outline](plugin-outline.md) |
| `SmartIndent` | After a line break or the like is typed | [Smart Indent](plugin-smart-indent.md) |
| `Complement` | When the input completion opens (the one chosen in **File Type Settings**) | [Input Completion](plugin-complement.md) |
| `ComplementGlobal` | When the input completion opens (all file types) | [Input Completion](plugin-complement.md) |

No jack runs at every key press. `SmartIndent` is called only for a line break and for the characters named in the definition file. The input completion calls once, when the completion opens.

## Languages that can run now

The extension of the handler decides its language.

| Extension | What runs it |
|---|---|
| `.js` | The bundled QuickJS ([JavaScript (QuickJS)](lang-quickjs.md)) |
| `.lua` | The bundled Lua ([Lua](lang-lua.md)) |
| `.upy` | The bundled MicroPython ([MicroPython](lang-micropython.md)). `.py` is for the Python that you installed |
| `.mruby` | The bundled mruby ([mruby](lang-mruby.md)). `.rb` is for the Ruby that you installed |
| `.cjs` | The Node.js that you installed ([JavaScript (Node.js) and TypeScript](lang-node.md)). `.mjs` (ES modules) and `.ts` (TypeScript) can run too |
| `.py` | The Python that you installed ([Python](lang-python.md)) |
| `.rb` | The Ruby that you installed ([Ruby](lang-ruby.md)) |
| `.php` | The PHP that you installed ([PHP](lang-php.md)) |
| `.ps1` | The PowerShell that you installed ([PowerShell](lang-powershell.md)). `pwsh` (PowerShell 7) is looked for; on Windows, Windows PowerShell 5.1 is used when `pwsh.exe` is not in `PATH` |
| `.pl` | The Perl that you installed ([Perl](lang-perl.md)) |
| `.el` | The Emacs Lisp of the Emacs that you installed ([Emacs Lisp](lang-emacs-lisp.md)) |
| `.applescript` | `osascript` of macOS ([AppleScript](lang-applescript.md)). Only on macOS |

These are the same in every language: your agreement, the time limits, the stop after 3 failures in a row, keeping the process with `UseCache=1` and `Resident=1`, and the objects such as `Plugin`. The external languages (Node.js, Python, Ruby, PHP, PowerShell, Perl, Emacs Lisp) do not run unless you have installed the interpreter; without it, a message "Cannot start `<language>`" appears. For AppleScript there is nothing to install on macOS, because macOS has `osascript`. On Windows and Linux it cannot run: when you choose a command, the status bar shows "AppleScript macros run only on macOS (they need osascript)". Where the call is automatic, such as an event, it is skipped without a message.

One plugin can have handlers in different languages. Each language runs in a process of its own. Failures are counted for the plugin, whatever the language: 3 failures in a row stop the plugin.

When the extension of a handler is not in the table above (except `.vbs`), choosing the command shows in the status bar "`<handler>` cannot run. The handler of a plugin must be one of .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript (only on macOS), .lua, .mruby and .upy". Where the call is automatic, such as an event, it is skipped without a message.

The list shows that the following plugins cannot be used, and you cannot enable them.

- Plugins whose type (`Type` in `[Plugin]`) is `dll`. The list shows "DLL plugins cannot be used".
- Plugins whose type is none of `wsh`, `script` and `dll`.
- Plugins that have a VBScript file (`.vbs`, `.vbe`) as a handler. The list shows "VBScript cannot be used".

## Differences from SAKURA Editor

- Adding a plugin does not make it run. You have to enable each plugin and agree on the confirmation screen. In SAKURA Editor a plugin runs as soon as it is added.
- Calls have a time limit ([Time Limits and Failures](plugin-limits.md)). SAKURA Editor has none.
- After 3 failures in a row the plugin is stopped.
- `SmartIndent` and the input completion are called at fewer moments. SAKURA Editor calls them at every character typed.
- The languages differ. SAKURA Editor uses the script engines of Windows (JScript and others). MATSU Editor runs `.js` with QuickJS. There is no `WScript` and no `ActiveXObject`; a handler that uses them ends with an error.
- Events that happen while a command of a plugin is running, or while a macro is running one of its calls, are given to no plugin. While a macro waits for the end of a save or a load, the events of that save or load are given.
- SAKURA Editor has one document in a window, but MATSU Editor has tabs. A plugin works on the document that caused the call ([What a Handler Can Use](plugin-api.md)).
