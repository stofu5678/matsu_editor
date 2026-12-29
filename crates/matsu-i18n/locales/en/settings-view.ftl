### The texts of these pages of the common settings: 全般, ウィンドウ, メインメニュー, ツールバー, タブバー,
### ステータスバー, カスタムメニュー.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_en-US.rc, and were
### changed: the access keys are the letters of the Japanese texts, written `(&X)` after the text, and a comment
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
###
### The access key of a label is the letter after the `&`: the dialog shows `(&F)` as `(F)`, and `&&` is an `&`.
###
### A sentence that has a field in it, such as a box for a number, is cut into pieces: `-before` is what stands before
### the field and `-after` what stands after it, both named after the field. Translate the pieces so that they read as
### one sentence together with the field. A piece that your language does not need is `{ "" }`.
###
### A text of more lines is written with each line on a line of its own. `{""}` at the end keeps the line break before
### it: the text ends with an empty line.

## 全般 (the dialog IDD_PROP_GENERAL)

settings-general-group-cursor = Cursor
settings-general-free-caret = Free Cursor(&F)
settings-general-stops-both-ends-word =
    When moving between words
    stop at each boundary(&B)
settings-general-stops-both-ends-paragraph =
    When moving between paragraphs
    stop on each boundary(&P)
settings-general-no-move-activate-by-mouse =
    Clicking on the window to gain focus
    does not move the cursor(&O)

settings-general-group-caret-type = Cursor Style
settings-general-caret-type-windows = Windows Style(&W)
settings-general-caret-type-dos = MS-DOS Style(&D)

settings-general-group-tray = Task Tray
settings-general-use-tray-icon = Use Task Tray(&T)
settings-general-stay-task-tray = Stay Resident in Task Tray(&R)
# Sakura has "Put short cut in Right-Click(Context) Menu", but it is the key that opens the menu of the left click.
settings-general-tray-menu-hot-key = Shortcut key of the left-click menu(&K)
settings-general-close-all-confirm =
    Confirm when closing
    multiple editor windows(&U)
# Sakura has "Sakura Editors".
settings-general-exit-confirm =
    When closing all MATSU Editors,
    confirm closing editor windows(&V)

settings-general-group-scroll = Scroll
# The number of the lines that the text scrolls by while a key is held down
# Sakura has "Line Numbers", but it is how many lines a key that is held down scrolls.
settings-general-repeated-scroll-lines = Number of lines(&N)
# Sakura has "Very Smooth", but the Japanese text says a little.
settings-general-repeated-scroll-smooth = Slightly smoother(&S)
# Sakura has "Mouse wheel vertical page scroll behavior is", which does not tell that the wheel scrolls by pages only
# together with the chosen button or key.
settings-general-wheel-page-scroll =
    Scroll by pages when the wheel is
    turned together with(&J)
# Sakura has "Mouse wheel horizontal page scroll behavior is": as above, and it does not scroll by pages.
settings-general-wheel-hscroll =
    Scroll sideways when the wheel is
    turned together with(&H)
settings-general-mem-dc = Cache Display(&G)

# What is held down while the wheel is turned: the choices of the two labels with the wheel
settings-general-wheel-none = Not used
settings-general-wheel-middle-button = Middle Button
settings-general-wheel-side-button-1 = Side Button 1
settings-general-wheel-side-button-2 = Side Button 2
settings-general-wheel-control-key = Control Key
settings-general-wheel-shift-key = Shift Key

settings-general-group-history = History
settings-general-max-mru-file = Maximum File History(&M)
settings-general-clear-mru-file = Clear History(&C)...
settings-general-max-mru-folder = Maximum Folder History(&X)
settings-general-clear-mru-folder = Clear History(&L)...

# The questions of the two buttons (OK and キャンセル), and what is said afterwards
settings-general-clear-mru-file-question =
    Are you sure you want to delete
    the recent file history?
    {""}
settings-general-clear-mru-file-done =
    Deleted recent file history.
    {""}
settings-general-clear-mru-folder-question =
    Are you sure you want to delete
    the recent folder history?
    {""}
settings-general-clear-mru-folder-done =
    Deleted recent folder history.
    {""}

## ウィンドウ (the dialog IDD_PROP_WIN)

settings-window-group-basic = Basic Settings
settings-window-disp-toolbar = Show Toolbar(&T)
settings-window-disp-funckey-wnd = Show Function Keys(&K)
settings-window-disp-status-bar = Show Status Bar(&S)
settings-window-scroll-bar-horz = Horizontal Scrollbar(&R)
settings-window-dark-mode = Dark Mode(&D)
# A note: whether the tab bar is shown is chosen on the page タブバー (settings-page-tab)
# Sakura has "NB: Tab-Bar display is in the tab bar tab", but it is a page here.
settings-window-tab-bar-note =
    Showing the tab bar is
    on the page [Tab Bar]
