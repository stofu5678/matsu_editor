### The texts of the parts without a window of their own: the output of commands, printing, the dialogs and the
### windows of the system, and the settings of an older place. The texts under "Texts of MATSU Editor" are not Sakura's.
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

# The title of the message boxes on Windows. $bits: 64bit or 32bit
system-box-title = MATSU Editor ({ $bits })
# At the end of the output of a command (外部コマンド実行, ワンライナー)
system-exec-stopped = Stopped.
system-exec-exit-code = Program's Exit Code: { $code }

## Texts of MATSU Editor: the dialogs of the system for files

# $reason: the error of the system
system-dialog-unavailable = The file dialog cannot be used: { $reason }
system-dialog-failed = The file dialog failed: { $reason }
# A portal is the service of a Linux desktop that shows the dialogs
system-portal-failed = the portal returned a failure
system-portal-no-name = The D-Bus connection has no name
system-portal-no-answer = The portal does not answer

## Texts of MATSU Editor: printing

system-print-no-dialog = Cannot show the print dialog
system-print-no-token = The answer of the print portal has no token
system-print-failed = Could not print
# $reason: why there is no print portal
system-print-saved-instead = The print portal cannot be used ({ $reason }). The PDF was saved to { $path }
# $error: why the PDF was not saved
system-print-not-saved = The print portal cannot be used ({ $reason }). The PDF cannot be saved either: { $error }
system-print-bad-paper = The paper size is not valid
system-print-no-pdf = Cannot make the PDF: { $reason }
system-print-unreadable-font = Cannot read the font
# $variable: the name of an environment variable
system-print-no-font = The print font { $font } was not found ({ $variable } can name another)
# $code: the number of the error
system-print-dialog-error = Error { $code } of the print dialog
system-print-no-printer = Cannot open the printer { $printer }
system-print-no-resolution = Cannot get the resolution of the printer
system-print-cannot-make-font = Cannot make the print font { $font }
system-print-cannot-start = Cannot start printing
system-print-cannot-start-page = Cannot start a page
system-print-cannot-draw = Cannot draw the text
system-print-cannot-end-page = Cannot end a page
system-print-cannot-end = Cannot end printing

## Texts of MATSU Editor: the association of file types (Linux)

# $file: the .desktop file of MATSU Editor
system-association-not-installed = { $file } was not found. Install MATSU Editor from the .deb or .rpm, or put this file in ~/.local/share/applications/ as README.txt of the tar.gz says.
system-association-busy = Another MATSU Editor is changing the same associations. Press again when it has finished.

## Texts of MATSU Editor: what the system cannot do with a window or an input method

# As the reason after another text
system-not-win32-window = not a Win32 window
system-doc-icon-unsupported = this OS cannot change the icon of a window for each document
system-ime-unsupported = on this OS a program cannot turn the IME on or off or choose its input mode
system-ime-no-context = cannot get the input context
system-reconvert-unsupported = on this OS a program cannot start a reconversion (start it from the Japanese input method)
system-reconvert-not-accepted = the Japanese input method in use does not accept reconversion
system-reconvert-refused = the Japanese input method did not accept the reconversion
# The next ones name what cannot be done: a macro gets them before " is not available here"
system-window-placement = placing windows (a Wayland compositor does not let a program move its windows)
system-window-topmost = keeping a window on top
system-window-restore = restoring the size of a window
system-window-work-area = getting the work area
system-window-position = getting the position of the window
system-window-move = moving the window
system-window-change-topmost = switching whether the window stays on top
system-window-not-appkit = a window that is not an AppKit window
system-window-main-thread = getting the screen on the main thread
system-window-screen = getting the screen

## Texts of MATSU Editor: the settings of an older place, told once at the start
## $from and $to: a file or a folder

system-settings-copied = The settings beside the program were copied to the place of the user (from { $from } to { $to }; the original file was left as it is)
system-settings-not-copied = The settings beside the program ({ $from }) could not be carried over to the place of the user ({ $to }): { $reason }. MATSU Editor starts with the default settings. Copy the file by hand if you need it
# $old: the name that MATSU Editor had before
system-settings-migrated = The settings of { $old } were carried over (copied from { $from } to { $to }; the old files were left as they are)
# $count: files that are not settings
system-settings-migrated-partly = The settings of { $old } were carried over (copied from { $from } to { $to }; the old files were left as they are). Files other than the settings that could not be copied: { $count }
system-settings-not-migrated = The settings of { $old } could not be carried over: { $reason } (the files of { $from } were not changed)
