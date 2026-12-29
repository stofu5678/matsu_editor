### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and
### キーワードヘルプ, and the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and
### 正規表現キーワード are in types-color.ftl.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the numbers and the names in a text are values.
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

## The names of the pages

types-page-screen = スクリーン
types-page-color = カラー
types-page-window = ウィンドウ
types-page-support = 支援
types-page-regex = 正規表現キーワード
types-page-keyhelp = キーワードヘルプ

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = 設定の名前(&N)
types-screen-type-exts = ファイル拡張子(&X)

types-screen-group-layout = レイアウト
types-screen-wrap-method = 折り返し方法(&<)
types-screen-wrap-method-none = 折り返さない
types-screen-wrap-method-column = 指定桁で折り返す
types-screen-wrap-method-window = 右端で折り返す
types-screen-max-line-ketas = 折り返し桁数(&R)
# The box for a number stands between a label and its -after
types-screen-column-space = 文字の間隔(&C)
types-screen-column-space-after = ドット
types-screen-line-space = 行の間隔(&L)
types-screen-line-space-after = ドット
types-screen-tab-space = TAB幅(&T)
types-screen-tab-arrow = T&AB表示
types-screen-tab-arrow-character = 文字指定
types-screen-tab-arrow-short = 短い矢印
types-screen-tab-arrow-long = 長い矢印
types-screen-ins-space = S&PACEの挿入
types-screen-tsv-mode-none = 通常
types-screen-tsv-mode-tsv = TSV
types-screen-tsv-mode-csv = CSV

types-screen-group-indent = インデント
types-screen-auto-indent = 自動インデント(&U)
types-screen-auto-indent-zenspace = 全角空白も(&Z)
types-screen-smart-indent = スマートインデント(&S)
types-screen-smart-indent-none = なし
types-screen-smart-indent-c-cpp = C/C++
types-screen-indent-chars = その他のインデント対象文字(&I)
types-screen-indent-layout = 折り返し行インデント(&2)
types-screen-indent-layout-none = なし
types-screen-indent-layout-tx2x = tx2x
types-screen-indent-layout-line-start = 論理行先頭
types-screen-rtrim-prev-line = 改行時に末尾の空白を削除(&E)