settings-window-menu-icon = Menu Icons(&I)
settings-window-win-size = Window pos && size(&W)...

settings-window-group-ruler = Ruler / Line Numbers
settings-window-ruler-height = Ruler Height(&E)
settings-window-ruler-bottom-space = Ruler and Text spacing(&P)
settings-window-line-number-right-space = Line Number and Text spacing(&L)

settings-window-group-splitter = Split Window
settings-window-splitter-v-scroll = Sync vertical scroll(&V)
settings-window-splitter-h-scroll = Sync horizontal scroll(&H)

settings-window-group-funckey = Function Keys
settings-window-funckey-place-top = Top(&O)
settings-window-funckey-place-bottom = Bottom(&B)
settings-window-funckey-group-num = Buttons per Group(&G)

settings-window-group-language = Language
# The language of these texts, by its own name: the only choice so far
settings-window-language-name = English

settings-window-group-title-bar = Title Bar
settings-window-win-caption-active = When Active(&1)
settings-window-win-caption-inactive = When Inactive(&2)

## メインメニュー (the dialog IDD_PROP_MAINMENU)

# The titles of the kinds of functions, the list of functions and the tree of the menu
settings-main-menu-kind = Category(&K)
settings-main-menu-functions = Function(&F)
settings-main-menu-tree = Menu(&M)
# Sakura has no "Always", but a key that is a letter of the name is shown in brackets only with this box.
settings-main-menu-parentheses = Always display Access Key in ( )(&P)

# The buttons between the lists. -node is for a new submenu; -above, -below and -add put the chosen function before
# the selected row, after it, and at the end; -expand and -collapse are for the whole tree.
settings-main-menu-delete = Delete(&D)
settings-main-menu-node = New Node(&N)
settings-main-menu-separator = ---(&S)
settings-main-menu-above = Ins Bef.(&Q)
settings-main-menu-below = Ins Aft.(&A)
settings-main-menu-add = Ins Bot.(&B)
settings-main-menu-up = Up(&U)
settings-main-menu-down = Down(&O)
settings-main-menu-right = Right(&R)
settings-main-menu-left = Left(&L)
# Sakura has "Expand", but the button opens every node.
settings-main-menu-expand = Expand All(&H)
# Sakura has "Collapse", but the button closes every node.
settings-main-menu-collapse = Collapse All(&Z)

settings-main-menu-import = Import(&I)...
settings-main-menu-export = Export(&X)...
settings-main-menu-check = Validate(&T)
settings-main-menu-clear = Erase All(&C)
settings-main-menu-initialize = Load Default(&E)

# The line that stands for a separator in the tree
settings-main-menu-separator-row = --------------------

# The questions of the buttons (OK and キャンセル)
settings-main-menu-clear-question = Are you sure you want to erase menu settings?
settings-main-menu-initialize-question = Are you sure you want to load default menu settings?
# Sakura has "delete selected item", but the question comes when there are items under it, which go too.
settings-main-menu-delete-question =
    Are you sure you want to delete the selected item
    and the items under it?

# What 検査 found: one line for each problem, or that there is none
settings-main-menu-check-ok = No problems detected.
# Sakura has "Not include [Common Settings]".
settings-main-menu-check-no-settings = There is no [Common Settings].
settings-main-menu-check-too-many-tops = Too many top-level items.
settings-main-menu-check-too-many-rows = Too many items.
settings-main-menu-check-duplicate-key = There are duplicate access keys.
settings-main-menu-check-no-key = Some access keys are not set.

# Sakura has "Is different format main menu setting file"; this is what it has for the custom menus.
settings-main-menu-wrong-format =
    The format of the main menu settings file is wrong.

    { $path }

## ツールバー (the dialog IDD_PROP_TOOLBAR)

# The titles of the kinds of functions, the list of functions and the list of the buttons of the toolbar
settings-toolbar-kind = Category(&K)
settings-toolbar-functions = Function(&F)
settings-toolbar-buttons = Toolbar(&T)
settings-toolbar-flat = Flat Button Style(&L)

# The buttons between the lists. -insert puts the chosen function before the selected row, -add at the end, and -wrap
# puts in a line break of the toolbar.
settings-toolbar-delete = Delete(&D)
settings-toolbar-separator = ---(&S)
settings-toolbar-insert = Ins(&A)
settings-toolbar-add = Add(&B)
settings-toolbar-up = Up(&U)
settings-toolbar-down = Down(&O)
settings-toolbar-wrap = New Line(&W)

