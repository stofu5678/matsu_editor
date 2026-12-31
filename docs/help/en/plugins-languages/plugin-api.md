<!-- ja: 058b6f0878e2297a -->
# What a Handler Can Use

You write a handler as `.js` for QuickJS ([JavaScript (QuickJS)](lang-quickjs.md)), `.cjs`, `.mjs` or `.ts` for Node.js ([JavaScript (Node.js) and TypeScript](lang-node.md)), `.py` for Python ([Python](lang-python.md)), `.rb` for Ruby ([Ruby](lang-ruby.md)), `.php` for PHP ([PHP](lang-php.md)), `.ps1` for PowerShell ([PowerShell](lang-powershell.md)), `.pl` for Perl ([Perl](lang-perl.md)), `.lua` for Lua, `.upy` for MicroPython, `.mruby` for mruby, `.el` for Emacs Lisp, or `.applescript` for AppleScript. A handler has the same `Editor` and `EditorError` as a macro from the start (QuickJS and Node.js also have `console`). Besides these, there are objects for plugins.

The "Rules for writing" below are those of `.js` for QuickJS. How Lua, MicroPython, mruby, Node.js, Python, Ruby, PHP, PowerShell, Perl, Emacs Lisp and AppleScript behave is described under "Running as a plugin" on the page of each language. The names of the objects and their functions are the same in every language. In Lua, MicroPython, mruby, Python and Ruby you write `Plugin.GetOption('A', 'B')`, in PHP `Plugin::GetOption('A', 'B')`, in PowerShell `$Plugin.GetOption('A', 'B')` and in Perl `Plugin->GetOption('A', 'B')`: the functions have the same spelling. In Emacs Lisp you write `(plugin-get-option "A" "B")`, and in AppleScript `editorCall("Plugin.GetOption", {"A", "B"})`. The page of each language shows which names correspond.

## Rules for writing

- Save the file as UTF-8. A BOM at the beginning is removed. A file that is not UTF-8 cannot run.
- The contents of the file run as the body of a function. The first line stays the first line, so the line numbers of errors are those of the file.
- `let`, `const`, `class`, `var` and functions belong to that call only. However often the same file is called, no error comes from declaring the same name twice.
- Put things that you want to keep until the next call in `globalThis`.
- Only the next calls of the same file see what you kept. Each handler file has a separate environment. Other files do not see it.
- Things are kept only while the process is kept. A plugin that sets neither `UseCache=1` in `[Wsh]` nor `Resident=1` in `[Matsu]` runs in a new process at every call, so nothing is kept ([Writing plugin.def](plugin-def.md)).
- The default is sloppy mode, not strict mode, because some plugins for SAKURA Editor assign to names that are not declared. If you write `"use strict"` at the beginning of the file, that file runs in strict mode.
- `this` is `globalThis`.
- There is no `require` and no `module`.

## `Editor`

The same functions as in macros can be used with the same names and arguments (the "Macro Functions" chapters). They work on the document that caused the call.

- The target document is fixed during the call. It does not change when you switch to another tab.
- When that document is closed, or the window loads another document, the calls of `Editor` return an error. The process is stopped too.
- What a plugin does with `Editor` is not recorded in key macros.
- What one call did to the document can be undone in one step with Undo. Calls of the input completion, and calls made while you are converting text with the IME, are not put together this way.
- Functions that wait for the user or for time, such as `MessageBox`, the dialogs that select a file and `Sleep`, are errors inside a plugin.

## `Plugin`

| Name | Description |
|---|---|
| `Plugin.id` | The `Id` of the plugin |
| `Plugin.dir` | The path of the folder of the plugin |
| `Plugin.jack` | The name of the jack that is being called |
| `Plugin.args` | The arguments of the call (table below) |
| `Plugin.GetPluginDir()` | The path of the folder of the plugin |
| `Plugin.GetDef(section, key)` | A value of `plugin.def`. An empty string if there is none |
| `Plugin.GetOption(section, key)` | The value of an option. If it is not in the file with the values, the default in `plugin.def`. If it is in neither, an empty string. The file is read again at every call |
| `Plugin.SetOption(section, key, value)` | Writes the value of an option to the file at once. `value` cannot be omitted. A value that is not a string is written in its JSON form |
| `Plugin.GetString(n)` | `S[n]` of `[String]`. When `n` is 0, the name of the language (`ja_JP`). An empty string for anything other than 0 to 99 |
| `Plugin.GetCommandNo()` | In the `Command` jack, the number of the command that was called. 0 elsewhere |
| `Plugin.AddCommand(handler, label, icon)` | Adds one command. See below |

The contents of `Plugin.args` depend on the jack.

| Jack | `Plugin.args` |
|---|---|
| `Command` | `{command: number of the command that was called}` |
| `SmartIndent` | `{char: typed character}` |
| `Complement`, `ComplementGlobal` | `{word: word before the cursor, option: options of the completion}` |
| Others | `{}` |

### `Plugin.AddCommand`

Adds a command to the running plugin. `handler` is the name of a file in the folder of the plugin. A file outside the folder is an error. If you omit `label`, `handler` becomes the name.

- The added command appears in the menu, in the key assignment and on the toolbar ([Commands](plugin-commands.md)).
- Adding the same `handler` and `label` again and again makes only one command. This is for plugins that add a command each time a window opens.
- One plugin can have up to 49 commands. More is an error.
- An added command stays until the plugin is disabled or removed. When `plugin.def` comes to have a command with the same number, the one of `plugin.def` is used.

## `Outline`, `Indent`, `Complement`

| Object | When it exists | Description |
|---|---|---|
| `Outline` | Only in a call of the `Outline` jack | `AddFuncInfo`, `AddFuncInfo2`, `AddFuncInfo3`, `AddFuncInfo4`, `SetTitle`, `SetListType`, `SetLabel`. See [Outline](plugin-outline.md) |
| `Indent` | In a call of the `SmartIndent` jack | `GetChar()`. Returns the typed character. For Enter it is `"\r"`. See [Smart Indent](plugin-smart-indent.md) |
| `Complement` | In a plugin | `GetCurrentWord()`, `GetOption()`, `AddList(word)`. See [Input Completion](plugin-complement.md) |

Using the `Outline` object outside the `Outline` jack is an error. Using `Complement.AddList` outside a call of the completion is an error too.

## How a call ends, and errors

- After the handler has ended, the work of `async` functions and `.then` is also waited for. A rejection that nothing handled is treated as an error.
- When a handler throws an exception or has a syntax error, the output panel shows an error with the line number ([Time Limits and Failures](plugin-limits.md)).
- Output such as that of `console.log` goes to the output panel. `console.error` and `console.warn` are treated as output to standard error. An automatic call, such as an event or a completion, does not show the output panel when it went well and wrote no output.

## Differences from SAKURA Editor

- The document that caused the call is fixed. SAKURA Editor has one document in a window, so it does not have this problem.
- A command added with `Plugin.AddCommand` exists once for the whole of MATSU Editor, not for each window.
- Dialogs and `Sleep` cannot be used.
- There is no `WScript` and no `ActiveXObject`.
