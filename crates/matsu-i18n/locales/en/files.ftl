### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
###
### The texts with a comment that names a string (STR_...) or a dialog (IDD_...) are from Sakura Editor
### (https://github.com/sakura-editor/sakura, commit 48db6c7c25e2d98bdf47baab201826b4da8c7303),
### sakura_lang/sakura_rc_en-US.rc, and were changed: the access keys
### are the letters of the Japanese texts, written `(X)` after the text, and wrong or unclear English was repaired. The
### others are not Sakura's.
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
### What a text says about what is saved, overwritten, deleted or lost is a promise to the user. Translate it so that it
### says exactly the same, no weaker and no stronger, and so that two buttons cannot be mixed up.

## Reading a file

# $name is the name of the file, $done and $total are MB
files-open-progress = Reading { $name } { $percent }% ({ $done } / { $total } MB)
# STR_LOADAGENT_ERR_OPEN
files-open-unreadable =
    '{ $path }'
    Cannot open file.
    You do not have read access to this file.
# $reason is an error
files-open-failed =
    '{ $path }'
    Could not open the file.
files-open-too-large = The file is too large ({ $size } bytes; files of up to { $max } bytes can be opened)
# The warnings before a file is opened: it does not exist, and STR_LOADAGENT_BIG_WARNING with its two buttons
files-open-not-exist =
    { $path }
    The above file does not exist.

    When you save this document the file will be created on the disk.
files-open-big-question =
    '{ $path }'
    The file size is { $size }MB or over. Do you want to open it?
files-open-big-yes = Open(Y)
files-open-big-no = Don't open(N)
# The question before a huge file is read whole, what that costs, and the button that reads it (the other one is Cancel)
files-open-whole-question =
    '{ $path }'
    is a { $size } MB file in { $encoding }.
files-open-whole-cost = This encoding cannot be read range by range, so the whole file will be read and converted. That takes time, and memory of 2 to 3 times the size of the file. Read it?
files-open-whole-yes = Read(Y)
files-open-changed-meanwhile = Not opened, because the document changed meanwhile: { $path }
# STR_ERR_CEDITVIEW_CMD29, and the button that reads the file again (the other one is Cancel)
files-reload-question =
    { $title }

    This file has been changed.
    Reloading will cause the changes to be lost. Is this OK?
files-reload-yes = Reload
# STR_CMDLINE_PARSECMD1, after a line with the name. The blank at the end is Sakura's
files-open-invalid-name = The above file name is not valid. The following characters cannot be used in a file name: \ / : * ? " < > |{" "}
# The status bar, when the header of a source file (or the other way round) is to be opened
files-open-no-counterpart = There is no corresponding header (source) file
# STR_ERR_DLGEDITVWCMDNW12
files-insert-read-error = An error occurred while trying to read the file.

## Finding the line breaks of a huge file: the status bar, beside other cells

files-scan-progress = Finding line breaks { $percent }% (about { $lines } lines)
files-scan-failed = Still read-only: cannot find the line breaks ({ $reason })
# A reason for the text above
files-scan-stopped = stopped
files-scan-done = Found the line breaks ({ $lines } lines)
files-scan-jump-waits = The cursor will move when the line breaks are found
# Why the document cannot be edited (the status bar) or saved (a message box)
files-scan-edit-refused = Cannot edit while the line breaks are being found
files-scan-save-refused = Cannot save while the line breaks are being found.
files-scan-edit-incomplete = Cannot edit: the file could not be read to its end
files-scan-save-incomplete = Cannot save: the file could not be read to its end.

## Closing a document or the editor

# STR_ERR_DLGEDITDOC31, and STR_CHANGE_CHARSET, with the first two buttons (the third one is Cancel). $title is the path
# or the name of the document
files-close-question =
    { $title }
    has been altered. Save before closing?
files-close-charset-question =
    { $title }
    The text has not been changed,
    but the encoding has been changed.
    Save before closing?
