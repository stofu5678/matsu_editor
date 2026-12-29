### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー,
### 生成 AI.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_en-US.rc, and were
### changed: the access keys are the letters of the Japanese texts, written `(&X)` after the text, and a comment
### tells what else.
### The texts under "Texts of MATSU Editor", and the pages シェル, ワンライナー and 生成 AI, are not Sakura's.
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
###
### The access key of a label is the letter after the `&`: the dialog shows `(&F)` as `(F)`, and `&&` is an `&`.
###
### A sentence that has a field in it, such as a box for a number, is cut into pieces: `-before` is what stands before
### the field and `-after` what stands after it, both named after the field. Translate the pieces so that they read as
### one sentence together with the field. A piece that your language does not need is `{ "" }`.
###
### A text of more lines is written with each line on a line of its own. `{""}` at the end keeps the line break before
### it: the text ends with an empty line.

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = Macro Folder
settings-macro-python-dir = Python Folder
settings-macro-name = Name(&N)
settings-macro-id = Id:
settings-macro-file = &File
# Puts the boxes into the row of the list that has the number of the box Id
settings-macro-register = Apply(&A)
settings-macro-reload = Reload file when Macro is run(&L)
# Sakura has "Cancel Timeout", but the macro is not stopped then: the editor asks whether to stop it.
settings-macro-cancel-timer = Ask to cancel after
settings-macro-cancel-timer-after = sec
# Stands before the three check boxes that follow: when the macro runs by itself
settings-macro-auto-run = Auto Run:
settings-macro-on-opened = After new/open file(&O)
settings-macro-on-type-changed = After changing Type(&T)
settings-macro-on-save = Before saving(&S)

# The titles of the list. The columns are narrow
settings-macro-list-number = No.
settings-macro-list-name = Macro Name
settings-macro-list-file = File Name
settings-macro-list-reload = Reload on Run
settings-macro-list-auto-run = Auto Run

# The title of the dialog that chooses the folder
settings-macro-choose-dir = Select the Macro Folder

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = Enable Plugin Feature(&E)
settings-plugin-open-folder = Open Folder(&F)
settings-plugin-search-new = Install Plugin(&I)
settings-plugin-install-zip = Install ZIP Plugin(&Z)
settings-plugin-list = Plugin List
settings-plugin-remove = Remove(&R)
settings-plugin-option = Properties(&P)
settings-plugin-readme = ReadMe(&M)
settings-plugin-url = Distribution Site(&D)

# What is told of the selected plugin, under the list
settings-plugin-description = Description
settings-plugin-author = Author
settings-plugin-version = Version

# The titles of the list
settings-plugin-list-number = No.
settings-plugin-list-name = Plugin name
settings-plugin-list-state = State
settings-plugin-list-folder = Folder

# The state of a plugin that was added, updated or removed in this dialog: OK writes it
settings-plugin-state-added = Added
settings-plugin-state-updated = Updated
settings-plugin-state-deleted = Removed

# The messages
# Sakura has "Do not loaded plugin this window or Folder is different for / You can't change the settings.", which
# begins like an order.
settings-plugin-cannot-set-options =
    The settings cannot be changed: the plugin is not loaded in this window,
    or its folder is a different one
# Sakura has "Don't open ReadMe File", which is an order.
settings-plugin-cannot-open-readme = Cannot open the ReadMe file
settings-plugin-no-readme = ReadMe file not found
settings-plugin-cannot-create-folder = Failed to create the plugin folder
settings-plugin-no-folder = The plugin folder was not found
settings-plugin-nothing-new = No new plugin was found
settings-plugin-canceled = Canceled
settings-plugin-remove-question = Are you sure you want to remove { $folder }?
settings-plugin-same-id-question =
    The same plugin is already installed under a different name. Do you want to overwrite it?
    {"  "}Yes: use the new "{ $new }"
    {"  "}No: use the installed "{ $old }"
settings-plugin-not-installed =
    Could not install the plugin "{ $folder }"
    Reason: { $reason }
settings-plugin-zip-not-installed =
    Could not install the plugin "{ $file }"
    Reason: { $reason }
settings-plugin-zip-question =
    "{ $file }" is already installed.
    Do you want to overwrite it?
settings-plugin-zip-not-unpacked =
    Failed to unpack the ZIP plugin "{ $file }"
    { $reason }

# Why a plugin was not installed: the reason in the two messages above. Plugin.ID is an entry of plugin.def
settings-plugin-error-no-definition = The plugin definition file (plugin.def) was not found
settings-plugin-error-no-id = Plugin.ID was not found
settings-plugin-error-reserved-char = "{ $characters }" cannot be used in Plugin.ID
settings-plugin-error-id-digit = Plugin.ID cannot start with a digit
settings-plugin-error-table-full = No more plugins can be registered
settings-plugin-error-same-id = Canceled by the user

## Texts of MATSU Editor: マクロ

