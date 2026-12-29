### The texts of 外部コマンド実行.
###
### Those of the dialog are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), the dialog IDD_EXEC of sakura_lang/sakura_rc_en-US.rc, and
### were changed: the access keys are the letters of the Japanese dialog, written `(N)` after the text, and
### a comment says where a text is another one than Sakura's. The texts under "Texts of MATSU Editor" are
### not Sakura's.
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

## The dialog 「ファイル名を指定して実行」

exec-dialog-title = Run External Command
exec-dialog-name = Name(N)
exec-dialog-note = [Note] $F=Editor File Name, $$=$
exec-dialog-get-stdout = Capture Standard Output(S)
# Sakura has "Std Out Redirect Address", which reads as a postal address, not as the place the output goes to.
exec-dialog-redirect = Send Standard Output To
exec-dialog-to-output = Output Window(O)
exec-dialog-to-window = Editor Window(C)
# Sakura has "Capture Standard Input", but the box sends the selection or the document to the command.
exec-dialog-send-stdin = Send to Standard Input(I)
exec-dialog-cur-dir = Current Directory(R)
exec-dialog-run = Run(E)

## Texts of MATSU Editor in the same dialog

# The hints in the empty boxes
exec-dialog-command-hint = Command
exec-dialog-cur-dir-hint = Current Directory
# The button that opens the list of the commands or folders used before, and an empty list
exec-dialog-history = History
exec-dialog-no-history = (No history)
# Read aloud by a screen reader, not drawn: the two lists and the two "..." buttons
exec-dialog-command-history = Command history
exec-dialog-cur-dir-history = Current directory history
exec-dialog-browse-command = Browse for a command
exec-dialog-browse-cur-dir = Browse for the current directory

## The box while a command runs (the first text is its name for a screen reader), and what stops a command from running

exec-running-name = Running a command
exec-running-title = Running a command...
exec-running-stopping = Stopping...
exec-busy = Another command is running. Wait until it has ended, and then run this.
# STR_EDITVIEW_EXECCMD_ERR, with the command line and an error
exec-failed =
    Failed to run the command.

    { $command }

    { $reason }
