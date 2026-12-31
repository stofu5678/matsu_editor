### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索,
### キー割り当て, 強調キーワード, 支援.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_en-US.rc, and were
### changed: the access keys are the letters of the Japanese texts, written `(&X)` after the text, and a comment
### tells what else.
### The texts under "Texts of MATSU Editor" are not Sakura's.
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

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = Copy
# Sakura has "Insert CR when line-wraps in copied text", but it is the line ending of the document, not always a CR.
settings-edit-add-crlf-when-copy = Add line breaks at wraps when copying(&C)
settings-edit-copy-and-disable-selection = Cancel selection after copying(&R)
settings-edit-enable-no-select-copy = Selectionless copy copies current line(&E)
settings-edit-enable-line-mode-paste = Pasting a Line pastes at start of line(&L)
# Sakura has "Pasting Lines with CR Conversion", but every line ending becomes the one of the document.
settings-edit-convert-eol-paste = Convert line endings when pasting(&P)

settings-edit-group-drag-drop = Drag'n'Drop
settings-edit-use-ole-drag-drop = Drag'n'Drop editing(&D)
# Sakura has "Allow other tools to drop", but it is the text of this window that can be dragged, not what others drop.
settings-edit-use-ole-drop-source = Allow dragging text from here(&S)

settings-edit-group-overwrite = Overwrite Mode
settings-edit-not-overwrite-crlf = Don't overwrite existing line breaks(&N)
# Sakura has "Fill Space when Overwrite 2-bytes by 1-byte", but it goes by the width of the characters, and a wide
# one over a narrow one takes the next one too.
settings-edit-overwrite-fix-mode = Keep columns aligned when overwriting(&F)
# Sakura has "Delete selecting area while box selecting", but it is typing that deletes, not selecting.
settings-edit-overwrite-box-delete = Delete the box selection when typing over it(&G)

settings-edit-group-clickable-url = URL Selection
settings-edit-select-clicked-url = Clicking selects whole URL(&U)

settings-edit-group-open-dialog-dir = Initial Folder for File Dialog
settings-edit-open-dialog-dir-current = Current Folder(&U)
settings-edit-open-dialog-dir-recent = Recently Used Folder(&M)
settings-edit-open-dialog-dir-selected = Specific Folder(&F)
# The button beside the box of the folder
settings-edit-open-dialog-sel-dir-browse = ...
# The title of the dialog that the button opens
# Sakura has "Select file dialog path", which does not tell that it is a folder.
settings-edit-open-dialog-sel-dir-title = Select the folder where file dialogs start

settings-edit-vista-style-file-dialog = Vista style File Dialog(&I)

settings-edit-group-other = Other
# Sakura has "Enable CR Code NEL, PS, LS", but they are line endings of their own.
settings-edit-enable-ext-eol = Enable the line endings NEL, PS and LS(&O)
# Sakura has "Lock Move Box Selecting", but it is the selection that is locked, not the move.
settings-edit-box-select-lock = Lock the selection in box select moves(&B)

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = Exclusive File Control
settings-file-share-mode = Exclusive(&H)
settings-file-share-mode-none = No Exclusive Mode
settings-file-share-mode-deny-write = Deny Write Access Mode
settings-file-share-mode-deny-read-write = Deny Read-Write Access Mode
settings-file-check-file-time-stamp = Watch for updates(&W)
settings-file-autoload-delay = Autoload Delay(&A)
settings-file-uneditable-if-unwritable = Forbid Editing when Detecting Read-Only(&N)

settings-file-group-save = File Saving
settings-file-enable-unmodified-overwrite = Save even if there are no changes(&S)
settings-file-auto-save = Automatically save(&U)
settings-file-auto-save-interval-before = Interval is every(&I)
settings-file-auto-save-interval-after = mins

# Sakura has "File List display filter for file-dialog", which does not tell when it applies. "User setting" is
# Sakura's name for that file type.
settings-file-group-no-filter-save = File list of Save As when the file type is [User setting]
settings-file-no-filter-save-new = Display all file types for new file(&O)
settings-file-no-filter-save-file = Display all file types for saved file(&F)

