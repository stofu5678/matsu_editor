<!-- ja: 77f12377c74e5cb1 -->
# Plugins and Scripting Languages

This chapter is about two things.

- **Plugins**. A plugin is a set of scripts that MATSU Editor calls at fixed moments (when you choose a command, before a file is saved, and so on).
- **Scripting languages**. For each language in which you can write macros and plugins: the version of the program that runs it (the interpreter), the standard library you can use, the encoding, how errors are shown, the time limit, and how to stop a script.

How to use macros, the table of languages and file extensions, and the way each language writes a call are in the chapter "Using Macros". They are not repeated here. The **Plugin** page of **Common Settings** (its buttons and list) is in the chapter "Commands: Options (Common Settings)".

## Plugins

| Page | Description |
|---|---|
| [What Is a Plugin](plugin-concept.md) | How it differs from a macro, the list of moments when it runs, the languages that can run now |
| [Installing a Plugin](plugin-install.md) | Where to put it, adding it, the confirmation when you enable it, detection of changes, removing it |
| [Writing plugin.def](plugin-def.md) | The items of the definition file and their limits |
| [What a Handler Can Use](plugin-api.md) | `Editor` `Plugin` `Outline` `Indent` `Complement` |
| [Commands](plugin-commands.md) | Run when you choose them from a menu, with a key or on the toolbar |
| [Events](plugin-events.md) | Open, close, save, start and end of a window |
| [Outline](plugin-outline.md) | Leave the outline analysis to a plugin |
| [Input Completion](plugin-complement.md) | Add candidates to the completion |
| [Smart Indent](plugin-smart-indent.md) | Leave the indent after a line break to a plugin |
| [Plugin Options](plugin-options.md) | The dialog of the **Properties** button, and where the values are kept |
| [Time Limits and Failures](plugin-limits.md) | The limit for each moment, how errors are shown, stopping |

## Scripting languages

| Page | Description |
|---|---|
| [What All Languages Have in Common](lang-common.md) | Encoding, output, errors, time limits, how to stop |
| [Lua](lang-lua.md) | Bundled. Can also run plugins |
| [JavaScript (QuickJS)](lang-quickjs.md) | Bundled. Can also run plugins |
| [MicroPython](lang-micropython.md) | Bundled. Can also run plugins |
| [mruby](lang-mruby.md) | Bundled. Can also run plugins |
| [JavaScript (Node.js) and TypeScript](lang-node.md) | External. Can also run plugins |
| [Python](lang-python.md) | External. Can also run plugins |
| [Ruby](lang-ruby.md) | External. Can also run plugins |
| [PHP](lang-php.md) | External. Can also run plugins |
| [PowerShell](lang-powershell.md) | External. Can also run plugins |
| [Perl](lang-perl.md) | External. Can also run plugins |
| [Emacs Lisp](lang-emacs-lisp.md) | External. Can also run plugins |
| [AppleScript](lang-applescript.md) | External (macOS only). Can also run plugins |
