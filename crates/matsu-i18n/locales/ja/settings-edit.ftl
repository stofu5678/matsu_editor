### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索,
### キー割り当て, 強調キーワード, 支援.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the names and numbers in a message are values, some buttons have no `...`, and the text about the
### detailed settings of the backup has a title.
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
###
### The access key of a label is the letter after the `&`: the dialog shows `(&F)` as `(F)`, and `&&` is an `&`.
###
### A sentence that has a field in it, such as a box for a number, is cut into pieces: `-before` is what stands before
### the field and `-after` what stands after it, both named after the field. Translate the pieces so that they read as
### one sentence together with the field. A piece that your language does not need is `{ "" }`.
###
### A text of more lines is written with each line on a line of its own. `{""}` at the end keeps the line break before
### it: the text ends with an empty line.

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = コピー
settings-edit-add-crlf-when-copy = 折り返し行に改行を付けてコピー(&C)
settings-edit-copy-and-disable-selection = コピーしたら選択解除(&R)
settings-edit-enable-no-select-copy = 選択なしでコピーを可能にする(&E)
settings-edit-enable-line-mode-paste = ラインモード貼り付けを可能にする(&L)
settings-edit-convert-eol-paste = 改行コードを変換して貼り付ける(&P)

settings-edit-group-drag-drop = ドラッグ && ドロップ
settings-edit-use-ole-drag-drop = ドラッグ && ドロップ編集する(&D)
settings-edit-use-ole-drop-source = ドロップ元にする(&S)

settings-edit-group-overwrite = 上書きモード
settings-edit-not-overwrite-crlf = 改行コードは上書きしない(&N)
settings-edit-overwrite-fix-mode = 文字幅に合わせてスペースを詰める(&F)
settings-edit-overwrite-box-delete = 矩形入力で選択範囲を削除する(&G)

settings-edit-group-clickable-url = クリッカブルURL
settings-edit-select-clicked-url = クリックで&URLを選択する

settings-edit-group-open-dialog-dir = ファイルダイアログの初期位置
settings-edit-open-dialog-dir-current = カレントフォルダー(&U)
settings-edit-open-dialog-dir-recent = 最近使ったフォルダー(&M)
settings-edit-open-dialog-dir-selected = 指定フォルダー(&F)
# The button beside the box of the folder
settings-edit-open-dialog-sel-dir-browse = ...
# The title of the dialog that the button opens
settings-edit-open-dialog-sel-dir-title = ファイルダイアログの指定フォルダーの選択

settings-edit-vista-style-file-dialog = Vistaスタイルのファイルダイアログ(&I)

settings-edit-group-other = その他
settings-edit-enable-ext-eol = 改行コードNEL, PS, LSを有効にする(&O)
settings-edit-box-select-lock = 矩形選択移動で選択をロックする(&B)

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = ファイルの排他制御
settings-file-share-mode = 排他制御(&H)
settings-file-share-mode-none = しない
settings-file-share-mode-deny-write = 上書きを禁止する
settings-file-share-mode-deny-read-write = 読み書きを禁止する
settings-file-check-file-time-stamp = 更新の監視(&W)
settings-file-autoload-delay = 自動読込時遅延(&A)
settings-file-uneditable-if-unwritable = 上書き禁止検出時は編集禁止にする(&N)

settings-file-group-save = ファイルの保存
settings-file-enable-unmodified-overwrite = 無変更でも上書きする(&S)
settings-file-auto-save = 自動的に保存する(&U)
settings-file-auto-save-interval-before = 間隔は(&I)
settings-file-auto-save-interval-after = 分ごと

settings-file-group-no-filter-save = 「名前を付けて保存」でファイルの種類が[ユーザー指定]のときのファイル一覧表示
settings-file-no-filter-save-new = 新規から保存時は全ファイル表示(&O)
settings-file-no-filter-save-file = 新規以外から保存時は全ファイル表示(&F)

