<!-- ja: 3a83a77b79036dee -->
# Perl

The extension is `.pl`. Scripts run with the Perl that you installed.

## Interpreter

| Item | Description |
|---|---|
| Name that is started | `perl` (looked for in `PATH`) |
| Version | `JSON::PP`, which is part of the standard modules since Perl 5.14, is used to handle JSON. Older versions of Perl have not been tested |
| Plugins | Can run. See "Running as a plugin" below |

## Behavior

- Perl is started with `perl -`. MATSU Editor passes the boot program and the definition of `Editor` on standard input. No file is opened, so Perl on Windows cannot fail by opening a file name in the ANSI code page.
- The environment variable `PERL5OPT` is removed before the start. This way nothing can switch modules or settings behind your back.
- The script runs with `eval` and a `#line` directive. Errors show the name and the line of the script itself.
- `use strict` and `use warnings` are not added to the script. It is the same as running it with `perl script.pl`. Write them yourself if you need them.
- Call `Editor` with class methods (`Editor->InsText("text");`). No `use` is needed.
- `$0` is the name of the script.

## Standard library

The standard modules of your Perl and the modules that you installed can be used as they are.

## Encoding

- String literals of the script are treated as characters (decoded strings).
- Standard output and standard error have the layer `:raw:utf8`. Strings are written as characters in UTF-8. Line breaks do not become CR LF, not even on Windows.
- Save scripts as UTF-8 (a BOM is removed).

## Errors

When a function of `Editor` fails, it throws an `EditorError` object with `die`.

| Method | Description |
|---|---|
| `code` | The number of the error |
| `message` | The reason |
| `file`, `line` | The place of the call |
| `as_string` | `EditorError NUMBER: REASON at FILE line LINE.` |

It goes to standard error in the form `... at FILE line LINE.`, the same as an ordinary error of Perl. The script ends with exit code 1.

## Running as a plugin

When the extension of the handler is `.pl`, your Perl runs it.

- MATSU Editor passes the text of the handler at every call (the text that was checked when you agreed). It runs with `eval` in `package main`. It has a `#line` directive, so the line numbers are those of the handler file.
- `Editor`, `EditorError`, `Plugin`, `Outline`, `Complement` and `Indent` are classes. Call them with class methods (`Plugin->GetOption('section', 'key')`; the name of the jack is `Plugin->jack`, the arguments are `Plugin->args`, the ID of the plugin is `Plugin->id`, the folder is `Plugin->dir`). `Indent->GetChar` returns the typed character only for `SmartIndent` (elsewhere it is an empty string) ([What a Handler Can Use](plugin-api.md)). No `use` is needed.
- The handler does not see the `my` variables of MATSU Editor (`@_` is empty too). A `my` variable of the handler belongs to that call only. While the process is kept (`UseCache=1` or `Resident=1`), hold values that you want to carry over to the next call in package variables, such as `our $count; $count++;`. Functions defined with `sub` stay too (defining them again at the next call is not an error).
- `return` only ends the handler. `exit` also only ends the handler and is not a failure (`exit` is replaced by a form that ends only the handler; an `exit` inside an `eval` of the handler itself is caught by that `eval`). `die` makes the call fail. Note: when the `return` that ends the handler has no value, and an `eval { ... }` of the handler itself failed before it and left `$@` set, the call is treated as a failure. Give `return` a value, as in `return 1;`, or clear it with `$@ = '';`.
- You can read a file in the folder of the plugin in a form like `require 'lib/word.pl';` (the folder of the plugin is first in `@INC`). Such files are read from the disk right after the editor has checked the folder (the same as files that Python, Ruby and PHP import). Once a file has been read with `require`, it is not read again.
- The message of a failure has the ordinary form of Perl (`... at HANDLER line LINE.`). The same is true for a syntax error (`syntax error`) and a failure of `Editor` (`EditorError NUMBER: REASON`). The process stays and takes the next call.
- The functions of the objects, such as `Plugin->GetOption('section', 'key')`, are functions with the same spelling. An `undef` at the end of the arguments counts as omitted.
