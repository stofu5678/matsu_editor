### The texts of these dialogs: the page setup of printing and the print preview, the fonts, the position and size of the
### window, the control codes, the help, the version, the list of the document types, the profile manager.
###
### Those outside of "Texts of MATSU Editor" are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), the dialogs and the string table of sakura_lang/sakura_rc_en-US.rc, and
### were changed: the access keys are written `(X)` or `(&X)` after the text, with the letters of the Japanese
### dialogs, and some texts say it in other words (noted above them, where the reason is not plain).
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

## The dialog 印刷ページ設定

windows-print-title = Page Setup
# The labels before the lists and the numbers stand in a column that is 104 px wide
windows-print-setting = Setup Profile(1)
windows-print-rename = Change Name(2)...
# Sakura has "Half Width Font" and "Full Width Font": with the key they do not fit in 104 px.
windows-print-font-han = Halfwidth Font(F)
windows-print-font-zen = Fullwidth Font(K)
windows-print-font-height = Font Height(P)
windows-print-line-spacing = Line Spacing(S)
# How many columns of text a page has, and the space between them
# Sakura has "Col sz", which reads as a size.
windows-print-columns = Columns(C)
windows-print-column-space = Column Space(E)
windows-print-paper = Paper Size(Z)
windows-print-orientation = Orientation
windows-print-portrait = Portrait(I)
windows-print-landscape = Landscape(A)
# The four margins: the first label names the group too
# Sakura has "Space/Top".
windows-print-margin-top = Margin/Top(T)
windows-print-margin-bottom = Bottom(B)
windows-print-margin-left = Left(L)
windows-print-margin-right = Right(R)
windows-print-settings = Settings
windows-print-line-number = Print Line Numbers(N)
windows-print-word-wrap = ASCII Word Wrap(W)
# The names of the same rules in the type settings (types-screen-kinsoku-head).
windows-print-kinsoku-head = Cannot start a line
windows-print-kinsoku-ret = Hang line breaks
windows-print-kinsoku-tail = Cannot end a line
windows-print-kinsoku-kuto = Hang punctuation
windows-print-chars-per-line = Chars per Line:
# Sakura has "Nr Lines :"; it is the number for one column of the page.
windows-print-lines = Lines per Column:
windows-print-color = Print Color(V)
windows-print-header = Header(U)
windows-print-footer = Footer(D)
# Whether the header (the footer) has a font of its own, and the button that chooses it
windows-print-use-font = Use
windows-print-font = Font
windows-print-rename-title = Page Setup Profile Name
windows-print-rename-message = Please enter a name for the page setup.

## The print preview

# The code adds the access key to the texts of the buttons
windows-preview-print = Print
windows-preview-prev = Prev
windows-preview-next = Next
windows-preview-zoom-out = Zoom Out
windows-preview-zoom-in = Zoom In
windows-preview-printer = Printer
windows-preview-page-setup = Page Setup
windows-preview-help = Help
windows-preview-close = Close
windows-preview-page = Page { $page }/{ $pages }
windows-preview-portrait = Portrait
windows-preview-landscape = Landscape
windows-preview-no-pages = The page is blank, there is nothing to print.

## The dialog 位置と大きさの設定

windows-size-title = Window Position and Size
windows-size-group-position = Initial Position
windows-size-position-default = Default(&D)
windows-size-position-save = Last Position(&I)
windows-size-position-set = Custom Position(&S)
# The four labels before the boxes: 72 px wide
windows-size-x = X pos(&X)
windows-size-y = Y pos(&Y)
windows-size-group-size = Size
windows-size-size-default = Default(&E)
windows-size-size-save = Last Size(&N)
windows-size-size-set = Custom Size(&T)
windows-size-width = Width(&W)
windows-size-height = Height(&G)
windows-size-kind-normal = Normal
windows-size-kind-maximized = Maximized
windows-size-kind-minimized = (Minimized)
windows-size-close = Close(&C)
windows-size-help = Help(&H)