# The buttons that choose a folder, and their names, which are read aloud by a screen reader
settings-macro-dir-ref = ...
settings-macro-dir-ref-name = Choose the macro folder
settings-macro-python-ref = ...
settings-macro-python-ref-name = Choose the Python folder
# The name of the list
settings-macro-list = Registered macros

## Texts of MATSU Editor: プラグイン

settings-plugin-enable-one = Enable(&V)
settings-plugin-disable-one = Disable(&N)
settings-plugin-run-test = Test Run(&T)
settings-plugin-list-id = ID
# The name of a list that is not shown: the files of the plugins that the user agreed to
settings-plugin-agreed = Files agreed to

# The state of a plugin
settings-plugin-state-enabled = Enabled
settings-plugin-state-disabled = Disabled
settings-plugin-state-changed = Changed (stopped)
settings-plugin-state-stopped = Stopped (failed repeatedly)
settings-plugin-state-not-found = Not found
# As settings-plugin-state-added and -updated, for a plugin that was enabled too, and for one that MATSU Editor cannot
# run, with the reason
settings-plugin-state-added-enabled = Added, enabled
settings-plugin-state-updated-enabled = Updated, enabled
settings-plugin-state-added-with-reason = Added ({ $reason })
settings-plugin-state-updated-with-reason = Updated ({ $reason })

# Why MATSU Editor cannot run a plugin
settings-plugin-unsupported-dll = DLL plugins cannot be used
settings-plugin-unsupported-vbscript = VBScript cannot be used
settings-plugin-unsupported-no-type = No type is given
settings-plugin-unsupported-type = The type "{ $kind }" cannot be used

# Why a plugin was not installed
settings-plugin-error-id-too-long = Plugin.ID can have up to 63 characters
settings-plugin-error-folder-too-long = The folder name can have up to 63 characters

# The buttons of the questions
settings-plugin-box-yes = Yes
settings-plugin-box-no = No
settings-plugin-box-add = Install
settings-plugin-box-skip = Do not install
settings-plugin-box-enable = Enable

# The title of the dialog that chooses the file
settings-plugin-choose-zip = Choose a ZIP file

# The messages. 「プラグインを有効にする」 is settings-plugin-enable, 「有効にする」 is settings-plugin-enable-one
settings-plugin-add-question = Install the plugin "{ $folder }"? (It does not run until you enable it.)
settings-plugin-enable-question = Enable the plugin "{ $name }"?
settings-plugin-definition-unreadable = Cannot read the plugin definition file (plugin.def)
settings-plugin-folder-not-found = The folder of the plugin was not found
settings-plugin-files-unreadable =
    Could not check the files of the plugin
    Reason: { $reason }
settings-plugin-files-changed = The files of the plugin changed while you were reading. Press "Enable" again
settings-plugin-test-no-window = There is no document window to run the plugin on
settings-plugin-test-not-enabled = "Enable Plugin Feature" is not checked. Check it and save with OK, and then try again
settings-plugin-test-not-saved = Save "Enable Plugin Feature" with OK, and then try again

# What the user reads before a plugin is added or enabled: each text is a line or a heading
settings-plugin-confirm-name = Name: { $value }
settings-plugin-confirm-author = Author: { $value }
settings-plugin-confirm-version = Version: { $value }
settings-plugin-confirm-url = Distribution site: { $value }
settings-plugin-confirm-folder = Folder: { $value }
# In place of a value above that the plugin does not have
settings-plugin-confirm-none = (none)
settings-plugin-confirm-folder-not-found = (not found)
settings-plugin-confirm-when = It runs:
settings-plugin-confirm-languages = Languages (interpreters):
# A line under one of the two headings above
settings-plugin-confirm-item = - { $text }
settings-plugin-confirm-language = { $language } ({ $interpreter })
settings-plugin-confirm-unknown-language = A kind that MATSU Editor does not know (.{ $extension })
settings-plugin-confirm-warning = This plugin runs with your rights and without any limits. Enable only plugins from a source that you trust.

# When the plugin runs
settings-plugin-when-command = When you choose it from a menu, the toolbar or with a key (only then)
settings-plugin-when-editor-start = By itself when a window opens
settings-plugin-when-editor-end = By itself when a window closes
settings-plugin-when-document-open = By itself after a file is opened
settings-plugin-when-document-close = By itself before a file is closed
settings-plugin-when-before-save = By itself before a file is saved
settings-plugin-when-after-save = By itself after a file is saved
settings-plugin-when-outline = In the outline analysis
settings-plugin-when-smart-indent = By itself after a line break or the like is typed
settings-plugin-when-complement = When candidates for the completion are looked for
settings-plugin-when-unknown = (the definition does not say when)

## シェル

settings-terminal-group-shell = Shell
settings-terminal-shell = Command line(&C):
# The command lines are examples for the box above: on Windows, and on the other systems
settings-terminal-example-windows = Example: cmd.exe /K title "MATSU Editor"    pwsh.exe -NoLogo
settings-terminal-example-unix = Example: /bin/zsh -l    /usr/bin/fish --login
settings-terminal-shell-note =
    Write the program and its arguments as on a command line.
    If it is empty, the default shell of the system is used
    (PowerShell on Windows, the login shell on macOS and Linux).
    On macOS and Linux, ~ and $HOME are not expanded.
