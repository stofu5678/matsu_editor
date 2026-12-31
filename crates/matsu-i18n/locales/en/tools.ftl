### The texts of the one-liners, of sending to a generative AI (the two windows before it, the log), of the options
### of a plugin, of running on a database, and of the shell tab.
###
### Those of the dialog of the options of a plugin, and the texts of the database with a comment that says so, are from
### Sakura Editor (https://github.com/sakura-editor/sakura, commit 48db6c7c25e2d98bdf47baab201826b4da8c7303),
### sakura_lang/sakura_rc_en-US.rc, and were changed: the access keys are the letters of the Japanese texts, written `(X)`
### after the text, a database stands in the place of Oracle SQL*Plus, and a comment tells what else. The others are not
### Sakura's.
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
### What a text says about what is sent, kept, run or changed is a promise to the user. Translate it so that it says
### exactly the same, no weaker and no stronger.
### $reason is why something failed: an error, or another text.

## ワンライナー: the dialog

oneliner-title = Enter a One-liner and Run
oneliner-run = Run(E)
oneliner-register = Register...(T)
# The place of the result, and its three choices
oneliner-place = Place of the result
oneliner-replace = Replace(R)
oneliner-next-line = On the next line(N)
oneliner-output = Output window(O)
oneliner-input-note = The selected text (the whole document if nothing is selected) goes to the standard input.
# The hints in the empty boxes of the line and of the name
oneliner-line-hint = One-liner (e.g. sort -u)
oneliner-name-hint = Name
oneliner-history = History
oneliner-no-history = (No history)
# Beside the box of the name
oneliner-register-ok = Register
oneliner-register-back = Back
# What the dialog says under the choices
oneliner-no-line = Enter a one-liner.
oneliner-no-line-to-register = Enter the one-liner to register.
oneliner-registered = Registered as one-liner { $number }.
oneliner-error-full = All the one-liners that can be registered ({ $max }) are in use. Make room in the settings.
oneliner-error-empty = The one-liner is empty.
oneliner-error-line-break = Write the name and the one-liner in one line each.
oneliner-error-name-too-long = The name is too long.
oneliner-error-line-too-long = The one-liner is too long.
oneliner-error-cannot-register = Cannot register it: { $reason }

## ワンライナー: the messages of a run

oneliner-not-registered = One-liner { $number } is not registered.
# 「枠」 is a numbered place for a one-liner in the settings, as in settings-oneliner-state-ai
oneliner-ai-slot = This is a generative AI slot. Move it to the generative AI settings.
oneliner-cannot-edit = This window cannot be edited, so the one-liner is not run.
oneliner-canceled = The one-liner was stopped.
# $line: the command line
oneliner-failed =
    Failed to run the one-liner.

    { $line }

    { $reason }
oneliner-error-shell =
    The shell of the settings cannot be used.
    { $reason }
oneliner-error-encoding = The input has characters (such as emoji) that the encoding of the shell (cmd) cannot represent. The one-liner was not run.
oneliner-error-input =
    Could not read the input.
    { $reason }
oneliner-error-shell-start =
    Could not start the shell { $program }.
    { $reason }
oneliner-error-output-too-large = The output went over { $size } MiB, so the run was stopped. The document was not changed.
oneliner-error-input-unchanged =
    Could not read the input. The document was not changed.
    { $reason }
oneliner-error-cannot-insert =
    Could not put the result into the document. The document was not changed.
    { $reason }
# Lines of the output window. The code writes a `#` before the first.
oneliner-stderr = Standard error
oneliner-truncated = (the rest is left out)
# A hint that PowerShell writes after the error of a line that does not use $input. The code of a script has it in single
# quotation marks: no text can have a ' in it.
oneliner-powershell-hint = The selection can be read with $input (example: $input | ForEach-Object {"{"} $_.ToUpper() {"}"})
oneliner-document-changed = The document changed, so the result was not put in.
# Why a run has no answer, in the AI log
oneliner-log-busy = Another command was running, so the run was stopped.
oneliner-log-closed = The document was closed, so the run was stopped.
oneliner-log-canceled = Stopped with Cancel.

## 生成 AI: the menu and the messages

# The submenu of the destinations, for sending without instructions
ai-send-plain-menu = Send as it is
# At the top of the window before sending, without instructions
ai-send-plain-notice = The selected text is sent as it is, as the prompt
# The same when nothing is selected
ai-send-plain-notice-document = The whole document is sent as it is, as the prompt
ai-send-not-registered = Generative AI destination { $number } is not registered.
ai-send-no-destination = No generative AI destination is registered.
ai-send-cannot-edit = This window cannot be edited, so nothing is sent to the generative AI.
ai-send-no-text = There is no text to send. Nothing was sent to the generative AI.
ai-send-cannot-read =
    Could not read the text to send.
    { $reason }
