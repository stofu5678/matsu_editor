### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_en-US.rc, and were changed: the access keys are
### the letters of the Japanese texts, written `(X)` after the text, the numbers and the names in a text are values,
### and some texts say what the Japanese ones do.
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

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = Search
search-replace-title = Replace
search-jump-title = Jump to Line
search-whole-word = Match Whole Word(W)
search-match-case = Case Sensitive(C)
search-regex = Regex(E)
search-notify-not-found = Display a message if not found(M)
search-wrap = Restart search from beginning(end)(Z)
search-auto-close-find = Automatically close the search dialog(L)
search-auto-close-replace = Automatically close dialog(L)
search-consecutive = 'Replace All' repeats Replace(I)
# What 置換 does with the match: the heading and its four choices
search-target = Replacement Method
search-target-match = Overwrite(0)
search-target-before = Insert before(1)
search-target-after = Insert after(2)
search-target-line = Delete whole line(3)
# Where すべて置換 replaces: the heading and its two choices
search-area = Scope
search-area-selection = Selected text(S)
search-area-all = Whole Document(O)
search-prev = Search Up(U)
search-next = Search Down(D)
# Sets a bookmark on every line that has a match
search-mark = Bookmark(B)
search-replace-one = Replace(R)
search-replace-all = Replace All(A)
# The labels before the two boxes of 置換, and before the box of 指定行へジャンプ
search-before = Find what(N)
search-after = Replace with(P)
search-line = Line Number(N)
# What the line number counts: the lines as they are wrapped on the screen, or the lines of the file
search-unit-rows = Wrapped Lines(R)
search-unit-lines = Whole Lines(W)

## Messages of the search

search-no-pattern = Please supply a search term first.
search-no-replace-pattern = Please supply the text to replace first.
search-replaced-to-end = Replaced all occurrences to end of file.
search-replaced-count = { $count ->
    [one] Replaced { $count } occurrence.
   *[other] Replaced { $count } occurrences.
}
search-regex-error-title = Regex Error
# $reason comes from the library of the regular expressions
search-regex-error =
    The given regex is incorrect.
    Details: { $reason }
# The status bar: the triangle tells the direction (down, up)
search-wrapped-next = ▼Restarted search from top
search-wrapped-prev = ▲Restarted search from bottom
search-not-found-next = ▽Not Found
search-not-found-prev = △Not Found
# The box that tells it. $text is what was looked for
search-not-found-box-next = Forward searching (↓) for '{ $text }' found no instances.
search-not-found-box-prev = Backward searching (↑) for '{ $text }' found no instances.
search-bookmark-not-found-next = No bookmark was found forward (↓).
search-bookmark-not-found-prev = No bookmark was found backward (↑).
search-modified-line-not-found-next = No modified line was found forward (↓).
search-modified-line-not-found-prev = No modified line was found backward (↑).
# The incremental search: after what was typed, in the status bar
search-isearch-not-found = (No Matches)
search-migemo-no-library = MIGEMO.DLL cannot be loaded, or was not found.
search-migemo-no-dictionary = MIGEMO is not available.

## The dialogs Grep and Grep置換

grep-replace-title = Grep Replace
grep-key = Find what(N)
grep-before = Find what(N)
grep-after = Replace with(Z)
grep-file = Filters(I)
grep-folder = Folder(L)
grep-exclude-file = Exclude file(J)
grep-exclude-folder = Exclude folder(K)
grep-browse = Browse(O)
grep-up = Up(U)
grep-current-folder = Curr. Folder(G)
grep-this-text = Current text(M)
# In the boxes ファイル and フォルダー while 編集中のテキストから検索 is on
grep-this-document = (Current document)
grep-sub-folder = Include subfolders(S)
grep-match-case = Case Sensitive(C)
grep-whole-word = Match Whole Word(W)
grep-regex = Regex(E)
grep-except-regex = Exclude file is a regex(Q)
grep-default-folder = Set current folder as default(D)
grep-paste = Replace with clipboard(V)
grep-backup = Make backup(B)
# What is written for a hit: the heading and its three choices
grep-output = Result output
grep-output-line = Matched line(1)
grep-output-part = Matched part(2)
grep-output-no-hit = Non-matching line(3)
# How the result is arranged: the heading, its three choices, and three check boxes. The first box limits what is
# written, not what is replaced
grep-format = Output format
grep-format-normal = Normal(4)
grep-format-per-file = Each file(5)
grep-format-result-only = Result only(6)
grep-file-only = Show only first match per file(7)
grep-separate-folder = Output by folder(8)
grep-base-folder = Output with relative path(9)
grep-charset = Encoding(A)
# The encoding of each file is detected
grep-charset-auto = Auto-Detect
grep-find = Find(F)
grep-replace = Replace(R)
# The title of the system's dialog that 参照 opens
grep-browse-title = Please select the folder to search.
# The bar over the window while a Grep runs
grep-real-time = Real Time View

