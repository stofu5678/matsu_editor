<!-- ja: af947eae6861a096 -->
# Emacs Lisp

The extension is `.el`. Scripts run with the Emacs that you installed.

## Interpreter

| Item | Description |
|---|---|
| Name that is started | `emacs` (looked for in `PATH`) |
| Version | Emacs 30 or later, because the JSON functions have been built in since Emacs 30. Emacs 29 also works if it was built with JSON support. If the support is missing, "Emacs Lisp macros need Emacs 30 or later" is shown and the script ends |
| Plugins | Can run. See "Running as a plugin" below |

## Behavior

- Emacs is started with `emacs -Q --batch --load boot.el`. `-Q` means that your init file and the site settings are not read. `--batch` means that no screen is shown.
- MATSU Editor reads the script and passes its contents. The top-level forms are read and evaluated one by one, in order. An error names the line where its form began.
- Evaluation uses lexical binding.
- The buffer from which the forms are read and the buffer in which they are evaluated are separate. Even if the script uses `goto-char`, `set-buffer` or `erase-buffer`, reading the remaining forms is not disturbed.
- The functions of `Editor` are in kebab case with `editor-` in front (`(editor-ins-text "text")`). A call whose name is not fixed is `(editor-call "NAME" ...)`. No `require` is needed.

## Standard library

The Lisp functions of your Emacs and the libraries that are part of Emacs can be used as they are. Because of `-Q`, your init file is not loaded, and what you installed there cannot be used.

## Encoding

- Save scripts as UTF-8 (a BOM is removed).
- Standard output and standard error are set to UTF-8, whatever the code page of the OS is.

## Errors

When a function of `Editor` fails, the signal `editor-error` is raised. Its data are the number and the reason.

An uncaught error goes to standard error in the form `SCRIPT:LINE: MESSAGE`. An error of `Editor` has the form `EditorError NUMBER: REASON`. The script ends with exit code 1.

## Running as a plugin

When the extension of the handler is `.el`, your Emacs runs it. It is started in the same way as for a macro (`emacs -Q --batch --load boot.el`).

- MATSU Editor passes the text of the handler at every call (the text that was checked when you agreed). As in a macro, the forms are read and evaluated one by one. The buffer from which the forms are read and the buffer in which they are evaluated are separate, and the latter is made anew for each call. An error names the line where its form began.
- The objects such as `Plugin` are variables and functions. The name of the jack is `plugin-jack`, the arguments are `plugin-args` (a JSON object is an alist: `(alist-get 'n plugin-args)`), the ID of the plugin is `plugin-id`, the folder is `plugin-dir`. The functions of `Editor` are the same as in a macro (`(editor-ins-text "text")`).

| Call | Emacs Lisp |
|---|---|
| `Plugin.GetPluginDir`, `GetDef`, `GetOption`, `SetOption`, `GetString`, `GetCommandNo`, `AddCommand` | `(plugin-get-plugin-dir)`, `(plugin-get-def ...)`, `(plugin-get-option "section" "key")`, `(plugin-set-option ...)`, `(plugin-get-string ...)`, `(plugin-get-command-no ...)`, `(plugin-add-command ...)` |
| `Outline.AddFuncInfo`, `AddFuncInfo2`, `AddFuncInfo3`, `AddFuncInfo4`, `SetTitle`, `SetListType`, `SetLabel` | `(plugin-outline-add-func-info ...)`, `(plugin-outline-add-func-info2 ...)`, `(plugin-outline-add-func-info3 ...)`, `(plugin-outline-add-func-info4 ...)`, `(plugin-outline-set-title ...)`, `(plugin-outline-set-list-type ...)`, `(plugin-outline-set-label ...)` |
| `Complement.GetCurrentWord`, `GetOption`, `AddList` | `(plugin-complement-get-current-word)`, `(plugin-complement-get-option)`, `(plugin-complement-add-list "word")` |
| `Indent.GetChar` | `(plugin-indent-get-char)` (returns the typed character only for `SmartIndent`; elsewhere it is `""`) |

- A `nil` at the end of the arguments counts as omitted.
- The handler does not see the variables of MATSU Editor. The forms are evaluated in an empty lexical environment, so a `let` variable of the handler belongs to its form only. If you set an undeclared variable with `setq`, it becomes a global variable, and while the process is kept (`UseCache=1` or `Resident=1`), it stays for the next call. Hold things that you want to keep with `(defvar NAME INITIAL-VALUE)` and `setq` (`defvar` does not reset a variable that has a value). Functions of `defun` stay too.
- The ways in which a handler can end itself end only the handler. `(kill-emacs)` only ends the call and is not a failure (the cleanup of `unwind-protect` runs). `(throw 'plugin-exit nil)` does the same. A `condition-case` of the handler itself does not catch `kill-emacs`.
- You can read files in the folder of the plugin with `(require 'foo)` and `(load ...)` (the folder of the plugin is first in `load-path`). Such files are read from the disk right after the editor has checked the folder (unlike the text of the handler, they are not the checked text; this is the same as with files that Python, Ruby and PHP import). Once a file has been read with `require`, it is not read again.
- The text of a failure is the kind of the error, the reason and the place. The line `KIND: REASON` is followed by a line `  at HANDLER:LINE` (`void-variable: ...`, `end-of-file: End of file during parsing`, `quit: Quit` and so on). A failure of `Editor` is `EditorError NUMBER: REASON`. The text of the handler does not appear in the text of a failure. Output written before the call failed is not lost. After a failure the process ends, and the next call starts a new one.
- If you write output without a line break and then call a function of `Editor`, that output stays on one line.
- When the handler exceeds the time limit ([Time Limits and Failures](plugin-limits.md)), the process is ended.
