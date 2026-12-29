### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
### The texts under "Texts of MATSU Editor" are not Sakura's.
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

# $path: the file; $reason: the error of the system
macro-cannot-write = マクロファイルを作成できませんでした。{ $path }: { $reason }
macro-nothing-to-save = 保存可能なマクロがありません。キーボードマクロ以外は保存できません。
# A macro of the settings. $number: its number; $file: its file
macro-registered-failed = マクロ { $number } ({ $file }) の実行に失敗しました。
# Why a ZIP file of a plugin is not installed, as the plugin-zip texts below
plugin-zip-unreadable = ZIPファイルにアクセス出来ません（{ $reason }）
# The question after a macro has run for some time, with common-box-cancel and macro-continue
macro-running = マクロ実行中・・・

## Texts of MATSU Editor: macros

# The button that lets the macro run on
macro-continue = 続ける
# The title of the boxes and dialogs that a macro shows
macro-box-title = MATSU Editor マクロ
# The buttons of MessageBox, with common-button-ok and common-box-cancel (the words of Windows)
macro-box-abort = 中止
macro-box-retry = 再試行
macro-box-ignore = 無視
macro-box-yes = はい
macro-box-no = いいえ
macro-box-try-again = 再実行
macro-box-continue = 続行
# The dialogs that choose a file: the title and the button
macro-open-title = ファイルを開く
macro-open-button = 開く
macro-save-title = キーマクロの保存
macro-save-button = 保存
macro-load-title = キーマクロの読み込み
macro-load-button = 読み込み
macro-run-title = マクロの実行
macro-run-button = 実行
# The types of files in these dialogs
macro-type-all = すべてのファイル
macro-type-every-macro = すべての対応マクロ
macro-type-key-macro = キーマクロ
# The panel with what a macro prints
macro-output = マクロの出力
macro-output-running = マクロの出力 (実行中)
macro-output-stop = 中断
macro-output-close = 閉じる
# Read aloud by a screen reader, not drawn: the lines of the panel
macro-output-lines = 出力
# At the end of a line of the output panel of which only the first part is drawn. $count: a number
macro-output-line-rest = …（あと { $count } 文字）

## Texts of MATSU Editor: why a macro does not run

macro-busy = マクロを実行中です
macro-no-temporary-folder = 一時フォルダーを作れません: { $reason }
# A macro that is given as text and not as a file
macro-bad-text = マクロの文字列: { $reason }
# $kind: what the caller gave, in quotation marks
macro-unknown-kind = マクロの種類 { $kind } は使えません。mac、mjs、js、cjs、ts、py、rb、php、ps1、pl、lua、mruby、upy のどれかにしてください
macro-unknown-extension = { $path }: マクロの拡張子は .mac、.mjs、.js、.cjs、.ts、.py、.rb、.php、.ps1、.pl、.el、.applescript、.lua、.mruby、.upy のどれかにしてください
# As macro-unknown-extension, where a key macro (.mac) cannot run
macro-unknown-script-extension = { $path }: マクロの拡張子は .mjs、.js、.cjs、.ts、.py、.rb、.php、.ps1、.pl、.el、.applescript、.lua、.mruby、.upy のどれかにしてください
macro-calls-itself = { $path }: マクロが自分自身を呼んでいます
macro-nested-too-deep = { $path }: マクロの入れ子が深すぎます (最大 { $max })
# $language: AppleScript
macro-only-on-macos = { $language } のマクロは macOS でだけ動かせます (osascript が要ります)
macro-cannot-prepare = マクロの準備に失敗しました: { $reason }
# The file of a macro or of a plugin
macro-cannot-read = { $path } を読めませんでした (UTF-8 で保存してください): { $reason }
# $language: such as Python; $program: the command that was started
macro-cannot-start = { $language } を起動できませんでした ({ $program }): { $reason }。インストールされているか、場所の指定が合っているか確かめてください
macro-cannot-choose-file = ファイルを選べません: { $reason }

## Texts of MATSU Editor: the run of a macro, in the panel and the status bar

macro-started = マクロ { $name } を開始します
# $result: one of the macro-result texts
macro-ended = マクロ { $name }: { $result }
# How a macro or the call of a plugin ended. $seconds: the time limit
macro-result-timed-out = 時間切れで中止しました ({ $seconds } 秒)
macro-result-stopped = 中断しました
macro-result-ended = 正常に終了しました (終了コード 0)
macro-result-failed = エラーで終了しました (終了コード { $code })
# $status: how the system describes the end, such as a signal
macro-result-crashed = 異常終了しました ({ $status })
# $result: macro-result-failed
macro-result-no-python = { $result }。Python が見つかりません。インストールを確かめてください
# A key macro stops at a call that fails. $count: the number of the call; $name: its function or macro
macro-key-stopped = キーマクロの { $count } 番目の呼び出し ({ $name }) で止まりました
macro-key-stopped-because = キーマクロの { $count } 番目の呼び出し ({ $name }) で止まりました: { $reason }

