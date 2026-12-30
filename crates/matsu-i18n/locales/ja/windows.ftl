### The texts of these dialogs: the page setup of printing and the print preview, the fonts, the position and size of the
### window, the control codes, the help, the version, the list of the document types, the profile manager.
###
### Those outside of "Texts of MATSU Editor" are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), the dialogs and the string table of sakura_core/sakura_rc.rc, and
### were changed: the access keys are written `(X)` or `(&X)` after the text.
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

## The dialog 印刷ページ設定

windows-print-title = 印刷ページ設定
# The labels before the lists and the numbers stand in a column that is 104 px wide
windows-print-setting = ページ設定(1)
windows-print-rename = 設定名変更(2)...
windows-print-font-han = 半角フォント(F)
windows-print-font-zen = 全角フォント(K)
windows-print-font-height = フォント高(P)
windows-print-line-spacing = 行送り(S)
# How many columns of text a page has, and the space between them
windows-print-columns = 段数(C)
windows-print-column-space = 段の隙間(E)
windows-print-paper = 用紙サイズ(Z)
windows-print-orientation = 用紙の向き
windows-print-portrait = 縦(I)
windows-print-landscape = 横(A)
# The four margins: the first label names the group too
windows-print-margin-top = 余白／上(T)
windows-print-margin-bottom = 下(B)
windows-print-margin-left = 左(L)
windows-print-margin-right = 右(R)
windows-print-settings = 設定
windows-print-line-number = 行番号を印刷(N)
windows-print-word-wrap = 英文ワードラップ(W)
windows-print-kinsoku-head = 行頭禁則
windows-print-kinsoku-ret = 改行ぶら下げ
windows-print-kinsoku-tail = 行末禁則
windows-print-kinsoku-kuto = 句読点ぶら下げ
windows-print-chars-per-line = 行あたりの文字数：
windows-print-lines = 縦方向の行数：
windows-print-color = カラー印刷(V)
windows-print-header = ヘッダー(U)
windows-print-footer = フッター(D)
# Whether the header (the footer) has a font of its own, and the button that chooses it
windows-print-use-font = 使用
windows-print-font = フォント
windows-print-rename-title = 設定名の変更
windows-print-rename-message = 設定の名称を入力してください。

## The print preview

# The code adds the access key to the texts of the buttons
windows-preview-print = 印刷
windows-preview-prev = 前
windows-preview-next = 次
windows-preview-zoom-out = 縮小
windows-preview-zoom-in = 拡大
windows-preview-printer = プリンター
windows-preview-page-setup = ページ設定
windows-preview-help = ヘルプ
windows-preview-close = 戻る
windows-preview-page = { $page }/{ $pages }頁
windows-preview-portrait = 縦
windows-preview-landscape = 横
windows-preview-no-pages = 印刷するページがありません。

## The dialog 位置と大きさの設定

windows-size-title = ウィンドウの位置と大きさ
windows-size-group-position = 起動時の位置
windows-size-position-default = 指定しない(&D)
windows-size-position-save = 継承する(&I)
windows-size-position-set = 直接指定(&S)
# The four labels before the boxes: 72 px wide
windows-size-x = X座標(&X)
windows-size-y = Y座標(&Y)
windows-size-group-size = 大きさ
windows-size-size-default = 指定しない(&E)
windows-size-size-save = 継承する(&N)
windows-size-size-set = 直接指定(&T)
windows-size-width = 幅(&W)
windows-size-height = 高さ(&G)
windows-size-kind-normal = 普通
windows-size-kind-maximized = 最大化
windows-size-kind-minimized = (最小化)
windows-size-close = 閉じる(&C)
windows-size-help = ヘルプ(&H)

## The dialog of コントロールコード入力

