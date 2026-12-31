<!-- ja: 17313e8ce5c2de5f -->
# JavaScript (Node.js) and TypeScript

Scripts run with the Node.js that you installed. The extension decides how they run.

| Extension | Behavior |
|---|---|
| `.mjs` | Runs as a Node.js module (ES modules) |
| `.cjs` | Runs as CommonJS of Node.js |
| `.ts` | Node.js strips the types and runs it (TypeScript) |

`.js` runs not with Node.js but with the bundled QuickJS ([JavaScript (QuickJS)](lang-quickjs.md)).

## Interpreter

| Item | Description |
|---|---|
| Name that is started | `node` (looked for in `PATH`) |
| Version | For `.mjs` and `.cjs` no minimum version is checked. `.ts` needs Node.js 22.18 or later (22 series), 23.6 or later (23 series), or 24 or later |
| Tested versions | Node.js v24, v25, 22.23 |
| Plugins | `.cjs`, `.mjs` and `.ts` can run. `.mjs` and `.ts` need Node.js 22.15 or later (22 series), 23.5 or later (23 series), or 24 or later. `.ts` also needs the version above. See "Running as a plugin" below |

When you try to run `.ts` with an older Node.js, you see `a TypeScript macro needs Node.js 22.18 or later (found vX)`, where `vX` is the version that was found, and the script ends.

Stripping the types is a feature of Node.js. Which syntax can be used is described in the documentation of your Node.js. The types are replaced by spaces, so the line numbers do not change.

Only `.ts` in lower case is TypeScript. `.TS` is not treated as a TypeScript macro.

## Standard library

The standard library of your Node.js can be used as it is (`fs`, `path` and so on). `Editor` and `EditorError` are globals from the start. You do not have to write `require` or `import` for them.

A call of a function of `Editor` waits until the answer comes back (it is synchronous). No `await` is needed. During the wait the event loop of Node.js does not advance.

## Encoding

- Output is UTF-8.
- Save scripts as UTF-8.

## Errors

`EditorError` has the code of the error in `code`.

An uncaught error goes to standard error in the form of Node.js, with its stack. The script ends with exit code 1.

## Running as a plugin

When the extension of the handler is `.cjs`, `.mjs` or `.ts`, your Node.js runs it. `.js` is for QuickJS.

- Besides `Editor`, `EditorError` and `console`, the globals `Plugin`, `Outline`, `Complement` and `Indent` exist ([What a Handler Can Use](plugin-api.md)). You do not have to add anything to use `Editor` and the others.
- Put things that you want to keep until the next call in `globalThis`. They stay only while the process is kept (`UseCache=1` or `Resident=1`). There is no separate environment for each handler file. Values that another file put in `globalThis` can be seen too.
- When a rejection of a Promise is left that nothing handled, the call fails.
- Timers that the handler started (`setTimeout`) are waited for within the call until all have ended. If you call `Editor` in a timer, it works on the document of that call. With a timer that never ends (`setInterval`), the call reaches the time limit. An exception raised in a timer is a failure of the call.
- During a call the event loop of Node.js does not advance. Calls of `Editor` and the other objects wait until the answer comes back, as in a macro.

### `.cjs` (CommonJS)

At every call, the text that was read when you agreed runs from the beginning as a new CommonJS module. You can read a file next to it with `require('./name.cjs')` (the extension can be left out).

### `.mjs` (ES modules) and `.ts` (TypeScript)

Export a function as `default`. Its argument is the same as `Plugin.args`. It may be `async`.

```js
// command.mjs
import { greeting } from './lib/greeting.mjs';

export default function (args) {
  Editor.InsText(greeting(Plugin.jack));
}
```

- A module is read only once in a process, at the first call. What is written at the top level of the module runs only at that time, and values held in variables stay for the next call. Only the exported function runs at every call. The module is not read again at each call, so memory use does not grow with the number of calls.
- Handlers that run in the same process share modules. A command and an event can import the same `.mjs` and pass values to each other.
- `.ts` is an ES module. Node.js strips the types (`module-typescript`). You can write `import type` and type annotations. Syntax that does not work by stripping types alone, such as `enum`, cannot be used. `.cts` is TypeScript for CommonJS.
- In `import`, write the name with its extension (`./lib/util.ts`). JSON can be read with `import data from './x.json' with { type: 'json' }`.
- `.ts` counts as a language of its own, apart from `.mjs` and `.cjs`. A `.ts` handler runs in a process separate from that of `.mjs` and `.cjs`.

### Only the text that you agreed to runs

The files in the folder of the plugin are compared with the SHA-256 that you agreed to, and only checked files are passed to Node.js.

- At the first call of a process, the editor reads the files in the folder that can be loaded (`.mjs` `.cjs` `.js` `.ts` `.mts` `.cts` `.json`), compares their SHA-256 with the ones that you agreed to, and passes their text to Node.js. `import` and `require` of Node.js read from that text. They do not read from the disk again.
- When a file was rewritten or added after you agreed, nothing runs and you see "`<file>` is not the file that you agreed to".
- If the files on the disk are rewritten after the process has started, what runs is the text that was passed first. When you press **Enable** and agree again, the rewritten files run in a new process.
- `import` and `require` can read only files in the folder and the standard modules of Node.js (`node:fs` and so on). Files outside the folder, places other than `file:` and packages (`import 'left-pad'` and so on) cannot be read. For a file that is not in the folder the error is `<name> is not in the agreed folder of the plugin: only the files that were agreed to can be loaded`, and for a package it is `<name> is a package: a plugin can load only the files of its own folder and the built-in modules of Node.js`. To use a package, bundle it into a file of the plugin itself with esbuild or a similar tool, and put that file in the folder. This is only about `import` and `require`. Reading other files with `node:fs` and the like, or running other programs with `child_process`, is not prevented. Your agreement means that the code in the folder may run. It is not a sandbox.
- A plugin whose `.mjs` `.cjs` `.js` `.ts` `.mts` `.cts` `.json` files exceed 16 MiB in total cannot be passed.

The feature of Node.js that the modules need is `module.registerHooks` (22.15 or later, 23.5 or later). If you call `.mjs` or `.ts` with an older Node.js, the call fails with a message that names the version it needs. For `.cjs` with a Node.js older than 22.15 (older than 23.5 in the 23 series), the handler itself is the text that you agreed to, but files next to it that it reads with `require` are read from the disk right after the editor has checked the folder (the same as files that Python, Ruby and PHP import). In that case `require` can also read files outside the folder and packages. To have all files read from the text that you agreed to, use 22.15 or later. Stripping the types of `.ts` is left to Node.js itself, by making the format that `load` returns `module-typescript`. `module.stripTypeScriptTypes` is not used.
