<!-- ja: 9df37bb0b3f22ff4 -->
# MicroPython

The extension is `.upy`. Scripts run with MicroPython in `matsu-script`, which is bundled with MATSU Editor. There is nothing to install.

`.py` runs with the CPython that you installed ([Python](lang-python.md)). `.mpy` is the extension of MicroPython bytecode, so it is not used.

## Interpreter

| Item | Description |
|---|---|
| Version | MicroPython 1.29.0 |
| Build | The C sources made with the official embed port are built together with the program (crate `matsu-micropython-sys`) |
| License | MIT. The regex engine (re1.5) is BSD-3-Clause |
| Plugins | Can run. See "Running as a plugin" below |
| Heap | Fixed at 64 MiB. Beyond that, `MemoryError` |

The language is that of MicroPython, not of CPython. Features that CPython has and MicroPython does not have cannot be used.

## Standard library

You can `import` only the built-in modules.

| Module | Remarks |
|---|---|
| `sys` | `sys.platform` is `matsu`. There is no `sys.path` and no `sys.argv` |
| `json` | |
| `math` | |
| `struct`, `array`, `binascii` | |
| `collections` | Has `deque` and `OrderedDict` |
| `heapq` | |
| `re` | See the section below |
| `io` | Has `BytesIO`. There is no class that opens files |
| `errno`, `gc` | |

Opening files, time, random numbers, `os`, the network, `asyncio` and `hashlib` do not exist. `input` and `help` cannot be used either.

### `re`

This is the small `re` of MicroPython (the engine is re1.5 and works on the bytes of UTF-8). It differs from the `re` of CPython as follows.

- Exists: `compile`, `match`, `search`, `sub`, `split` of a compiled pattern, groups, `span`, `start`, `end`
- Does not exist: lookahead and lookbehind, named groups, inline flags, flags such as `re.I`, `{m,n}` (the braces are ordinary characters), `\b`, `findall`, `finditer`, `fullmatch`, `escape`, `split` of the module
- `.` also matches a line break.
- `.` and repetitions work on one byte, not on one character. A match that ends in the middle of a character that is not ASCII, such as a Japanese one, gives a `UnicodeError`. Literal characters, `|` and ranges can be used.

## Encoding

- Save scripts as UTF-8 (a BOM is removed).
- Strings are Unicode. Internally they are UTF-8.
- A floating-point number with an integer value is passed as an integer.
- A `None` at the end of the arguments counts as omitted.

## Errors

`EditorError` (inherits from `Exception`) has `code` and `message`.

An uncaught exception goes to standard error in the form of MicroPython (`File "NAME", line 3, in <module>`). The script ends with exit code 1. The texts of the errors are the same as in CPython as far as possible.

## Running as a plugin

The bundled MicroPython runs handlers with the extension `.upy`. `.py` runs with the Python that you installed ([Python](lang-python.md)).

- Only one MicroPython can run in a process, so the loop that waits for calls is written in Python (`micropython_plugin.py`). It makes a namespace (a dictionary of globals) for each handler file and runs the text with `exec`. While the process is kept (`UseCache=1` or `Resident=1`), the next call of the same file uses the same namespace. The text runs from the beginning at every call, so read a value of the previous call in a form like `globals().get('name', initial_value)`. The namespace of another file cannot be seen.
- `Editor`, `EditorError`, `Plugin`, `Outline` and `Complement` (and `Indent` for `SmartIndent`) are in the namespace. No `import` is needed. There are `Plugin.id`, `Plugin.dir`, `Plugin.jack` and `Plugin.args` (a dictionary with the arguments of the call, or `None` if there are none) ([What a Handler Can Use](plugin-api.md)).
- The functions are functions with the same spelling (`Plugin.GetOption('A', 'B')`). A `None` at the end of the arguments counts as omitted. `Complement.AddList` applies `str` to its argument.
- `import __main__` returns an object with which you can read the names in the namespace of the handler file (the variables of the loop that waits for calls cannot be seen). MicroPython cannot make a module from a dictionary and cannot intercept the assignment of an attribute. A value assigned with `__main__.name = value` therefore stays in the object of that file and does not become a global variable of the handler. Other files do not see it.
- `sys.exit()` only ends the handler. It is not a failure.
- When an exception is raised, the call fails. The traceback has the line numbers of the handler file (`File "NAME", line 3, in <module>`).
- Output to standard error (`print(..., file=sys.stderr)`) reaches the editor before the call ends.
- There is one heap (64 MiB) for all files.