windows-ctrl-code-title = コントロールコード
# The titles of the columns. The second one (`^[`) is 40 px wide
windows-ctrl-code-code = コード
windows-ctrl-code-symbol = 表記
windows-ctrl-code-name = 名前
windows-ctrl-code-description = 説明
# What each code is: 180 px
windows-ctrl-code-00 = 空文字
windows-ctrl-code-01 = ヘッダー開始
windows-ctrl-code-02 = テキスト開始
windows-ctrl-code-03 = テキスト終了
windows-ctrl-code-04 = 転送終了
windows-ctrl-code-05 = 照会
windows-ctrl-code-06 = 受信OK
windows-ctrl-code-07 = 警告(ベル)
windows-ctrl-code-08 = 後退
windows-ctrl-code-09 = タブ
windows-ctrl-code-0a = 改行
windows-ctrl-code-0b = 垂直タブ
windows-ctrl-code-0c = 改ページ
windows-ctrl-code-0d = 復帰
windows-ctrl-code-0e = シフトアウト
windows-ctrl-code-0f = シフトイン
windows-ctrl-code-10 = データリンクエスケープ
windows-ctrl-code-11 = 装置制御1
windows-ctrl-code-12 = 装置制御2
windows-ctrl-code-13 = 装置制御3
windows-ctrl-code-14 = 装置制御4
windows-ctrl-code-15 = 受信失敗
windows-ctrl-code-16 = 同期
windows-ctrl-code-17 = 転送ブロック終了
windows-ctrl-code-18 = キャンセル
windows-ctrl-code-19 = メディア終了
windows-ctrl-code-1a = 置換
windows-ctrl-code-1b = エスケープ
# Sakura has 「フォーム区切」, a slip: FS is the file separator (its own comment in CDlgCtrlCode.cpp says so).
windows-ctrl-code-1c = ファイル区切
windows-ctrl-code-1d = グループ区切
windows-ctrl-code-1e = レコード区切
windows-ctrl-code-1f = ユニット区切
windows-ctrl-code-7f = 削除

## The help functions and the completion

# The questions before 支援 of the common settings opens
windows-help-ext-not-set =
    外部ヘルプ１が設定されていません。
    今すぐ設定しますか?
windows-help-ext-html-not-set =
    外部HTMLヘルプが設定されていません。
    今すぐ設定しますか?
windows-completion-none = 補完対象がありません

## The list of the document types

windows-type-list-title = タイプ別設定一覧
windows-type-list-choose = 下からタイプを選択してください:
# The buttons at the right: 116 px
windows-type-list-settings = 設定変更(S)...
windows-type-list-apply = 一時適用(R)
windows-type-list-import = インポート(I)...
windows-type-list-export = エクスポート(E)...
windows-type-list-reset = 初期化(N)
windows-type-list-copy = 複製(C)
windows-type-list-add = 追加(A)
windows-type-list-delete = 削除(D)
windows-type-list-ask-delete = { $name } を削除します。 よろしいですか？
windows-type-list-ask-reset = { $name } を初期化します。 よろしいですか？
windows-type-list-was-reset = { $name } を初期化しました。
# The two check boxes under the list
windows-assoc-menu = 右クリックメニューに追加
windows-assoc-default = ダブルクリックで開く
# Asked before the first change, on Windows
windows-assoc-ask-windows =
    Windowsの関連付け設定を変更しようとしています。
    この操作は同じ設定を利用する他のソフトにも影響を与える可能性があります。
    実施しますか？
# $reason comes from the system
windows-assoc-failed =
    関連付けに失敗しました
    { $reason }
windows-assoc-remove-failed =
    関連付け解除に失敗しました
    { $reason }

## The question before a document type is imported

windows-import-title = インポート確認
# Where the type goes: a new one, or the selected one (its name follows)
windows-import-to = 読込先:
windows-import-add = 新規追加(A)
windows-import-type-name = 新タイプ名: { $name }
# Where the colors come from
windows-import-color = 色選択(C):
windows-import-color-as-is = --そのままインポート--
windows-import-ask = 上記条件でインポートします。よろしいですか？
windows-import-not-a-type-file =
    不正な形式です。
    インポートを中止します
# $version is a version of MATSU Editor, $structure the number of the format of its settings
windows-import-other-version =
    エクスポートした MATSU Editor({ $version }/{ $structure }) とバージョンが異なります。

    インポートしてもよろしいですか？
windows-import-done =
    ファイルをインポートしました。

    { $path }

## The profile manager