## Messages of Grep

grep-error-no-pattern = Please supply the text to replace first.
grep-error-no-clipboard = There is no valid data in the clipboard!
grep-error-quotes = Enclose patterns in Filters, Exclude file and Exclude folder correctly in double quotes.
grep-error-no-folder = Please define the target search folder.
grep-error-folder = Target folder is not correct.
grep-error-wildcard = Wildcards cannot be used in the folder part of Filters.
grep-error-full-path = A full path cannot be used in Filters.
# $reason comes from the library of the regular expressions
grep-error-exclude-regex =
    The regex in Exclude file is invalid.
    { $pattern }
    { $reason }
# A macro called Grep or GrepReplace without an argument
grep-macro-no-key = The Grep pattern is not specified.
grep-macro-no-replacement = The Grep replacement is not specified.
grep-macro-no-file = The file type is not specified.
grep-macro-no-folder = The folder to search is not specified.

## The result of Grep, which is a text in a window of its own
##
## The headings of the first lines: with the blanks at the end, each is 21 columns wide in a monospaced font. The
## program writes a □, which is two columns wide, before the first one.

grep-result-condition = Search Conditions{"  "}
# In place of the condition: only the names of the files are looked for
grep-result-file-search = <File Search>
grep-result-replace-to = Replace With{"         "}
grep-result-paste = (Paste From Clipboard)
grep-result-target = Search Target{"        "}
grep-result-folder = Folder{"               "}
grep-result-exclude-file = Exclude File{"         "}
grep-result-exclude-folder = Exclude Folder{"       "}
# The options, each on a line of its own
grep-result-sub-folder-yes = (Search Subfolders = Yes)
grep-result-sub-folder-no = (Search Subfolders = No)
grep-result-except-regex = (Exclude files = Regex)
grep-result-whole-word = (Match Whole Word)
grep-result-case-yes = (Case Sensitivity = Yes)
grep-result-case-no = (Case Sensitivity = No)
# $version is the name and the version of the library
grep-result-regex = (Regex:{ $version })
grep-result-charset-auto = (Encoding = Auto-Detect)
grep-result-charset = (Encoding:{ $name })
grep-result-lines = (Matching lines displayed)
grep-result-no-hit-lines = (Non-matching lines displayed)
grep-result-first-part = (Show only first match per line)
grep-result-parts = (Only matching parts displayed)
grep-result-file-only = (Show only first match per file)
# The last lines
grep-result-suspended = Stopped.
grep-result-count = { $hits ->
    [one] { $hits } item was found.
   *[other] { $hits } items were found.
}
grep-result-replace-count = { $count ->
    [one] { $count } item replaced.
   *[other] { $count } items replaced.
}
# A file that went wrong, among the hits
grep-result-delete-failed = Failed to delete the file. [{ $path }]
grep-result-replace-failed = Failed to replace the file. [{ $path }]
grep-result-write-failed = Could not write to the file. [{ $path }]
grep-result-read-failed = An error occurred while reading the file. [{ $path }]

## The dialog of the tag jump

tags-list-title-direct = Direct Tag Jump List
tags-list-keyword-label = Keyword(K)
# In place of the label while the list is filled
tags-list-searching = Searching for the keyword...
tags-list-ignore-case = Case Insensitive(F)
tags-list-partial = Match inside string(A)
tags-list-previous = Previous(P)
tags-list-next = Next(N)
tags-list-jump = Jump(J)
# The titles of the columns. 階層 is narrow: how many folders up the tags file is
tags-list-column-keyword = Keyword
tags-list-column-depth = Depth
tags-list-column-line = Line
tags-list-column-kind = Type
tags-list-column-file = File Name
tags-list-column-note = Notes
# The row of an empty list: under キーワード, and under ファイル名
tags-list-notice = (notice)
tags-list-not-found = (Not Found)