types-screen-group-outline = アウトライン解析方法
types-screen-outline-standard = 標準ルール(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-cpp = C++
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = アセンブラ
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = WZ階層付テキスト
types-screen-outline-html = HTML
types-screen-outline-xml = XML
types-screen-outline-tex = TeX
types-screen-outline-text = テキスト
types-screen-outline-file = ルールファイル(&D)
types-screen-outline-rule-browse = (&1)...

types-screen-group-font = タイプ別フォント
types-screen-use-type-font = 使用する(&G)
types-screen-type-font-button = フォント(&F)...

types-screen-group-kinsoku = 禁則処理
types-screen-word-wrap = 英文ワードラップ(&W)
types-screen-kinsoku-ret = 改行ぶら下げ(&^)
types-screen-kinsoku-hide = ぶら下げを隠す(&-)
types-screen-kinsoku-kuto = 句読点ぶら下げ(&\)
types-screen-kinsoku-head = 行頭禁則(&[)
types-screen-kinsoku-tail = 行末禁則(&])

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = デフォルトの文字コード
types-window-default-eol = 改行コード(&E)
types-window-default-bom = &BOM
types-window-default-code = 文字コード(&C)
# The check box after which the list of the code pages can be used
types-window-code-page = C&P
types-window-prior-cesu8 = 自動判別時にCESU-8 を優先する(&U)

types-window-group-ime = 起動時のIME (日本語入力変換)
types-window-ime-switch = ON/OFF状態(&M)
types-window-ime-switch-keep = そのまま
types-window-ime-switch-on = 常にON
types-window-ime-switch-off = 常にOFF
types-window-ime-state = 入力モード(&D)
types-window-ime-state-default = 標準設定
types-window-ime-state-full = 全角
types-window-ime-state-hiragana = 全角ひらがな
types-window-ime-state-katakana = 全角カタカナ
types-window-ime-state-no-conversion = 無変換

types-window-group-window = ウィンドウ
types-window-use-doc-icon = 文書アイコンを使う(&O)

types-window-group-line-num = 行番号の表示
types-window-line-num-rows = 折り返し単位(&R)
types-window-line-num-lines = 改行単位(&W)
types-window-line-num-width = 桁数

types-window-group-line-term = 行番号区切り
types-window-line-term-none = なし(&N)
types-window-line-term-line = 縦線(&V)
types-window-line-term-other = 任意(&Y)
types-window-line-term-char = 半角(&S)

types-window-group-bg = 背景画像
types-window-bg-browse = ...
types-window-bg-pos = 表示位置
types-window-bg-pos-top-left = 左上
types-window-bg-pos-top-right = 右上
types-window-bg-pos-bottom-left = 左下
types-window-bg-pos-bottom-right = 右下
types-window-bg-pos-center = 中央
types-window-bg-pos-top-center = 中央上
types-window-bg-pos-bottom-center = 中央下
types-window-bg-pos-center-left = 中央左
types-window-bg-pos-center-right = 中央右
types-window-bg-offset-x = Offset X
types-window-bg-offset-y = Offset Y
types-window-bg-repeat-x = Repeat X
types-window-bg-repeat-y = Repeat Y
types-window-bg-scroll-x = Scroll X
types-window-bg-scroll-y = Scroll Y
types-window-bg-transparency = 透明度

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = 入力補完機能
types-support-hokan-file = 単語ファイル(&W)
types-support-hokan-file-browse = (&1)...
types-support-hokan-type-none = なし
types-support-hokan-lo-hi-case = 英大文字小文字を同一視(&I)
# Before the two check boxes that say where the candidates come from
types-support-hokan-sources = 候補：
types-support-hokan-by-file = 編集中のファイル(&F)
types-support-hokan-by-keyword = 強調キーワード(&K)

types-support-group-ext-help = 外部ヘルプの設定(&L)
types-support-ext-help-browse = (&2)...
types-support-group-ext-html-help = 外部HTMLヘルプの設定(&P)
types-support-ext-html-help-browse = (&3)...
types-support-html-help-single = ビューアを複数起動しない(&N)

types-support-chk-enter-at-end = 保存時に改行コードの混在を警告する(&E)

types-support-group-indent-cpp = C/C++インデント詳細設定
types-support-indent-cpp-string = 文字列を無視する(&S)
types-support-indent-cpp-comment = コメントを無視する(&C)
types-support-indent-cpp-undo = Undoバッファを分ける(&U)

types-support-detect-indent = ファイル読み込み時にインデントスタイルを検出する(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = キーワードヘルプ機能を使う(&K)
types-keyhelp-list = 辞書ファイル一覧(&L)
# The titles of the columns of the list, and the labels of the boxes under it (-edit)
types-keyhelp-list-path = 辞書ファイル
types-keyhelp-list-path-edit = 辞書ファイル
types-keyhelp-list-about = 辞書の説明
types-keyhelp-list-about-edit = 辞書の説明

types-keyhelp-import = インポート(&I)...
types-keyhelp-export = エクスポート(&X)...
types-keyhelp-all-search = ヒットした次の辞書も検索(&A)
types-keyhelp-key-disp = キーワードも表示する(&W)
types-keyhelp-prefix = 選択範囲で前方一致検索(&P)
types-keyhelp-rmenu = 右クリックメニュー(&R)
types-keyhelp-rmenu-none = 表示しない
types-keyhelp-rmenu-top = 先頭に表示
types-keyhelp-rmenu-bottom = 末尾に表示

# The messages
types-keyhelp-full = これ以上登録できません。
types-keyhelp-already = 既に登録済みの辞書です。
types-keyhelp-import-invalid-lines =
    一部のデータが読み込めませんでした
    不正な行数: { $count }

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = 強調キーワードの設定
# The label of the list for each of the ten sets
types-keyword-slot = 強調キーワード{ $number }

## Texts of MATSU Editor

# A choice of a list that stands for a plugin which is off or gone, and one whose plugin does not stay in memory
# (UseCache is the name of a setting of the plugin)
types-plugin-not-usable = （使えないプラグイン { $number }）
types-plugin-not-resident = { $plugin }（常駐が必要: UseCache=1）

types-window-code-page-number = コードページ
types-window-code-page-note = CP で選べるのは、MATSU Editor が変換表を持つコードページだけです。437・850 などの OEM のコードページと、ISO-2022-KR など変換表のないものは、選べません。Windows の変換機能を使わず、どの OS でも同じ結果にするためです。
types-window-ime-note = この OS では、アプリから IME のオン・オフと入力モードを決められないため、使えません。(Windows の IMM32 だけが、アプリから IME を操作できます。)
# The names are those of settings-page-tab and settings-tab-icon
types-window-doc-icon-note = この OS では、ウィンドウのアイコンを文書ごとに変えられないため、使えません。(タブのアイコンは、「タブバー」の「アイコン表示」で決まります。)

# The column that tells whether a dictionary is used. The user types ○ or × in its box: both stay as they are.
types-keyhelp-list-use = 使用
types-keyhelp-list-use-edit = 使用(○/×)

# The titles of the dialogs that choose a file, and the button of the one for インポート
types-screen-outline-rule-title = アウトライン解析ルールファイルの選択
types-window-bg-title = 背景画像ファイルの選択
types-support-hokan-file-title = 単語ファイルの選択
types-support-ext-help-title = 外部ヘルプファイルの選択
types-support-ext-html-help-title = 外部HTMLヘルプファイルの選択
types-keyhelp-import-title = キーワードヘルプのインポート
types-keyhelp-import-choose = インポート

# Read aloud by a screen reader, not drawn: the names of what has no label of its own
types-screen-tab-view-string-name = TAB表示の文字列
types-screen-tsv-mode-name = TSVモード
types-screen-outline-name = 標準ルールの種類
types-screen-outline-rule-file-name = ルールファイル
types-screen-outline-rule-browse-name = ルールファイルを参照
types-screen-kinsoku-kuto-chars-name = 句読点ぶら下げの文字
types-screen-kinsoku-head-chars-name = 行頭禁則の文字
types-screen-kinsoku-tail-chars-name = 行末禁則の文字
types-window-bg-path-name = 背景画像のファイル
types-window-bg-browse-name = 背景画像のファイルを参照
types-support-hokan-file-browse-name = 単語ファイルを参照
types-support-hokan-type-name = 入力補完機能の種類
types-support-ext-help-name = 外部ヘルプの設定
types-support-ext-help-browse-name = 外部ヘルプの設定を参照
types-support-ext-html-help-name = 外部HTMLヘルプの設定
types-support-ext-html-help-browse-name = 外部HTMLヘルプの設定を参照
# The list of a slot and the set that is chosen in it; types-keyword-none is in the place of the set when there is none
types-keyword-slot-name = 強調キーワード{ $number }: { $set }
types-keyword-none = なし