files-close-save = Save(Y)
files-close-dont-save = Don't save(N)
# STR_TRAY_EXITALL. A document with changes is still asked about after this
files-close-exit-question = Close all open editor windows and exit?
# STR_ERR_CSHAREDATA19
files-close-several-question = Attempting to close multiple editor windows. Do you want to close them?
files-close-grep-running = Grep is running.
files-close-changed-meanwhile = Not closed: the document changed while waiting for plugins

## Saving

# The status bar while the work runs: saving, the check before it, and the backup before it; first without and then with
# a known size. $name is the name of the file, $done and $total are MB
files-save-save-running = Saving { $name } (Esc to stop)
files-save-save-progress = Saving { $name } { $percent }% ({ $done } / { $total } MB) (Esc to stop)
files-save-check-running = Checking { $name } (Esc to stop)
files-save-check-progress = Checking { $name } { $percent }% ({ $done } / { $total } MB) (Esc to stop)
files-save-backup-running = Backing up { $name } (Esc to stop)
files-save-backup-progress = Backing up { $name } { $percent }% ({ $done } / { $total } MB) (Esc to stop)
files-save-stopped = Saving was stopped
files-save-running = Not available while saving (Esc to stop)
files-save-dialog-open = The settings of another Save as are being chosen
files-save-not-needed = Not saved: there are no changes
# The status bar after a save, and what may follow it
files-save-done = Saved to { $path }
files-save-note-substituted = {" "}({ $count ->
        [one] { $count } character was
       *[other] { $count } characters were
    } replaced with ?)
files-save-note-hard-links = {" "}(the other hard links of the file keep the old content)
# $note is one of the two below. They are also shown as lines of a message box
files-save-note = {" "}({ $note })
files-save-note-attributes = Creation time, named streams and ACL could not be carried over
files-save-note-leftover = The temporary copy { $path } could not be deleted
# STR_SAVEAGENT_VIEW_FILE
files-save-view-mode = Cannot overwrite file in view-mode.
# STR_SAVEAGENT_OTHER and STR_SAVEAGENT_OTHER_APP
files-save-other-window =
    '{ $path }'
    Cannot save file.
    It is in use in another window.
files-save-other-app =
    '{ $path }'
    Could not save the file.
    The path may not exist, or the file may be in use by another application.
# Shown under the path of a file: IDC_FILEUPDATEMSG
files-changed-outside =
    { $title }
    This file has been altered by an external editor or other program.
# The question under the text above, for a document that was brought back after a crash, and the button that overwrites the
# file (the other one is Cancel)
files-save-restored-question = Overwrite it with the unsaved content of the last session?
files-save-restored-yes = Overwrite(Y)
# STR_CODECHECKER_EOL_UNIFY, with the first two buttons (the third one is Cancel). $name is CRLF, LF ...
files-save-eol-question =
    The line endings are mixed.
    Unify them to { $name }, the current line ending for input?
files-save-eol-unify = Unify(Y)
files-save-eol-keep = Save as it is(N)
# STR_CODECHECKER_CONFORM_LOSESOME, what stands under it, and the three buttons: only the first one saves
files-save-unmappable-question =
    You are about to save in the encoding { $encoding }.
    Some characters will be lost by the encoding conversion.
    Do you want to continue saving?
files-save-unmappable-first =
    First place: line { $line }, column { $column }, character [{ $char }] { $code }
    In all: { $total }
    "Go to the place" moves there without saving
files-save-unmappable-total = In all: { $total }
files-save-unmappable-continue = Continue saving(Y)
files-save-unmappable-stop = Don't save(N)
files-save-unmappable-go = Go to the place
# A save that failed, and why. $reason, $cause and $error are errors
files-save-failed =
    '{ $path }'
    Could not save the file.
files-save-error-read-only = Writing is not allowed
files-save-error-no-space =
    There is not enough free space on the disk (up to { $needed } MiB needed, { $available } MiB free)
    The original file has not been changed