settings-file-group-open = ファイルオープン
settings-file-drop-file-and-close = ファイルのドロップは「閉じて開く」にする(&L)
# Sakura has 「ドロップファイルは1つのみ有効」, but several can be dropped, and the first one is opened.
settings-file-drop-file-and-close-note = ←注：最初の1ファイルだけ開きます
settings-file-drop-file-num-max-before = ファイルのドロップは一度に&MAX
settings-file-drop-file-num-max-after = 個までとする
settings-file-restore-cur-position = ファイルを開いたときにカーソル位置を復元する(&C)
settings-file-restore-bookmarks = ファイルを開いたときにブックマークを復元する(&B)
settings-file-auto-mime-decode = ファイルを開いたときにMIMEエンコードされたヘッダーをデコードする(&D)
settings-file-query-if-code-change = 前回と異なる文字コードのとき問い合わせを行う(&Q)
settings-file-alert-if-file-not-exist = 開こうとしたファイルが存在しないとき警告する(&E)
settings-file-alert-if-large-file = 開こうとしたファイルが大きい場合に警告する(&T)
settings-file-alert-file-size-after = MBから

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = 長いパスの省略表示(&L)
settings-file-name-short-path-max-width = 文字数(&N)
settings-file-name-group-list = ファイル名の簡易表示(&I)
# The headings of the list, and the labels of the boxes under it
settings-file-name-list-from-title = 置換前
settings-file-name-list-to-title = 置換後
settings-file-name-list-from = 置換前(&F)
settings-file-name-list-to = 置換後(&R)
# What is said when the list is full
settings-file-name-list-full = これ以上登録できません。

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = バックアップの作成
settings-backup-on = 保存時にバックアップを作成する(&K)
settings-backup-advanced = 詳細設定する(&A)
settings-backup-type-bak = 拡張子を .bakに変更したもの(1世代 &B)
settings-backup-type-numbered = 拡張子を連番(.b00～b98)に変更したもの(&G)
settings-backup-retain-ext = 元の拡張子を保存(&R)
settings-backup-generations = 保存する世代数(1-99 &N)
settings-backup-type-date = ファイル名の後ろに保存時の日付・時刻を付加したもの(&E)
settings-backup-type-previous-date = ファイル名の後ろに前回の保存時の日付・時刻を付加したもの(&U)
# The parts of the date and the time in the name
settings-backup-year = 西暦(&Y)
settings-backup-month = 月(&M)
settings-backup-day = 日(&D)
settings-backup-hour = 時(&H)
settings-backup-min = 分(&I)
settings-backup-sec = 秒(&S)
# What can be written in the box of the detailed settings. Only the words are translated, not `$x`, `*` and `%Y`.
settings-backup-advanced-help =
    詳細設定
    $x : x個上のフォルダー名(0-9)
    {"*"} : 拡張子

    %Y/%m/%d : 年月日 %y西暦(2桁)
    %H:%M:%S: 時分秒
    %% : '%'記号
settings-backup-advanced-type-now = 保存時の日付・時刻を使用
settings-backup-advanced-type-previous = 前回のファイル更新時の日付・時刻を使用
settings-backup-folder-on = 指定フォルダーに作成する(&P)
settings-backup-folder-removable = リムーバブルメディアのみ(&L)
settings-backup-folder = フォルダー名(&F)
# The button beside the box of the folder
settings-backup-folder-browse = &...
settings-backup-dust-box = バックアップファイルをごみ箱に放り込む(&X)
settings-backup-dialog = 作成前に確認する(&V)

## 書式 (the dialog IDD_PROP_FORMAT)

