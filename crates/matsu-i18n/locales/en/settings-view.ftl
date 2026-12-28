### The texts of these pages of the common settings: 全般.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_en-US.rc, and were
### changed: the access keys are the letters of the Japanese texts, written `(&X)` after the text, and a comment
### tells what else.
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
settings-general-repeated-scroll-smooth = Slightly smooth(&S)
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
    Deleting recent file history,
    OK?
    {""}
settings-general-clear-mru-file-done =
    Deleted recent file history.
    {""}
settings-general-clear-mru-folder-question =
    Deleting recent folder history,
    OK?
    {""}
settings-general-clear-mru-folder-done =
    Deleted recent folder history
    {""}
