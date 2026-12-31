<!-- ja: 9bb34128be8d4c98 -->
# PHP

The extension is `.php`. Scripts run with the PHP that you installed (the command line version of `php`).

## Interpreter

| Item | Description |
|---|---|
| Name that is started | `php` (looked for in `PATH`) |
| Version | No minimum version is checked |
| Plugins | Can run. See "Running as a plugin" below |

## Behavior

- The script is read with `require` in the global scope. Line numbers are those of the file.
- Begin the file with `<?php`, like any PHP file.
- `Editor` is a class with static methods (`Editor::InsText("text");`). `EditorError` is a class that inherits from `Exception`. No `require` is needed.
- `$argv` and `$_SERVER['SCRIPT_FILENAME']` of the script point to the script itself.
- PHP is started with the following settings. They make an error appear only once on standard error, as plain text and not as HTML.

| Setting | Value |
|---|---|
| `display_errors` | `stderr` |
| `log_errors` | `0` |
| `html_errors` | `0` |
| `error_reporting` | `E_ALL` |
| `output_buffering` | `0` |

## Standard library

The standard functions of your PHP and its enabled extensions can be used as they are.

## Encoding

- Save scripts as UTF-8.
- A string of PHP is a sequence of bytes. Strings that you pass to the functions of `Editor` must be valid UTF-8. Otherwise an exception is raised when they are sent (because `json_encode` fails).

## Errors

`getCode()` of `EditorError` is the number of the error.

An uncaught exception or an error of PHP goes to standard error with its line number. PHP decides the exit code.

## Running as a plugin

When the extension of the handler is `.php`, your PHP runs it.

- The text of the handler runs with `eval` in the global scope. Begin the file with `<?php`, like any PHP file (you can also write `declare(strict_types=1);`). Line numbers are those of the file.
- `Editor`, `EditorError`, `Plugin`, `Outline`, `Complement` and `Indent` are classes. Call them with static methods (`Plugin::GetOption('section', 'key')`; the name of the jack is `Plugin::$jack`, the arguments are `Plugin::$args`). `Indent::GetChar()` returns the typed character only for `SmartIndent` (elsewhere it is an empty string). No `require` is needed ([What a Handler Can Use](plugin-api.md)).
- Variables are global variables. While the process is kept (`UseCache=1` or `Resident=1`), they are carried over to the next call. They are not separate for each file. The text runs from the beginning at every call, so read a value of the previous call in a form like `$count = ($count ?? 0) + 1`.
- Variables whose name begins with `$_matsu_` belong to MATSU Editor. Do not use them in a handler. `return` only ends the handler.
- If you declare a `function` or a `class` in the handler, PHP stops at the second call with "Cannot redeclare" (the process ends and the call fails). Write declarations in another file and `require_once` it.
- The first place where `require_once` and the like look (`include_path`) is the folder of the plugin. You can read a file in the folder in a form like `require_once 'lib/word.php';`.
- `exit` and `die` end the process of PHP. Do not use them to end a handler (the call fails).
- When an exception is raised, the call fails. The message has the line number of the handler file. The same is true for a syntax error (`ParseError`). Warnings of PHP go to standard error. Their line number is that of `eval()'d code`.
- The functions of the objects, such as `Plugin::GetOption('section', 'key')`, are functions with the same spelling. A `null` at the end of the arguments counts as omitted.
- The text that you agreed to: the editor compares the SHA-256 of the handler file with the one that you agreed to, and runs only the text it has checked. Files that the handler reads with `require` are read from the disk right after the editor has checked the folder (there is no way yet to pass only the text that you agreed to, as there is for `.mjs` and `.ts` of Node.js).
