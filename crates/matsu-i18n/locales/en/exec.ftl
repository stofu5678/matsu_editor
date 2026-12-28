# Some of the English texts below are ported from Sakura Editor
# (https://github.com/sakura-editor/sakura, commit 48db6c7c25e2):
#   sakura_lang/sakura_rc_en-US.rc
#
# Copyright (C) 1998-2022 by Norio Nakatani & Collaborators
# Copyright (C) 2011-2022 by Lucien & Collaborators
# Copyright (C) 2018-2022, Sakura Editor Organization
#
# This file is derived from the file above and was modified: the texts were rewritten in the
# Fluent format, the access keys were written as in the Japanese texts (`Name(N)`), and texts that
# Sakura does not have were added (those are MATSU Editor's own).
#
# zlib License
#
# This software is provided 'as-is', without any express or implied
# warranty.  In no event will the authors be held liable for any damages
# arising from the use of this software.
#
# Permission is granted to anyone to use this software for any purpose,
# including commercial applications, and to alter it and redistribute it
# freely, subject to the following restrictions:
#
# 1. The origin of this software must not be misrepresented; you must not
#    claim that you wrote the original software. If you use this software
#    in a product, an acknowledgment in the product documentation would be
#    appreciated but is not required.
# 2. Altered source versions must be plainly marked as such, and must not be
#    misrepresented as being the original software.
# 3. This notice may not be removed or altered from any source distribution.

## The dialog "Execute an external command", the box of the running command and their messages
## (`crates/matsu-ui/src/exec`).

exec-dialog-title = Execute an external command
exec-dialog-name = Name(N)
exec-dialog-command-placeholder = Command
exec-dialog-history = History
exec-dialog-command-history = Command history
exec-dialog-cur-dir-history = Current directory history
exec-dialog-no-history = (No history)
exec-dialog-browse-command = Browse for a command
exec-dialog-browse-cur-dir = Browse for the current directory
exec-dialog-note = [Note] $F=Editor Filename, $$=$
exec-dialog-get-stdout = Capture Standard Output(S)
exec-dialog-redirect = Std Out Redirect Address
exec-dialog-to-output = Output Window(O)
exec-dialog-to-window = Editor Window(C)
exec-dialog-send-stdin = Capture Standard Input(I)
exec-dialog-cur-dir = Current Directory(R)
exec-dialog-cur-dir-placeholder = Current directory
exec-button-run = Exec(E)
exec-button-cancel = Cancel(X)

exec-running-name = Executing command
exec-running-title = Executing Command . . .
exec-running-stopping = Stopping…

exec-error-busy = Another command is running. Run this one after it has finished.
# $command: the command line. $error: what the OS said.
exec-error-start =
    Failed to execute command.

    { $command }

    { $error }