## The dialog of コントロールコード入力

windows-ctrl-code-title = Control Code
# The titles of the columns. The second one (`^[`) is 40 px wide
windows-ctrl-code-code = Code
# Sakura has "Symbol", which is wider than the column.
windows-ctrl-code-symbol = Sign
windows-ctrl-code-name = Name
windows-ctrl-code-description = Description
# What each code is: 180 px
windows-ctrl-code-00 = Null
windows-ctrl-code-01 = Start of Header
windows-ctrl-code-02 = Start of Text
windows-ctrl-code-03 = End of Text
windows-ctrl-code-04 = End of Transmission
windows-ctrl-code-05 = Enquiry
windows-ctrl-code-06 = Acknowledge
windows-ctrl-code-07 = Bell
windows-ctrl-code-08 = Backspace
windows-ctrl-code-09 = Tab
windows-ctrl-code-0a = Line Feed
windows-ctrl-code-0b = Vertical Tab
windows-ctrl-code-0c = Form Feed
windows-ctrl-code-0d = Carriage Return
windows-ctrl-code-0e = Shift Out
windows-ctrl-code-0f = Shift In
windows-ctrl-code-10 = Data Link Escape
# Sakura has "Data Control 1" to "4".
windows-ctrl-code-11 = Device Control 1
windows-ctrl-code-12 = Device Control 2
windows-ctrl-code-13 = Device Control 3
windows-ctrl-code-14 = Device Control 4
windows-ctrl-code-15 = Negative Acknowledge
windows-ctrl-code-16 = Synchronize
windows-ctrl-code-17 = End of Transmission Block
windows-ctrl-code-18 = Cancel
windows-ctrl-code-19 = End of Medium
windows-ctrl-code-1a = Substitute
windows-ctrl-code-1b = Escape
# Sakura has "Form Select", "Group Select" and so on.
windows-ctrl-code-1c = File Separator
windows-ctrl-code-1d = Group Separator
windows-ctrl-code-1e = Record Separator
windows-ctrl-code-1f = Unit Separator
windows-ctrl-code-7f = Delete

## The help functions and the completion

# The questions before 支援 of the common settings opens
windows-help-ext-not-set =
    External Help 1 is not set.
    Set it now?
# Sakura has "External Help", but it is the HTML help.
windows-help-ext-html-not-set =
    External HTML Help is not set.
    Set it now?
windows-completion-none = There are no completions.

## The list of the document types

windows-type-list-title = File Type List
windows-type-list-choose = Select the type from below:
# The buttons at the right: 116 px
windows-type-list-settings = Settings(S)...
windows-type-list-apply = Temp Apply(R)
windows-type-list-import = Import(I)...
windows-type-list-export = Export(E)...
windows-type-list-reset = Initialize(N)
windows-type-list-copy = Duplicate(C)
windows-type-list-add = Add(A)
windows-type-list-delete = Del(D)
windows-type-list-ask-delete = Are you sure you want to delete { $name }?
windows-type-list-ask-reset = Are you sure you want to initialize { $name }?
windows-type-list-was-reset = { $name } has been initialized.
# The two check boxes under the list
windows-assoc-menu = Add to Context Menu
windows-assoc-default = Open on Double Click
# Asked before the first change, on Windows
windows-assoc-ask-windows =
    You are about to change the association settings of Windows.
    This may affect other apps that use the same settings.
    Are you sure you want to do it?
# $reason comes from the system
windows-assoc-failed =
    Failed to set association settings.
    { $reason }
windows-assoc-remove-failed =
    Failed to reset association settings.
    { $reason }

## The question before a document type is imported

windows-import-title = Import File Type Settings
# Where the type goes: a new one, or the selected one (its name follows)
windows-import-to = Import to:
windows-import-add = Add New(A)
windows-import-type-name = Type Name: { $name }
# Where the colors come from
windows-import-color = Color(C):
# Sakura has "--Without change import--".
windows-import-color-as-is = --Import as it is--
windows-import-ask = Press OK to import the type settings as above.
windows-import-not-a-type-file =
    The format is not valid.
    The import was stopped.