ai-send-no-folder =
    Could not create the working folder.
    { $reason }
ai-send-declined = Not sending to the generative AI, so nothing was sent.
# Another dialog is open. In the AI log too
ai-send-not-shown = The confirmation window could not be shown, so nothing was sent.
ai-send-changed = The document or the settings changed, so nothing was sent.
ai-send-document-changed = The document changed, so nothing was sent.
ai-send-no-log = The AI log cannot be opened, so nothing was sent.
# $command: command-f-ai-log-show. Short: it stands in the status bar beside the selection.
ai-send-recorded = The AI log has what was sent and the answer ("{ $command }")
# A text was longer than the log keeps
ai-send-recorded-part = The AI log has only the first part ("{ $command }")
# The log was closed meanwhile, or its limit dropped the record
ai-send-not-recorded = There is no record of this in the AI log.
# In the AI log. $button: ai-confirm-dont-send
ai-send-log-declined = Not sent. "{ $button }" was chosen in the confirmation window, or the window was closed.
# When the program starts: the 「枠」 of the one-liners that were for an AI move to the section [AI] of matsu.ini
ai-send-move-failed = The generative AI slots of the one-liners could not be moved to the generative AI destinations ([AI]): { $reason }. Those slots do not run until they can be moved.
ai-send-moved =
    { $count ->
        [one] { $count } generative AI slot of the one-liners was
       *[other] { $count } generative AI slots of the one-liners were
    } moved to the generative AI destinations ([AI]). Key assignments, custom menus, toolbars and macros (F_ONELINER_n, OneLinern) that called a moved slot no longer reach it.
ai-send-move-full =
    The generative AI destinations ([AI]) are full, and { $count ->
        [one] { $count } generative AI slot
       *[other] { $count } generative AI slots
    } of the one-liners could not be moved. Until there is room, those slots do not run.

## 生成 AI: the window before sending

ai-confirm-title = Confirm before sending to the AI
# The two buttons, of the window with instructions too. They must be impossible to mix up.
ai-confirm-send = Send
ai-confirm-dont-send = Do not send
ai-confirm-dont-ask = Do not ask again (for this destination only)
ai-confirm-destination = Destination: { $name }
ai-confirm-command = Command: { $command }
# The counts, as texts (`12,345`, `24 KB`); the second when there are at least $chars characters
ai-confirm-counts = Characters: { $chars } / Lines: { $lines } / { $size }
ai-confirm-counts-at-least = Characters: at least { $chars } / Lines: { $lines } / { $size }
# $button: ai-confirm-dont-send
ai-confirm-large = The text is large (over { $size }). Make sure that you really want to send all of it. "{ $button }" is selected at first.
# $count: a number as a text (`1,234`)
ai-confirm-secrets = Warning: lines that look like secrets (API keys, tokens, private keys and so on): { $count }. They are shown with a part masked.
# $kinds: names of kinds of secrets, with ai-confirm-secret-separator between them; $text: the line
ai-confirm-secret-line = Line { $line } ({ $kinds }): { $text }
ai-confirm-secret-separator = ,{" "}
# The names of the kinds
ai-confirm-secret-api-key = API key (sk-)
ai-confirm-secret-github = GitHub token
ai-confirm-secret-gitlab = GitLab token
ai-confirm-secret-aws = AWS access key
ai-confirm-secret-private-key = private key
ai-confirm-secret-slack = Slack token
ai-confirm-secret-google = Google API key
ai-confirm-secret-stripe = Stripe key
ai-confirm-secret-jwt = JWT
ai-confirm-secret-bearer = Bearer token
ai-confirm-secret-url-password = password in a URL
ai-confirm-more-secrets = { $count } more
ai-confirm-text = Text to send (the beginning and the end; the parts that look like secrets are masked)
ai-confirm-empty = (empty)
# Between the beginning and the end of the text. $count: a number as a text (`1,234`)
ai-confirm-omitted = (lines left out: { $count })
ai-confirm-partly-checked = The text is large, so only a part at its beginning was checked for lines that look like secrets. The number of characters is counted too low.
ai-confirm-tools-note = MATSU Editor cannot check whether the flags of this command really turn off the tools of the AI.
ai-confirm-secrets-note = The check for lines that look like secrets goes by their form. There are also secrets that it cannot find.
# Said by a screen reader
ai-confirm-text-name = Text to send
ai-confirm-secrets-name = Lines that look like secrets

