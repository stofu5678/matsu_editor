<!-- ja: 26c18b27cd16c06c -->
# Python

The extension is `.py`. Scripts run with the Python that you installed. This is different from `.upy` of MicroPython ([MicroPython](lang-micropython.md)).

## Interpreter

| Item | Description |
|---|---|
| Name that is started | `python` on Windows, `python3` elsewhere (looked for in `PATH`) |
| Version | No minimum version is checked. Tested with 3.13 and 3.15 |
| Plugins | Can run. See "Running as a plugin" below |

When `python` on Windows is only the pointer to the Microsoft Store, it ends with exit code 9009. In that case you see "Python was not found: check that it is installed".

## Behavior

- Python is started with `-u` (output is not buffered). The calls of `Editor` and the output come in the right order.
- The script runs as `__main__` through `runpy.run_path`. Line numbers are those of the file.
- `Editor` and `EditorError` are globals of the script. No `import` is needed.
- The first place where modules are looked for is the folder of the script. You can `import` a module that is next to it.
- The environment variables `PYTHONUTF8=1` and `PYTHONDONTWRITEBYTECODE=1` are set.

## Standard library

The standard library of your Python and the packages that you installed can be used as they are.

## Encoding

- Save scripts as UTF-8.
- With `PYTHONUTF8=1`, standard output is UTF-8. This is because Python on Windows, if nothing is set, writes to a pipe in CP932 or another code page. Python 3.15 uses UTF-8 even if nothing is set.

## Errors

`EditorError` inherits from `Exception`. It has `code` and a message.

An uncaught exception goes to standard error as a Python traceback. The script ends with exit code 1.

## Running as a plugin

When the extension of the handler is `.py`, your Python runs it.

- The text of the handler runs as `__main__` in a namespace (a dictionary of globals) of its own for each file. The namespace belongs to a module object named `__main__`, and while the handler runs, `sys.modules['__main__']` is that object. `pickle` of classes defined in the handler, and `dataclass` with `from __future__ import annotations`, can be used. `Editor`, `EditorError`, `Plugin`, `Outline` and `Complement` (and `Indent` for `SmartIndent`) are in it. No `import` is needed ([What a Handler Can Use](plugin-api.md)).
- While the process is kept (`UseCache=1` or `Resident=1`), the namespace is carried over to the next call of the same file. The text runs from the beginning at every call, so read a value of the previous call in a form like `globals().get('name', initial_value)`. The namespace of another file cannot be seen.
- The first place where modules are looked for is the folder of the plugin. You can `import` a file that is next to the handler. Once a module has been read, a module of the same name is not read again at the next call.
- `sys.exit()` only ends the handler. It is not a failure.
- When an exception is raised, the call fails. The traceback has the line numbers of the handler file.
- The functions of the objects, such as `Plugin.GetOption('section', 'key')`, are functions with the same spelling. A `None` at the end of the arguments counts as omitted.
- The text that you agreed to: the editor compares the SHA-256 of the handler file with the one that you agreed to, and runs only the text it has checked. Files that the handler reads with `import` are read from the disk right after the editor has checked the folder (there is no way yet to pass only the text that you agreed to, as there is for `.mjs` and `.ts` of Node.js).