# $version is a version of MATSU Editor, $structure the number of the format of its settings
# Sakura has "Export %s(%s/%d) Different version.", which does not say what is different.
windows-import-other-version =
    Exported from another version of MATSU Editor ({ $version }/{ $structure }).

    Are you sure you want to import it?
# Sakura has "Imported to the file.", but the file is what was read.
windows-import-done =
    Imported the file.

    { $path }

## The profile manager

windows-profile-title = Profile Manager
# Makes the chosen profile the default one when 起動 is pressed
# Sakura has "Start Default Setting", but it makes the chosen profile the default one.
windows-profile-default-start = Set as default and start(E)
windows-profile-start = Start(S)
windows-profile-close = Close(X)
# The buttons at the right: 140 px with their frame
windows-profile-create = New(N)
windows-profile-rename = Rename(R)
windows-profile-delete = Delete(D)
windows-profile-set-default = Set Default(F)
windows-profile-clear-default = Clear Default(C)
windows-profile-create-title = New Profile Name
windows-profile-create-message = Please enter a name for the new profile
windows-profile-rename-title = Rename Profile
windows-profile-rename-message = Please enter a new name for the profile
windows-profile-cannot-write = Failed to write profile settings.
# Sakura has "Contains is not available characters."
windows-profile-invalid-char = The name has characters that cannot be used.
windows-profile-already = There is already a profile of the same name.
windows-profile-file-in-the-way = You cannot create it because there is a file with the same name.
# Sakura has "Profile there is a possibility of being used."
windows-profile-cannot-rename =
    Failed to change the name.
    The profile may be in use.

## Texts of MATSU Editor

# Read aloud by a screen reader, not drawn: the numbers of 印刷ページ設定, the six boxes of its header and footer, the
# box of the kind of window, the lists
windows-print-name-font-height = Font height
windows-print-name-line-spacing = Line spacing
windows-print-name-columns = Columns
windows-print-name-column-space = Column space
windows-print-name-margin-top = Top margin
windows-print-name-margin-bottom = Bottom margin
windows-print-name-margin-left = Left margin
windows-print-name-margin-right = Right margin
windows-print-name-header-left = Header left
windows-print-name-header-center = Header center
windows-print-name-header-right = Header right
windows-print-name-footer-left = Footer left
windows-print-name-footer-center = Footer center
windows-print-name-footer-right = Footer right
windows-size-name-kind = Initial size
windows-completion-name = Input Completion
windows-type-list-name = Types
windows-type-list-name-choose = Select the type from below
windows-import-name-color = Color
windows-profile-name-list = Profiles
# A row of the list: the profile that starts when none is named
windows-profile-name-default = { $name }, default
# What became of a print, in the status bar or in the bar of the preview
windows-print-done = Printed
windows-print-cancelled = Printing was canceled
windows-print-no-window = Could not get the window to print from
windows-preview-wait = Please wait until the pages are laid out.
windows-preview-laying-out = Laying out... { $percent } %
# The font dialog of macOS and Linux
windows-font-title = Font
windows-font-family = Font:
windows-font-style = Font style:
windows-font-size = Size:
windows-font-sample = Sample
windows-font-name-family = Font
windows-font-name-style = Font style
windows-font-name-size = Size
windows-font-regular = Regular
windows-font-italic = Italic
windows-font-bold = Bold
windows-font-bold-italic = Bold Italic
# The version dialog
windows-about-title = About MATSU Editor
windows-about-copy = Copy
# The word between the two licenses in $license
windows-about-or = or
# $license is `MIT or Apache-2.0`
windows-about-description =
    The license is { $license }
    MATSU Editor is a text editor based on SAKURA Editor and rewritten in Rust
    It follows the design of SAKURA Editor, and some of its behavior is its own
    Parts of the code are ported under the zlib License
    It runs on Windows, Mac and Linux
