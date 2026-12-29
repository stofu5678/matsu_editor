### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示,
### ファイル内容比較, 履歴とお気に入りの管理 and ファイルツリー設定.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the numbers and the names in a text are values, and the names of Sakura are the names of MATSU
### Editor.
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

## アウトライン解析: the pane

# Its access keys are `(X)`
outline-button-settings = 設定(S)
outline-button-copy = コピー(C)
outline-check-ignore-blank = 空行を無視する(B)
outline-button-update = 更新
outline-button-close = 閉じる
outline-sort = 順序
outline-sort-default = デフォルト
outline-sort-default-desc = デフォルト(降順)
outline-sort-alphabetical = アルファベット順
outline-sort-alphabetical-desc = アルファベット(降順)
# The columns of a list. The column of the remarks shows no title.
outline-column-line = 行
outline-column-column = 桁
outline-column-text = テキスト
outline-column-function = 関数名

## アウトライン解析: the messages

# The jumps between the functions
outline-next-not-found = 前方(↓) に関数が見つかりません。
outline-prev-not-found = 後方(↑) に関数が見つかりません。
# $rule: the line of the rule file, $reason: what the regular expression engine says
outline-rule-regex-error =
    正規表現ルール
    { $rule }
    でエラーが発生しました。
    { $reason }

## アウトライン解析: the titles

outline-title-c = C 関数一覧
outline-title-cpp = C++ メソッドツリー
outline-title-java = Java メソッドツリー
outline-title-perl = Perl 関数一覧
outline-title-visual-basic = Visual Basic アウトライン
outline-title-text = テキスト トピックツリー
outline-title-wztxt = WZ階層付テキスト
outline-title-python = Python メソッドツリー
outline-title-plsql = PL/SQL 関数一覧
outline-title-cobol = COBOL アウトライン
outline-title-asm = アセンブラ アウトライン
outline-title-bookmark = ブックマーク
outline-title-rule-file = ルールファイル
outline-title-erlang = Erlang 関数一覧

## アウトライン解析: the words in the names of the items

# The names are split at `::` and `\`, so a word has none of `:`, `\`, `<` and `>` and no blank at its ends (tested in
# matsu-outline/src/words.rs). The code writes the `::` or the space before a word.
# What stands for a name: the place where a namespace or a class is defined, and what has no name
outline-name-def-pos = 定義位置
outline-name-unnamed = 無名
outline-name-undefined = 名称未定
# After the name of a class of Python
outline-name-python-class = クラス
outline-name-no-title = (無題)
# After the names in the trees of C++ and Java
outline-append-declare = (宣言)
outline-append-class = クラス
outline-append-struct = 構造体
outline-append-enum = 列挙体
outline-append-union = 共用体
outline-append-namespace = 名前空間
outline-append-interface = インターフェース
# The node of what is in no class
outline-append-global = グローバル

## アウトライン解析: the remarks

outline-remark-declaration = 宣言
outline-remark-function-declaration = 関数宣言
outline-remark-procedure-declaration = プロシージャ宣言
outline-remark-function = 関数
outline-remark-procedure = プロシージャ
outline-remark-package-specification = ■パッケージ仕様部
outline-remark-package-body = ■パッケージ本体部
outline-remark-label = ラベル
# Visual Basic: $kind is one of the kinds, $access one of the accesses after them
outline-vb-remark = { $kind }（{ $access }）
outline-vb-function = 関数
outline-vb-function-declaration = 関数宣言
outline-vb-procedure = プロシージャ
outline-vb-procedure-declaration = プロシージャ宣言
outline-vb-property-get = プロパティ 取得
outline-vb-property-get-declaration = プロパティ 取得宣言
outline-vb-property-let = プロパティ 設定
outline-vb-property-let-declaration = プロパティ 設定宣言
outline-vb-property-set = プロパティ 参照
outline-vb-property-set-declaration = プロパティ 参照宣言
outline-vb-constant = 定数
outline-vb-constant-declaration = 定数宣言
outline-vb-enum = 列挙型
outline-vb-enum-declaration = 列挙型宣言
outline-vb-type = ユーザ定義型
outline-vb-type-declaration = ユーザ定義型宣言
outline-vb-event = イベント
outline-vb-event-declaration = イベント宣言
outline-vb-private = プライベート
outline-vb-private-static = 静的 プライベート
outline-vb-friend = フレンド
outline-vb-friend-static = 静的 フレンド
outline-vb-public = パブリック
outline-vb-public-static = 静的 パブリック

## DIFF差分表示: the dialog

diff-title = DIFF差分表示
# $file: the name of the file of the window, with its marks
diff-own-file = 編集中のファイル: { $file }
diff-compare-with = 比較するファイル
diff-external-file = 外部ファイルを指定
diff-other-window = 他の編集中のファイル
diff-button-browse = 参照(R)...
diff-check-case = 大文字小文字の同一視(C)
diff-check-space = 空白無視(W)
diff-check-space-change = 空白変更無視(B)
diff-check-blank-lines = 空白行無視(L)
diff-check-tab-space = タブ空白変換(T)
diff-own-is = 編集中ファイルが...
diff-radio-new = 新ファイル(N)
diff-radio-old = 旧ファイル(D)
diff-jump = 次の差分(前の差分)へ移動時
diff-check-notify = 見つからないときにメッセージを表示(M)
diff-check-wrap = 先頭（末尾）から再検索する(Z)
diff-check-notify-none = DIFF差分がないときにメッセージを表示

