<!-- ja: dfee03380da66ce0 -->
# Lua

The extension is `.lua`. Scripts run with `matsu-script`, which is bundled with MATSU Editor. There is nothing to install. Examples of calls are in the chapter "Using Macros".

## Interpreter

| Item | Description |
|---|---|
| Version | Lua 5.4 |
| Build | The Rust crate `mlua` takes in the C sources and builds them together with the program |
| License | MIT |
| Plugins | Can run. See "Running as a plugin" below |

## Standard library

The standard library of Lua can be used, including `io`, which opens files. The bundled interpreter is not locked in: a script can read and write files with your rights.

`print` applies `tostring` to all arguments, separates them with tabs and writes them as one line. Output is passed on at once, so its order relative to the calls of `Editor` never changes. `io.write` and `io.stderr` also write without buffering.

## Encoding

- Save scripts as UTF-8 (a BOM is removed).
- Strings that you pass to the functions of `Editor` must be valid UTF-8. For any other string, no characters are replaced to let it through: it is an error (`EditorError`, number `-32602`).
- A floating-point number with an integer value (such as `2.0` from `4 / 2`) is passed as an integer.
- Tables and functions cannot be passed as arguments. Passing one gives the error `-32602`.
- A `nil` at the end of the arguments counts as omitted.
- A `null` in a return value becomes `nil`. A `null` in the middle of an array becomes a hole.

## Errors

When a function of `Editor` fails, it throws an `EditorError` value. You can catch it with `pcall`.

| Field | Description |
|---|---|
| `code` | The number of the error |
| `message` | The reason |
| `where` | The place of the call (in the form `NAME:LINE:`) |

If you do not catch it, the script ends, and the error goes to standard error in the form `NAME:3: EditorError -32602: ...`. Errors of Lua itself also begin with `NAME:LINE:`. The name is the path of the script.

When the first line begins with `#` (a shebang), that line is made a comment and the line numbers stay the same.

## Running as a plugin

- Each handler file gets a Lua state (`lua_State`) of its own. While the process is kept (`UseCache=1` or `Resident=1`), the next call of the same file uses the same state. Put things that you want to keep between calls in global variables. A `local` is gone after each call. The global variables of another file cannot be seen.
- The text of the handler is the contents of the file as they are, run as one chunk. `return` only ends the handler. `os.exit()` (with any argument) also only ends the handler and is not a failure.
- `Plugin`, `Outline` and `Complement` (and `Indent` for `SmartIndent`) are globals. Call their functions with a dot, as with `Editor` (`Plugin.GetOption('A', 'B')`, `Complement.AddList(word)`). A `nil` at the end of the arguments counts as omitted.
- There are `Plugin.id` (the ID of the plugin), `Plugin.dir`, `Plugin.jack` and `Plugin.args` (a table with the arguments of the call, or `nil` if there are none) ([What a Handler Can Use](plugin-api.md)).
- `Complement.AddList` turns numbers and booleans into strings.
- When an error is raised, the call fails. The message has the line number of the handler file.
- Output to standard error reaches the editor before the call ends.
