### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and
### キーワードヘルプ, and the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and
### 正規表現キーワード are in types-color.ftl.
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

## The names of the pages

types-page-screen = Screen
types-page-color = Color
types-page-window = Window
types-page-support = Support
types-page-regex = Regex Keyword
types-page-keyhelp = Keyword Help

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = Name(&N)
types-screen-type-exts = File Ext(&X)

types-screen-group-layout = Layout
types-screen-wrap-method = Line Wrap Method(&<)
types-screen-wrap-method-none = Don't Wrap
types-screen-wrap-method-column = Wrap at Set Column
types-screen-wrap-method-window = Wrap at Window Edge
types-screen-max-line-ketas = Wrap Width(&R)
# The box for a number stands between a label and its -after
types-screen-column-space = Letter spacing(&C)
types-screen-column-space-after = dots
types-screen-line-space = Line spacing(&L)
types-screen-line-space-after = dots
types-screen-tab-space = TAB Width(&T)
types-screen-tab-arrow = TAB Symbol(&A)
types-screen-tab-arrow-character = Character
types-screen-tab-arrow-short = Short Arrow
types-screen-tab-arrow-long = Long Arrow
types-screen-ins-space = Insert SPACE(&P)
types-screen-tsv-mode-none = Normal
types-screen-tsv-mode-tsv = TSV
types-screen-tsv-mode-csv = CSV

types-screen-group-indent = Indent
types-screen-auto-indent = Auto-Indent(&U)
types-screen-auto-indent-zenspace = Full-Width Spaces Too(&Z)
types-screen-smart-indent = Smart-Indent(&S)
types-screen-smart-indent-none = None
types-screen-smart-indent-c-cpp = C/C++
# Sakura has "Alternative Indent Char", but the characters count beside the blanks, not in their place.
types-screen-indent-chars = Other Indent Chars(&I)
types-screen-indent-layout = Wrapped Line Indent(&2)
types-screen-indent-layout-none = None
types-screen-indent-layout-tx2x = tx2x
# Sakura has "prev. line start", but it is the start of the line that is wrapped.
types-screen-indent-layout-line-start = Logical Line Start
# Sakura has "Trim Blank at end of line", but only a line break that is typed trims, and only the line it leaves.
types-screen-rtrim-prev-line = Trim blanks at line end on Enter(&E)

