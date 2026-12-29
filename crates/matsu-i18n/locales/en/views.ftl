### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示,
### ファイル内容比較, 履歴とお気に入りの管理 and ファイルツリー設定.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_en-US.rc, and were
### changed: the access keys are the letters of the Japanese texts, written `(X)` after the text, and a comment
### tells what else.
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

## アウトライン解析: the pane

# Its access keys are `(X)`
outline-button-settings = Settings(S)
outline-button-copy = Copy(C)
# Sakura has "Mark Blank Lines": the bookmarks on blank lines are left out.
outline-check-ignore-blank = Ignore Blank Lines(B)
outline-button-update = Update
outline-button-close = Close
outline-sort = Sort
outline-sort-default = Default
outline-sort-default-desc = Default (Desc)
outline-sort-alphabetical = Alphabetical Order
outline-sort-alphabetical-desc = Alphabetical Order (Desc)
# The columns of a list. The column of the remarks shows no title.
outline-column-line = Ln
outline-column-column = Col
outline-column-text = Text
outline-column-function = Function name

## アウトライン解析: the messages

# The jumps between the functions
outline-next-not-found = No function was found forward (↓).
outline-prev-not-found = No function was found backward (↑).
# $rule: the line of the rule file, $reason: what the regular expression engine says
outline-rule-regex-error =
    The regex rule
    { $rule }
    caused an error.
    { $reason }

## アウトライン解析: the titles

outline-title-c = C Function List
outline-title-cpp = C++ Method Tree
outline-title-java = Java Method Tree
outline-title-perl = Perl Function List
outline-title-visual-basic = Visual Basic Outline
outline-title-text = Text Topic Tree
outline-title-wztxt = WZ Hierarchy Text
outline-title-python = Python Method Tree
outline-title-plsql = PL/SQL Function List
outline-title-cobol = COBOL Outline
outline-title-asm = Assembler Outline
outline-title-bookmark = Bookmark
outline-title-rule-file = Rule File
outline-title-erlang = Erlang Function List

## アウトライン解析: the words in the names of the items

# The names are split at `::` and `\`, so a word has none of `:`, `\`, `<` and `>` and no blank at its ends (tested in
# matsu-outline/src/words.rs). The code writes the `::` or the space before a word.
# What stands for a name: the place where a namespace or a class is defined, and what has no name
outline-name-def-pos = def. pos.
# Sakura has "No Name", which the tree takes for a class called `No`.
outline-name-unnamed = (unnamed)
outline-name-undefined = unset name
# After the name of a class of Python
outline-name-python-class = Class
outline-name-no-title = (No Title)
# After the names in the trees of C++ and Java
outline-append-declare = (Declaration)
outline-append-class = class
outline-append-struct = struct
outline-append-enum = enum
outline-append-union = union
outline-append-namespace = namespace
outline-append-interface = interface
# The node of what is in no class
outline-append-global = Global

## アウトライン解析: the remarks

# Sakura has "Definition" for a declaration.
outline-remark-declaration = Declaration
outline-remark-function-declaration = Function Declaration
outline-remark-procedure-declaration = Procedure Declaration
outline-remark-function = Function
outline-remark-procedure = Procedure
outline-remark-package-specification = ■Package Specification
outline-remark-package-body = ■Package Body
outline-remark-label = Label
# Visual Basic: $kind is one of the kinds, $access one of the accesses after them
outline-vb-remark = { $kind } ({ $access })
outline-vb-function = function
outline-vb-function-declaration = function declaration
outline-vb-procedure = procedure
outline-vb-procedure-declaration = procedure declaration
outline-vb-property-get = property get
outline-vb-property-get-declaration = property get declaration
# Sakura has "property set" for `Property Let` and "property reference" for `Property Set`.
outline-vb-property-let = property let
outline-vb-property-let-declaration = property let declaration
outline-vb-property-set = property set
outline-vb-property-set-declaration = property set declaration
outline-vb-constant = Constant
outline-vb-constant-declaration = Constant declaration
outline-vb-enum = Enumerated type
outline-vb-enum-declaration = Enumerated type declaration
outline-vb-type = User Defined Type
outline-vb-type-declaration = User Defined Type declaration
outline-vb-event = event
outline-vb-event-declaration = event declaration
outline-vb-private = private
outline-vb-private-static = static private
outline-vb-friend = friend
outline-vb-friend-static = static friend
outline-vb-public = public
outline-vb-public-static = static public

## DIFF差分表示: the dialog

