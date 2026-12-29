### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_en-US.rc, and were changed: the numbers
### and the names in a text are values, and what stands around a text (line breaks, the reason of a failure) is MATSU
### Editor's.
### The English was corrected, and one thing has one word in all the files (docs/translation.md).
###
### zlib License
###
### Copyright (C) 2018-2022, Sakura Editor Organization
###
### This software is provided 'as-is', without any express or implied
### warranty.  In no event will the authors be held liable for any damages
### arising from the use of this software.
###
### Permission is granted to anyone to use this software for any purpose,
### including commercial applications, and to alter it and redistribute it
### freely, subject to the following restrictions:
###
### 1. The origin of this software must not be misrepresented; you must not
###    claim that you wrote the original software. If you use this software
###    in a product, an acknowledgment in the product documentation would be
###    appreciated but is not required.
### 2. Altered source versions must be plainly marked as such, and must not be
###    misrepresented as being the original software.
### 3. This notice may not be removed or altered from any source distribution.

## Texts of Sakura Editor

# $path: the file; $reason: the error of the system
macro-cannot-write = Could not create the macro file. { $path }: { $reason }
macro-nothing-to-save = There is no macro that can be saved. Only key macros can be saved.
# A macro of the settings. $number: its number; $file: its file
macro-registered-failed = Failed to run macro { $number } ({ $file }).
# Why a ZIP file of a plugin is not installed, as the plugin-zip texts below
plugin-zip-unreadable = Cannot access the ZIP file ({ $reason })
# The question after a macro has run for some time, with common-box-cancel and macro-continue
macro-running = Running a macro...

## Texts of MATSU Editor: macros

# The button that lets the macro run on
macro-continue = Let it run
# The title of the boxes and dialogs that a macro shows
macro-box-title = MATSU Editor macro
# The buttons of MessageBox, with common-button-ok and common-box-cancel (the words of Windows)
macro-box-abort = Abort
macro-box-retry = Retry
macro-box-ignore = Ignore
macro-box-yes = Yes
macro-box-no = No
macro-box-try-again = Try again
macro-box-continue = Continue
# The dialogs that choose a file: the title and the button
macro-open-button = Open
macro-save-title = Save the key macro
macro-save-button = Save
macro-load-title = Load a key macro
macro-load-button = Load
macro-run-title = Run a macro
macro-run-button = Run
# The types of files in these dialogs
macro-type-every-macro = All supported macros
macro-type-key-macro = Key macro
# The panel with what a macro prints
macro-output = Macro output
macro-output-running = Macro output (running)
macro-output-stop = Stop
macro-output-close = Close
# Read aloud by a screen reader, not drawn: the lines of the panel
macro-output-lines = Output
# At the end of a line of the output panel of which only the first part is drawn. $count: a number
macro-output-line-rest = … ({ $count } more characters)

## Texts of MATSU Editor: why a macro does not run

macro-busy = A macro is running
macro-no-temporary-folder = Cannot make a temporary folder: { $reason }
# A macro that is given as text and not as a file
macro-bad-text = The text of the macro: { $reason }
# $kind: what the caller gave, in quotation marks
macro-unknown-kind = The macro type { $kind } cannot be used. Use one of mac, mjs, js, cjs, ts, py, rb, php, ps1, pl, lua, mruby and upy
macro-unknown-extension = { $path }: the extension of a macro must be one of .mac, .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby and .upy
# As macro-unknown-extension, where a key macro (.mac) cannot run
macro-unknown-script-extension = { $path }: the extension of a macro must be one of .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby and .upy
macro-calls-itself = { $path }: the macro calls itself
macro-nested-too-deep = { $path }: too many macros call each other (at most { $max } levels)
# $language: AppleScript
macro-only-on-macos = { $language } macros run only on macOS (they need osascript)
macro-cannot-prepare = Cannot prepare the macro: { $reason }
# The file of a macro or of a plugin
macro-cannot-read = Cannot read { $path } (save it as UTF-8): { $reason }
# $language: such as Python; $program: the command that was started
macro-cannot-start = Cannot start { $language } ({ $program }): { $reason }. Check that it is installed and that its place is given correctly
macro-cannot-choose-file = Cannot choose a file: { $reason }

## Texts of MATSU Editor: the run of a macro, in the panel and the status bar

macro-started = Macro { $name } starts
# $result: one of the macro-result texts
macro-ended = Macro { $name }: { $result }
# How a macro or the call of a plugin ended. $seconds: the time limit
macro-result-timed-out = Stopped: the time limit was reached ({ $seconds } seconds)
macro-result-stopped = Stopped
macro-result-ended = Ended normally (exit code 0)
macro-result-failed = Ended with an error (exit code { $code })
# $status: how the system describes the end, such as a signal
macro-result-crashed = Ended abnormally ({ $status })
# $result: macro-result-failed
macro-result-no-python = { $result }. Python was not found: check that it is installed
# A key macro stops at a call that fails. $count: the number of the call; $name: its function or macro
macro-key-stopped = The key macro stopped at call { $count } ({ $name })
macro-key-stopped-because = The key macro stopped at call { $count } ({ $name }): { $reason }