## DIFF差分表示: the messages

# $reason: why, one of the texts below or an error
diff-failed =
    差分コマンド実行は失敗しました。

    { $reason }
diff-file-not-found =
    差分コマンド実行は失敗しました。

    比較するファイルが見つかりません。
diff-binary-file = DIFF差分を行おうとしたファイルはバイナリファイルです。
diff-no-difference = DIFF差分は見つかりませんでした。
diff-next-not-found = 前方(↓) に差分が見つかりません。
diff-prev-not-found = 後方(↑) に差分が見つかりません。

## ファイル内容比較

diff-compare-title = ファイル内容比較
diff-compare-list = 相手のファイル
diff-compare-check-tile = 左右に並べて表示(T)
diff-compare-no-difference = 異なる箇所は見つかりませんでした。
diff-compare-found-difference = 異なる箇所が見つかりました。

## 履歴とお気に入りの管理: the dialog

history-title = 履歴とお気に入りの管理
# The tabs
history-tab-files = ファイル
history-tab-folders = フォルダー
history-tab-except = ファイル・フォルダー除外
history-tab-search = 検索
history-tab-replace = 置換
history-tab-grep-file = GREPファイル
history-tab-grep-folder = GREPフォルダー
history-tab-command = コマンド
history-tab-cur-dir = カレントディレクトリ
history-column-favorite = お気に入り
# After the access key of an item that the menu does not show
history-hidden = (非表示)
history-button-add = 追加(I)
# Before the buttons that delete
history-delete = 削除:
history-button-all = すべて(A)
history-button-non-favorites = お気に入り以外(F)
history-button-missing = 存在しない項目(N)
history-button-selected = 選択項目(D)
history-button-close = 閉じる(C)
# The menu of a right click
history-menu-edit = 編集
history-menu-add = 新規追加
history-menu-add-except = 除外リストに追加
history-menu-delete-all = すべて削除
history-menu-delete-non-favorites = お気に入り以外削除
history-menu-delete-missing = 存在しない項目削除
history-menu-delete-selected = 選択項目削除
# The panel that asks for a text
history-add-title = 追加
history-add-message = 追加する文字列を入力してください。
history-edit-title = 編集
history-edit-message = 編集する文字列を入力してください。

## 履歴とお気に入りの管理: the messages

# One sentence for each tab that has the button, with the name of the tab
history-confirm-all-files =
    最近使ったファイルの履歴を削除します。
    よろしいですか？
    {""}
history-confirm-all-folders =
    最近使ったフォルダーの履歴を削除します。
    よろしいですか？
    {""}
history-confirm-all-except =
    最近使ったファイル・フォルダー除外の履歴を削除します。
    よろしいですか？
    {""}
history-confirm-all-search =
    最近使った検索の履歴を削除します。
    よろしいですか？
    {""}
history-confirm-all-replace =
    最近使った置換の履歴を削除します。
    よろしいですか？
    {""}
history-confirm-all-grep-file =
    最近使ったGREPファイルの履歴を削除します。
    よろしいですか？
    {""}
history-confirm-all-grep-folder =
    最近使ったGREPフォルダーの履歴を削除します。
    よろしいですか？
    {""}
history-confirm-all-command =
    最近使ったコマンドの履歴を削除します。
    よろしいですか？
    {""}
history-confirm-all-cur-dir =
    最近使ったカレントディレクトリの履歴を削除します。
    よろしいですか？
    {""}
history-confirm-non-favorites-files =
    最近使ったファイルの履歴のお気に入り以外を削除します。
    よろしいですか？
history-confirm-non-favorites-folders =
    最近使ったフォルダーの履歴のお気に入り以外を削除します。
    よろしいですか？
history-confirm-missing-files =
    最近使ったファイルの存在しないパスを削除します。
    よろしいですか？
history-confirm-missing-folders =
    最近使ったフォルダーの存在しないパスを削除します。
    よろしいですか？
history-confirm-missing-grep-folder =
    最近使ったGREPフォルダーの存在しないパスを削除します。
    よろしいですか？
history-confirm-missing-cur-dir =
    最近使ったカレントディレクトリの存在しないパスを削除します。
    よろしいですか？
# $lists: names of tabs, with history-separator between them
history-refreshed = 履歴({ $lists })が更新されたため編集中情報を破棄し再表示しました。
history-separator = 、
history-except-full = 除外リストがいっぱいで追加できませんでした。
# Before a file is opened in another encoding than the last time: $new and $old are names of encodings. The buttons are
# common-box-yes and common-box-no.
history-code-change-question =
    { $path }

    このファイルを文字コード { $new } で開こうとしていますが、前回は別の文字コード { $old } で開かれています。
    前回と同じ文字コードを使いますか？

    ・[はい(Y)]  ＝{ $old }
    ・[いいえ(N)]＝{ $new }
    {""}

