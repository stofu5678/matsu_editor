### The texts of these pages of the common settings: 全般, ウィンドウ, メインメニュー, ツールバー, タブバー,
### ステータスバー, カスタムメニュー.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the name of the editor.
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

## 全般 (the dialog IDD_PROP_GENERAL)

settings-general-group-cursor = カーソル
settings-general-free-caret = フリーカーソル(&F)
settings-general-stops-both-ends-word =
    単語単位で移動するときに
    単語の両端に止まる(&B)
settings-general-stops-both-ends-paragraph =
    段落単位で移動するときに
    段落の両端に止まる(&P)
settings-general-no-move-activate-by-mouse =
    マウスクリックでのアクティブ化では
    カーソルを移動しない(&O)

settings-general-group-caret-type = カーソル形状
settings-general-caret-type-windows = &Windows風
settings-general-caret-type-dos = MS-&DOS風

settings-general-group-tray = タスクトレイ
settings-general-use-tray-icon = タスクトレイを使う(&T)
settings-general-stay-task-tray = タスクトレイに常駐(&R)
settings-general-tray-menu-hot-key = 左クリックメニューのショートカットキー(&K)
settings-general-close-all-confirm =
    同時に複数の編集用ウィンドウを
    閉じるとき確認(&U)
settings-general-exit-confirm =
    マツエディタの全終了で編集用
    ウィンドウを閉じるとき確認(&V)

settings-general-group-scroll = スクロール
# The number of the lines that the text scrolls by while a key is held down
settings-general-repeated-scroll-lines = 行数(&N)
settings-general-repeated-scroll-smooth = 少し滑らかにする(&S)
settings-general-wheel-page-scroll =
    組み合わせてホイール操作した時
    ページスクロールする(&J)
settings-general-wheel-hscroll =
    組み合わせてホイール操作した時
    横スクロールする(&H)
settings-general-mem-dc = 画面キャッシュを使う(&G)

# What is held down while the wheel is turned: the choices of the two labels with the wheel
settings-general-wheel-none = 組み合わせなし
settings-general-wheel-middle-button = マウス中ボタン
settings-general-wheel-side-button-1 = マウスサイドボタン1
settings-general-wheel-side-button-2 = マウスサイドボタン2
settings-general-wheel-control-key = CONTROLキー
settings-general-wheel-shift-key = SHIFTキー

settings-general-group-history = 履歴
settings-general-max-mru-file = ファイルの履歴&MAX
settings-general-clear-mru-file = 履歴をクリア(&C)...
settings-general-max-mru-folder = フォルダーの履歴MA&X
settings-general-clear-mru-folder = 履歴をクリア(&L)...

# The questions of the two buttons (OK and キャンセル), and what is said afterwards
settings-general-clear-mru-file-question =
    最近使ったファイルの履歴を削除します。
    よろしいですか？
    {""}
settings-general-clear-mru-file-done =
    最近使ったファイルの履歴を削除しました。
    {""}
settings-general-clear-mru-folder-question =
    最近使ったフォルダーの履歴を削除します。
    よろしいですか？
    {""}
settings-general-clear-mru-folder-done =
    最近使ったフォルダーの履歴を削除しました。
    {""}

## ウィンドウ (the dialog IDD_PROP_WIN)

settings-window-group-basic = 基本設定
settings-window-disp-toolbar = ツールバー表示(&T)
settings-window-disp-funckey-wnd = ファンクションキー表示(&K)
settings-window-disp-status-bar = ステータスバー表示(&S)
settings-window-scroll-bar-horz = 水平スクロールバー(&R)
settings-window-dark-mode = ダークモード(&D)
# A note: whether the tab bar is shown is chosen on the page タブバー (settings-page-tab)
settings-window-tab-bar-note =
    タブバー表示は
    {"["}タブバー]タブにあります
settings-window-menu-icon = アイコン付きメニュー(&I)
settings-window-win-size = 位置と大きさの設定(&W)...

settings-window-group-ruler = ルーラー / 行番号
settings-window-ruler-height = ルーラーの高さ(&E)
settings-window-ruler-bottom-space = ルーラーとテキストの隙間(&P)
settings-window-line-number-right-space = 行番号とテキストの隙間(&L)

settings-window-group-splitter = 分割ウィンドウ
settings-window-splitter-v-scroll = 垂直スクロールの同期をとる(&V)
settings-window-splitter-h-scroll = 水平スクロールの同期をとる(&H)