## Texts of MATSU Editor: why a plugin does not run
## 「有効にする」 is settings-plugin-enable-one, 「プラグインを有効にする」 is settings-plugin-enable, and OK is the button of the
## settings

plugin-waiting = Waiting for a plugin
plugin-command-unusable = This plugin command cannot be used now (plugin not enabled or not loaded)
plugin-not-registered = This plugin is not registered any more
plugin-not-saved = This plugin is not saved yet. Save with OK, and then try again
plugin-no-definition = Cannot read plugin.def
plugin-not-enabled = Not enabled. Press "Enable", save with OK, and then try again
plugin-files-changed = Stopped because its files changed. Press "Enable" again
plugin-no-command = This plugin has no command
# A jack is an event that a plugin has a handler for; the word of plugin.def
plugin-jack-gone = This plugin does not use this jack any more
plugin-jack-needs-resident = Only a resident plugin can use this jack (UseCache=1 in [Wsh] or Resident=1 in [Matsu] of plugin.def)
# $handler: the file of the handler
plugin-unknown-handler = { $handler } cannot run. The handler of a plugin must be one of .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript (only on macOS), .lua, .mruby and .upy
plugin-stopped = Stopped because it failed repeatedly. Press "Enable" again to bring it back
# The next six stand after the name of the plugin (plugin-message)
plugin-stopped-short = Stopped because it failed repeatedly
plugin-call-running = The call before this one has not ended yet
plugin-handler-outside = { $handler } is outside of the folder of the plugin. Only files in the folder can run
plugin-file-not-agreed = { $path } is not the file that you agreed to. Press "Enable" again
plugin-files-too-large = Cannot hand over the files of the plugin: they are larger than { $size } MiB
plugin-files-too-many = Cannot hand over the files of the plugin: there are too many

## Texts of MATSU Editor: the call of a plugin, in the panel, the status bar and the outline
## $name: the name of the plugin; $jack: the event, or Command; $handler: the file of the handler

plugin-busy = Plugin { $name }: it cannot run while another plugin or a macro is running
plugin-started = { $jack } ({ $handler }) of the plugin { $name } starts
# The heading of what follows
plugin-call = { $jack } ({ $handler }) of the plugin { $name }
plugin-result-ended = Ended normally
plugin-result-failed = Ended with an error
# $reason: how the process ended
plugin-result-died = The process of the plugin has ended ({ $reason })
# $message: why the plugin does not run, or how its call ended
plugin-message = Plugin { $name }: { $message }
plugin-jack-message = Plugin { $name }: { $jack }: { $message }
# $result: plugin-result-failed or plugin-result-died; $reason: the first line of the error
plugin-failed-because = Plugin { $name }: { $result }: { $reason }
plugin-ended-early = Plugin { $name }: stopped before the end
plugin-now-stopped = This plugin was stopped because it failed repeatedly. Press "Enable" again to bring it back

## Texts of MATSU Editor: why a ZIP file of a plugin is not installed
## They stand after a line of settings-plugin-zip-not-installed or settings-plugin-zip-not-unpacked.
## $name: a path in the ZIP file

plugin-zip-not-zip = Cannot be read as a ZIP file
plugin-zip-zip64 = ZIP64 files cannot be used
plugin-zip-split = ZIP files in several parts cannot be used
plugin-zip-encrypted = Encrypted ZIP files cannot be used
plugin-zip-method = The compression method of this ZIP file is not supported
plugin-zip-too-large = The ZIP file is too large (up to { $size } MiB)
plugin-zip-too-many-files = There are too many files in the ZIP file (up to { $count })
# $size: for one file; $total: for all of them
plugin-zip-contents-too-large = The contents of the ZIP file are too large (up to { $size } MiB for a file and { $total } MiB in all)
plugin-zip-not-one-folder = The top level of the ZIP file must have only one folder, the one of the plugin
plugin-zip-bad-folder-name = The folder name of a plugin can have up to { $max } characters and cannot start with a period
plugin-zip-unsafe-path = There is a path that cannot be used: { $name }
plugin-zip-special-file = Links and device files cannot be included: { $name }
plugin-zip-duplicate = The same path is there twice: { $name }
plugin-zip-corrupt = The contents of the ZIP file are damaged: { $name }
plugin-zip-cannot-write = Cannot unpack the file ({ $reason })
plugin-zip-id-characters = Plugin.ID has a character that cannot be used
