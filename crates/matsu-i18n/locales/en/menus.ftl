### The texts of the popup menus, the tabs and the list of the windows.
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

## The right-click menu of the outline

menus-outline-update = Update(U)
menus-outline-copy = Copy(C)
menus-outline-expand-all = Expand All(E)
menus-outline-collapse-all = Collapse All(O)
menus-outline-delete-bookmark = Delete Bookmark(D)
# Sakura has "delete All bookmark", which reads as one bookmark.
menus-outline-delete-all-bookmarks = Delete All Bookmarks(A)
menus-outline-position = Window Position(W)
menus-outline-close = Close(X)
menus-outline-dock-left = Left Docking(L)
menus-outline-dock-right = Right Docking(R)
menus-outline-dock-top = Top Docking(T)
menus-outline-dock-bottom = Bottom Docking(B)
menus-outline-float = Floating(F)
menus-outline-no-docking = No Docking(I)
menus-outline-sync = Sync Docking Position(S)
menus-outline-inherit-common = Inherit Docking Position from Common Settings(C)
menus-outline-inherit-type = Inherit Docking Position from File Type Settings(Y)
menus-outline-unify = Unify Inherited Settings(U)

## The tab bar and its list

menus-tabs-show-all = Show All(A)
menus-tabs-show-names = Switch to Tab Name List(W)
menus-tabs-show-paths = Switch to Path Name List(W)

# The tip of the button ▼, two lines
menus-tabs-list-tip =
    Left-Click: Tab Name List
    Right-Click: Path Name List

# The tips of the button × at the right end
menus-tabs-close = Close Tab
menus-tabs-close-group = Close Group
menus-tabs-close-all = Quit All Editors

## The list of the windows

menus-windows-name = Window list
menus-windows-dialog-title = Window List
menus-windows-save = Save(S)
menus-windows-close = Close Window(C)

## The names of custom menus that the user has not named

menus-custom-right-click = Right-Click Menu
menus-custom-tab = Tab Menu
menus-custom-numbered = Menu { $number }

## Texts of MATSU Editor

# In place of the items of a list that has none, such as the recent files
menus-list-empty = (None)

# The menus of a preview
menus-preview-title = Preview(P)
menus-preview-refresh = Refresh(R)
menus-preview-to-source = Back to Source(S)
menus-preview-as-markdown = Show as Markdown(M)
menus-preview-as-html = Show as HTML(H)
menus-preview-close = Close Preview(C)

# The menus of a shell tab
menus-shell-title = Shell(S)
menus-shell-close = Close Shell Tab(C)
menus-shell-copy = Copy(O)
menus-shell-paste = Paste(V)
menus-shell-settings = Shell Settings(T)...
menus-shell-open = Open Shell Tab(S)
menus-shell-new = New(N)
menus-shell-next-window = Next Window(W)
menus-shell-prev-window = Prev Window(P)

# The menus of the AI log
menus-ai-log-title = AI Log(L)
menus-ai-log-copy = Copy(C)
menus-ai-log-select-all = Select All(A)
menus-ai-log-close = Close AI Log(X)

# Read aloud by a screen reader, not drawn: the tab bar, the list of its tabs, the tab that is shown, and the
# button × of a tab
menus-tabs-name = Tabs
menus-tabs-list = Tab list
menus-tabs-current = Current tab
menus-tabs-close-named = Close Tab: { $tab }

# Read aloud too: the rows of the list of the windows, and the check box of a row
menus-windows-rows = Windows
menus-windows-select = Select { $window }