diff-title = DIFF Differences
# $file: the name of the file of the window, with its marks
diff-own-file = Current Editor File: { $file }
diff-compare-with = Compare with
diff-external-file = Using External File
diff-other-window = Other Open Editor Files
diff-button-browse = Browse(R)...
diff-check-case = Case Insensitive(C)
diff-check-space = Ignore Whitespace(W)
diff-check-space-change = Ignore Whitespace Changes(B)
diff-check-blank-lines = Ignore Blank Lines(L)
# Sakura has "Tab whitespace diff": tabs are turned into spaces (`diff -t`).
diff-check-tab-space = Convert tabs to spaces(T)
diff-own-is = Editor File is...
diff-radio-new = New File(N)
diff-radio-old = Old File(D)
diff-jump = When jumping to Next(Prev) diff
diff-check-notify = Show message if not found(M)
# Sakura has "Continue search from top of file", but the jump back goes on from the end. The same words as
# search-wrap, the same option in the dialog 検索.
diff-check-wrap = Restart search from beginning(end)(Z)
diff-check-notify-none = Show message if no differences found

## DIFF差分表示: the messages

# $reason: why, one of the texts below or an error
diff-failed =
    DIFF command failed.

    { $reason }
diff-file-not-found =
    DIFF command failed.

    The file to compare with was not found.
diff-binary-file = The file to be used for comparison appears to be a binary file.
diff-no-difference = No differences were found by DIFF.
diff-next-not-found = No difference was found forward (↓).
diff-prev-not-found = No difference was found backward (↑).

## ファイル内容比較

diff-compare-title = File Compare
diff-compare-list = Choose a file from below to use as comparison:
diff-compare-check-tile = Display side-by-side(T)
diff-compare-no-difference = Did not find any differences.
diff-compare-found-difference = Some differences were found.

## 履歴とお気に入りの管理: the dialog

history-title = History Management
# The tabs
history-tab-files = File
history-tab-folders = Folder
history-tab-except = Exclude File/Folder
history-tab-search = Search
history-tab-replace = Replace
history-tab-grep-file = GREP-File
history-tab-grep-folder = GREP-Folder
history-tab-command = Command
history-tab-cur-dir = Current Dir
history-column-favorite = Favorite
# After the access key of an item that the menu does not show
history-hidden = (hidden)
history-button-add = Add(I)
# Before the buttons that delete
history-delete = Clear History:
history-button-all = All(A)
history-button-non-favorites = Except Favorites(F)
history-button-missing = Missing(N)
history-button-selected = Selected(D)
history-button-close = Close(C)
# The menu of a right click
history-menu-edit = Edit
history-menu-add = Add New
# Sakura has "add for except List".
history-menu-add-except = Add to Exclude List
history-menu-delete-all = Delete All
history-menu-delete-non-favorites = Delete All Except Favorites
history-menu-delete-missing = Delete Missing Paths
history-menu-delete-selected = Delete Selected Items
# The panel that asks for a text
history-add-title = Add
history-add-message = Please enter a string to add.
history-edit-title = Edit
history-edit-message = Please enter a string to edit.

## 履歴とお気に入りの管理: the messages

# One sentence for each tab that has the button. Sakura has "Delete recent %s history" with "(except Favorites)" and "(Missing path)" after
# it, which does not read well with every name.
history-confirm-all-files = Are you sure you want to delete the recent history of "File"?
history-confirm-all-folders = Are you sure you want to delete the recent history of "Folder"?
history-confirm-all-except = Are you sure you want to delete the recent history of "Exclude File/Folder"?
history-confirm-all-search = Are you sure you want to delete the recent history of "Search"?
history-confirm-all-replace = Are you sure you want to delete the recent history of "Replace"?
history-confirm-all-grep-file = Are you sure you want to delete the recent history of "GREP-File"?
history-confirm-all-grep-folder = Are you sure you want to delete the recent history of "GREP-Folder"?
history-confirm-all-command = Are you sure you want to delete the recent history of "Command"?
history-confirm-all-cur-dir = Are you sure you want to delete the recent history of "Current Dir"?
history-confirm-non-favorites-files = Are you sure you want to delete the recent history of "File" except the favorites?
history-confirm-non-favorites-folders = Are you sure you want to delete the recent history of "Folder" except the favorites?
history-confirm-missing-files = Are you sure you want to delete the missing paths from the recent history of "File"?
history-confirm-missing-folders = Are you sure you want to delete the missing paths from the recent history of "Folder"?
history-confirm-missing-grep-folder = Are you sure you want to delete the missing paths from the recent history of "GREP-Folder"?
history-confirm-missing-cur-dir = Are you sure you want to delete the missing paths from the recent history of "Current Dir"?
# $lists: names of tabs, with history-separator between them
history-refreshed = History ({ $lists }) has been updated, so the information being edited was discarded and the list was shown again.
history-separator = {", "}
# Sakura has "It was not possible to add full except list."
history-except-full = The exclude list is full, so not everything could be added.
# Before a file is opened in another encoding than the last time: $new and $old are names of encodings. The buttons are
# common-box-yes and common-box-no.
history-code-change-question =
    { $path }

    Opening in { $new }, but it was opened in { $old } last time.
    Use the same encoding as last time?

    ・[Yes(Y)] = { $old }
    ・[No(N)] = { $new }
    {""}

