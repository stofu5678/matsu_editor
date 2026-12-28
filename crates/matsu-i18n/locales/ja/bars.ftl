### The texts of the menu bar, the toolbar, the status bar and the command list.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the access keys are written `(X)`, not `(&X)`.
### The texts under "Texts of MATSU Editor" are not Sakura's.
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
bars-status-position = { $line } 行 { $column } 桁
bars-status-charset-bom = { $charset } BOM付
bars-status-insert = 挿入
bars-status-overwrite = 上書

# Not shown: the widest text of a part of the bar, which makes its width: the position with five and four
# digits, the character encoding with a BOM, and the wider one of the two input modes
bars-status-width-position = 99999 行 9999 列
bars-status-width-charset = UTF-16 BOM付
bars-status-width-mode = 上書

# The menu of the line endings, after the ones for CRLF, LF and CR
bars-status-eol-nel = 入力改行コード指定(&NEL)
bars-status-eol-ls = 入力改行コード指定(L&S)
bars-status-eol-ps = 入力改行コード指定(&PS)

## Names of the bars and the command list, read aloud by a screen reader

bars-toolbar-name = ツールバー
bars-status-name = ステータスバー
bars-command-list-name = コマンド一覧

## Texts of MATSU Editor

# The item of the application menu of macOS
bars-app-quit = MATSU Editor を終了

# The number of a line that is only estimated yet, in a huge file
bars-status-line-about = 約{ $line }

# The rest is read aloud by a screen reader and not drawn.
bars-funckeys-name = ファンクションキー
bars-menu-bar-name = メニューバー

# The arrow beside a button of the toolbar
bars-toolbar-menu-of = { $function }のメニュー
bars-search-box-name = 検索ボックス
bars-search-box-history = 検索履歴
bars-command-list-groups = グループ
bars-command-list-functions = 機能

# The parts of the status bar, and a part with the text it shows
bars-status-name-message = メッセージ
bars-status-name-position = カーソル位置
bars-status-name-eol = 改行コード
bars-status-name-char-code = カーソル位置の文字コード
bars-status-name-charset = 文字コード
bars-status-name-rec = キーマクロの記録
bars-status-name-mode = 入力モード
bars-status-name-zoom = 拡大率
bars-status-part = { $part }: { $text }
