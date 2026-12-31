<!-- ja: 5099c5e06020ed3b -->
# mruby

The extension is `.mruby`. Scripts run with mruby in `matsu-script`, which is bundled with MATSU Editor. There is nothing to install. Building it does not need Ruby either.

`.rb` runs with the Ruby that you installed ([Ruby](lang-ruby.md)).

## Interpreter

| Item | Description |
|---|---|
| Version | mruby 4.0.0 (the upstream tag `4.0.0`) |
| Build | The C sources and the generated files are built together with the program (crate `matsu-mruby-sys`) |
| License | MIT |
| Plugins | Can run. See "Running as a plugin" below |

mruby is a small Ruby for embedding. It is not the same as CRuby. Much of the standard library of CRuby is missing.

## Standard library

The following is included, limited to what macros use.

| Kind | Included |
|---|---|
| Language extensions | Extension methods of `String`, `Array`, `Hash`, `Numeric`, `Range`, `Symbol`, `Object`, `Kernel`, `Class`, `Proc`, `Comparable`, `Enumerable` |
| Numbers | Big integers (such as `2**70`), `Math`, `rand` and `Random` |
| Formatting | `format`, `sprintf`, `String#%`, `Array#pack`, `String#unpack` |
| Data | `Set`, `Struct`, `Data` |
| Time | `Time` and `strftime` |
| Control | `Enumerator` (including lazy and chained ones), `Fiber`, `catch` and `throw`, `loop` |
| Reflection | `define_method`, `instance_variable_get`, `Method`, `eval`, `binding`, `ObjectSpace` |

The following is not included. There is no exchange with files or the outside at all.

- `IO`, `File`, `Dir`, sockets, `sleep`, running external commands
- `Rational`, `Complex`

There is no `require`.

`puts`, `printf`, `pp`, `warn`, `$stdout` and `$stderr` belong to the original input/output module of mruby, so MATSU Editor defines them again. `puts` flattens an array and writes one element per line.

## Encoding

- Save scripts as UTF-8. A BOM at the beginning is removed.
- Strings are UTF-8. If you pass a string that is not valid UTF-8 to a function of `Editor`, no characters are replaced: it is an error.
- A floating-point number with an integer value is passed as an integer.
- A `nil` at the end of the arguments counts as omitted. Parentheses can be left out.

## Errors

`EditorError` (inherits from `StandardError`) has `code`. The line of the call is in the `backtrace` of the exception. There is no `where`.

An uncaught exception goes to standard error in the form `NAME:LINE: MESSAGE (CLASS)`. Syntax errors have the same form. The script ends with exit code 1.

## Running as a plugin

The bundled mruby runs handlers with the extension `.mruby`. `.rb` runs with the Ruby that you installed ([Ruby](lang-ruby.md)).

- The loop that waits for calls is written in Ruby (`mruby_plugin.rb`). The text of the handler runs with `instance_eval` of an object, one for each file. While the process is kept (`UseCache=1` or `Resident=1`), the instance variables and methods of that object stay for the next call of the same file. The object of another file cannot be seen. Local variables are gone after each call. Global variables (`$x`) and constants are shared by all files.
- `return` in a handler only ends the handler.
- `Plugin`, `Outline` and `Complement` (and `Indent` for `SmartIndent`) are constants. There are `Plugin.id`, `Plugin.dir`, `Plugin.jack` and `Plugin.args` (a hash with the arguments of the call, whose keys are strings, or `nil` if there are none) ([What a Handler Can Use](plugin-api.md)).
- The functions are methods with the same spelling (`Plugin.GetOption('A', 'B')`). A `nil` at the end of the arguments counts as omitted. `Complement.AddList` applies `to_s` to its argument.
- When an exception is raised, the call fails. The message has the form `NAME:LINE: MESSAGE (CLASS)`.
- Output to standard error (`$stderr.puts`) reaches the editor before the call ends.