settings-format-group-date = 日付書式
settings-format-date-standard = 標準(&S)
settings-format-date-custom = カスタム(&C)
# Before the box of the format: only the access key
settings-format-date = &D:
settings-format-group-time = 時刻書式
settings-format-time-standard = 標準(&N)
settings-format-time-custom = カスタム(&U)
# As above
settings-format-time = &T:
settings-format-group-heading-marks = 見出し記号(&R)
settings-format-group-quote-string = 引用符(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = 検索／置換／Grep
settings-search-caret-text-for-search = カーソル位置の文字列をデフォルトの検索文字列にする(&C)
settings-search-inherit-key-other-view = 次・前検索で他のビューでの検索条件変更を引き継ぐ(&I)
settings-search-regexp-lib = 正規表現ライブラリ指定(&L)

settings-search-group-grep = Grep
settings-search-grep-exit-confirm = Grepモードで保存確認する(&V)
settings-search-grep-real-time = リアルタイムで表示する(&R)

settings-search-group-grep-tag-jump = Grep結果からのタグジャンプ
settings-search-gtjw-return = エンターキーでタグジャンプ(&E)
settings-search-gtjw-ldblclk = ダブルクリックでタグジャンプ(&W)

settings-search-group-tag-jump = タグジャンプ
settings-search-tag-jump-mode = タグファイルの検索(&T):
settings-search-tag-jump-mode-keyword = キーワード指定のタグファイル検索(&K):
# The choices of the two
settings-search-tag-jump-mode-first = 次のファイルを検索しない
settings-search-tag-jump-mode-hit = ヒットしたら次のファイルを検索しない
settings-search-tag-jump-mode-exact = 完全一致でヒットしたら次のファイルを検索しない
settings-search-tag-jump-mode-all = 次のファイルを検索する

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = 種別(&K)
settings-keys-functions = 機能(&F)
settings-keys-assigned = 機能に割り当てられているキー(&G)
# The keys of the keyboard
settings-keys-shift = &Shift
settings-keys-ctrl = &Ctrl
# Sakura has `A&Lt`, which is seen as "ALt" (a slip: its English resource has `A&lt`)
settings-keys-alt = A&lt
settings-keys-assign = 割当(&B)
settings-keys-release = 解除(&R)
settings-keys-import = インポート(&I)...
settings-keys-export = エクスポート(&X)...
settings-keys-keys = キー(&Y)
settings-keys-key-function = キーに割り当てられている機能
# In place of the function of a key that has none
settings-keys-unassigned = 未割当
settings-keys-wrong-format =
    キー設定ファイルの形式が違います。

    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

# Over the list of the sets
settings-keyword-set = セット名
settings-keyword-add-set = セット追加(&M)
settings-keyword-rename-set = 変更(&H)
settings-keyword-delete-set = セット削除(&R)...
settings-keyword-group-words = 強調キーワード(&K)
# How long a keyword can be, how many the set has, and how many more fit
settings-keyword-info = (最大 { $max } 文字, 登録数 { $count }, 空き { $free } 個)
settings-keyword-edit-word = 編集(&E)
settings-keyword-case = 英大文字小文字区別(&C)
settings-keyword-clean = 整理(&O)
settings-keyword-import = インポート(&I)...
settings-keyword-export = エクスポート(&X)...

# The messages
settings-keyword-sets-full =
    セットは{ $count }個までしか登録できません。
    {""}
settings-keyword-words-full =
    登録できるキーワード数が上限に達しています。
    {""}
settings-keyword-clean-question = 現在の設定では強調キーワードとして表示できないキーワードを削除しますか？
settings-keyword-import-full = キーワードの数が上限に達したため、いくつかのキーワードを追加できませんでした。
# `types` is a list with a line for each type
settings-keyword-delete-set-question =
    「{ $name }」のセットを削除します。
    よろしいですか？
    削除しようとするセットは、以下のファイルタイプに割り当てられています。
    削除したセットは無効になります。

    { $types }

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = 入力補完機能
# Before the three keys
settings-support-hokan-keys = 候補決定キー
settings-support-hokan-return = &Enter
settings-support-hokan-tab = &Tab
settings-support-hokan-right = →(&R)

settings-support-group-ext-help = 外部ヘルプの設定(&L)
# The buttons beside the boxes of the files have only an access key
settings-support-ext-help-ref = (&1)...
settings-support-group-ext-html-help = 外部HTMLヘルプの設定(&P)
settings-support-ext-html-help-ref = (&2)...
settings-support-html-help-single = ビューアを複数起動しない(&N)

settings-support-group-key-help = キーワードヘルプ
settings-support-font-button = フォント(&F)...

settings-support-group-migemo = migemo設定
settings-support-migemo-dll = DLL(&M)
settings-support-migemo-dll-ref = (&3)...
settings-support-migemo-dict = 辞書(&I)
settings-support-migemo-dict-ref = (&4)...
# The title of the dialog that the button opens
settings-support-migemo-dict-title = 辞書のフォルダーを選んでください

## Texts of MATSU Editor

# ファイル: the copies of the documents that are not saved, and the files that are not read as a whole. The size is
# in the box before the text.
settings-file-keep-unsaved = 保存していない文書を残し、次の起動で戻す(&K)
settings-file-keep-unsaved-no-ask = 終了のとき保存の確認をしない(&Z)
settings-file-huge-file-size-mb-after = MB以上のファイルは、範囲ごとに読んで開く(&H)

# バックアップ: the title of the dialog that chooses the folder
settings-backup-folder-title = バックアップを作成するフォルダーの選択

# キー割り当て: the titles and the buttons of the file dialogs, and why the assignment of a key does nothing
settings-keys-import-title = キー割り当てのインポート
settings-keys-import-button = インポート
settings-keys-export-title = キー割り当てのエクスポート
settings-keys-export-button = 保存
settings-keys-unusable-mouse = MATSU Editor は、この操作をキー割り当てから引きません。
settings-keys-unusable-pc98 = PC-98 のキーボードにあるキーで、MATSU Editor では押せません。

# 強調キーワード: the two boxes, the titles and the button of the file dialogs, and a message
settings-keyword-name = セット名の入力(&N)
settings-keyword-word = キーワードの入力(&W)
settings-keyword-import-title = キーワードのインポート
settings-keyword-export-title = キーワードのエクスポート
settings-keyword-export-button = 保存
settings-keyword-changed-elsewhere =
    強調キーワードのセットが、このダイアログを開いたあとに別の場所で変更されたため、セットは保存しませんでした。
    ダイアログを開き直してください。

# 支援: the titles of the file dialogs
settings-support-ext-help-title = 外部ヘルプファイルの選択
settings-support-ext-html-help-title = 外部HTMLヘルプファイルの選択
settings-support-migemo-dll-title = Migemoライブラリの選択

# Read aloud by a screen reader, not drawn: the names of boxes and buttons whose label does not tell what they are for
settings-edit-open-dialog-sel-dir-name = 指定フォルダー
settings-edit-open-dialog-sel-dir-browse-name = 指定フォルダーを参照
settings-file-alert-file-size-name = 警告するファイルの大きさ（MB）
settings-file-huge-file-size-mb-name = 範囲ごとに読むファイルの大きさ（MB）
settings-file-name-list-name = ファイル名の簡易表示
settings-backup-file-name = 詳細設定の書式
settings-backup-folder-browse-name = バックアップフォルダーを参照
settings-format-heading-marks-name = 見出し記号
settings-format-quote-string-name = 引用符
settings-support-ext-help-name = 外部ヘルプの設定
settings-support-ext-help-ref-name = 外部ヘルプの設定を参照
settings-support-ext-html-help-name = 外部HTMLヘルプの設定
settings-support-ext-html-help-ref-name = 外部HTMLヘルプの設定を参照
settings-support-migemo-dll-ref-name = DLLを参照
settings-support-migemo-dict-ref-name = 辞書を参照