settings-terminal-group-scrollback = Scrollback
settings-terminal-scrollback = Lines to keep(&L):
settings-terminal-scrollback-note = From 0 to 50000 lines. Each tab uses about 29 MB of memory for 10000 lines.
settings-terminal-new-tabs-note =
    The shell and the number of lines are used by the shell tabs that you open from now on.
    The tabs that are open stay as they are.
# On macOS only. Option and Meta are keys
settings-terminal-group-keyboard = Keyboard
settings-terminal-option-as-meta = Use Option as Meta(&M)
settings-terminal-option-as-meta-note =
    On: Option and a key send ESC and that key.
    Off: they type the character that Option gives.

# In red under the box, while its command line cannot be used
settings-terminal-problem-quote = A quotation mark is not closed. As it is, the default shell will be used.
settings-terminal-problem-no-program = There is no program. As it is, the default shell will be used.

## ワンライナー

settings-oneliner-name = Name(&N)
settings-oneliner-id = Id:
settings-oneliner-command = Command(&C)
# Puts the boxes into the row of the list that has the number of the box Id
settings-oneliner-register = Apply(&A)
settings-oneliner-output = Place of the result(&O)
settings-oneliner-output-replace = Replace
settings-oneliner-output-next-line = On the next line
settings-oneliner-output-window = Output window
# 「シェル」 and 「生成 AI」 are pages of this window, 「生成 AI の枠」 is settings-oneliner-state-ai
settings-oneliner-note =
    The selected text (the whole document if nothing is selected) goes to the standard input, and the output to the place of the result.
    Write the command in one line. It runs in the shell of the page "Shell".
    A number without a command is not registered.
    To send text to a generative AI, use the page "Generative AI".
    A slot with the state "Generative AI slot" does not run. It could not be moved to the page "Generative AI" and cannot be changed here (make room on that page, and it moves at the next start).

# The list: its name, which is read aloud by a screen reader, the titles, and the state of a row
settings-oneliner-list = Registered one-liners
settings-oneliner-list-number = No.
settings-oneliner-list-name = Name
settings-oneliner-list-command = Command
settings-oneliner-list-output = Result
settings-oneliner-list-state = State
settings-oneliner-state-ai = Generative AI slot

# Why the boxes cannot be put into the list (生成 AI has these messages too)
settings-oneliner-problem-name-break = A name cannot have a line break.
settings-oneliner-problem-command-break = A command cannot have a line break. Write it in one line.
settings-oneliner-problem-name-too-long = The name is too long. It can have up to { $max } characters (an emoji and the like count as 2).
settings-oneliner-problem-command-too-long = The command is too long. It can have up to { $max } characters (an emoji and the like count as 2).
settings-oneliner-problem-no-command = It cannot be registered without a command. Write a command, or delete the name.
settings-oneliner-problem-ai-slot = This is still a generative AI slot and cannot be changed. Make room on the page "Generative AI", and it moves there at the next start.

## 生成 AI

settings-ai-modes-note =
    Mode a sends the selected text (the whole document if nothing is selected) as it is. Mode b sends it with the instructions that you enter.
    Write a command that can read the prompt from the standard input.
settings-ai-name = Name(&N)
settings-ai-id = Id:
settings-ai-command = Command(&C)
# Puts the boxes into the row of the list that has the number of the box Id
settings-ai-register = Apply(&A)
settings-ai-output = Place of the result(&O)
settings-ai-output-replace = Replace
settings-ai-output-next-line = On the next line
settings-ai-output-log-only = Log tab only
settings-ai-ask = Ask before sending(&K)

settings-ai-template = Template(&T)
settings-ai-template-none = (choose one)
settings-ai-template-claude-code = Claude Code
settings-ai-template-codex-cli = Codex CLI
settings-ai-put-template = Insert Template(&I)
# 「次の行に入れる」 is settings-ai-output-next-line
settings-ai-template-note =
    A template puts an example into the command and sets the place of the result to "On the next line". It has no instructions.
    The selected text itself is the prompt and goes to the standard input.
    What a template has to be can change with the version of the AI tool.

# 「シェル」 is a page of this window
settings-ai-log-note =
    What is sent and the answers stay in a read-only log tab. The text may go to an outside service.
    MATSU Editor cannot tell whether the command turns the tools of the AI off.
    Write the command in one line. It runs in the shell of the page "Shell". A number without a command is not registered.

# The list: its name, which is read aloud by a screen reader, the titles, and the texts of the last column
settings-ai-list = Generative AI destinations
settings-ai-list-number = No.
settings-ai-list-name = Name
settings-ai-list-command = Command
settings-ai-list-output = Result
settings-ai-list-ask = Ask first
settings-ai-ask-yes = Yes
settings-ai-ask-no = No
