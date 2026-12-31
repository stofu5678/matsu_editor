<!-- ja: 3504b6d593cf5f0f -->
# JavaScript (QuickJS)

The extension is `.js`. Scripts run with QuickJS in `matsu-script`, which is bundled with MATSU Editor. There is nothing to install. If you want to run a script with Node.js, make the extension `.mjs` or `.cjs` ([JavaScript (Node.js) and TypeScript](lang-node.md)).

It is a bundled language that can run both macros and handlers of plugins. You can also write plugins in other languages, such as Node.js ([JavaScript (Node.js) and TypeScript](lang-node.md)) and Python ([Python](lang-python.md)).

## Interpreter

| Item | Description |
|---|---|
| Interpreter | QuickJS-NG. The Rust crate `rquickjs` (0.15) takes in the C sources and builds them together with the program |
| License | MIT |
| Extent of the language | What QuickJS has. The features of browsers and of Node.js do not exist |

## What you can use

- The built-in objects of the language (`Promise`, `JSON`, `Date`, `RegExp`, `Map`, `Set` and so on).
- `Editor`, `EditorError`, `console`.
- In a plugin, also `Plugin`, `Outline`, `Indent`, `Complement` ([What a Handler Can Use](plugin-api.md)).

The following does not exist.

- `require` and `module`. There is no way to split a script into files and load them.
- The `import` statement and top-level `await`, because a script runs as an ordinary script, not as a module.
- Features of Node.js such as `fs` and `process`.

## Running as a macro

- A script runs as an ordinary script, in strict mode. Assigning to a name that is not declared is an error.
- The work of `async` functions and `.then` is waited for after the script has ended, until all of it is done. If a rejection is left that nothing handled, the script ends with an error.
- Recursion stops just before 512 KB of the machine stack and gives a `RangeError`.

## `console`

| Call | Where it goes |
|---|---|
| `console.log`, `console.info`, `console.debug` | Standard output |
| `console.error`, `console.warn`, `console.trace` | Standard error |

Values are written as follows: a string as it is, an `Error` with its stack, an object as the result of `JSON.stringify`, a function in the form `[Function: name]`, a `BigInt` with `n` at its end. Several arguments are separated by a space. Output is passed on at once.

## Passing values

- A number with an integer value (such as `2.0`) is passed as an integer.
- An `undefined` at the end of the arguments counts as omitted. An `undefined` inside an array or an object becomes `null`.
- Functions, symbols, `BigInt` values and strings with an unpaired surrogate cannot be passed as arguments. Passing one gives an `EditorError` (number `-32602`). No characters are replaced to let a string through.
- A value nested more than 64 levels deep cannot be passed. A value that contains itself (a cycle) stops here, without a stack overflow.
- An integer above 2^53 loses its lower digits, as a JavaScript number does.

## Errors

`EditorError` inherits from `Error` and has `name` and `code`. The stack begins at the place of the call.

An uncaught error goes to standard error as a stack with `SCRIPT:LINE:COLUMN`. When the value given to `throw` is not an `Error`, it is written as "Uncaught" followed by the value. In both cases the script ends with exit code 1.

`InternalError` (a string became too long, memory ran out, and so on) cannot be caught with `try` and `catch`. The code in `finally` does not run either, and the script ends with an error. The same is true for one thrown with `throw new InternalError(...)`. This is how QuickJS-NG behaves.

## Running as a plugin

- Each handler file gets an environment (a QuickJS runtime) of its own. While the process is kept, the next call of the same file uses the same environment.
- The contents of the handler run as the body of a function. Sloppy mode (not strict) is the default. If you write `"use strict"` at the beginning of the file, it runs in strict mode. Details are in [What a Handler Can Use](plugin-api.md).
- Put things that you want to keep between calls in `globalThis`.
