<!-- ja: 55ad57da4eac0c0e -->
# Ruby

The extension is `.rb`. Scripts run with the Ruby that you installed. This is different from `.mruby` of mruby ([mruby](lang-mruby.md)).

## Interpreter

| Item | Description |
|---|---|
| Name that is started | `ruby` (looked for in `PATH`) |
| Version | No minimum version is checked |
| Plugins | Can run. See "Running as a plugin" below |

## Behavior

- Ruby is started with `ruby -E UTF-8`. Whatever the language settings of the OS are, strings and files are treated as UTF-8.
- The script is read with `load`. Line numbers are those of the file.
- `Editor` and `EditorError` are top-level constants. No `require` is needed.
- The parentheses of the functions of `Editor` can be left out (`Editor.InsText "text"`).

## Standard library

The standard library of your Ruby and the gems that you installed can be used as they are. MATSU Editor loads `json`.

## Encoding

- Standard input and output are treated as bytes. Output is UTF-8. Line breaks do not become CR LF, not even on Windows.
- Save scripts as UTF-8.

## Errors

`EditorError` inherits from `StandardError`. It has `code`.

An uncaught exception goes to standard error in the form of Ruby. The script ends with exit code 1.

## Running as a plugin

When the extension of the handler is `.rb`, your Ruby runs it.

- The text of the handler runs with `instance_eval` in an `Object`, one for each file. `self` is that object, so while the process is kept (`UseCache=1` or `Resident=1`), an `@variable` and a `def` of the handler are carried over to the next call of the same file. The text runs from the beginning at every call, so read a value of the previous call in a form like `@count = (@count || 0) + 1`. Local variables are not carried over. The object of another file cannot be seen.
- `Editor`, `EditorError`, `Plugin`, `Outline` and `Complement` (and `Indent` for `SmartIndent`) are top-level constants. No `require` is needed ([What a Handler Can Use](plugin-api.md)).
- If you define a constant in the handler, the second call gives the warning "already initialized constant". Write constants in another file and `require` it.
- The first place where `require` looks is the folder of the plugin. You can read a file in the folder in a form like `require 'lib/word'`. Once a file has been read with `require`, it is not read again.
- `exit` only ends the handler. It is not a failure. `return` also only ends the handler (you can use it to end early). The local variables of the handler are separate from the variables of MATSU Editor, and changing them has no effect there.
- When an exception is raised, the call fails. The message has the line number of the handler file.
- The functions of the objects, such as `Plugin.GetOption('section', 'key')`, are functions with the same spelling. A `nil` at the end of the arguments counts as omitted.
- The text that you agreed to: the editor compares the SHA-256 of the handler file with the one that you agreed to, and runs only the text it has checked. Files that the handler reads with `require` are read from the disk right after the editor has checked the folder (there is no way yet to pass only the text that you agreed to, as there is for `.mjs` and `.ts` of Node.js).