## The dialog タグファイルの作成

tags-make-title = Make Tag File
tags-make-folder = Tag Creation Folder
tags-make-up = Up(B)
tags-make-recursive = Recurse subfolders
tags-make-command-line = Command line options
tags-make-create = Create(O)
tags-make-running = Creating the tag file...
tags-make-finished = Tag file creation completed.
# $detail is what ctags or the system says
tags-make-failed =
    Tag creation command failed to run.

    { $detail }

## Texts of MATSU Editor in the same dialogs

search-close = Close(X)
# The hints in the empty boxes. The box of the line number is narrow (35 pixels for the text)
search-text-hint = Text to find
search-replacement-hint = Text to replace it with
search-line-hint = Line
# Read aloud by a screen reader, not drawn: the boxes and the lists of what was used before
search-find-name = Text to find
search-find-history = History of the text to find
search-before-name = Find what
search-before-history = History of Find what
search-after-name = Replace with
search-after-history = History of Replace with
search-line-name = Line number
# The status bar. $reason says why, in the words of another part of the program
search-failed = Could not search: { $reason }
search-replace-failed = Could not replace: { $reason }
search-no-start-position = No search has started yet
search-migemo-dictionary-path = The path of the MIGEMO dictionary has a character that the system code page cannot write.
# The hints in the empty boxes of Grep
grep-key-hint = Text to find (empty: only look for file names)
grep-folder-hint = Folders to search
grep-exclude-file-hint = Files to exclude
grep-exclude-folder-hint = Folders to exclude
grep-replacement-hint = Text to replace it with
# Read aloud by a screen reader, not drawn
grep-key-name = Find what
grep-key-history = History of Find what
grep-file-name = Filters
grep-file-history = History of Filters
grep-folder-name = Folder
grep-folder-history = History of Folder
grep-exclude-file-name = Exclude file
grep-exclude-file-history = History of Exclude file
grep-exclude-folder-name = Exclude folder
grep-exclude-folder-history = History of Exclude folder
grep-after-name = Replace with
grep-after-history = History of Replace with
# The bar over the window while a Grep runs: the hits so far, and the file that is searched now
grep-progress = Grep running  { $hits } found  { $file }
grep-stop = Stop
# The status bar
grep-no-result-window = Could not open a window for the result of Grep: { $reason }
grep-result-not-written = Could not write the result of Grep
grep-text-changed = The current text was changed during the search, so nothing was replaced. Please run it again.
grep-error-scanning = Grep Replace has to wait until the huge file of the current text is loaded.
# In the result, among the hits. $size and $limit are in MB
grep-result-changed = The file was changed during the replacement, so it was not replaced. [{ $path }]
grep-result-no-temp = No temporary file can be made in the folder, so the file was not replaced. [{ $path }]
grep-result-links = The other names (hard links) of the file still have the old content. [{ $path }]
grep-result-attributes = The creation time, the named streams and the ACL were not kept. [{ $path }]
grep-result-leftover = The temporary copy { $left } could not be deleted. [{ $path }]
grep-result-line-too-long = Line { $line } is too long ({ $size } MB, the limit is { $limit } MB) and was not searched. [{ $path }]
grep-result-line-too-long-kept = Line { $line } is too long ({ $size } MB, the limit is { $limit } MB): it was neither searched nor replaced, and stays as it is. [{ $path }]
# Follows an error of a file, in brackets
grep-result-no-ranges = this file cannot be read in parts
# The dialogs of the tag jump
tags-list-title-keyword = Tag Jump by Keyword
tags-list-keyword-hint = Keyword
# Read aloud by a screen reader, not drawn: the list, a row of it, the box and its list, and the "..." button
tags-list-name = Tags
tags-list-row = { $keyword }, line { $line }, { $kind }, { $file }
tags-list-row-with-note = { $keyword }, line { $line }, { $kind }, { $file }, { $note }
tags-list-keyword-name = Keyword
tags-list-keyword-history = History of Keyword
tags-make-browse = Browse for the Tag Creation Folder
# Stops ctags
tags-make-stop = Stop(X)
# $command is the name of the program, ctags
tags-make-no-ctags =
    Tag creation command failed to run.

    { $command } could not be found.

    Please install ctags (such as Universal Ctags) into a folder of the PATH or into the folder of MATSU Editor. MATSU Editor does not come with ctags.