files-save-error-no-temp =
    Cannot save, because no temporary file can be made in the folder of this file (this save never writes into the original file, as with a huge file or when bytes are written out)
    The original file has not been changed. Save under another name
files-save-error-put-back =
    Failed to write ({ $cause })
    The original content was put back from the copy. The original file is as it was
files-save-error-damaged =
    Failed to write ({ $cause }), and failed to put the original content back too ({ $error })
    The file may be damaged. A copy of the original content is left here:
    { $copy }
files-save-error-other =
    { $reason }
    The original file has not been changed
# STR_ERR_CEDITVIEW_CMD14, for a selection that is written; for the whole document, with an error; STR_ERR_DLGEDITVWCMDNW11
files-write-failed =
    Failed to write to the file.

    { $path }
files-write-failed-why =
    Failed to write to the file.
    { $path }
    { $reason }
files-write-no-temp =
    '{ $path }'
    Cannot save file.
    No temporary file can be made in the folder of this file, so it cannot be written. Save under another name.
files-write-error = An error occurred while trying to write to the file.

## The backup before a save

# The question before the backup (STR_BACKUP_CONFORM_MSG1); the two paths stand under it. No(N) saves without a backup
files-backup-question =
    A backup file will be created before the file is changed.
    Is this OK?  [No(N)] saves without a backup: the file is overwritten (or saved under the new name).
files-backup-to-trash = The backup file will be thrown into the Recycle Bin.
# STR_BACKUP_ERR_PATH_CRETE and STR_BACKUP_ERR_MSG: Yes(Y) saves without a backup, No(N) does not save
files-backup-bad-path =
    An error occurred while making the path of the backup.
    The path is too long or its format is invalid.
    Is it OK to overwrite the file without creating a backup?
files-backup-failed = Failed to create the backup. Do you want to continue and overwrite the original file?
# STR_BACKUP_ERR_DELETE and STR_BACKUP_ERR_MOVE, over a path
files-backup-delete-failed = Failed to delete
files-backup-move-failed = Failed to move

## The dialogs for files

files-dialog-open = Open a file
files-dialog-folder = Select a folder
# STR_DLGOPNFL3
files-dialog-save = Save as
# The lists of the recent files and folders: STR_FILEDIALOG_MRU, STR_FILEDIALOG_OPENFOLDER
files-dialog-recent-files = Recent Files(&F):
files-dialog-recent-folders = Recent Folders(&D):
# The file types: STR_DLGOPNFL_EXTNAME1, 2 and 3
files-dialog-type-user = User setting
files-dialog-type-text = Text File
files-dialog-type-all = All Files
# The name that is offered for a document without a file, before _20261009_030405: STR_NO_TITLE2. It becomes the name of a
# file, so it has only letters that one can have
files-dialog-untitled = Untitled
# The encoding and the line ending: STR_FILEDIALOG_CODE and STR_FILEDIALOG_EOL on Windows, without the key elsewhere
files-dialog-encoding-key = Encoding(&C):
files-dialog-encoding = Encoding
files-dialog-eol-key = Line Ending(&E):
files-dialog-eol = Line Ending
# STR_DLGOPNFL1: the line endings stay as they are
files-dialog-eol-none = As is
files-dialog-bom = Add a BOM
# The title of IDD_SETCHARSET
files-dialog-charset-title = Select Encoding

## A file that another program changed

# Under files-changed-outside: STR_ERR_DLGUPQRY1 for a document with changes, STR_ERR_DLGUPQRY2 for one without
files-watch-reload-modified = Reloading will cause the changes to be lost. Is this OK?
files-watch-reload = Reload?
# The buttons of IDD_FILEUPDATEQUERY. (C) closes the question and not the file, the last three say what happens from now on
files-watch-button-reload = Reload(R)
files-watch-button-close = Close this message(C)
files-watch-button-auto-load = Auto-reload while not modified(L)
files-watch-button-notify = Only show a message from now on(M)
files-watch-button-stop = Stop watching for updates(N)
# STR_AUTORELOAD_.... $time is 12:34:56
files-watch-updated = ★File Updated at { $time }

