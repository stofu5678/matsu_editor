### The texts of these pages of the type settings: カラー (with the dialogs 文字色統一 and 背景色統一) and
### 正規表現キーワード. The names of the colors are the texts that both pages show.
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
### The access key of a label is the letter after the `&`: the dialog shows `(&F)` as `(F)`, and `&&` is an `&`. The
### dialogs 文字色統一 and 背景色統一 write it without the `&`: `(A)`.
###
### Nothing here goes into a file: the settings and the exported files have the names of the entries (`TXT`, `RK1`). A
### name on the list of colors is also read from a file of regular expression keywords, in every language, so the names
### of two colors must be different.

## カラー: the list of the colors and what the chosen one has (the dialog IDD_PROP_COLOR)

types-color-group-colors = Colors(&L)
types-color-disp = Enable highlight(&D)
types-color-bold = Bold(&B)
types-color-underline = Underline(&U)
types-color-text = Text(C)
types-color-back = Background(K)
types-color-same-text = Unify Text Color(&<)...
types-color-same-back = Unify Background Color(&>)...
types-color-import = Import(&I)...
types-color-export = Export(&X)...

## カラー: the keyword sets, the comments and the strings

types-color-group-keywords = Keyword Highlight
# Sakura has the full-width sign ～ between the numbers.
types-color-keyword-select = Set &2-10...
types-color-keyword-edit = Common Settings(&C)...
types-color-group-comments = Comments
types-color-block1-from = Block(&F)
types-color-block1-to = to(&T)
types-color-block2-from = Block(&A)
types-color-block2-to = to(&Z)
types-color-line-comment1 = Line(&M)
types-color-line-comment1-pos-on = Col(&P)
types-color-line-comment2 = Line(&E)
types-color-line-comment2-pos-on = Col(&O)
types-color-line-comment3 = Line(&G)
types-color-line-comment3-pos-on = Col(&J)
types-color-group-strings = Escape(&Q)
types-color-string-c = C/C++    \"
types-color-string-plsql = PL/SQL   ""
types-color-string-html = HTML/XML =""
types-color-string-csharp = C#       @""
types-color-string-python = Python   """
types-color-string-line-only = Single line(&\)
types-color-string-end-line = Highlight to line end if no end mark(&N)
types-color-vert-lines = Vertical Line(&3)
# Sakura has "Align using Step(Begin, End) and separate with commas", but a column by itself can be written too.
types-color-vert-lines-note = * Columns or Step(Begin, End), separated with commas

## The names of the colors (the strings STR_COLOR_*), in the order of the list. The key ends with the
## name of the entry in the settings file.

types-color-item-txt = Text
types-color-item-rul = Ruler
types-color-item-car = Cursor
types-color-item-ime = Cursor(IME ON)
types-color-item-cbk = CursorLine Background
types-color-item-und = CursorLine Underline
types-color-item-cvl = Cursor pos VertLine
types-color-item-not = Note Line
types-color-item-lno = Line No.
types-color-item-mod = Line No.(edited)
types-color-item-ebk = Even Line Background
types-color-item-tab = TAB Mark
types-color-item-spc = ASCII Space
types-color-item-zen = Japanese Space
types-color-item-ctl = Control Code
types-color-item-eol = Newline Mark
types-color-item-rap = Wrapping Point
types-color-item-ver = Specific pos VertLine
types-color-item-eof = EOF Mark
# Sakura has "HalfHeight Numerals", but 半角 is the width of the letters.
types-color-item-num = HalfWidth Numerals
types-color-item-brc = Parenthesis highlight
types-color-item-sel = Selected Area
types-color-item-fnd = Search string
types-color-item-fn2 = Search string 2
types-color-item-fn3 = Search string 3
types-color-item-fn4 = Search string 4
types-color-item-fn5 = Search string 5
types-color-item-cmt = Comment
types-color-item-sqt = Single Quote String
types-color-item-wqt = Double Quote String
types-color-item-hdc = Here Document
types-color-item-url = URL
types-color-item-kw1 = Keyword Highlight 1
types-color-item-kw2 = Keyword Highlight 2
types-color-item-kw3 = Keyword Highlight 3
types-color-item-kw4 = Keyword Highlight 4
types-color-item-kw5 = Keyword Highlight 5
types-color-item-kw6 = Keyword Highlight 6
types-color-item-kw7 = Keyword Highlight 7
types-color-item-kw8 = Keyword Highlight 8
types-color-item-kw9 = Keyword Highlight 9
types-color-item-kwa = Keyword Highlight 10
types-color-item-rk1 = RegEx Keyword 1
types-color-item-rk2 = RegEx Keyword 2
types-color-item-rk3 = RegEx Keyword 3
types-color-item-rk4 = RegEx Keyword 4
types-color-item-rk5 = RegEx Keyword 5
types-color-item-rk6 = RegEx Keyword 6
types-color-item-rk7 = RegEx Keyword 7
types-color-item-rk8 = RegEx Keyword 8
types-color-item-rk9 = RegEx Keyword 9
types-color-item-rka = RegEx Keyword 10
types-color-item-dfa = DIFF area (added)
types-color-item-dfc = DIFF area (changed)
types-color-item-dfd = DIFF area (deleted)
types-color-item-mrk = Bookmark
types-color-item-pgv = View Range(Minimap)

## The dialogs 文字色統一 and 背景色統一 (IDD_SAMECOLOR)

types-color-same-title-text = Unify Text Color
types-color-same-title-back = Unify Background Color
types-color-same-color = Color
# Sakura has "Check colors to consolidate on.", but the checked colors are the ones that are replaced.
types-color-same-targets = Check the colors(C) to change
types-color-same-all = Check All(A)
types-color-same-none = Check None(N)

## The message of インポート of the colors

types-color-import-old-format =
    The format of the color settings file is different. The old format is no longer supported.
    { $path }

## 正規表現キーワード (the dialog IDD_PROP_REGEX)

types-regex-use = Use Regex Keywords(&R)
types-regex-list = Regex Keyword(&K)
types-regex-list-keyword = Keyword
types-regex-list-keyword-edit = Regex(&N)
# Sakura has "Color Index" here, "Colorization" for the box under the list and [Colorize] in the note, but the three
# are one thing, and it is a name, not a number.
types-regex-list-color = Color
types-regex-list-color-edit = Color(&C)
types-regex-url-note = If you specify [URL] in the [Color] field then the matched text will become clickable.
types-regex-import = Import(&I)...
types-regex-export = Export(&X)...

## 正規表現キーワード: the messages

types-regex-full = Cannot register any further keywords.
types-regex-not-framed =
    A regex keyword should be enclosed in / and /k.
    When the keyword has a /, use m# and #k to enclose it.
types-regex-already = The same keyword is already registered.
types-regex-not-compiled =
    The format is incorrect, or the regex library cannot be found.

    Register anyway?

# Sakura says in the next three that a keyword was "truncated", but it is left out as a whole.
types-regex-import-too-many = Keywords were left out because the number of keywords has reached the upper limit.
types-regex-import-list-full = Keywords were left out because the keyword area is full.
types-regex-import-too-long = A keyword was left out because it is too long.
# Sakura has "Ignore invalid keyword.", which reads as an order.
types-regex-import-invalid = Invalid keywords were ignored.

## Texts of MATSU Editor

# The dialogs that choose the file, and their buttons
types-color-import-title = Import colors
types-color-import-button = Import
types-color-export-title = Export colors
types-color-export-button = Save
types-regex-import-title = Import regex keywords
types-regex-import-button = Import
types-regex-export-title = Export regex keywords
types-regex-export-button = Save

# The library that searches (Sakura shows the version of its DLL here)
types-regex-engine = Regex engine: Onigmo

# Read aloud by a screen reader, not drawn: the names of controls that have their label beside or above them
types-color-sel-name = Colors
types-color-string-type-name = Escape
types-color-line-comment1-pos-name = Column of line comment 1
types-color-line-comment2-pos-name = Column of line comment 2
types-color-line-comment3-pos-name = Column of line comment 3
types-color-same-list-name = Colors to change
types-color-same-items-name = Items that use the selected color
