### The texts of the menu bar, the toolbar, the status bar and the command list.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_en-US.rc, and were
### changed: the access keys are the letters of the Japanese texts, written `(X)` after the text, and
### a comment tells what else.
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

## The status bar

# The line and the column of the caret. The values have blanks in front, so that they stay in their places.
bars-status-position = { $line } Ln { $column } Col
bars-status-charset-bom = { $charset } BOM
bars-status-insert = INS
bars-status-overwrite = OVR

# Not shown: the widest text of a part of the bar, which makes its width: the position with five and four
# digits, the character encoding with a BOM, and the wider one of the two input modes
# (Sakura has them only in Japanese, in CEditWnd.cpp.)
bars-status-width-position = 99999 Ln 9999 Col
bars-status-width-charset = UTF-16 BOM
bars-status-width-mode = OVR

# The menu of the line endings, after the ones for CRLF, LF and CR
bars-status-eol-nel = Input Line Ending (&NEL)
bars-status-eol-ls = Input Line Ending (L&S)
bars-status-eol-ps = Input Line Ending (&PS)

## Names of the bars and the command list, read aloud by a screen reader

bars-toolbar-name = Toolbar
bars-status-name = Status Bar
bars-command-list-name = Command list

## Texts of MATSU Editor

# The item of the application menu of macOS
bars-app-quit = Quit MATSU Editor

# The number of a line that is only estimated yet, in a huge file
bars-status-line-about = ~{ $line }

# The rest is read aloud by a screen reader and not drawn.
bars-funckeys-name = Function keys
bars-menu-bar-name = Menu bar

# The arrow beside a button of the toolbar
bars-toolbar-menu-of = { $function } menu
bars-search-box-name = Search box
bars-search-box-history = Search history
bars-command-list-groups = Groups
bars-command-list-functions = Functions

# The parts of the status bar, and a part with the text it shows
bars-status-name-message = Message
bars-status-name-position = Cursor position
bars-status-name-eol = Line ending
bars-status-name-char-code = Character code at the cursor
bars-status-name-charset = Encoding
bars-status-name-rec = Key macro recording
bars-status-name-mode = Input mode
bars-status-name-zoom = Zoom
bars-status-part = { $part }: { $text }