settings-file-group-open = File Opening
settings-file-drop-file-and-close = Close existing file when a new one is dropped(&L)
# Sakura has "Only possible to drop 1 file", but several can be dropped, and the first one is opened.
settings-file-drop-file-and-close-note = NB: Only the first dropped file is opened
# Sakura has "Support up to MAX … files", which does not tell that it is about files that are dropped.
settings-file-drop-file-num-max-before = Drop at most(&M)
settings-file-drop-file-num-max-after = files at once
settings-file-restore-cur-position = Restore cursor position on file open(&C)
settings-file-restore-bookmarks = Restore bookmarks on file open(&B)
settings-file-auto-mime-decode = Decode MIME headers on file open(&D)
# Sakura has "Display a dialog if char. encoding changes", but it is compared with the last time the file was open.
settings-file-query-if-code-change = Ask if the encoding differs from the last time(&Q)
settings-file-alert-if-file-not-exist = Alert if file does not Exist(&E)
settings-file-alert-if-large-file = Alert if file is overly large(&T)
settings-file-alert-file-size-after = MB

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = Long path ellipsis(&L)
settings-file-name-short-path-max-width = Chars(&N)
settings-file-name-group-list = Simple File Name Display(&I)
# The headings of the list, and the labels of the boxes under it
settings-file-name-list-from-title = Before Replacement
settings-file-name-list-to-title = After Replacement
settings-file-name-list-from = From(&F)
settings-file-name-list-to = To(&R)
# What is said when the list is full
settings-file-name-list-full = Cannot register any more.

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = Backup Creation
settings-backup-on = Create backup during save(&K)
settings-backup-advanced = Detailed Settings(&A)
settings-backup-type-bak = Save once as .bak(&B)
settings-backup-type-numbered = Save repeatedly as .b00-.b98(&G)
settings-backup-retain-ext = Retain original extension(&R)
settings-backup-generations = Number of backups (1-99)(&N)
settings-backup-type-date = Append backup date/time to file name(&E)
# Sakura has "Append backup date/time each time to file name", but it is the time of the save before.
settings-backup-type-previous-date = Append date/time of the previous save to file name(&U)
# The parts of the date and the time in the name
settings-backup-year = Yr(&Y)
settings-backup-month = Mth(&M)
settings-backup-day = Day(&D)
settings-backup-hour = Hr(&H)
settings-backup-min = Min(&I)
settings-backup-sec = Sec(&S)
# What can be written in the box of the detailed settings. Only the words are translated, not `$x`, `*` and `%Y`.
settings-backup-advanced-help =
    Detailed Settings
    $x : name of the x-th folder above (x=0-9)
    {"*"} : Extension

    %Y/%m/%d : YMD, %y: 2-digit year
    %H:%M:%S: HMS
    %% : '%' symbol
settings-backup-advanced-type-now = Use date/time when saving file
settings-backup-advanced-type-previous = Use date/time from previous file update
settings-backup-folder-on = Create in specific folder(&P)
# Sakura has "Apply for Files on Removable Media", which does not tell that the others are left out.
settings-backup-folder-removable = Only for Files on Removable Media(&L)
settings-backup-folder = Folder Name(&F)
# The button beside the box of the folder
settings-backup-folder-browse = &...
settings-backup-dust-box = Throw backup file into Recycle Bin(&X)
settings-backup-dialog = Confirm before creating(&V)

## 書式 (the dialog IDD_PROP_FORMAT)

