### What MATSU Editor writes by itself into `matsu.ini` and into documents: default names and formats.
###
### These texts are compared with what is in the settings file: when the language changes, a value that is still the
### default of the old language becomes the one of the new language (`settings/language_defaults.rs` in `matsu-config`).
### A text that is changed here is a value of the user in every file that was written before.
###
### The texts are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 0a3554f28f356a86747349e20652bb4a3ff25c23), the string table of sakura_core/sakura_rc.rc, and were
### changed: "MATSU's own" marks the texts that Sakura does not have.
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

## The words in the titles of the windows and the tabs. The code puts them into the format, so none may have a `$`.

defaults-title-output = アウトプット
defaults-title-modified = (更新)
defaults-title-view-mode = (ビューモード)
defaults-title-read-only = (上書き禁止)
defaults-title-recording = 【キーマクロの記録中】
defaults-title-tab-grep = 【Grep】
defaults-title-tab-output = 【アウトプット】

## The formats of the date and the time, in the letters of `GetDateFormat` and `GetTimeFormat` of Windows

defaults-date-format = yyyy'年'M'月'd'日('dddd')'
defaults-time-format = tthh'時'mm'分'ss'秒'

## What stands for the folders in 「ファイル名表示」

defaults-folder-desktop = デスクトップ\
defaults-folder-documents = マイドキュメント\
defaults-folder-cache = IEキャッシュ\
defaults-folder-temp = TEMP\
defaults-folder-shared-desktop = 共有デスクトップ\
defaults-folder-shared-documents = 共有ドキュメント\
defaults-folder-app-data = アプリデータ\

## The print settings, the document types, the backup and the dictionaries of the keyword help

defaults-print-setting = 印刷設定 { $number }
defaults-type-basic = 基本
defaults-type-text = テキスト
defaults-type-assembler = アセンブラ
defaults-type-batch = MS-DOSバッチファイル
defaults-type-rich-text = リッチテキスト
defaults-type-ini = 設定ファイル
defaults-type-numbered = 設定{ $number }
defaults-backup-recycle-bin = (ゴミ箱)
defaults-dictionary-not-found = 【辞書ファイルが見つかりません】
defaults-menu-new-node = 編集してください

## MATSU's own: a document type and the submenus of the main menu

defaults-type-shell = シェルスクリプト
defaults-menu-oneliner = ワンライナー
defaults-menu-ai = 生成 AI
defaults-menu-ai-plain = そのまま送る

## MATSU's own: the names in a date and a time, which Sakura Editor asks Windows for. The first letter of the last two
## stands for them where the format has one `t`.

defaults-weekday-sunday = 日曜日
defaults-weekday-monday = 月曜日
defaults-weekday-tuesday = 火曜日
defaults-weekday-wednesday = 水曜日
defaults-weekday-thursday = 木曜日
defaults-weekday-friday = 金曜日
defaults-weekday-saturday = 土曜日
defaults-weekday-short-sunday = 日
defaults-weekday-short-monday = 月
defaults-weekday-short-tuesday = 火
defaults-weekday-short-wednesday = 水
defaults-weekday-short-thursday = 木
defaults-weekday-short-friday = 金
defaults-weekday-short-saturday = 土
defaults-month-january = 1月
defaults-month-february = 2月
defaults-month-march = 3月
defaults-month-april = 4月
defaults-month-may = 5月
defaults-month-june = 6月
defaults-month-july = 7月
defaults-month-august = 8月
defaults-month-september = 9月
defaults-month-october = 10月
defaults-month-november = 11月
defaults-month-december = 12月
defaults-month-short-january = 1月
defaults-month-short-february = 2月
defaults-month-short-march = 3月
defaults-month-short-april = 4月
defaults-month-short-may = 5月
defaults-month-short-june = 6月
defaults-month-short-july = 7月
defaults-month-short-august = 8月
defaults-month-short-september = 9月
defaults-month-short-october = 10月
defaults-month-short-november = 11月
defaults-month-short-december = 12月
defaults-time-am = 午前
defaults-time-pm = 午後
