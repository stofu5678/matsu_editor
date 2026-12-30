### The names of the functions and of their groups. The keys, and the Japanese texts, are generated
### (`cargo xtask sakura-tables`); this file is written by hand.
###
### The texts are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), the string table of sakura_lang/sakura_rc_en-US.rc, and were
### changed: a comment says where a text says something else than Sakura's, and "MATSU's own" marks the texts that
### Sakura does not have. `&&` is a literal `&`.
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

## The functions, by their names in Sakura Editor

command-f-default = -- unknown --
command-f-window-list = Window List
command-f-file-used-recently = Recently Used Files
command-f-folder-used-recently = Recently Used Folders
command-f-custmenu-list = Custom Menus
command-f-usermacro-list = Registered Macros
command-f-plugin-list = Plugin Commands
command-f-filenew = New
command-f-fileopen = Open...
command-f-filesave = Save
command-f-filesaveas-dialog = Save As...
# Sakura has "Close Untitled", but it closes the file and leaves an untitled document.
command-f-fileclose = Close and Open Untitled
command-f-fileclose-open = Close and Open...
command-f-fileopen-dropdown = Open... (Dropdown)
command-f-filesaveclose = Save && Close
command-f-filenew-newwindow = Open New Window
command-f-file-reopen-sjis = Re-Open as SJIS
command-f-file-reopen-jis = Re-Open as JIS
command-f-file-reopen-euc = Re-Open as EUC
command-f-file-reopen-unicode = Re-Open as UTF-16
command-f-file-reopen-utf8 = Re-Open as UTF-8
command-f-file-reopen-utf7 = Re-Open as UTF-7
command-f-file-reopen-unicodebe = Re-Open as UTF-16 BE
command-f-file-reopen-cesu8 = Re-Open as CESU-8
command-f-file-reopen = Re-Open
command-f-filesaveall = Save All
command-f-file-reopen-latin1 = Re-Open as Latin1
command-f-print = Print...
command-f-print-preview = Print Preview
command-f-print-pagesetup = Page Setup...
# Sakura has "Open C/C++ header with same name...", but from a header it opens the source.
command-f-open-hfromtoc = Open C/C++ Header/Source with Same Name
# MATSU's own
command-f-activate-sqlplus = Show Database Output
command-f-plsql-compile-on-sqlplus = Run on Database
command-f-plsql-compile-on-database-choice = Choose a Connection and Run on Database...
# Sakura's
# Sakura has "Browse", which is the button that chooses a file.
command-f-browse = Open with Default Program
command-f-viewmode = View Mode
command-f-property-file = File Properties
command-f-profilemgr = Profile Manager
command-f-exitalleditors = Quit All Editors
# Sakura has "Exit Sakura completely", with its own name.
command-f-exitall = Exit MATSU Editor Completely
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
command-f-worddeletetostart = Delete to Start of Word
# Sakura has "Delete to End of Word", but the blanks after the word are deleted too.
command-f-worddeletetoend = Delete to Next Word
command-f-wordcut = Cut Entire Word
command-f-worddelete = Delete Entire Word
command-f-linecuttostart = Cut to Start of Whole Line
command-f-linecuttoend = Cut to End of Whole Line
command-f-linedeletetostart = Delete to Start of Whole Line
command-f-linedeletetoend = Delete to End of Whole Line
command-f-cut-line = Cut Entire Wrapped Line
command-f-delete-line = Delete Entire Wrapped Line
command-f-duplicateline = Duplicate Wrapped Line
command-f-indent-tab = Tab Indent
command-f-unindent-tab = Reverse Tab Indent
command-f-indent-space = Space Indent
command-f-unindent-space = Reverse Space Indent
command-f-ltrim = Left Trim Whitespace
command-f-rtrim = Right Trim Whitespace
command-f-sort-asc = Sort Selected Lines Ascending
command-f-sort-desc = Sort Selected Lines Descending
# Sakura has "Merge selected lines, Unique only", but only equal lines that follow each other become one.
command-f-merge = Delete Consecutive Duplicate Lines
command-f-reconvert = Reconvert
command-f-up = Cursor Up
command-f-down = Cursor Down
command-f-left = Cursor Left
command-f-right = Cursor Right
command-f-up2 = Move Cursor Up - 2 Lines
command-f-down2 = Move Cursor Down - 2 Lines
command-f-wordleft = Move Cursor to Left of Word
# Sakura has "Right of Word", but the cursor goes to the start of the next word (also in the two below).
command-f-wordright = Move Cursor to Next Word
command-f-golinetop = Move to Start of Wrapped Line
command-f-golineend = Move to End of Wrapped Line
command-f-halfpageup = Half Page Up
command-f-halfpagedown = Half Page Down
command-f-1pageup = 1 Page Up
command-f-1pagedown = 1 Page Down
command-f-gofiletop = Start of File
command-f-gofileend = End of File
command-f-curlinecenter = Current Line to Center
command-f-curlinetop = Current Line to Top
command-f-curlinebottom = Current Line to Bottom
command-f-jumphist-prev = Jump History: Previous
command-f-jumphist-next = Jump History: Next
command-f-jumphist-set = Add Current Location to Jump History
# Sakura has "Scroll text up 1 line", but the text moves down.
command-f-wndscrolldown = Scroll Text Down 1 Line
# Sakura has "Scroll text down 1 line", but the text moves up.
command-f-wndscrollup = Scroll Text Up 1 Line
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
command-f-selectline = Select Complete Line
command-f-begin-sel = Begin Selection
command-f-up-sel = (Sel.) Cursor Up
command-f-down-sel = (Sel.) Cursor Down
command-f-left-sel = (Sel.) Cursor Left
command-f-right-sel = (Sel.) Cursor Right
command-f-up2-sel = Select 2 Lines Above
command-f-down2-sel = Select 2 Lines Below
command-f-wordleft-sel = Select to Left Side of Word
command-f-wordright-sel = Select to Next Word
command-f-golinetop-sel = Select to Start of Wrapped Line
command-f-golineend-sel = Select to End of Wrapped Line
command-f-halfpageup-sel = (Sel.) Half Page Up
command-f-halfpagedown-sel = (Sel.) Half Page Down
command-f-1pageup-sel = Select 1 Page Up
command-f-1pagedown-sel = Select 1 Page Down
command-f-gofiletop-sel = Select to Top of File
command-f-gofileend-sel = Select to End of File
# Sakura has "Select next paragraph", but the selection goes from the caret to there.
command-f-gonextparagraph-sel = Select to Next Paragraph
# Sakura has "Select previous paragraph", but the selection goes from the caret to there.
command-f-goprevparagraph-sel = Select to Previous Paragraph
# Sakura has "Select Next Modified Line", but the selection goes from the caret to there.
command-f-modifyline-next-sel = Select to Next Modified Line
# Sakura has "Select Prev Modified Line", but the selection goes from the caret to there.
command-f-modifyline-prev-sel = Select to Prev Modified Line
# Sakura has "Box select being", a mistake in writing.
command-f-begin-box = Begin Box Selection
command-f-up-box = (Box Sel.) Cursor Up
command-f-down-box = (Box Sel.) Cursor Down
command-f-left-box = (Box Sel.) Cursor Left
command-f-right-box = (Box Sel.) Cursor Right
command-f-up2-box = (Box Sel.) 2 Lines Above
command-f-down2-box = (Box Sel.) 2 Lines Below
command-f-wordleft-box = (Box Sel.) To Left Side of Word
command-f-wordright-box = (Box Sel.) To Next Word
command-f-gologicallinetop-box = (Box Sel.) To Start of Whole Line
command-f-golinetop-box = (Box Sel.) To Start of Wrapped Line
command-f-golineend-box = (Box Sel.) To End of Wrapped Line
command-f-halfpageup-box = (Box Sel.) Half Page Up
command-f-halfpagedown-box = (Box Sel.) Half Page Down
command-f-1pageup-box = (Box Sel.) 1 Page Up
command-f-1pagedown-box = (Box Sel.) 1 Page Down
command-f-gofiletop-box = (Box Sel.) To Top of File
command-f-gofileend-box = (Box Sel.) To End of File
command-f-cut = Cut
command-f-copy = Copy
# Sakura has "Copy adding CRLF", but it adds them only where a line is wrapped.
command-f-copy-addcrlf = Copy Adding Line Breaks at Wraps
command-f-copy-crlf = Copy Using CRLF
# MATSU's own
command-f-copy-lf = Copy Using LF
command-f-copy-cr = Copy Using CR
# Sakura's
command-f-paste = Paste
command-f-pastebox = Paste Box
command-f-instext-w = Paste Text
command-f-copylines = Copy Selected Lines
command-f-copylinesaspassage = Copy Selected Lines as Quotation
command-f-copylineswithlinenumber = Copy Selected Lines with Line Numbers
command-f-copy-color-html = Copy Selection as Colored HTML
command-f-copy-color-html-linenumber = Copy Selection as Colored HTML with Line Numbers
command-f-copypath = Copy This File's Path
command-f-copytag = Copy File Path and Cursor Location
command-f-copyfname = Copy This File's Name
command-f-createkeybindlist = Copy Key Assignment List
command-f-copydirpath = Copy This File's Folder Path
command-f-ins-date = Ins. Date
command-f-ins-time = Ins. Time
command-f-ctrl-code-dialog = Control Code Input...
command-f-ins-file-used-recently = Ins. Recently Used File
command-f-ins-folder-used-recently = Ins. Recently Used Folder
command-f-tolower = Lower Case
command-f-toupper = Upper Case
# Sakura has "Full Height → Half Height", but it is the width of the letters.
command-f-tohankaku = Full-Width → Half-Width
command-f-tohankata = Full-Width Katakana → Half-Width Katakana
# Sakura has "Half Height + Hiragana → Full/Katakana".
command-f-tozenkakukata = Half-Width + Hiragana → Full-Width/Katakana
# Sakura has "Half Height + Katakana → Full/Hiragana".
command-f-tozenkakuhira = Half-Width + Katakana → Full-Width/Hiragana
# Sakura has "Half Height Katakana → Full Katakana".
command-f-hankatatozenkata = Half-Width Katakana → Full-Width Katakana
command-f-hankatatozenhira = Half-Width Katakana → Full-Width Hiragana
# Sakura has "Half Alphabetic → Full Alphabetic", but it converts the digits too.
command-f-tozenei = Half-Width Alphanumeric → Full-Width Alphanumeric
# Sakura has "Full Alphabetic → Half Alphabetic", but it converts the digits too.
command-f-tohanei = Full-Width Alphanumeric → Half-Width Alphanumeric
command-f-tabtospace = TAB→Spaces
command-f-spacetotab = Spaces→TAB
# MATSU's own
command-f-url-encode = URL Encode
command-f-url-decode = URL Decode
command-f-html-escape = HTML Escape
command-f-html-unescape = HTML Unescape
command-f-base64-encode = Base64 Encode
command-f-base64-decode-text = Base64 Decode
# Sakura's
command-f-codecnv-auto2sjis = Automatic → SJIS Code
command-f-codecnv-email = E-Mail (JIS→SJIS) Code
command-f-codecnv-euc2sjis = EUC→SJIS Code
command-f-codecnv-unicode2sjis = UTF-16→SJIS Code
command-f-codecnv-unicodebe2sjis = UTF-16 BE→SJIS Code
command-f-codecnv-utf82sjis = UTF-8→SJIS Code
command-f-codecnv-utf72sjis = UTF-7→SJIS Code
command-f-codecnv-sjis2jis = SJIS→JIS Code
command-f-codecnv-sjis2euc = SJIS→EUC Code
command-f-codecnv-sjis2utf8 = SJIS→UTF-8 Code
command-f-codecnv-sjis2utf7 = SJIS→UTF-7 Code
command-f-base64decode = Base64 Decode and Save
command-f-uudecode = uudecode and Save
command-f-search-dialog = Find...
command-f-search-next = Next
command-f-search-prev = Prev
command-f-replace-dialog = Replace...
command-f-replace = Replace
command-f-replace-all = Replace All
# Sakura has "Clear search marker", but the function sets the marks too.
command-f-search-clearmark = Toggle Search Marker
command-f-jump-srchstartpos = Jump to Initial Search Start Position
command-f-search-box = Search (Box)
command-f-grep-dialog = Grep...
command-f-grep = Grep
command-f-grep-replace-dlg = Grep Replace...
command-f-grep-replace = Grep Replace
command-f-jump-dialog = Jump to Line...
command-f-jump = Jump to Line
command-f-outline = Outline Analysis...
command-f-outline-toggle = Outline Analysis (Toggle)...
command-f-tagjump = Tag Jump
command-f-tagjumpback = Tag Jump Back
command-f-tags-make = Make Tag File...
command-f-direct-tagjump = Direct Tag Jump
command-f-tagjump-close = Close and Tag Jump
command-f-tagjump-keyword = Tag Jump by Keyword...
command-f-compare = File Compare...
command-f-bracketpair = Matching Bracket Search
command-f-bookmark-set = Set/Delete Bookmark
command-f-bookmark-next = Next Bookmark
command-f-bookmark-prev = Prev Bookmark
command-f-bookmark-reset = Delete All Bookmarks
command-f-bookmark-view = View Bookmark List...
# Sakura has "Set Bookmark", but the function marks every line that has the search text.
command-f-bookmark-pattern = Bookmark Matching Lines
command-f-diff-dialog = DIFF Differences...
command-f-diff = DIFF Differences
command-f-diff-next = Next Difference
command-f-diff-prev = Prev Difference
command-f-diff-reset = Reset All Differences
command-f-isearch-next = Incremental Search Forward
command-f-isearch-prev = Incremental Search Backward
command-f-isearch-regexp-next = Regex Incremental Search Forward
command-f-isearch-regexp-prev = Regex Incremental Search Backward
command-f-isearch-migemo-next = MIGEMO Incremental Search Forward
command-f-isearch-migemo-prev = MIGEMO Incremental Search Backward
command-f-funclist-next = Next Function List Mark
command-f-funclist-prev = Prev Function List Mark
command-f-filetree = File Tree
command-f-chgmod-ins = Insert/Overwrite Mode Toggle
command-f-chg-charset = Select Encoding...
command-f-chgmod-eol-crlf = Input Line Ending (CRLF)
command-f-chgmod-eol-lf = Input Line Ending (LF)
command-f-chgmod-eol-cr = Input Line Ending (CR)
command-f-cancel-mode = Cancel Mode
command-f-showtoolbar = Hide/Show Toolbar
# Sakura has "Hide/Show Function", without the word for the keys.
command-f-showfunckey = Hide/Show Function Keys
command-f-showstatusbar = Hide/Show Status Bar
command-f-showtab = Hide/Show Tab Bar
command-f-showminimap = Hide/Show Minimap
command-f-type-list = File Type List...
command-f-option-type = File Type Settings...
command-f-option = Common Settings...
command-f-favorite = Manage History...
command-f-font = Font Settings...
command-f-setfontsize = Font Size Settings
command-f-setfontsizeup = Increase Font Size
command-f-setfontsizedown = Decrease Font Size
command-f-wrapwindowwidth = Wrap Width
command-f-tmpwrapnowrap = Don't Wrap
# Sakura has "Wrap at set line", but the number is a column.
command-f-tmpwrapsetting = Wrap at Set Column
command-f-tmpwrapwindow = Wrap at Window Edge
# Sakura has "Count Byte Count", but the function switches between characters and bytes.
command-f-select-count-mode = Character Count Method
command-f-reckeymacro = Start/Stop Recording Key Macro
command-f-savekeymacro = Save Key Macro
command-f-loadkeymacro = Load Key Macro
command-f-execkeymacro = Run Key Macro
command-f-execextmacro = Run a Macro by Name...
command-f-execmd-dialog = Run External Command...
command-f-execmd = Run External Command
command-f-split-v = Toggle Horizontal Split
command-f-split-h = Toggle Vertical Split
command-f-split-vh = Toggle 4-way Split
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
command-f-bind-window = Group Windows
command-f-topmost = Always on Top
command-f-nextwindow = Next Window
command-f-prevwindow = Prev Window
command-f-winlist = Window List...
command-f-dlgwinlist = Window List (Dialog)...
command-f-maximize-v = Maximize Vertically
command-f-minimize-all = Minimize All
command-f-maximize-h = Maximize Horizontally
command-f-redraw = Redraw
command-f-win-output = Show Output Window
# MATSU's own
command-f-preview-tab = Open Preview in Another Tab
command-f-shell-tab = Open Shell Tab
command-f-oneliner-list = Registered One-liners
command-f-oneliner-dialog = Enter a One-liner and Run...
command-f-oneliner-settings = One-liner Settings...
command-f-ai-log-show = Show AI Log
command-f-ai-prompt-list = Registered Generative AI Destinations
command-f-ai-ask = Send with Instructions...
command-f-ai-settings = Generative AI Settings...
# Sakura's
command-f-groupclose = Close Group
command-f-nextgroup = Next Group
command-f-prevgroup = Prev Group
command-f-tab-moveright = Move Tab Right
command-f-tab-moveleft = Move Tab Left
command-f-tab-separate = New Tab Group
command-f-tab-jointnext = Move to Next Group
command-f-tab-jointprev = Move to Prev Group
command-f-tab-closeother = Close All Other Windows or Tabs
command-f-tab-closeleft = Close All Tabs to the Left
command-f-tab-closeright = Close All Tabs to the Right
# Sakura has "Supplemental Input", but the function completes the word that is being typed.
command-f-hokan = Input Completion
command-f-toggle-key-search = Auto-display Keyword Help
command-f-help-contents = Open Help Contents
command-f-help-search = Search Help by Keyword
command-f-menu-allfunc = Command List
command-f-exthelp1 = External Help 1
command-f-exthtmlhelp = External HTML Help
# Sakura has "About Sakura", with its own name.
command-f-about = About MATSU Editor
command-f-menu-rbutton = Right-Click Menu
command-f-custmenu-24 = Tab Menu
command-f-chgmod-eol = Input Line Ending
command-f-textwrapmethod = Line Wrap Method
command-f-tab-manip-submenu = Tab Control
command-f-tab-groupize = Create Tab Group
command-f-tab-groupdel = Ungroup Tabs
command-f-topmost-rel = Release Always on Top
command-f-topmost-set = Set Always on Top
command-f-file-reopen-submenu = Re-Open with Encoding
command-f-file-rcntfile-submenu = Recently Used Files
command-f-file-rcntfldr-submenu = Recently Used Folders
command-f-edit-ins-submenu = Insert
command-f-edit-cos-submenu = Formatting
command-f-edit-mov-submenu = Cursor Movement
command-f-edit-sel-submenu = Selection
command-f-edit-hlv-submenu = Advanced Editing
command-f-conv-encode-submenu = Change Encoding
command-f-reckeymacro-rec = Start Recording Key Macro
command-f-savekeymacro-rec = Save Key Macro
command-f-loadkeymacro-rec = Load Key Macro
command-f-execkeymacro-rec = Run Key Macro
command-f-reckeymacro-appe = Stop Recording Key Macro
command-f-savekeymacro-appe = Stop && Save Key Macro
command-f-loadkeymacro-appe = Stop && Load Key Macro
command-f-execkeymacro-appe = Stop && Run Key Macro
command-f-execkeymacro-regd = Registered Macros
command-f-tool-custom-submenu = Custom Menu
command-f-showtoolbar-on = Show Toolbar
command-f-showfunckey-on = Show Function Keys
command-f-showtab-on = Show Tab Bar
command-f-showstatusbar-on = Show Status Bar
command-f-showtoolbar-off = Hide Toolbar
command-f-showfunckey-off = Hide Function Keys
command-f-showtab-off = Hide Tab Bar
command-f-showstatusbar-off = Hide Status Bar
command-f-toggle-key-search-off = Don't Automatically Show Keyword Help
command-f-toggle-key-search-on = Automatically Show Keyword Help
# Sakura has "Split document Vertically", but the panes are one above the other: "Toggle Horizontal Split" above.
command-f-split-v-on = Split Document Horizontally
# Sakura has "Stop Split document Vertically".
command-f-split-v-off = Stop Splitting Horizontally
# Sakura has "Split document Horizontally", but the panes are side by side: "Toggle Vertical Split" above.
command-f-split-h-on = Split Document Vertically
# Sakura has "Stop Split document Horizontally".
command-f-split-h-off = Stop Splitting Vertically
command-f-chgmod-eol-submenu = Input Line Ending
command-f-split-vh-on = Split Four Ways
command-f-split-vh-off = Stop Splitting Four Ways
command-f-bookmark-submenu = Bookmark
command-f-isearch-submenu = Incremental Search
command-f-tab-closeother-tab = Close All Other Tabs
command-f-tab-closeother-window = Close All Other Windows
command-f-edit-box-sel-submenu = Box Selection
command-f-file-topmenu = File
command-f-edit-topmenu = Edit
command-f-convert-topmenu = Convert
command-f-search-topmenu = Search
command-f-tool-topmenu = Tool
command-f-option-topmenu = Options
command-f-window-topmenu = Window
command-f-help-topmenu = Help
command-f-window-list-submenu = Window List
command-f-showminimap-off = Hide Minimap
command-f-showminimap-on = Show Minimap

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
command-group-other = Other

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