windows-profile-title = プロファイルマネージャ
# Makes the chosen profile the default one when 起動 is pressed
windows-profile-default-start = デフォルト設定にして起動(E)
windows-profile-start = 起動(S)
windows-profile-close = 閉じる(X)
# The buttons at the right: 140 px with their frame
windows-profile-create = 新規作成(N)
windows-profile-rename = 名前変更(R)
windows-profile-delete = 削除(D)
windows-profile-set-default = デフォルト設定(F)
windows-profile-clear-default = デフォルト解除(C)
windows-profile-create-title = 新規プロファイル名
windows-profile-create-message = プロファイル名を入力してください
windows-profile-rename-title = プロファイル名の変更
windows-profile-rename-message = プロファイル名を入力してください
windows-profile-cannot-write = プロファイル設定の書き込みに失敗しました。
windows-profile-invalid-char = 利用できない文字が含まれています。
windows-profile-already = すでに同じ名前のプロファイルがあります。
windows-profile-file-in-the-way = 同名のファイルがあるため作成できません。
windows-profile-cannot-rename =
    名前の変更に失敗しました。
    プロファイルは利用中の可能性があります。

## Texts of MATSU Editor

# Read aloud by a screen reader, not drawn: the numbers of 印刷ページ設定, the six boxes of its header and footer, the
# box of the kind of window, the lists
windows-print-name-font-height = フォント高
windows-print-name-line-spacing = 行送り
windows-print-name-columns = 段数
windows-print-name-column-space = 段の隙間
windows-print-name-margin-top = 余白／上
windows-print-name-margin-bottom = 余白／下
windows-print-name-margin-left = 余白／左
windows-print-name-margin-right = 余白／右
windows-print-name-header-left = ヘッダー左
windows-print-name-header-center = ヘッダー中央
windows-print-name-header-right = ヘッダー右
windows-print-name-footer-left = フッター左
windows-print-name-footer-center = フッター中央
windows-print-name-footer-right = フッター右
windows-size-name-kind = 起動時の大きさ
windows-completion-name = 入力補完
windows-type-list-name = タイプ
windows-type-list-name-choose = 下からタイプを選択してください
windows-import-name-color = 色選択
windows-profile-name-list = プロファイル一覧
# A row of the list: the profile that starts when none is named
windows-profile-name-default = { $name }、デフォルト
# What became of a print, in the status bar or in the bar of the preview
windows-print-done = 印刷しました
windows-print-cancelled = 印刷を取り消しました
windows-print-no-window = 印刷するウィンドウを取得できません
windows-preview-wait = ページの割り付けが終わるまでお待ちください。
windows-preview-laying-out = 割り付け中... { $percent } %
# The font dialog of macOS and Linux
windows-font-title = フォント
windows-font-family = フォント名:
windows-font-style = スタイル:
windows-font-size = サイズ:
windows-font-sample = サンプル
windows-font-name-family = フォント名
windows-font-name-style = スタイル
windows-font-name-size = サイズ
windows-font-regular = 標準
windows-font-italic = 斜体
windows-font-bold = 太字
windows-font-bold-italic = 太字 斜体
# The version dialog
windows-about-title = バージョン情報
windows-about-copy = コピー
# The word between the two licenses in $license
windows-about-or = or
# $license is `MIT or Apache-2.0`
windows-about-description =
    ライセンスは { $license } です
    マツエディタ(MATSU Editor)はサクラエディタ(SAKURA Editor)を元にRustで再実装したテキストエディタです
    サクラエディタの設計を元に一部独自仕様になっています
    コードの一部はzlib Licenseの元で移植しています
    Windows、Mac、Linuxのマルチプラットフォームに対応しています
# The status bar, after the help was opened. $key is Ctrl+F, or Command+F on macOS
windows-help-search-in-page = ヘルプ全体を 1 ページで開きました。ブラウザーの検索（{ $key }）で探してください
windows-help-no-keyword-lookup = この環境ではヘルプをキーワードで検索できないため、ファイルを開きました
# The list of the document types
windows-type-list-thirty = タイプを 30 個にはできません。設定ファイルの nTypesCount=30 は 36 個として読むためです。
# $reason comes from the system
windows-type-list-cannot-write =
    設定ファイルに書けませんでした。

    { $reason }
