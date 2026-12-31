<!-- ja: 63207ac81350e241 -->
<!-- not a name: 中止 -->
# Time Limits and Failures

A plugin runs in another process. Even if it hangs or loops forever, MATSU Editor does not freeze. Each call has a time limit that depends on the jack.

## Time limits

| Jack | Limit |
|---|---|
| `Command` | 30 seconds |
| `EditorStart`, `EditorEnd` | 5 seconds |
| `DocumentOpen`, `DocumentClose` | 5 seconds |
| `DocumentBeforeSave`, `DocumentAfterSave` | 5 seconds |
| `Outline` | 10 seconds |
| `Complement`, `ComplementGlobal` | 1 second |
| `SmartIndent` | 0.5 seconds |

The times are fixed. No setting changes them.

When the limit is exceeded, the process is ended (the edits that the handler made with `Editor` until then stay).

- When `DocumentBeforeSave` exceeds the time, saving goes on.
- When `Outline` exceeds the time, an empty outline and the reason are shown.
- `Complement` keeps the candidates that were added before the limit.
- `SmartIndent` inserts nothing after that.

## How failures are counted, and stopping

Each of these three counts as a "failure".

- The handler threw an exception (including a syntax error)
- The time limit was exceeded
- The process ended in the middle of a call

After 3 failures in a row, the plugin is stopped. One success sets the count back to 0.

- The state of a stopped plugin in the list is "Stopped (failed repeatedly)".
- A stopped plugin is not called. When you choose a command of it, you see "Stopped because it failed repeatedly. Press "Enable" again to bring it back".
- To bring it back, press **Enable** in the list and agree on the confirmation screen. You can also bring it back by pressing **Disable** and then enabling it again.
- That a plugin was stopped is remembered only while MATSU Editor is running. After you exit, the count starts again.

These do not count as failures.

- The user stopped it (the window was closed, the document was replaced by another one, and so on).
- The call did not start (the plugin is stopped, the handler points to a file outside the folder, the file of the handler cannot be read, the interpreter cannot be started, and so on).

## The life of the process

- The process starts at the first call of the plugin. Reading the settings alone does not start it.
- For a plugin that sets neither `UseCache=1` nor `Resident=1` (the default), the process is ended after each call. It is started for each call, so nothing is kept.
- For a plugin with `UseCache=1` or `Resident=1`, the process is kept after each successful call and used for the next one. After a failure the process is ended. The next call starts a new one.
- The process ends when you disable the plugin, remove it, or exit MATSU Editor.
- One plugin can run only one call at a time. When it is called from several windows at once, the calls wait, or are skipped where a late call makes no sense, as for the completion and smart indent.

## How errors are shown

Errors appear in the output panel and in the status bar.

| What happened | Output panel and status bar |
|---|---|
| Exception in the handler | The text of the error with the file name and the line number, followed by "Ended with an error" |
| The time limit was exceeded | "Stopped: the time limit was reached (N seconds)" |
| The process crashed | "The process of the plugin has ended (...)" |
| It could not start | "Plugin `<name>`: `<reason>`" |

When 3 failures in a row stopped the plugin, you also see "This plugin was stopped because it failed repeatedly. Press "Enable" again to bring it back".

A command reports its start and its end in the output panel. Events, the outline, the completion and smart indent say nothing when they go well. They open the output panel only when they fail or when the handler wrote output. A smart indent call that was stopped because you went on typing also says nothing.

**Stop** in the output panel is for macros. At present there is no way to stop the call of a plugin by hand.

## Differences from SAKURA Editor

- SAKURA Editor has neither time limits nor a stop after failures. The editor waits until the call ends.
- In MATSU Editor the failure of a plugin does not stop saving or closing.
