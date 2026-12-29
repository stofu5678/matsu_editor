### The texts of 外部コマンド実行.
###
### Those of the dialog are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), the dialog IDD_EXEC of sakura_core/sakura_rc.rc, and were
### changed: the access keys are written `(N)`, not `(&N)`. The texts under "Texts of MATSU Editor" are not
### Sakura's.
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

## The dialog 「ファイル名を指定して実行」

exec-dialog-title = ファイル名を指定して実行
exec-dialog-name = 名前(N)
exec-dialog-note = [Note] $Fで編集中ファイル名, $$で$
exec-dialog-get-stdout = 標準出力を得る(S)
exec-dialog-redirect = 標準出力リダイレクト先
exec-dialog-to-output = アウトプットウィンドウ(O)
exec-dialog-to-window = 編集中のウィンドウ(C)
exec-dialog-send-stdin = 標準入力に送る(I)
exec-dialog-cur-dir = カレントディレクトリ(R)
exec-dialog-run = 実行(E)

## Texts of MATSU Editor in the same dialog

# The hints in the empty boxes
exec-dialog-command-hint = コマンド
exec-dialog-cur-dir-hint = カレントディレクトリ
# The button that opens the list of the commands or folders used before, and an empty list
exec-dialog-history = 履歴
exec-dialog-no-history = (履歴なし)
# Read aloud by a screen reader, not drawn: the two lists and the two "..." buttons
exec-dialog-command-history = コマンドの履歴
exec-dialog-cur-dir-history = カレントディレクトリの履歴
exec-dialog-browse-command = コマンドを参照
exec-dialog-browse-cur-dir = カレントディレクトリを参照

## The box while a command runs (the first text is its name for a screen reader), and what stops a command from running

exec-running-name = コマンド実行中
exec-running-title = コマンド実行中・・・
exec-running-stopping = 中断しています…
exec-busy = 別のコマンドを実行中です。終了してから実行してください。
# STR_EDITVIEW_EXECCMD_ERR, with the command line and an error
exec-failed =
    コマンド実行は失敗しました。

    { $command }

    { $reason }