# The status bar, after the help was opened. $key is Ctrl+F, or Command+F on macOS
windows-help-search-in-page = Opened the whole help as one page. Use the search of the browser ({ $key }) to find the word
windows-help-no-keyword-lookup = The help cannot be searched for a keyword on this system, so the file was opened
# The list of the document types
windows-type-list-thirty = There cannot be 30 types, because nTypesCount=30 in the settings file is read as 36 types.
# $reason comes from the system
windows-type-list-cannot-write =
    Could not write to the settings file.

    { $reason }
windows-type-list-import-title = Import type settings
windows-type-list-import-button = Import
windows-type-list-export-title = Export type settings
windows-type-list-export-button = Save
windows-type-list-export-gone = The type to export is no longer there.
windows-import-gone = The type to import to, or the type to take the colors from, is no longer there.
# The file associations: asked before the first change, on Linux and on macOS
windows-assoc-ask-linux =
    You are about to change the file associations (mimeapps.list).
    They are set for each MIME type, so this may affect other extensions of the same type and other apps.
    Are you sure you want to do it?
windows-assoc-ask-mac =
    You are about to change the file associations (the default apps).
    They are set for each type, so this may affect other extensions of the same type and other apps.
    macOS may ask you to confirm the change.
    Are you sure you want to do it?
# 「情報を見る」 and the others are the words of Finder in the language
windows-assoc-not-off-mac =
    macOS has no way to take a default app away, so it cannot be turned off here.
    To open the files with another app, select a file with the extension in Finder, choose the app under "Open with" in "Get Info", and press "Change All…".
windows-assoc-cannot-read =
    Could not read the state of the association
    { $reason }
# $list is one or more extensions (`.c .h`). 「既定のアプリ」 is a page of the settings of Windows
windows-assoc-chosen = { $list }: MATSU Editor is chosen in "Default apps" of Windows, so a double click opens MATSU Editor whatever this check box says. To change it, choose another app for each extension under "Apps", "Default apps" in the settings of Windows.
windows-assoc-overridden = { $list }: another app is chosen in "Default apps" of Windows, so a double click opens that app. To open the files with MATSU Editor, choose MATSU Editor for each extension under "Apps", "Default apps" in the settings of Windows.
windows-assoc-inactive = { $list }: the types were written, but they are not active yet, because update-mime-database was not found. Install shared-mime-info and press the check box again.
# A line of the lists below: $type is a type of the system, such as `public.plain-text` or `text/plain`
windows-assoc-no-default-app = { $type }: no default app
windows-assoc-other-apps =
    A double click opens these types with an app other than MATSU Editor:
    { $lines }
windows-assoc-done =
    MATSU Editor is now the default app of these types:
    { $lines }
windows-assoc-refused =
    MATSU Editor could not become the default app of these types (refused or failed):
    { $lines }
windows-assoc-confirm-mac = macOS may ask you to confirm the change. The types that you do not allow stay as they are.
windows-assoc-other-default =
    The setting was written, but another setting of the desktop comes first, and MATSU Editor is not the default (the answer of the desktop).
    { $lines }
    MATSU Editor does not change the settings files of a desktop or of the system.
windows-assoc-not-installed-mac = MATSU Editor was not started from "MATSU Editor.app", so macOS does not know it as an app that can open files. Start it from the app in /Applications or another folder.
# $file is matsu-editor.desktop or the like
windows-assoc-not-installed-linux = { $file } was not found. Install the .deb or the .rpm, or put this file into ~/.local/share/applications/ as README.txt of the tar.gz says.
# The profile manager
windows-profile-in-use =
    This profile is in use.
    A profile in use cannot be renamed or deleted.
windows-profile-gone =
    The chosen profile is not in the list.
    Another profile manager changed the list, so it was read again.
windows-profile-folder-exists = There is a folder of the same name
