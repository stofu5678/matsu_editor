### The texts of the window of the common settings and of the type settings: the names of the pages, the lists with
### buttons, the messages. The texts of the pages are in the other files settings-*.ftl.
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

## The titles of the windows

settings-dialog-common = Common Settings
settings-dialog-type = File Type Settings

## The names of the pages of the common settings

settings-page-general = General
settings-page-window = Window
settings-page-main-menu = Main Menu
settings-page-toolbar = Toolbar
settings-page-tab = Tab Bar
settings-page-status-bar = Status Bar
settings-page-edit = Editing
settings-page-file = File
settings-page-file-name = File Name Display
settings-page-backup = Backup
settings-page-format = Format
settings-page-search = Search
# Sakura has "Function Key", but the page is for the functions of all the keys.
settings-page-keys = Key Assignment
settings-page-custom-menu = Custom Menu
settings-page-keyword = Keyword Highlight
settings-page-support = Support
settings-page-macro = Macro
settings-page-plugin = Plugin

## The buttons beside a list: they move the selected row, or put the texts of the boxes under the list into it

settings-op-top = Top(&T)
settings-op-up = Up(&U)
settings-op-down = Down(&G)
settings-op-last = Bottom(&B)
settings-op-insert = Insert(&S)
settings-op-add = Add(&A)
# Sakura has "Edit", but the row is edited in the boxes before, and the button puts it back into the list.
settings-op-update = Update(&E)
settings-op-delete = Del(&D)

## The messages of インポート and エクスポート

settings-transfer-cannot-open =
    Could not open the file.

    { $path }
settings-transfer-cannot-export =
    Could not export the file.

    { $path }
settings-transfer-exported =
    Exported to the file.

    { $path }

## Texts of MATSU Editor

settings-page-terminal = Shell
settings-page-oneliner = One-liner
settings-page-ai = Generative AI

# In place of a page, and after a control, that MATSU Editor does not have yet
settings-page-not-available = The page "{ $page }" is not available in MATSU Editor yet.
settings-not-available = (not available)

# Beside the button that chooses a font, while none is chosen
settings-font-not-set = (default)

# The buttons of a question
settings-box-no = No(&N)
settings-box-yes = Yes(&Y)

# Read aloud by a screen reader, not drawn: the list of the pages, the row with the titles of a list, a row without a
# text, what stands between the texts of a row, and a cell without a text
settings-name-pages = Pages
settings-name-header-row = Header
settings-name-row = Row { $number }
settings-name-separator = {", "}
# A drop-down list and what is chosen in it
settings-name-chosen = { $list }: { $chosen }
settings-name-empty-cell = { $column } (empty)