# The rows of the list of buttons that are not a function: a separator, a line break, and a button that MATSU Editor does
# not know
settings-toolbar-separator-row = ---------------------
settings-toolbar-wrap-row = -- Toolbar Break --
# Sakura has "disabled", but the button is one that is not known.
settings-toolbar-unknown-row = ----- unknown -----

## タブバー (the dialog IDD_PROP_TAB)

settings-tab-bar = Show Tab Bar(&D)

# Sakura has "Automatic Mode", but nothing here is automatic.
settings-tab-group-mode = Operation Mode
settings-tab-grouped = Group windows into a tab group(&B)
settings-tab-retain-empty = After closing last document, open a new blank document(&R)
settings-tab-close-one-win = Closing main window closes only the active file(&C)
settings-tab-open-new-win = Open in New Window when started from outside(&O)

settings-tab-group-appearance = Appearance of Tabs
settings-tab-icon = Display Icons(&I)
settings-tab-same-width = Fixed Width(&E)
settings-tab-disp-close = Close Btn(&X)
settings-tab-disp-close-none = None
settings-tab-disp-close-always = Always
settings-tab-disp-close-auto = Auto
settings-tab-font = Font(&F)...
settings-tab-sort-list = Sort Tab List(&S)
settings-tab-multi-line = Multi Line(&M)
settings-tab-position = Position(&P)
settings-tab-position-top = Top
settings-tab-position-bottom = Bottom
settings-tab-caption = Title(&T)

settings-tab-group-others = Other
settings-tab-change-by-wheel = Change tabs using mouse Wheel(&W)

## ステータスバー (the dialog IDD_PROP_STATUSBAR)

settings-status-bar-group-char-code = Character Code
settings-status-bar-disp-unicode-in-sjis = Display Character Code as Unicode when using SJIS, Latin1, etc.(&S)
settings-status-bar-disp-unicode-in-jis = Display Character Code as Unicode when using JIS(&J)
settings-status-bar-disp-unicode-in-euc = Display Character Code as Unicode when using EUC(&E)
settings-status-bar-disp-utf8-codepoint = Display Code Point when using UTF-8, CESU-8(&8)
settings-status-bar-disp-sp-codepoint = Display Code Point for Surrogate Pair(&P)

settings-status-bar-group-char-count = Character Count
# Sakura has no "Selected", but it is only the count of the selected text.
settings-status-bar-disp-sel-count-by-byte = Display Selected Character Count in Bytes(&B)   * High load, not recommended
settings-status-bar-disp-col-by-char = Display Column by Character Count(&C)

## カスタムメニュー (the dialog IDD_PROP_CUSTMENU)

# The titles of the kinds of functions, the list of functions, the menu that is edited and the list of its items
settings-custom-menu-kind = Category(&K)
settings-custom-menu-functions = Function(&F)
settings-custom-menu-menu = Select(&C)
settings-custom-menu-items = Menu(&M)
settings-custom-menu-name = Menu Name(&N)
# The button that takes the name from the box
settings-custom-menu-set-name = Set(&R)
settings-custom-menu-submenu = Display as Sub Menu(&S)

# The buttons between the lists. -insert puts the chosen function before the selected item, -add at the end.
settings-custom-menu-delete = Del(&D)
settings-custom-menu-separator = ---(&S)
settings-custom-menu-insert = Insert(&A)
settings-custom-menu-add = Ins. Bot.(&B)
settings-custom-menu-up = Up(&U)
settings-custom-menu-down = Down(&O)

settings-custom-menu-import = Import(&I)...
settings-custom-menu-export = Export(&X)...

# The line that stands for a separator in the list
settings-custom-menu-separator-row = --------------------------

settings-custom-menu-wrong-format =
    The format of the custom menu settings file is wrong.

    { $path }

## Texts of MATSU Editor

# Of the page メインメニュー: the box with the name of a node and the box with the access key of a row, each with the
# button that takes the text from the box
settings-main-menu-name = Node name(&V)
settings-main-menu-set-name = Set(&J)
settings-main-menu-key = Access key(&Y)
settings-main-menu-set-key = Set(&G)
# A row with a command that MATSU Editor does not know, and what the file has for it
settings-main-menu-unknown-row = (unknown) { $text }
# The dialog that chooses the file to import, and its button
settings-main-menu-import-title = Import the main menu
settings-main-menu-import-choose = Import

# Of the page タブバー: why OK does nothing. Also in the status bar, when the function that shows the tab bar is refused
settings-tab-blocked = The tab bar cannot be changed while a file is being read

# Of the page カスタムメニュー: as those of the main menu
settings-custom-menu-key = Access key(&Y)
settings-custom-menu-set-key = Set(&G)
settings-custom-menu-unknown-row = (unknown) { $text }
settings-custom-menu-import-title = Import the custom menus
settings-custom-menu-import-choose = Import