## ファイルツリー設定: the dialog

# The access keys are `(&X)`, shown as `(X)`
filetree-title = ファイルツリー設定
# Where the items come from; with +ファイル when a project file is given
filetree-from-common = 設定: 共通設定
filetree-from-common-file = 設定: 共通設定+ファイル
filetree-from-type = 設定: タイプ別設定
filetree-from-type-file = 設定: タイプ別設定+ファイル
filetree-from-file = 設定: { $path }
filetree-check-load-ini = 各フォルダーの設定を読み込む(&I)
filetree-default-ini = デフォルト設定ファイル名(&J)
filetree-button-load = 読み込み(&V)
filetree-group-kind = 種類
filetree-radio-file = ファイル(&F)
filetree-radio-folder = フォルダー(&2)
filetree-path = パス(&T)
filetree-label = ラベル(&E)
filetree-file = ファイル(&K)
filetree-group-hide = 非表示属性
filetree-check-hidden = 隠しファイル(&W)
filetree-check-read-only = 読み取り専用(&Z)
filetree-check-system = システムファイル(&S)
filetree-button-delete = 削除(&4)
filetree-button-insert-above = 上⇒(&Q)
filetree-button-insert-below = 下⇒(&A)
filetree-button-update = 更新(&P)
filetree-button-add-files = ファイル挿入(&C)...
filetree-button-replace = パスの一括置換(&N)...
filetree-button-import = インポート(&M)
filetree-button-export = エクスポート(&Y)
filetree-button-cancel = キャンセル(&X)
filetree-button-help = ヘルプ(&H)
# The menu ▼: folders that go into the path
filetree-menu-root = INIルート(I)
filetree-menu-documents = マイ ドキュメント(Y)
filetree-menu-music = マイ ミュージック(M)
filetree-menu-videos = マイ ビデオ(V)
filetree-menu-desktop = デスクトップ(D)
filetree-menu-data = matsuデータ(A)
# A node of the current folder
filetree-current-folder = <カレントフォルダー>

## ファイルツリー設定: the messages

filetree-delete-question =
    選択している項目を下位項目ごと削除します。
    よろしいですか？
filetree-replace-title = 文字列を指定してください。
filetree-replace-from = 置換元パスを指定してください
filetree-replace-to = 置換先文字列を指定してください

## Texts of MATSU Editor

# アウトライン解析. The first is said by a screen reader for a pane without a title, the next two for the button ■ and for
# the column of the remarks, and the row for a line of a list ($text: the name of the item).
outline-pane-name = アウトライン
outline-remember-name = 位置と大きさを記憶する
outline-column-remark-name = 備考
outline-row-name = { $line }行 { $column }桁 { $text }
outline-analyzing = 解析中...
outline-huge-file = 巨大なファイルなので、アウトライン解析は使えません
outline-plugin-unavailable = このアウトラインのプラグインは、今は使えません（無効か、登録されていません）
outline-no-settings-folder = 設定ファイルの場所が分かりません
# The question before 継承情報を統一
outline-unify-question =
    現在の画面のドッキング配置情報をすべての共通設定・タイプ別設定にコピーして統一します。
    （現在開いている他画面の状態も統一します。）
    {""}
# DIFF差分表示. $what is a side of the comparison: `own-window`, `other-window` or `other-file`.
diff-still-scanning =
    { $what ->
        [own-window] このウィンドウのテキスト
        [other-window] 比較する相手のテキスト
       *[other-file] 比較する相手のファイル
    }はまだ改行位置を調べている途中なので、DIFF差分を行えません。調べ終わってからやり直してください。
# $size and $limit: numbers of megabytes
diff-too-big =
    { $what ->
        [own-window] このウィンドウのテキスト
        [other-window] 比較する相手のテキスト
       *[other-file] 比較する相手のファイル
    }が大きすぎる（{ $size } MB。上限は { $limit } MB）ので、DIFF差分を行えません。差分を求めるには両方のテキスト全体をメモリに読む必要があります。
# In the status bar
diff-text-changed = DIFFの間に文書が変わったので、差分を表示しなかった
# ファイル内容比較
diff-compare-own-file = ソースファイル: { $file }
diff-compare-list-name = 相手のファイル
diff-compare-scanning = まだ改行位置を調べている途中のウィンドウがあるので、比較できません。調べ終わってからやり直してください。
diff-compare-failed = 比較できなかった: { $reason }
# 履歴とお気に入りの管理. The names are said by a screen reader ($text: the item that the check box belongs to).
history-tabs-name = 対象
history-list-name = 一覧
history-favorite-name = お気に入り: { $text }
history-button-add-except = 除外リストに追加(X)
# ファイルツリー設定. The names are said by a screen reader.
filetree-default-ini-browse-name = デフォルト設定ファイル名を参照
filetree-path-browse-name = パスを参照
filetree-path-menu-name = パスに入れる
filetree-browse-title = 検索するフォルダーを選んでください
filetree-cannot-write =
    設定ファイルに書き込めませんでした。

    { $path }
filetree-too-many = 最大数({ $max })を超えたため切り捨てました