settings-window-group-funckey = ファンクションキー
settings-window-funckey-place-top = 上(&O)
settings-window-funckey-place-bottom = 下(&B)
settings-window-funckey-group-num = グループボタン数(&G)

settings-window-group-language = 言語
# The language of these texts, by its own name: the only choice so far
settings-window-language-name = 日本語

settings-window-group-title-bar = タイトルバー
settings-window-win-caption-active = アクティブ時(&1)
settings-window-win-caption-inactive = 非アクティブ時(&2)

## メインメニュー (the dialog IDD_PROP_MAINMENU)

# The titles of the kinds of functions, the list of functions and the tree of the menu
settings-main-menu-kind = 種別(&K)
settings-main-menu-functions = 機能(&F)
settings-main-menu-tree = メニュー(&M)
settings-main-menu-parentheses = アクセスキーを必ず( )付で表示(&P)

# The buttons between the lists. -node is for a new submenu; -above, -below and -add put the chosen function before
# the selected row, after it, and at the end; -expand and -collapse are for the whole tree.
settings-main-menu-delete = 削除(&D)
settings-main-menu-node = ＋(&N)
settings-main-menu-separator = ---(&S)
settings-main-menu-above = 上⇒(&Q)
settings-main-menu-below = 下⇒(&A)
settings-main-menu-add = >>(&B)
settings-main-menu-up = ↑(&U)
settings-main-menu-down = ↓(&O)
settings-main-menu-right = →(&R)
settings-main-menu-left = ←(&L)
settings-main-menu-expand = 全開(&H)
settings-main-menu-collapse = 全閉(&Z)

settings-main-menu-import = インポート(&I)...
settings-main-menu-export = エクスポート(&X)...
settings-main-menu-check = 検査(&T)
settings-main-menu-clear = クリア(&C)
settings-main-menu-initialize = 初期設定(&E)

# The line that stands for a separator in the tree
settings-main-menu-separator-row = ――――――――――

# The questions of the buttons (OK and キャンセル)
settings-main-menu-clear-question =
    メニューの設定をクリアします。
    よろしいですか？
settings-main-menu-initialize-question =
    メニューの設定を初期状態に戻します。
    よろしいですか？
settings-main-menu-delete-question =
    選択している項目を下位項目ごと削除します。
    よろしいですか？

# What 検査 found: one line for each problem, or that there is none
settings-main-menu-check-ok = 問題ありませんでした。
settings-main-menu-check-no-settings = 『共通設定』が有りません。
settings-main-menu-check-too-many-tops = トップレベルの項目数が多すぎます。
settings-main-menu-check-too-many-rows = 登録項目数が多すぎます。
settings-main-menu-check-duplicate-key = 重複したアクセスキーがあります。
settings-main-menu-check-no-key = 未設定のアクセスキーがあります。

settings-main-menu-wrong-format =
    メインメニュー設定ファイルの形式が違います。

    { $path }

## ツールバー (the dialog IDD_PROP_TOOLBAR)

# The titles of the kinds of functions, the list of functions and the list of the buttons of the toolbar
settings-toolbar-kind = 種別(&K)
settings-toolbar-functions = 機能(&F)
settings-toolbar-buttons = ツールバー(&T)
settings-toolbar-flat = フラットなボタン(&L)

# The buttons between the lists. -insert puts the chosen function before the selected row, -add at the end, and -wrap
# puts in a line break of the toolbar.
settings-toolbar-delete = 削除(&D)
settings-toolbar-separator = ---(&S)
settings-toolbar-insert = →(&A)
settings-toolbar-add = >>(&B)
settings-toolbar-up = ↑(&U)
settings-toolbar-down = ↓(&O)
settings-toolbar-wrap = 折返(&W)

# The rows of the list of buttons that are not a function: a separator, a line break, and a button that MATSU Editor does
# not know
settings-toolbar-separator-row = ───────────
settings-toolbar-wrap-row = ――ツールバー折返――
settings-toolbar-unknown-row = ────不　明────

## タブバー (the dialog IDD_PROP_TAB)

settings-tab-bar = タブバーを表示する(&D)

settings-tab-group-mode = 動作モード
settings-tab-grouped = ウィンドウをまとめてグループ化する(&B)
settings-tab-retain-empty = 最後のファイルを閉じたとき(無題)文書を残す(&R)
settings-tab-close-one-win = ウィンドウの閉じるボタンは現在のファイルのみ閉じる(&C)
settings-tab-open-new-win = 外部から起動するときは新しいウインドウで開く(&O)

