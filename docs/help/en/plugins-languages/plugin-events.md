<!-- ja: f4cc06a7b0ccb182 -->
# Events

Six jacks run at turning points of windows and files. You do not press anything. They do not run at every key press.

| Jack | When it runs |
|---|---|
| `EditorStart` | After a window has been made |
| `EditorEnd` | Before a window closes |
| `DocumentOpen` | After a file is opened |
| `DocumentClose` | Before a file is closed (after the question whether to save the changes) |
| `DocumentBeforeSave` | Before saving |
| `DocumentAfterSave` | After saving |

Write the name of the jack and the handler in `[Plug]` of `plugin.def`.

```
[Plug]
DocumentBeforeSave=before_save.js
DocumentAfterSave=after_save.js
```

## Order

- When several plugins declare the same event, they run one at a time in the order of the list of plugins. Within one plugin, the order is that of `[Plug]`.
- In one window, the next event runs after the one before it has ended. For example, the first `DocumentOpen` runs after `EditorStart` has ended.
- Events that happen while a command of a plugin is running, or while a macro is running one of its calls, are not given to plugins. While a macro waits for the end of a save or a load, the events of that save or load are given (see "Relation to macros" below).

## The order of saving and closing

Saving runs in this order.

1. The macro before saving (the one registered on the **Macro** page of **Common Settings**)
2. `DocumentBeforeSave`
3. For **Save As**, `DocumentClose` for the old document
4. The file is written
5. `DocumentAfterSave`
6. For **Save As**, the macro after opening, and `DocumentOpen` for the new document

Steps 3 and 6 happen only for **Save As**. With an ordinary **Save** too, step 4 writes the file and step 5 runs `DocumentAfterSave`.

When the macro before saving or `DocumentBeforeSave` has changed the document, the questions before writing (mixed line endings, and characters that cannot be written in the encoding) are asked once more.

When you close, `DocumentClose` runs first and then the document closes. When the whole window closes, `EditorEnd` runs after that. If you type while the plugins are waited for, closing is given up, and the status bar shows "Not closed: the document changed while waiting for plugins". When you close again, it starts again from the questions.

When a window was not closed after all, `EditorStart` is sent to it once more. If a plugin does its initialization in `EditorStart`, the initialization runs again each time closing is given up.

## Waiting and failures

- The call of an event can take up to 5 seconds ([Time Limits and Failures](plugin-limits.md)). You can use the window during the wait. When the wait exceeds 0.3 seconds, the status bar shows "Waiting for a plugin".
- When a handler throws an exception, is too slow, or its process crashes, the output panel says so. Saving and closing go on. The failure of a plugin never stops saving or closing.
- An event that ends well says nothing. The output panel opens only when the handler wrote output.

## When `EditorStart` is called

MATSU Editor has several windows in one process. `EditorStart` is called each time a window is made. `EditorEnd` is also called for each window.

When you start with a file, `EditorStart` is called after the file has been read. When you start with Grep (`-GREPMODE`), `EditorStart` and `DocumentOpen` are called after the search has ended.

## Relation to macros

Events are also called when a macro (a key macro or a script) saves or loads a file. The order is the same as when you save or load. The macro goes on to its next call only after the save or load has ended, including the plugins of the events.

When a plugin does not answer, it is cut off at the time limit of the jack ([Time Limits and Failures](plugin-limits.md)), and the macro goes on.

## Differences from SAKURA Editor

- SAKURA Editor waits without a time limit. MATSU Editor cuts the call off after 5 seconds and goes on with the operation.
- SAKURA Editor has one document in a window. MATSU Editor has tabs, so you can open a tab or type while a plugin is waited for. What happens then is described above.
- When the OS ends the application directly (quitting from the Dock, logging out), no events are called.
- When you start with `-GREPDLG`, no events are called after the dialog.