## 生成 AI: the window with instructions

ai-ask-title = Send to the AI with instructions
ai-ask-instructions = Instructions (what to do)
ai-ask-hint = Write what to do (e.g. Translate into English)
ai-ask-history = Earlier instructions (click one to insert it; in the empty box, ↑ and ↓ choose one too)
ai-ask-destinations = Destination
# Above the text, with instructions and without
ai-ask-lead = The instructions and the selected text, joined together, are sent as they are on the standard input
ai-ask-lead-empty = The instructions are empty. Enter them, and what will be sent is shown here (now only the selected text is shown)
# The same two when nothing is selected
ai-ask-lead-document = The instructions and the whole document, joined together, are sent as they are on the standard input
ai-ask-lead-empty-document = The instructions are empty. Enter them, and what will be sent is shown here (now only the whole document is shown)
# Said by a screen reader
ai-ask-instructions-name = Instructions
ai-ask-history-name = Earlier instructions

## AI ログ

# The caption of the tab and the title of the window
ai-log-caption = AI log
ai-log-tooltip = AI log: the texts sent to the generative AI and the answers (kept only in memory, and gone when you close the tab)
# The line above the records
ai-log-header = AI log: the texts sent to the generative AI and the answers to them (kept only in memory and not written to a file; gone when you close the tab)
# The records are Markdown, and the code writes its marks (`**`, `*`). So a text here has none of these characters, and
# does not start like a list or a heading (tested in ai_log/records.rs).
ai-log-empty = There are no records yet.
# $time: `2026-11-13 09:05:07`
ai-log-started = Start: { $time }
# $running: ai-log-running-word, in bold
ai-log-running = State: { $running }
ai-log-running-word = running
# $code: the exit code; $time: ai-log-seconds or ai-log-minutes
ai-log-ended = State: exit code { $code }, { $time }
ai-log-ended-without-code = State: no exit code, { $time }
# $seconds: a number as a text (`1.25`)
ai-log-seconds = { $seconds } s
ai-log-minutes = { $minutes } min { $seconds } s
ai-log-mode-a = Mode: a (sent the selected text as it is)
# Nothing was selected
ai-log-mode-a-document = Mode: a (sent the whole document as it is)
ai-log-mode-b = Mode: b (sent with instructions)
# Nothing was sent: the user declined, or the command did not start
ai-log-mode-a-not-sent = Mode: a (not sent)
ai-log-mode-b-not-sent = Mode: b (not sent)
# The headings of the texts of a record
ai-log-command-line = Command line
ai-log-instructions = Instructions
ai-log-input = Input
ai-log-answer = Answer (standard output)
ai-log-stderr = Standard error
# Directly after a heading
ai-log-characters = {" "}({ $count ->
        [one] { $count } character
       *[other] { $count } characters
    })
ai-log-cut = The text is long, so only its first { $size } KiB are kept (it had { $original } bytes).
# In place of a text that is empty
ai-log-none = (none)

## プラグインの設定 (the dialog IDD_PLUGIN_OPTION)

# $name: the name of the plugin
plugin-option-title = { $name } Plugin Settings
plugin-option-note = Set the options of the plugin
# Sakura has "Option doesn't exist", which reads as if one certain option was missing.
plugin-option-none = There are no options that can be set
plugin-option-item = Item
plugin-option-value = Value
plugin-option-value-label = Value:
plugin-option-readme = ReadMe(M)
# The title of the system's dialog for a folder. $label: the name of the option
plugin-option-select-folder = Select { $label }

## プラグインの設定: texts of MATSU Editor

plugin-option-cannot-save =
    Could not save the options
    Reason: { $reason }
# Said by a screen reader: the list, a row of it, the words for a box that is checked or not, and buttons
plugin-option-list-name = Options
plugin-option-row-name = { $label }, { $value }
plugin-option-on = On
plugin-option-off = Off
plugin-option-browse-name = Select a folder
plugin-option-up-name = Increase
plugin-option-down-name = Decrease

## データベースで実行

# `Default=`, `Command=`, `Kind=`, [Database] and [Connection.…] are what stands in databases.ini. The name after
# `Connection.` is an example.
database-no-place = The place of the settings file of the database connections (databases.ini) cannot be determined.
# $path: the file
database-cannot-read =
    Cannot read the settings file of the connections.

    { $path }

    { $reason }
# $command: command-f-plsql-compile-on-database-choice
database-no-default =
    No database connection is set as the one to use.

    { $path }
    In Default= of [Database] of this file, write the name of a [Connection.name].

    Only to choose a connection and run, you can use "{ $command }" in the Tool menu.