## Texts of MATSU Editor: why a plugin does not run
## 「有効にする」 is settings-plugin-enable-one, 「プラグインを有効にする」 is settings-plugin-enable, and OK is the button of the
## settings

plugin-waiting = プラグインを待っています
plugin-command-unusable = このプラグインコマンドは、今は使えません（プラグインが有効でないか、読み込まれていません）
plugin-not-registered = このプラグインはもう登録されていません
plugin-not-saved = このプラグインはまだ保存されていません。OK で保存してから試してください
plugin-no-definition = plugin.def を読めません
plugin-not-enabled = 有効にしていません。「有効にする」を押して OK で保存してから試してください
plugin-files-changed = ファイルが変わったので止めています。もう一度「有効にする」を押してください
plugin-no-command = このプラグインにコマンドがありません
# A jack is an event that a plugin has a handler for; the word of plugin.def
plugin-jack-gone = このプラグインは、このジャックを使わなくなりました
plugin-jack-needs-resident = このジャックは、常駐するプラグイン（plugin.def の [Wsh] に UseCache=1、または [Matsu] に Resident=1）だけが使えます
# $handler: the file of the handler
plugin-unknown-handler = { $handler } は動かせません。プラグインのハンドラは .js、.cjs、.mjs、.ts、.py、.rb、.php、.ps1、.pl、.el、.applescript (macOS だけ)、.lua、.mruby、.upy のどれかにしてください
plugin-stopped = 失敗が続いたので止めています。もう一度「有効にする」を押すと戻ります
# The next six stand after the name of the plugin (plugin-message)
plugin-stopped-short = 失敗が続いたので止めています
plugin-call-running = 前の呼び出しがまだ終わっていません
plugin-handler-outside = { $handler } はプラグインのフォルダーの外にあります。フォルダーの中のファイルだけ動かせます
plugin-file-not-agreed = { $path } が、同意したときのファイルと違います。もう一度「有効にする」を押してください
plugin-files-too-large = プラグインのファイルを渡せません: { $size } MiB を超えています
plugin-files-too-many = プラグインのファイルを渡せません: ファイルが多すぎます

## Texts of MATSU Editor: the call of a plugin, in the panel, the status bar and the outline
## $name: the name of the plugin; $jack: the event, or Command; $handler: the file of the handler

plugin-busy = プラグイン { $name }: ほかのプラグインかマクロが動いている間は動かせません
plugin-started = プラグイン { $name } の { $jack } ({ $handler }) を開始します
# The heading of what follows
plugin-call = プラグイン { $name } の { $jack } ({ $handler })
plugin-result-ended = 正常に終了しました
plugin-result-failed = エラーで終了しました
# $reason: how the process ended
plugin-result-died = プラグインのプロセスが終わりました ({ $reason })
# $message: why the plugin does not run, or how its call ended
plugin-message = プラグイン { $name }: { $message }
plugin-jack-message = プラグイン { $name }: { $jack }: { $message }
# $result: plugin-result-failed or plugin-result-died; $reason: the first line of the error
plugin-failed-because = プラグイン { $name }: { $result }: { $reason }
plugin-ended-early = プラグイン { $name }: 終わる前に中止しました
plugin-now-stopped = 失敗が続いたので、このプラグインを止めました。もう一度「有効にする」を押すと戻ります

## Texts of MATSU Editor: why a ZIP file of a plugin is not installed
## They stand after a line of settings-plugin-zip-not-installed or settings-plugin-zip-not-unpacked.
## $name: a path in the ZIP file

plugin-zip-not-zip = ZIPファイルとして読めません
plugin-zip-zip64 = ZIP64のZIPファイルは扱えません
plugin-zip-split = 複数に分かれたのZIPファイルは扱えません
plugin-zip-encrypted = 暗号化されたのZIPファイルは扱えません
plugin-zip-method = 圧縮方式に対応していないのZIPファイルは扱えません
plugin-zip-too-large = ZIPファイルが大きすぎます（{ $size } MiB まで）
plugin-zip-too-many-files = ZIPファイルの中のファイルが多すぎます（{ $count } 個まで）
# $size: for one file; $total: for all of them
plugin-zip-contents-too-large = ZIPファイルの中身が大きすぎます（1 ファイル { $size } MiB、全体で { $total } MiB まで）
plugin-zip-not-one-folder = ZIPファイルの一番上には、プラグインのフォルダー 1 つだけを置いてください
plugin-zip-bad-folder-name = プラグインのフォルダー名は{ $max }文字までで、. で始められません
plugin-zip-unsafe-path = 使えないパスがあります：{ $name }
plugin-zip-special-file = リンクやデバイスのファイルは含められません：{ $name }
plugin-zip-duplicate = 同じパスが 2 つあります：{ $name }
plugin-zip-corrupt = ZIPファイルの中身が壊れています：{ $name }
plugin-zip-cannot-write = 解凍に失敗しました（{ $reason }）
plugin-zip-id-characters = Plugin.IDに使用できない文字があります