## Locking a file

# STR_FILE_LOCK_ERR, with STR_EXCLU_DENY_READWRITE and STR_EXCLU_DENY_WRITE in it
files-lock-failed-read-write =
    { $path }
    could not be locked with [Deny Read-Write Access Mode].
    The exclusive control of this file is not in effect now.
files-lock-failed-write =
    { $path }
    could not be locked with [Deny Write Access Mode].
    The exclusive control of this file is not in effect now.
# Lines of the file property: STR_DLGFLPROP_W_LOCK, STR_DLGFLPROP_RW_LOCK and STR_DLGFLPROP_NOT_LOCK
files-lock-line-write = You have a lock on this file that prevents other processes from overwriting it.
files-lock-line-read-write = You have a lock on this file that prevents other processes from reading or writing it.
files-lock-line-none = You have not locked this file.

## The file property (STR_DLGFLPROP_...)

# One line each: a name, two blanks and the value
files-property-name = File Name  { $path }
files-property-encoding = Encoding  { $encoding }
files-property-encoding-bom = Encoding  { $encoding } with BOM
files-property-eol = Line Ending  { $name }
files-property-lines = Total Lines  { $count }
files-property-rows = Total including wrapped lines  { $count }
files-property-view-mode = Opened in View Mode.
files-property-modified = Changed since last save
files-property-not-modified = Not changed since last save
files-property-file-info = --File Information-----------------
files-property-attributes = File Attributes{"  "}
files-property-attributes-read-only = File Attributes  /Read Only
files-property-created = Created  { $time }
files-property-updated = Modified  { $time }
files-property-accessed = Accessed  { $time }
files-property-size =
    File Size  { $size ->
        [one] { $size } Byte
       *[other] { $size } Bytes
    }
# A time in the lines above: STR_DLGFLPROP_YMDHMS. The numbers of the day have no 0 before them, $time is 09:05:03
files-property-time = { $year }/{ $month }/{ $day } { $time }

## Keeping the documents that are not saved

# The question when the function was turned off: what is kept can be deleted or kept
files-unsaved-off = Keeping unsaved documents was turned off.
files-unsaved-clear-question = Delete what was kept until now (the copies that bring the documents back at the next start)?
files-unsaved-clear-delete = Delete
files-unsaved-clear-keep = Keep
# The status bar, so they are short. $count is a number of documents
files-unsaved-copy-failed = Some copies of unsaved documents cannot be written or deleted.
files-unsaved-locked = Unsaved documents are not kept: another MATSU Editor uses the folder.
files-unsaved-no-folder = The folder for unsaved documents cannot be used.
files-unsaved-clear-failed = Kept copies not deleted: another MATSU Editor uses the folder, or it is unusable.
files-unsaved-too-big = Unsaved content is not kept, because it is too big.
files-unsaved-restored = { $count ->
    [one] Brought back { $count } unsaved document of the last session.
   *[other] Brought back { $count } unsaved documents of the last session.
}
files-unsaved-restored-changed = { $count ->
    [one] For { $count } of them the file on the disk has changed.
   *[other] For { $count } of them the files on the disk have changed.
}
files-unsaved-restored-rejected = { $count ->
    [one] { $count } could not be read and was moved to the folder "rejected".
   *[other] { $count } could not be read and were moved to the folder "rejected".
}
# Between two of the three sentences above
files-unsaved-restored-separator = {" "}

## The status bar and the message boxes of a window