database-cannot-use =
    The connection cannot be used.

    { $path }

    { $reason }
# What is wrong with a connection. $name in the first is in quotation marks.
database-problem-name = The connection name { $name } cannot be used.
database-problem-kind = Kind={ $value } of the connection { $name } is not a known kind.
database-problem-encoding = The encoding { $value } of the connection { $name } is not a known name.
database-problem-no-command = The connection { $name } has no Command=.
database-problem-no-default = The connection of Default={ $name } is not in the file.
# The file is not there yet: the question, its buttons and the answer
database-example-question =
    There is no settings file of the database connections.

    { $path }

    Create a file with examples?
database-example-create = Create
database-example-dont-create = Do not create
database-example-made =
    Created.

    { $path }

    Choose the connection to use, and write its name in Default= of [Database]. The examples for psql, mysql and sqlite3 were checked with the real clients; the ones for sqlplus, sqlcmd and bq were not. In all of them, change the host names, the database names and the like to your own. Do not write a password.
database-example-failed =
    Cannot create the file.

    { $path }

    { $reason }
# The dialog that chooses a connection
database-choose-title = Choose a Connection and Run on Database
database-choose-message = Choose the connection to run on.
# In place of the command of a connection. $word: how it gives the password (`-p`, `--password=`)
database-choose-password = (a password seems to be written in it: { $word }. It cannot be run)
# Under the list. $problems: sentences, the texts database-problem-…
database-choose-problems = Some connections cannot be used. { $problems }
# A row of the list, said by a screen reader
database-choose-row-name = { $name }, { $kind }, { $command }
database-choose-none =
    There is no connection to choose.

    { $path }
    Write a [Connection.name] in this file.
# Before a run. $word: as in database-choose-password
database-password = A password seems to be written in the command of the connection { $name } ({ $word }).

    Do not write a password in the command. Leave it to the client's own way (~/.pgpass, mysql_config_editor, Oracle Wallet, gcloud auth, the integrated authentication of Windows and so on). The command is not run.
# STR_ERR_CEDITVIEW_CMD18 of Sakura, which has "Save before passing to Oracle SQL*Plus?". $title: the document
database-save-question =
    { $title }
    has been changed. Save it before running it on the database?
database-save-yes = Yes
database-save-no = No
# STR_ERR_CEDITVIEW_CMD21 of Sakura ("If the SQL isn't saved to a file then Oracle SQL*Plus can not run it.")
database-not-saved = The SQL cannot be run on the database unless it is saved to a file.
database-file-name-unreadable = The name of the file cannot be read as text, so it cannot be run.
database-cannot-run =
    Cannot run on the connection { $name }.

    { $reason }
database-error-no-file = There is no file to run.
# $character: the character, the name of a blank (database-error-character-…), or a code (U+000A)
database-error-file-name = The name of the file has a character ({ $character }) that cannot be passed to the command safely. Change the name, and then run it. If the command of the connection is a single command that starts with a client such as psql or mysql, names with blanks and the like can be used too.
# $character of database-error-file-name when it is a blank, which cannot be seen
database-error-character-space = a space
database-error-character-wide-space = a full-width space
database-error-escape = The command of the connection has a \ or ^ directly before $F. The name of the file cannot be passed safely, so rewrite the command.
database-error-too-long = The command is too long (up to { $max } characters). Give the file a shorter path, or make the command of the connection shorter.

## シェルのタブ

# The title of the window, and what a screen reader says. $title: the title or the name of the shell
terminal-title = Shell: { $title }
# The caption of the tab when the shell has ended
terminal-caption-ended = { $title } (ended)
# In place of the name of a shell that has none
terminal-no-name = Shell
# In the status bar; the code writes the size of the terminal after it
terminal-ended = The shell has ended
terminal-ended-with-code = The shell has ended (exit code { $code })
# The questions have the buttons common-box-yes and common-box-no
terminal-close-one = A shell is running. If you close it, the shell and the programs running in it end. Close it?
# $count: 2 or more
terminal-close-many = { $count } shells are running. If you close them, the shells and the programs running in them end. Close them?
# $lines: 2 or more
terminal-paste-question = { $lines } lines of text will be pasted. In a shell, the pasted lines may be run as commands, one at each line break. Paste them?
# $address: the address of the link
terminal-link-question =
    Open this link in the browser?
    { $address }
terminal-link-refused =
    This link cannot be opened. Only http and https links can be opened (and an address with a user name is not opened either).
    { $address }