## ファイルツリー設定: the dialog

# The access keys are `(&X)`, shown as `(X)`
filetree-title = File Tree Settings
# Where the items come from; with +ファイル when a project file is given
filetree-from-common = Settings: Common
filetree-from-common-file = Settings: Common+File
filetree-from-type = Settings: File Type
filetree-from-type-file = Settings: File Type+File
filetree-from-file = Settings: { $path }
filetree-check-load-ini = Load settings of each folder(&I)
filetree-default-ini = Default Settings File(&J)
filetree-button-load = Load(&V)
filetree-group-kind = Type
filetree-radio-file = File(&F)
filetree-radio-folder = Folder(&2)
filetree-path = Path(&T)
filetree-label = Label(&E)
filetree-file = File(&K)
# Sakura has "Excepting File Att": the files with these attributes are not shown.
filetree-group-hide = Attributes to hide
filetree-check-hidden = Hidden file(&W)
filetree-check-read-only = Read Only(&Z)
filetree-check-system = System file(&S)
filetree-button-delete = Del(&4)
filetree-button-insert-above = Ins Bef(&Q)
filetree-button-insert-below = Ins Aft(&A)
filetree-button-update = Update(&P)
filetree-button-add-files = Insert Files(&C)...
filetree-button-replace = Replace Paths(&N)...
filetree-button-import = Import(&M)
filetree-button-export = Export(&Y)
filetree-button-cancel = Cancel(&X)
filetree-button-help = Help(&H)
# The menu ▼: folders that go into the path. Sakura's last one is "Sakura data".
filetree-menu-root = INI Root(I)
filetree-menu-documents = My Documents(Y)
filetree-menu-music = My Music(M)
filetree-menu-videos = My Videos(V)
filetree-menu-desktop = Desktop(D)
filetree-menu-data = matsu data(A)
# A node of the current folder
filetree-current-folder = <Current Folder>

## ファイルツリー設定: the messages

# Sakura has "delete selected item", but the question comes when there are items under it, which go too.
filetree-delete-question =
    Are you sure you want to delete the selected item
    and the items under it?
# Sakura shows "No Selected Text to Replace" over the boxes that ask for a text.
filetree-replace-title = Please enter a string.
filetree-replace-from = Please enter the path to replace
filetree-replace-to = Please enter the text to replace it with

## Texts of MATSU Editor

# アウトライン解析. The first is said by a screen reader for a pane without a title, the next two for the button ■ and for
# the column of the remarks, and the row for a line of a list ($text: the name of the item).
outline-pane-name = Outline
outline-remember-name = Remember the position and the size
outline-column-remark-name = Remarks
outline-row-name = Line { $line }, column { $column }: { $text }
outline-analyzing = Analyzing...
outline-huge-file = Outline Analysis cannot be used because the file is huge
outline-plugin-unavailable = The plugin of this outline cannot be used now (it is disabled or not registered)
outline-no-settings-folder = The place of the settings file is not known
# The question before 継承情報を統一
# Sakura's English resources have this text in Japanese.
outline-unify-question =
    The docking position of this window is copied to the common settings and to the settings of every type.
    (The other open windows get it too.)
    {""}
# DIFF差分表示. $what is a side of the comparison: `own-window`, `other-window` or `other-file`.
diff-still-scanning =
    { $what ->
        [own-window] The text of this window
        [other-window] The text to compare with
       *[other-file] The file to compare with
    } is still being scanned for its line breaks, so DIFF cannot run. Try again when the scan is done.
# $size and $limit: numbers of megabytes
diff-too-big =
    { $what ->
        [own-window] The text of this window
        [other-window] The text to compare with
       *[other-file] The file to compare with
    } is too big ({ $size } MB, the limit is { $limit } MB), so DIFF cannot run. Both texts have to be read into memory as a whole.
# In the status bar
diff-text-changed = The document changed during DIFF, so the differences are not shown
# ファイル内容比較
diff-compare-own-file = Source file: { $file }
diff-compare-list-name = File to compare with
diff-compare-scanning = A window is still being scanned for its line breaks, so the files cannot be compared. Try again when the scan is done.
diff-compare-failed = Could not compare: { $reason }
# 履歴とお気に入りの管理. The names are said by a screen reader ($text: the item that the check box belongs to).
history-tabs-name = History to show
history-list-name = List
history-favorite-name = Favorite: { $text }
history-button-add-except = Add to Exclude List(X)
# ファイルツリー設定. The names are said by a screen reader.
filetree-default-ini-browse-name = Browse for the default settings file
filetree-path-browse-name = Browse for the path
filetree-path-menu-name = Put into the path
filetree-browse-title = Choose the folder to search
filetree-cannot-write =
    Could not write to the settings file.

    { $path }
# Sakura's English resources have this text in Japanese.
filetree-too-many = There were more than { $max } items, so the rest was left out