settings-format-group-date = Date Format
settings-format-date-standard = Standard(&S)
settings-format-date-custom = Custom(&C)
# Before the box of the format: only the access key
settings-format-date = &D:
settings-format-group-time = Time Format
settings-format-time-standard = Standard(&N)
settings-format-time-custom = Custom(&U)
# As above
settings-format-time = &T:
# Sakura has "Header Numbering", but they are the characters that a heading starts with, also ones like ■.
settings-format-group-heading-marks = Heading Marks(&R)
settings-format-group-quote-string = Quotation Character(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = Search/Replace/Grep
settings-search-caret-text-for-search = Use word at cursor as default search text(&C)
settings-search-inherit-key-other-view = Use search conditions of other views in Search Up/Down(&I)
settings-search-regexp-lib = Regex library name(&L)

settings-search-group-grep = Grep
settings-search-grep-exit-confirm = Confirm saving when closing Grep results(&V)
settings-search-grep-real-time = Display Results in real time(&R)

settings-search-group-grep-tag-jump = Tag Jump using Grep results
settings-search-gtjw-return = Tag Jump using Enter key(&E)
settings-search-gtjw-ldblclk = Tag Jump using double-click(&W)

settings-search-group-tag-jump = Tag Jump
settings-search-tag-jump-mode = Search Tag file(&T):
settings-search-tag-jump-mode-keyword = Search Tag file by Keyword(&K):
# The choices of the two
settings-search-tag-jump-mode-first = Don't search next file
settings-search-tag-jump-mode-hit = If hit, don't search next file
settings-search-tag-jump-mode-exact = If exact match, don't search next file
# Sakura has a period at the end, which the other choices do not have.
settings-search-tag-jump-mode-all = Search next file

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = Category(&K)
settings-keys-functions = Function(&F)
settings-keys-assigned = Keys assigned to the function(&G)
# The keys of the keyboard
settings-keys-shift = Shift(&S)
settings-keys-ctrl = Ctrl(&C)
settings-keys-alt = Alt(&L)
settings-keys-assign = Assign(&B)
settings-keys-release = Release(&R)
settings-keys-import = Import(&I)...
settings-keys-export = Export(&X)...
settings-keys-keys = Key(&Y)
settings-keys-key-function = Function assigned to the key
# In place of the function of a key that has none
settings-keys-unassigned = Unassigned
settings-keys-wrong-format =
    The format of the key assignment file is wrong.

    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

# Over the list of the sets
settings-keyword-set = Name
settings-keyword-add-set = Make Set(&M)
settings-keyword-rename-set = Rename(&H)
settings-keyword-delete-set = Delete Set(&R)...
settings-keyword-group-words = Keyword Highlight(&K)
# How long a keyword can be, how many the set has, and how many more fit
settings-keyword-info = (Max { $max } chars, keywords { $count }, space { $free })
settings-keyword-edit-word = Edit(&E)
settings-keyword-case = Match Case(&C)
# Sakura has "Order", but the button also deletes keywords: the ones that are there twice.
settings-keyword-clean = Clean Up(&O)
settings-keyword-import = Import(&I)...
settings-keyword-export = Export(&X)...

# The messages
settings-keyword-sets-full =
    Up to { $count } sets can be registered.
    {""}
settings-keyword-words-full =
    Reached the maximum number of registerable keywords.
    {""}
# Not the text of Sakura, which asks about the keywords that cannot be displayed: its code only sorts the keywords
# and deletes the duplicates (`CKeyWordSetMgr::CleanKeyWords`).
settings-keyword-clean-question = Sort the keywords and delete the duplicates?
settings-keyword-import-full = Some keywords could not be added, because the maximum number of keywords was reached.
# `types` is a list with a line for each type
# Sakura has "is one of the below types", but the set is not a type: the types use it.
settings-keyword-delete-set-question =
    Are you sure you want to delete the set "{ $name }"?
    The set is assigned to the file types below.
    The deleted set will no longer be in effect.

    { $types }

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = Input Completion
# Before the three keys
settings-support-hokan-keys = Candidate Selection Key
settings-support-hokan-return = Enter(&E)
settings-support-hokan-tab = Tab(&T)
settings-support-hokan-right = Right Arrow(&R)

settings-support-group-ext-help = External Help Settings(&L)
# The buttons beside the boxes of the files have only an access key
settings-support-ext-help-ref = (&1)...
settings-support-group-ext-html-help = External HTML Help Settings(&P)
settings-support-ext-html-help-ref = (&2)...
settings-support-html-help-single = Don't open multiple viewers(&N)

settings-support-group-key-help = Keyword Help
settings-support-font-button = Font(&F)...

settings-support-group-migemo = migemo settings
settings-support-migemo-dll = DLL(&M)
settings-support-migemo-dll-ref = (&3)...
settings-support-migemo-dict = Dict(&I)
settings-support-migemo-dict-ref = (&4)...
# The title of the dialog that the button opens
settings-support-migemo-dict-title = Please select the folder of the dictionary

## Texts of MATSU Editor

# ファイル: the copies of the documents that are not saved, and the files that are not read as a whole. The size is
# in the box before the text.
settings-file-keep-unsaved = Keep unsaved documents and restore them at the next start(&K)
settings-file-keep-unsaved-no-ask = Do not ask to save when exiting(&Z)
settings-file-huge-file-size-mb-after = MB or larger files are opened by reading them in parts(&H)

# バックアップ: the title of the dialog that chooses the folder
settings-backup-folder-title = Select the folder for the backups

# キー割り当て: the titles and the buttons of the file dialogs, and why the assignment of a key does nothing
settings-keys-import-title = Import key assignments
settings-keys-import-button = Import
settings-keys-export-title = Export key assignments
settings-keys-export-button = Save
settings-keys-unusable-mouse = MATSU Editor does not look up this action in the key assignments.
settings-keys-unusable-pc98 = This key is on the keyboard of the PC-98 and cannot be pressed in MATSU Editor.

# 強調キーワード: the two boxes, the titles and the button of the file dialogs, and a message
settings-keyword-name = Enter a set name(&N)
settings-keyword-word = Enter a keyword(&W)
settings-keyword-import-title = Import keywords
settings-keyword-export-title = Export keywords
settings-keyword-export-button = Save
settings-keyword-changed-elsewhere =
    The keyword sets were not saved, because they were changed elsewhere after this dialog was opened.
    Please open the dialog again.

# 支援: the titles of the file dialogs
settings-support-ext-help-title = Select the external help file
settings-support-ext-html-help-title = Select the external HTML help file
settings-support-migemo-dll-title = Select the Migemo library

# Read aloud by a screen reader, not drawn: the names of boxes and buttons whose label does not tell what they are for
settings-edit-open-dialog-sel-dir-name = Specific folder
settings-edit-open-dialog-sel-dir-browse-name = Browse for the specific folder
settings-file-alert-file-size-name = Size of the files to alert about (MB)
settings-file-huge-file-size-mb-name = Size of the files to read in parts (MB)
settings-file-name-list-name = Simple file name display
settings-backup-file-name = Format of the detailed settings
settings-backup-folder-browse-name = Browse for the backup folder
settings-format-heading-marks-name = Heading marks
settings-format-quote-string-name = Quotation character
settings-support-ext-help-name = External help settings
settings-support-ext-help-ref-name = Browse for the external help file
settings-support-ext-html-help-name = External HTML help settings
settings-support-ext-html-help-ref-name = Browse for the external HTML help file
settings-support-migemo-dll-ref-name = Browse for the DLL
settings-support-migemo-dict-ref-name = Browse for the dictionary