windows-type-list-import-title = タイプ別設定のインポート
windows-type-list-import-button = インポート
windows-type-list-export-title = タイプ別設定のエクスポート
windows-type-list-export-button = 保存
windows-type-list-export-gone = エクスポートするタイプが無くなりました。
windows-import-gone = インポート先、または色の取り込み元のタイプが無くなりました。
# The file associations: asked before the first change, on Linux and on macOS
windows-assoc-ask-linux =
    ファイルの関連付け設定（mimeapps.list）を変更しようとしています。
    設定は MIME の種類ごとなので、同じ種類の他の拡張子や、他のソフトにも影響する可能性があります。
    実施しますか？
windows-assoc-ask-mac =
    ファイルの関連付け設定（既定のアプリ）を変更しようとしています。
    設定は種類ごとなので、同じ種類の他の拡張子や、他のソフトにも影響する可能性があります。
    macOS が、変更の確認を求めることがあります。
    実施しますか？
# 「情報を見る」 and the others are the words of Finder in the language
windows-assoc-not-off-mac =
    macOS には、既定のアプリを外す操作がないため、ここでは外せません。
    別のアプリで開くようにするには、Finder でその拡張子のファイルを選び、「情報を見る」の「このアプリケーションで開く」でアプリを選んで、「すべてを変更…」を押してください。
windows-assoc-cannot-read =
    関連付けの状態を読めませんでした
    { $reason }
# $list is one or more extensions (`.c .h`). 「既定のアプリ」 is a page of the settings of Windows
windows-assoc-chosen = { $list } は、Windows の「既定のアプリ」で MATSU Editor が選ばれているため、このチェックによらず、ダブルクリックでは MATSU Editor が開きます。変えるには、Windows の設定の「アプリ」の「既定のアプリ」で、拡張子ごとに別のアプリを選んでください。
windows-assoc-overridden = { $list } は、Windows の「既定のアプリ」で別のアプリが選ばれているため、ダブルクリックではそのアプリが開きます。MATSU Editor で開くには、Windows の設定の「アプリ」の「既定のアプリ」で、拡張子ごとに MATSU Editor を選んでください。
windows-assoc-inactive = { $list } の種類は書きましたが、update-mime-database が見つからないため、まだ有効ではありません。shared-mime-info を入れてから、もう一度押してください。
# A line of the lists below: $type is a type of the system, such as `public.plain-text` or `text/plain`
windows-assoc-no-default-app = { $type }: 既定のアプリなし
windows-assoc-other-apps =
    ダブルクリックで開くアプリが MATSU Editor でない種類:
    { $lines }
windows-assoc-done =
    MATSU Editor を既定のアプリにした種類:
    { $lines }
windows-assoc-refused =
    既定のアプリにできなかった種類（拒まれたか、失敗した）:
    { $lines }
windows-assoc-confirm-mac = macOS は、変更の確認を求めることがあります。許可しなかった種類は、変わりません。
windows-assoc-other-default =
    設定は書きましたが、デスクトップのほかの設定が優先されていて、既定は MATSU Editor になっていません（デスクトップの答え）。
    { $lines }
    MATSU Editor は、デスクトップごとの設定やシステムの設定のファイルを書き換えません。
windows-assoc-not-installed-mac = MATSU Editor が「MATSU Editor.app」から起動していないため、macOS は MATSU Editor を開けるアプリとして知りません。/Applications などに置いたアプリから起動してください。
# $file is matsu-editor.desktop or the like
windows-assoc-not-installed-linux = { $file } が見つかりません。.deb か .rpm で入れるか、tar.gz の README.txt のとおり、このファイルを ~/.local/share/applications/ に置いてください。
# The profile manager
windows-profile-in-use =
    このプロファイルは使用中です。
    使用中のプロファイルの名前変更と削除はできません。
windows-profile-gone =
    選んだプロファイルは、一覧にありません。
    別のプロファイルマネージャで変更されたので、一覧を読み直しました。
windows-profile-folder-exists = 同じ名前のフォルダーがあります