types-screen-group-outline = Outline Analysis Method
types-screen-outline-standard = Standard Rules(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-cpp = C++
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = Assembler
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = WZ Hierarchy Text
types-screen-outline-html = HTML
types-screen-outline-xml = XML
types-screen-outline-tex = TeX
types-screen-outline-text = Text
types-screen-outline-file = Rule File(&D)
types-screen-outline-rule-browse = (&1)...

types-screen-group-font = Type-Specific Font
types-screen-use-type-font = Enable(&G)
types-screen-type-font-button = Font(&F)...

# Sakura has "Misc".
types-screen-group-kinsoku = Line Breaking Rules
types-screen-word-wrap = ASCII Word Wrap(&W)
types-screen-kinsoku-ret = Hang line breaks(&^)
types-screen-kinsoku-hide = Hide hanging characters(&-)
types-screen-kinsoku-kuto = Hang punctuation(&\)
types-screen-kinsoku-head = Cannot start a line(&[)
types-screen-kinsoku-tail = Cannot end a line(&])

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = Default Encoding
# Sakura has "CR Code", but it is any line ending, not only a CR.
types-window-default-eol = Line Ending(&E)
types-window-default-bom = BOM(&B)
types-window-default-code = Encoding(&C)
# The check box after which the list of the code pages can be used
types-window-code-page = CP(&P)
types-window-prior-cesu8 = Give Priority to CESU-8 at Auto-Detection(&U)

types-window-group-ime = IME State at Editor Startup
types-window-ime-switch = ON/OFF(&M)
types-window-ime-switch-keep = Don't Set
types-window-ime-switch-on = Turn On
types-window-ime-switch-off = Turn Off
types-window-ime-state = IME Input Mode(&D)
types-window-ime-state-default = Default
# Sakura has "Full Height" in these three, but the characters are full width.
types-window-ime-state-full = Full-Width
types-window-ime-state-hiragana = Full-Width Hiragana
types-window-ime-state-katakana = Full-Width Katakana
types-window-ime-state-no-conversion = No Conversion

types-window-group-window = Window Settings
types-window-use-doc-icon = Use Document Icon(&O)

types-window-group-line-num = Line Number Display
# Sakura has "Layout" and "CRLF", but the numbers count the rows of the wrapped text or the lines, whatever
# their line ending is.
types-window-line-num-rows = Wrapped Lines(&R)
types-window-line-num-lines = Whole Lines(&W)
# Sakura has "Column", but it is how many digits have room at least.
types-window-line-num-width = Digits

types-window-group-line-term = Line Number Delimiter
types-window-line-term-none = None(&N)
types-window-line-term-line = Vertical Line(&V)
types-window-line-term-other = Other(&Y)
# Sakura has "HH-Spacer".
types-window-line-term-char = Half-Width(&S)

types-window-group-bg = Background Image
types-window-bg-browse = ...
types-window-bg-pos = Placement
types-window-bg-pos-top-left = Top left
types-window-bg-pos-top-right = Top right
types-window-bg-pos-bottom-left = Bottom left
types-window-bg-pos-bottom-right = Bottom right
types-window-bg-pos-center = Center
types-window-bg-pos-top-center = Top center
types-window-bg-pos-bottom-center = Bottom center
types-window-bg-pos-center-left = Center left
types-window-bg-pos-center-right = Center right
types-window-bg-offset-x = Offset X
types-window-bg-offset-y = Offset Y
types-window-bg-repeat-x = Repeat X
types-window-bg-repeat-y = Repeat Y
types-window-bg-scroll-x = Scroll X
types-window-bg-scroll-y = Scroll Y
types-window-bg-transparency = Transparency

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = Input Completion
types-support-hokan-file = Lexicon File(&W)
types-support-hokan-file-browse = (&1)...
types-support-hokan-type-none = None
types-support-hokan-lo-hi-case = Case Insensitive(&I)
# Before the two check boxes that say where the candidates come from
types-support-hokan-sources = Candidates:
types-support-hokan-by-file = In current file(&F)
types-support-hokan-by-keyword = From Keyword Set(&K)

types-support-group-ext-help = External Help Settings(&L)
types-support-ext-help-browse = (&2)...
types-support-group-ext-html-help = External HTML Help Settings(&P)
types-support-ext-html-help-browse = (&3)...
types-support-html-help-single = Don't open multiple viewers(&N)

# Sakura has "Check CR consistence when save", but it is about all the line endings.
types-support-chk-enter-at-end = Warn about mixed line endings when saving(&E)

types-support-group-indent-cpp = C/C++ Indent Settings
types-support-indent-cpp-string = Ignore strings(&S)
types-support-indent-cpp-comment = Ignore comments(&C)
types-support-indent-cpp-undo = Undo separately from typing(&U)

types-support-detect-indent = Detect an indentation style when a file is loaded(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = Use Keyword Help(&K)
types-keyhelp-list = Dictionary File List(&L)
# The titles of the columns of the list, and the labels of the boxes under it (-edit)
types-keyhelp-list-path = Dictionary File
types-keyhelp-list-path-edit = Dictionary File
types-keyhelp-list-about = Description
types-keyhelp-list-about-edit = Description

types-keyhelp-import = Import(&I)...
types-keyhelp-export = Export(&X)...
types-keyhelp-all-search = Search other dictionaries too(&A)
types-keyhelp-key-disp = Also show keyword(&W)
# Sakura has "Search within selection", but the selection is what is looked up, and a longer word is found too.
types-keyhelp-prefix = Prefix search of selection(&P)
types-keyhelp-rmenu = Right-Click Menu(&R)
types-keyhelp-rmenu-none = Hide
types-keyhelp-rmenu-top = Show at Top
types-keyhelp-rmenu-bottom = Show at Bottom

# The messages
types-keyhelp-full = Cannot register any more dictionaries.
types-keyhelp-already = You have already registered this dictionary.
# Sakura has "Incorrect line: %d", but it is how many lines, not which one.
types-keyhelp-import-invalid-lines =
    A part of the data could not be read
    Incorrect lines: { $count }

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = Keyword Highlight Settings
# The label of the list for each of the ten sets
types-keyword-slot = Highlight { $number }

## Texts of MATSU Editor

# A choice of a list that stands for a plugin which is off or gone, and one whose plugin does not stay in memory
# (UseCache is the name of a setting of the plugin)
types-plugin-not-usable = (unusable plugin { $number })
types-plugin-not-resident = { $plugin } (must stay loaded: UseCache=1)

types-window-code-page-number = Code page
types-window-code-page-note = CP offers only the code pages that MATSU Editor has a table for. OEM code pages such as 437 and 850, and those without a table such as ISO-2022-KR, cannot be chosen. This gives the same result on every OS, without the conversion of Windows.
types-window-ime-note = Not available on this OS: an application cannot turn the IME on or off or set its input mode here. (Only IMM32 of Windows lets an application control the IME.)
# The names are those of settings-page-tab and settings-tab-icon
types-window-doc-icon-note = Not available on this OS: a window cannot have an icon for each document here. (The icons of the tabs are set by "Display Icons" on the page "Tab Bar".)

# The column that tells whether a dictionary is used. The user types ○ or × in its box: both stay as they are.
types-keyhelp-list-use = Use
types-keyhelp-list-use-edit = Use(○/×)

# The titles of the dialogs that choose a file, and the button of the one for インポート
types-screen-outline-rule-title = Select the outline rule file
types-window-bg-title = Select the background image file
types-support-hokan-file-title = Select the lexicon file
types-support-ext-help-title = Select the external help file
types-support-ext-html-help-title = Select the external HTML help file
types-keyhelp-import-title = Import the keyword help
types-keyhelp-import-choose = Import

# Read aloud by a screen reader, not drawn: the names of what has no label of its own
types-screen-tab-view-string-name = Characters of the TAB symbol
types-screen-tsv-mode-name = TSV mode
types-screen-outline-name = Standard rule
types-screen-outline-rule-file-name = Rule file
types-screen-outline-rule-browse-name = Browse for the rule file
types-screen-kinsoku-kuto-chars-name = Punctuation that hangs
types-screen-kinsoku-head-chars-name = Characters that cannot start a line
types-screen-kinsoku-tail-chars-name = Characters that cannot end a line
types-window-bg-path-name = Background image file
types-window-bg-browse-name = Browse for the background image file
types-support-hokan-file-browse-name = Browse for the lexicon file
types-support-hokan-type-name = Kind of input completion
types-support-ext-help-name = External help settings
types-support-ext-help-browse-name = Browse for the external help file
types-support-ext-html-help-name = External HTML help settings
types-support-ext-html-help-browse-name = Browse for the external HTML help file
# The list of a slot and the set that is chosen in it; types-keyword-none is in the place of the set when there is none
types-keyword-slot-name = Highlight { $number }: { $set }
types-keyword-none = None