# $name is the name of a function in macros
files-function-not-ready = { $name } is not available yet
files-no-file = Not available: the document has no file
# Opening the command prompt or the like. $what is the program, in English; $reason is an error
files-shell-unavailable = Not available in this environment: { $what }
files-shell-failed = Could not open it: { $reason }
# The shell of a tab
files-shell-tab-failed = The shell cannot be started: { $reason }
# $first is the first problem of the settings file, $count the number of the others
files-settings-problems = matsu.ini: { $first } (and { $count } more)
# STR_ERR_TAGJMP1 and STR_ERR_TAGJMPBK1
files-tag-jump-failed = Tag Jump is not possible
files-tag-jump-back-failed = Tag Jump Back is not possible
files-reconvert-failed = Cannot reconvert: { $reason }
files-pane-macro-running = This split cannot be removed while a macro is running in it
files-no-profile-place = There is no place for the list of the profiles
# STR_ERR_DLGEDITWND13, the first line of the codes of a character. Two tabs and the character follow
files-codes-character = Character:

## The preview of a document in a tab

# $title is the title of the window, the name of the document or its path
preview-caption = Preview: { $title }
# The line above the preview. $format is Markdown ...
preview-header = { $format } preview: { $name }
preview-header-too-large = {" "}(Not previewed because it is large. Files of up to { $max } MiB are shown)
preview-header-cut = {" "}(Only the first { $size } KiB are shown because it is large)
preview-too-large = Not previewed because it is large (files of up to { $max } MiB are shown).

## Editing: the message boxes and the status bar

# A selection that is too large to copy or to cut, in MB
edit-copy-too-big = The selection is too large ({ $size } MB, the limit is { $max } MB) to copy. Make the range smaller and try again.
edit-cut-too-big = The selection is too large ({ $size } MB, the limit is { $max } MB) to cut. No text has been deleted. Make the range smaller and try again.
edit-copy-html-long-line = The selection has a line that is too long ({ $size } MB, the limit is { $max } MB), so the colored HTML cannot be copied. Make the range smaller and try again.
# The same for the functions that change a range
edit-sort-too-big = The range is too large ({ $size } MB, the limit is { $max } MB) to sort. No text has been changed. Make the range smaller and try again.
edit-merge-too-big = The range is too large ({ $size } MB, the limit is { $max } MB) to merge. No text has been changed. Make the range smaller and try again.
edit-trim-too-big = The range is too large ({ $size } MB, the limit is { $max } MB) to trim. No text has been changed. Make the range smaller and try again.
edit-convert-too-big = The range is too large ({ $size } MB, the limit is { $max } MB) to convert. No text has been changed. Make the range smaller and try again.
# STR_ERR_DLGEDITVWCMDNW7 and STR_ERR_DLGEDITVWCMDNW8
edit-merged = { $count ->
    [one] { $count } line was successfully merged.
   *[other] { $count } lines were successfully merged.
}
edit-nothing-to-merge = There were no lines of text that could be merged in your selection.
# STR_ERR_UNINDENT1
edit-unindent-selection-only = ★Reverse indent only works on selected text

## The right-click menu of the help for keywords

# STR_MENU_KEYWORDINFO and STR_MENU_OPENKEYWORDDIC
keyhelp-copy = Copy Keyword description to clipboard
keyhelp-open = Open keyword dictionary

## The header and the footer of a page, the title of a window

# STR_NOT_SAVED: in the place of the date and the time of the file
print-not-saved = (Not Saved)
# STR_PREVIEW_ONLY: in the place of the number of the page
print-preview-only = (Available only in Print Preview)
# STR_ERR_DLGPRNPRVW3_1, and a layout that was stopped
print-no-printable-area = Page Setup error: there is no printable area
print-layout-stopped = The layout was stopped

## Read aloud by a screen reader, not drawn

# The view of the text, and the print preview in its place
a11y-editor = Text editor
a11y-print-preview = Print preview
# An item of a menu: its name, its shortcut and its state
a11y-separator = {", "}
a11y-checked = checked
a11y-unavailable = unavailable