settings-tab-group-appearance = タブの外観
settings-tab-icon = アイコン表示(&I)
settings-tab-same-width = 等幅(&E)
settings-tab-disp-close = 閉じるボタン(&X)
settings-tab-disp-close-none = なし
settings-tab-disp-close-always = 常に表示
settings-tab-disp-close-auto = 自動表示
settings-tab-font = フォント(&F)...
settings-tab-sort-list = タブ一覧をソートする(&S)
settings-tab-multi-line = 多段(&M)
settings-tab-position = 表示位置(&P)
settings-tab-position-top = 上
settings-tab-position-bottom = 下
settings-tab-caption = タイトル(&T)

settings-tab-group-others = その他
settings-tab-change-by-wheel = マウスホイールでタブ切替(&W)

## ステータスバー (the dialog IDD_PROP_STATUSBAR)

settings-status-bar-group-char-code = 表示文字コードの指定
settings-status-bar-disp-unicode-in-sjis = SJIS, Latin1等で文字コード値をUnicodeで表示する(&S)
settings-status-bar-disp-unicode-in-jis = JISで文字コード値をUnicodeで表示する(&J)
settings-status-bar-disp-unicode-in-euc = EUCで文字コード値をUnicodeで表示する(&E)
settings-status-bar-disp-utf8-codepoint = UTF-8およびCESU-8をコードポイントで表示する(&8)
settings-status-bar-disp-sp-codepoint = サロゲートペアをコードポイントで表示する(&P)

settings-status-bar-group-char-count = 表示文字数の指定
settings-status-bar-disp-sel-count-by-byte = 選択文字数を文字単位ではなくバイト単位で表示する(&B)　※高負荷のため非推奨
settings-status-bar-disp-col-by-char = 現在桁をルーラー単位ではなく文字単位で表示する(&C)

## カスタムメニュー (the dialog IDD_PROP_CUSTMENU)

# The titles of the kinds of functions, the list of functions, the menu that is edited and the list of its items
settings-custom-menu-kind = 種別(&K)
settings-custom-menu-functions = 機能(&F)
settings-custom-menu-menu = 選択(&C)
settings-custom-menu-items = メニュー(&M)
settings-custom-menu-name = メニュー名(&N)
# The button that takes the name from the box
settings-custom-menu-set-name = 設定(&R)
settings-custom-menu-submenu = サブメニューとして表示(&S)

# The buttons between the lists. -insert puts the chosen function before the selected item, -add at the end.
settings-custom-menu-delete = 削除(&D)
settings-custom-menu-separator = ---(&S)
settings-custom-menu-insert = →(&A)
settings-custom-menu-add = >>(&B)
settings-custom-menu-up = ↑(&U)
settings-custom-menu-down = ↓(&O)

settings-custom-menu-import = インポート(&I)...
settings-custom-menu-export = エクスポート(&X)...

# The line that stands for a separator in the list
settings-custom-menu-separator-row = ─────────────

settings-custom-menu-wrong-format =
    カスタムメニュー設定ファイルの形式が違います。

    { $path }

## Texts of MATSU Editor

# Of the page メインメニュー: the box with the name of a node and the box with the access key of a row, each with the
# button that takes the text from the box
settings-main-menu-name = ノード名(&V)
settings-main-menu-set-name = 設定(&J)
settings-main-menu-key = アクセスキー(&Y)
settings-main-menu-set-key = 設定(&G)
# A row with a command that MATSU Editor does not know, and what the file has for it
settings-main-menu-unknown-row = （不明）{ $text }
# The dialog that chooses the file to import, and its button
settings-main-menu-import-title = メインメニュー設定のインポート
settings-main-menu-import-choose = インポート

# Of the page タブバー: why OK does nothing. Also in the status bar, when the function that shows the tab bar is refused
settings-tab-blocked = ファイルの読み込み中は、タブの表示を切り替えられない

# Of the page カスタムメニュー: as those of the main menu
settings-custom-menu-key = アクセスキー(&Y)
settings-custom-menu-set-key = 設定(&G)
settings-custom-menu-unknown-row = （不明）{ $text }
settings-custom-menu-import-title = カスタムメニュー設定のインポート
settings-custom-menu-import-choose = インポート
