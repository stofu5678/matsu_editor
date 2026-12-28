### The names of the functions and of their groups. The keys, and the Japanese texts, are generated
### (`cargo xtask sakura-tables`); this file is written by hand.
###
### The texts are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), the string table of sakura_lang/sakura_rc_en-US.rc, and were
### changed: a comment says where a text is another one than Sakura's, and "MATSU's own" marks the texts that
### Sakura does not have. `&&` is a literal `&`.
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

## The functions, by their names in Sakura Editor

command-f-default = -- unknown --
command-f-window-list = Window List
command-f-file-used-recently = Recently Used File
command-f-folder-used-recently = Recently Used Folder
command-f-custmenu-list = Custom Menus
command-f-usermacro-list = Registered Macros
command-f-plugin-list = Plugin Commands
command-f-filenew = New
command-f-fileopen = Open...
command-f-filesave = Save
command-f-filesaveas-dialog = Save As
# Sakura has "Close Untitled", but it closes the file and leaves an untitled document.
command-f-fileclose = Close and Open Untitled
command-f-fileclose-open = Close and Open...
command-f-fileopen-dropdown = Open... (Dropdown)
command-f-filesaveclose = Save&&Close
command-f-filenew-newwindow = Open New Window
command-f-file-reopen-sjis = Re-open as SJIS
command-f-file-reopen-jis = Re-Open as JIS
command-f-file-reopen-euc = Re-Open as EUC
command-f-file-reopen-unicode = Re-Open as UTF-16
command-f-file-reopen-utf8 = Re-Open as UTF-8
command-f-file-reopen-utf7 = Re-Open as UTF-7
command-f-file-reopen-unicodebe = Re-Open as UTF-16 BE
command-f-file-reopen-cesu8 = Re-Open as CESU-8
command-f-file-reopen = Re-Open
command-f-filesaveall = Save all
command-f-file-reopen-latin1 = Re-Open as Latin1
command-f-print = Print...
command-f-print-preview = Print PreView...
command-f-print-pagesetup = Page SetUp...
# Sakura has "Open C/C++ header with same name...", but from a header it opens the source.
command-f-open-hfromtoc = Open C/C++ header/source with same name...
# MATSU's own
command-f-activate-sqlplus = Show database output
command-f-plsql-compile-on-sqlplus = Run on database
command-f-plsql-compile-on-database-choice = Choose a connection and run on database...
# Sakura's
command-f-browse = Browse
command-f-viewmode = View Mode
command-f-property-file = File Property
command-f-profilemgr = Profile Manager
command-f-exitalleditors = Quit All Editors
# Sakura has "Exit Sakura completely", with its own name.
command-f-exitall = Exit MATSU Editor completely
command-f-open-folder-in-explorer = Open Containing Folder
command-f-open-command-prompt = Open Command Prompt
command-f-open-command-prompt-as-admin = Open Command Prompt As Admin
command-f-open-powershell = Open PowerShell
command-f-open-powershell-as-admin = Open PowerShell As Admin
command-f-wchar = Character Input
# Sakura has "Hlf-Width Character Input", but the function takes full-width characters.
command-f-ime-char = Full-Width Character Input
command-f-undo = Undo
command-f-redo = Redo
command-f-delete = Delete
command-f-delete-back = Delete Back
command-f-worddeletetostart = Delete to start of word
command-f-worddeletetoend = Delete to end of word
command-f-wordcut = Cut entire word
command-f-worddelete = Delete entire word
command-f-linecuttostart = Cut to start of line
command-f-linecuttoend = Cut to end of line
command-f-linedeletetostart = Delete to start of line
command-f-linedeletetoend = Delete to End of line
command-f-cut-line = Cut entire line
command-f-delete-line = Delete entire line
command-f-duplicateline = Duplicate line
command-f-indent-tab = Tab Indent
command-f-unindent-tab = Back-Tab Indent
command-f-indent-space = Space Indent
command-f-unindent-space = Reverse Space Indent
command-f-ltrim = Left trim whitespace
command-f-rtrim = Right trim whitespace
command-f-sort-asc = Ascending sort selected lines
command-f-sort-desc = Descending sort selected lines
# Sakura has "Merge selected lines, Unique only", but only equal lines that follow each other become one.
command-f-merge = Delete consecutive duplicate lines
command-f-reconvert = Reconvert
command-f-up = Cursor Up
command-f-down = Cursor Down
command-f-left = Cursor Left
command-f-right = Cursor Right
command-f-up2 = Move Cursor Up - 2 lines
command-f-down2 = Move Cursor Down - 2 lines
command-f-wordleft = Move Cursor to Left of word
command-f-wordright = Move Cursor to Right of word
command-f-golinetop = Move to start of line
command-f-golineend = Move to End of line
command-f-halfpageup = Half page up
command-f-halfpagedown = Half page down
command-f-1pageup = 1 page Up
command-f-1pagedown = 1 page Down
command-f-gofiletop = Start of file
command-f-gofileend = End of file
command-f-curlinecenter = Center Current Line
command-f-curlinetop = Top Current Line
command-f-curlinebottom = Bottom Current Line
command-f-jumphist-prev = Jump History: Previous
command-f-jumphist-next = Jump History: Next
command-f-jumphist-set = Set current location in Jump History
# Sakura has "Scroll text up 1 line", but the text moves down.
command-f-wndscrolldown = Scroll text down 1 line
# Sakura has "Scroll text down 1 line", but the text moves up.
command-f-wndscrollup = Scroll text up 1 line
command-f-gonextparagraph = Next Paragraph
command-f-goprevparagraph = Prev Paragraph
command-f-autoscroll = Auto Scroll
command-f-wheelup = Wheel Up
command-f-wheeldown = Wheel Down
command-f-wheelleft = Wheel Left
command-f-wheelright = Wheel Right
command-f-wheelpageup = Wheel Page Up
command-f-wheelpagedown = Wheel Page Down
command-f-wheelpageleft = Wheel Page Left
command-f-wheelpageright = Wheel Page Right
command-f-modifyline-next = Next Modified Line
command-f-modifyline-prev = Prev Modified Line
command-f-selectword = Select Word at Cursor
command-f-selectall = Select All
command-f-selectline = Select complete line
command-f-begin-sel = Begin Selection
command-f-up-sel = (Sel.)Cursor Up
command-f-down-sel = (Sel.)Cursor Down
command-f-left-sel = (Sel.)Cursor Left
command-f-right-sel = (Sel.)Cursor Right
command-f-up2-sel = Select 2 lines above
command-f-down2-sel = Select 2 lines below
command-f-wordleft-sel = Select to Left side of word
command-f-wordright-sel = Select to Right side of word
command-f-golinetop-sel = Select to start of line
command-f-golineend-sel = Select to end of line
command-f-halfpageup-sel = (Select)Half page up
command-f-halfpagedown-sel = (Select)Half page down
command-f-1pageup-sel = Select 1 page Up
command-f-1pagedown-sel = Select 1 page Down
command-f-gofiletop-sel = Select to top of file
command-f-gofileend-sel = Select to end of file
# Sakura has "Select next paragraph", but the selection goes from the caret to there.
command-f-gonextparagraph-sel = Select to next paragraph
# Sakura has "Select previous paragraph", but the selection goes from the caret to there.
command-f-goprevparagraph-sel = Select to previous paragraph
# Sakura has "Select Next Modified Line", but the selection goes from the caret to there.
command-f-modifyline-next-sel = Select to Next Modified Line
# Sakura has "Select Prev Modified Line", but the selection goes from the caret to there.
command-f-modifyline-prev-sel = Select to Prev Modified Line
# Sakura has "Box select being", a mistake in writing.
command-f-begin-box = Begin Box Selection
command-f-up-box = (Box Sel.)Cursor Up
command-f-down-box = (Box Sel.)Cursor Down
command-f-left-box = (Box Sel.)Cursor Left
command-f-right-box = (Box Sel.)Cursor Right
command-f-up2-box = (Box Sel.) 2 lines above
command-f-down2-box = (Box Sel.) 2 lines below
command-f-wordleft-box = (Box Sel.)To Left side of word
command-f-wordright-box = (Box Sel.)To Right side of word
command-f-gologicallinetop-box = (Box Sel.)To start of line
command-f-golinetop-box = (Box Sel.)To left side of line
command-f-golineend-box = (Box Sel.)To end of line
command-f-halfpageup-box = (Box Sel.)Half page up
command-f-halfpagedown-box = (Box Sel.)Half page down
command-f-1pageup-box = (Box Sel.) 1 page Up
command-f-1pagedown-box = (Box Sel.) 1 page Down
command-f-gofiletop-box = (Box Sel.)To top of file
command-f-gofileend-box = (Box Sel.)To end of file
command-f-cut = Cut
command-f-copy = Copy
# Sakura has "Copy adding CRLF", but it adds them only where a line is wrapped.
command-f-copy-addcrlf = Copy adding line breaks at wraps
command-f-copy-crlf = Copy using CRLF
# MATSU's own
command-f-copy-lf = Copy using LF
command-f-copy-cr = Copy using CR
# Sakura's
command-f-paste = Paste
command-f-pastebox = Paste Box
command-f-instext-w = Paste Text
command-f-copylines = Copy selected lines
command-f-copylinesaspassage = Copy selected as passage
command-f-copylineswithlinenumber = Copy selected with line nr
command-f-copy-color-html = Copy selected with HTML markup
command-f-copy-color-html-linenumber = Copy selected with line nr && HTML
command-f-copypath = Copy this file's path
command-f-copytag = Copy file path and cursor location
command-f-copyfname = Copy this file's name
command-f-createkeybindlist = Copy the Key Binding list
command-f-copydirpath = Copy this file's directory path
command-f-ins-date = Ins. Date
command-f-ins-time = Ins. Time
command-f-ctrl-code-dialog = Control Code Input
command-f-ins-file-used-recently = Ins. Recently Used File
command-f-ins-folder-used-recently = Ins. Recently Used Folder
command-f-tolower = Lower case
command-f-toupper = Upper case
# Sakura has "Full Height → Half Height", but it is the width of the letters.
command-f-tohankaku = Full Width → Half Width
command-f-tohankata = Full Katakana → Half Katakana
# Sakura has "Half Height + Hiragana → Full/Katakana".
command-f-tozenkakukata = Half Width + Hiragana → Full/Katakana
# Sakura has "Half Height + Katakana → Full/Hiragana".
command-f-tozenkakuhira = Half Width + Katakana → Full/Hiragana
# Sakura has "Half Height Katakana → Full Katakana".
command-f-hankatatozenkata = Half Width Katakana → Full Katakana
command-f-hankatatozenhira = Half Katakana → Full Hiragana
# Sakura has "Half Alphabetic → Full Alphabetic", but it converts the digits too.
command-f-tozenei = Half Alphanumeric → Full Alphanumeric
# Sakura has "Full Alphabetic → Half Alphabetic", but it converts the digits too.
command-f-tohanei = Full Alphanumeric → Half Alphanumeric
command-f-tabtospace = TAB→Spaces
command-f-spacetotab = Spaces→TAB
# MATSU's own
command-f-url-encode = URL encode
command-f-url-decode = URL decode
command-f-html-escape = HTML escape
command-f-html-unescape = HTML unescape
command-f-base64-encode = Base64 encode
command-f-base64-decode-text = Base64 decode
# Sakura's
command-f-codecnv-auto2sjis = Automatic → SJIS Code
command-f-codecnv-email = E-Mail(JIS→SJIS) Code
command-f-codecnv-euc2sjis = EUC→SJIS Code
command-f-codecnv-unicode2sjis = UTF-16→SJIS Code
command-f-codecnv-unicodebe2sjis = UTF-16 BE→SJIS Code
command-f-codecnv-utf82sjis = UTF-8→SJIS Code
command-f-codecnv-utf72sjis = UTF-7→SJIS Code
command-f-codecnv-sjis2jis = SJIS→JIS Code
command-f-codecnv-sjis2euc = SJIS→EUC Code
command-f-codecnv-sjis2utf8 = SJIS→UTF-8 Code
command-f-codecnv-sjis2utf7 = SJIS→UTF-7 Code
command-f-base64decode = Base64 Decode and save
command-f-uudecode = uudecode and save
command-f-search-dialog = Find
command-f-search-next = Next
command-f-search-prev = Prev
command-f-replace-dialog = Replace
command-f-replace = Replace
command-f-replace-all = Replace All
# Sakura has "Clear search marker", but the function sets the marks too.
command-f-search-clearmark = Toggle search marker
command-f-jump-srchstartpos = Jump to Initial search start position
command-f-search-box = Search (Box)
command-f-grep-dialog = Grep
command-f-grep = Grep
command-f-grep-replace-dlg = Grep Replace...
command-f-grep-replace = Grep Replace
command-f-jump-dialog = Jump to Line
command-f-jump = Jump to Line
command-f-outline = Outline analysis
command-f-outline-toggle = Outline analysis(toggle)
command-f-tagjump = Tagjump
command-f-tagjumpback = Tag Jump Back
command-f-tags-make = Make Tag file...
command-f-direct-tagjump = Direct Tag Jump
command-f-tagjump-close = Close, Tag Jump
command-f-tagjump-keyword = Set keyword and jump to tag
command-f-compare = File Compare
command-f-bracketpair = Matching Bracket Search
command-f-bookmark-set = Set/Delete Bookmark
command-f-bookmark-next = Next Bookmark
command-f-bookmark-prev = Prev Bookmark
command-f-bookmark-reset = Delete all bookmarks
command-f-bookmark-view = View Bookmark list
# Sakura has "Set Bookmark", but the function marks every line that has the search text.
command-f-bookmark-pattern = Bookmark matching lines
command-f-diff-dialog = DIFF Differences
command-f-diff = DIFF Differences
command-f-diff-next = Next Difference
command-f-diff-prev = Prev Difference
command-f-diff-reset = Reset all Differences
command-f-isearch-next = Next Incremental search
command-f-isearch-prev = Prev Incremental search
command-f-isearch-regexp-next = Regex Next Incremental search
command-f-isearch-regexp-prev = Regex Prev Incremental search
command-f-isearch-migemo-next = MIGEMO Next Incremental search
command-f-isearch-migemo-prev = MIGEMO Prev Incremental search
command-f-funclist-next = Next Function List Mark
command-f-funclist-prev = Prev Function List Mark
command-f-filetree = File Tree
command-f-chgmod-ins = Insert/Overwrite mode toggle
command-f-chg-charset = Select Encoding...
command-f-chgmod-eol-crlf = End of line type (CRLF)
command-f-chgmod-eol-lf = End of line type (LF)
command-f-chgmod-eol-cr = End of line type (CR)
command-f-cancel-mode = Cancel Mode
command-f-showtoolbar = Hide/Show Tool Bar
# Sakura has "Hide/Show Function", without the word for the keys.
command-f-showfunckey = Hide/Show Function Keys
command-f-showstatusbar = Hide/Show Status Bar
command-f-showtab = Hide/Show Tab Bar
command-f-showminimap = Hide/Show Mini Map
command-f-type-list = File type list
command-f-option-type = File type settings
command-f-option = Common Settings
command-f-favorite = Manage History
command-f-font = Font settings
command-f-setfontsize = Font Size Settings
command-f-setfontsizeup = Increase Font Size
command-f-setfontsizedown = Decrease Font Size
command-f-wrapwindowwidth = Line Wrap Width
command-f-tmpwrapnowrap = Don't wrap
# Sakura has "Wrap at set line", but the number is a column.
command-f-tmpwrapsetting = Wrap at set column
command-f-tmpwrapwindow = Wrap at right side of window
# Sakura has "Count Byte Count", but the function switches between characters and bytes.
command-f-select-count-mode = Character Count Method
command-f-reckeymacro = Start/Stop recording Key Macro
command-f-savekeymacro = Save Key Macro
command-f-loadkeymacro = Load Key Macro
command-f-execkeymacro = Run Key Macro
command-f-execextmacro = Run an Existing macro
command-f-execmd-dialog = Execute an external command
command-f-execmd = Execute an external command
command-f-split-v = Toggle Horizontal split
command-f-split-h = Toggle Vertical split
command-f-split-vh = Toggle 4-way split
# MATSU's own
command-f-winmaximize = Maximize
command-f-winminimize = Minimize
command-f-winrestore = Restore
# Sakura's
command-f-winclose = Close
command-f-win-closeall = Close All
command-f-cascade = Cascade
# Sakura has "Tile Vertically", but the windows are placed one above the other, which Windows calls "horizontally".
command-f-tile-v = Tile Horizontally
# Sakura has "Tile Horizontally", but the windows are placed side by side, which Windows calls "vertically".
command-f-tile-h = Tile Vertically
command-f-bind-window = Group windows
command-f-topmost = Always on top
command-f-nextwindow = Next window
command-f-prevwindow = Prev window
command-f-winlist = Window list
command-f-dlgwinlist = Window List(Dlg)...
command-f-maximize-v = Maximize Vertically
command-f-minimize-all = Minimize all
command-f-maximize-h = Maximize Horizontally
command-f-redraw = Redraw
command-f-win-output = Show output window
# MATSU's own
command-f-preview-tab = Open preview in another tab
command-f-shell-tab = Open shell tab
command-f-oneliner-list = Registered one-liners
command-f-oneliner-dialog = Enter a one-liner and run...
command-f-oneliner-settings = One-liner settings...
command-f-ai-log-show = Show AI log
command-f-ai-prompt-list = Registered generative AI destinations
command-f-ai-ask = Send with instructions...
command-f-ai-settings = Generative AI settings...
# Sakura's
command-f-groupclose = Group Close
command-f-nextgroup = Next group
command-f-prevgroup = Prev group
command-f-tab-moveright = Move tab Right
command-f-tab-moveleft = Move tab Left
command-f-tab-separate = New Tab Group
command-f-tab-jointnext = Move to next group
command-f-tab-jointprev = Move to prev group
command-f-tab-closeother = Close all Other windows or tabs
command-f-tab-closeleft = Close all tabs to the Left
command-f-tab-closeright = Close all tabs to the Right
# Sakura has "Supplemental Input", but the function completes the word that is being typed.
command-f-hokan = Input Completion
command-f-toggle-key-search = Auto-display keyword help
command-f-help-contents = Open help contents
command-f-help-search = Search help by keyword
command-f-menu-allfunc = Command list
command-f-exthelp1 = External Help1
command-f-exthtmlhelp = External HTML Help
# Sakura has "About Sakura", with its own name.
command-f-about = About MATSU Editor
command-f-menu-rbutton = Right Click Menu
command-f-custmenu-24 = Tab Menu
command-f-chgmod-eol = Newline code setting
command-f-textwrapmethod = Line Wrap Method
command-f-tab-manip-submenu = Tab control
command-f-tab-groupize = Create Tab group
command-f-tab-groupdel = Tab group delete
command-f-topmost-rel = Release Always on top
command-f-topmost-set = Set Always on top
command-f-file-reopen-submenu = Re-open With encoding
command-f-file-rcntfile-submenu = Recently Used File
command-f-file-rcntfldr-submenu = Recently Used Folder
command-f-edit-ins-submenu = Insert
command-f-edit-cos-submenu = Cosmetic
command-f-edit-mov-submenu = Cursor Movement
command-f-edit-sel-submenu = Selection
command-f-edit-hlv-submenu = High Level Editing
command-f-conv-encode-submenu = Change Encoding
command-f-reckeymacro-rec = Start Recording Macro
command-f-savekeymacro-rec = Save the macro
command-f-loadkeymacro-rec = Load the macro
command-f-execkeymacro-rec = Run the macro
command-f-reckeymacro-appe = Stop Recording Macro
command-f-savekeymacro-appe = Stop && Save the macro
command-f-loadkeymacro-appe = Stop && Load the macro
command-f-execkeymacro-appe = Stop && Run the macro
command-f-execkeymacro-regd = Registered Macros
command-f-tool-custom-submenu = Custom Menu
command-f-showtoolbar-on = Show Tool bar
command-f-showfunckey-on = Show Function Keys
command-f-showtab-on = Show Multi-Tabs
command-f-showstatusbar-on = Show Status bar
command-f-showtoolbar-off = Hide Tool bar
command-f-showfunckey-off = Hide Function Keys
command-f-showtab-off = Hide Multi-Tabs
command-f-showstatusbar-off = Hide Status bar
command-f-toggle-key-search-off = Don't show Keyword help
command-f-toggle-key-search-on = Automatically show Keyword help
# Sakura has "Split document Vertically", but the panes are one above the other: "Toggle Horizontal split" above.
command-f-split-v-on = Split document Horizontally
# Sakura has "Stop Split document Vertically".
command-f-split-v-off = Stop Split document Horizontally
# Sakura has "Split document Horizontally", but the panes are side by side: "Toggle Vertical split" above.
command-f-split-h-on = Split document Vertically
# Sakura has "Stop Split document Horizontally".
command-f-split-h-off = Stop Split document Vertically
command-f-chgmod-eol-submenu = End of line setting
command-f-split-vh-on = Split four ways
command-f-split-vh-off = Stop Split four ways
command-f-bookmark-submenu = Bookmark
command-f-isearch-submenu = Incremental Search
command-f-tab-closeother-tab = Close all Other tabs
command-f-tab-closeother-window = Close all Other windows
command-f-edit-box-sel-submenu = Box Selection
command-f-file-topmenu = File
command-f-edit-topmenu = Edit
command-f-convert-topmenu = Convert
command-f-search-topmenu = Search
command-f-tool-topmenu = Tool
command-f-option-topmenu = Option
command-f-window-topmenu = Window
command-f-help-topmenu = Help
command-f-window-list-submenu = Window List
command-f-showminimap-off = Hide Mini Map
command-f-showminimap-on = Show Mini Map

## The functions that differ only by a number

command-custom-menu = Custom Menu { $number }
# MATSU's own
command-oneliner = One-liner { $number }
command-ai-prompt = Send to generative AI { $number }

## The groups of the functions

command-group-file = File related
command-group-edit = Edit related
command-group-cursor = Cursor related
command-group-select = Selection related
command-group-box-select = Box Selection related
command-group-clipboard = Clipboard related
command-group-insert = Insert related
# Sakura has "Replace related", but the group converts the selected text.
command-group-convert = Convert related
command-group-search = Search related
command-group-mode = Mode change related
command-group-settings = Settings related
command-group-macro = Macro related
command-group-window = Window related
command-group-support = Support related
command-group-other = Misc Others

## The other texts of the lists of functions

command-group-external-macro = External Macro
command-group-custom-menu = Custom Menu
command-group-plugin = Plugin
command-group-special = Special Function
# MATSU's own
command-group-oneliner = One-liner
command-group-ai = Generative AI
# Sakura's
command-macro-unregistered = Macro { $number } (Unregistered)
# MATSU's own
command-oneliner-unregistered = One-liner { $number } (Unregistered)
command-ai-prompt-unregistered = Send to generative AI { $number } (Unregistered)
