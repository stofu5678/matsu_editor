### The texts of the parts without a window of their own: the output of commands, printing, the dialogs and the
### windows of the system, and the settings of an older place. The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were changed: the numbers and the
### names in a text are values, and what stands around a text (line breaks, the reason of a failure) is MATSU Editor's.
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

## Texts of Sakura Editor

# The title of the message boxes on Windows. $bits: 64bit or 32bit
system-box-title = マツエディタ({ $bits })
# At the end of the output of a command (外部コマンド実行, ワンライナー)
system-exec-stopped = 中断しました。
system-exec-exit-code = 終了コード: { $code }

## Texts of MATSU Editor: the dialogs of the system for files

# $reason: the error of the system
system-dialog-unavailable = ファイルダイアログを使えません: { $reason }
system-dialog-failed = ファイルダイアログが失敗しました: { $reason }
# A portal is the service of a Linux desktop that shows the dialogs
system-portal-failed = ポータルが失敗を返した
system-portal-no-name = D-Bus の接続に名前がありません
system-portal-no-answer = ポータルが応答しません

## Texts of MATSU Editor: printing

system-print-no-dialog = 印刷ダイアログを出せません
system-print-no-token = 印刷のポータルの応答に token がありません
system-print-failed = 印刷できませんでした
# $reason: why there is no print portal
system-print-saved-instead = 印刷のポータルを使えません（{ $reason }）。PDF を { $path } に保存しました
# $error: why the PDF was not saved
system-print-not-saved = 印刷のポータルを使えません（{ $reason }）。PDF も保存できません: { $error }
system-print-bad-paper = 用紙の大きさが不正です
system-print-no-pdf = PDF を作れません: { $reason }
system-print-unreadable-font = フォントを読めません
# $variable: the name of an environment variable
system-print-no-font = 印刷のフォント { $font } が見つかりません（{ $variable } で指定できます）
# $code: the number of the error
system-print-dialog-error = 印刷ダイアログのエラー { $code }
system-print-no-printer = プリンター { $printer } を開けません
system-print-no-resolution = プリンターの解像度を取得できません
system-print-cannot-make-font = 印刷のフォント { $font } を作れません
system-print-cannot-start = 印刷を始められません
system-print-cannot-start-page = ページを始められません
system-print-cannot-draw = 文字を描けません
system-print-cannot-end-page = ページを終えられません
system-print-cannot-end = 印刷を終えられません

## Texts of MATSU Editor: the association of file types (Linux)

# $file: the .desktop file of MATSU Editor
system-association-not-installed = { $file } が見つかりません。.deb か .rpm で MATSU Editor を入れるか、tar.gz の README.txt のとおり、このファイルを ~/.local/share/applications/ に置いてください。
system-association-busy = もう 1 つの MATSU Editor が、同じ関連付けを変えています。終わってから、もう一度押してください。

## Texts of MATSU Editor: what the system cannot do with a window or an input method

# As the reason after another text
system-not-win32-window = Win32 のウィンドウではない
system-doc-icon-unsupported = この OS では、ウィンドウのアイコンを文書ごとに変えられない
system-ime-unsupported = この OS では、プログラムから IME のオン・オフと入力モードを決められない
system-ime-no-context = 入力コンテキストを取得できない
system-reconvert-unsupported = この OS では、プログラムから再変換を始められない (日本語入力のほうから始める)
system-reconvert-not-accepted = 使っている日本語入力は、再変換を受け付けない
system-reconvert-refused = 日本語入力が再変換を受け付けなかった
# The next ones name what cannot be done: a macro gets them before " is not available here"
system-window-placement = ウィンドウの配置 (Wayland のコンポジタは、プログラムがウィンドウを動かすことを認めない)
system-window-topmost = 常に手前に表示
system-window-restore = ウィンドウを元の大きさに戻す
system-window-work-area = 作業領域の取得
system-window-position = ウィンドウの位置の取得
system-window-move = ウィンドウの移動
system-window-change-topmost = 常に手前に表示の切り替え
system-window-not-appkit = AppKit のウィンドウではない
system-window-main-thread = メインスレッドでの画面の取得
system-window-screen = 画面の取得

## Texts of MATSU Editor: the settings of an older place, told once at the start
## $from and $to: a file or a folder

system-settings-copied = プログラムの隣の設定を、利用者ごとの場所へコピーしました（{ $from } から { $to } へ。元のファイルはそのまま残してあります）
system-settings-not-copied = プログラムの隣の設定（{ $from }）を、利用者ごとの場所（{ $to }）へ引き継げませんでした: { $reason }。初期の設定で始めます。必要なら、手でコピーしてください
# $old: the name that MATSU Editor had before
system-settings-migrated = { $old } の設定を引き継ぎました（{ $from } から { $to } へコピー。古いファイルはそのまま残してあります）
# $count: files that are not settings
system-settings-migrated-partly = { $old } の設定を引き継ぎました（{ $from } から { $to } へコピー。古いファイルはそのまま残してあります）。設定ファイル以外の { $count } 個はコピーできませんでした
system-settings-not-migrated = { $old } の設定を引き継げませんでした: { $reason }（{ $from } のファイルは変えていません）
