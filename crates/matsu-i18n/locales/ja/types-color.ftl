### The texts of these pages of the type settings: カラー (with the dialogs 文字色統一 and 背景色統一) and
### 正規表現キーワード. The names of the colors are the texts that both pages show.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the path in a message is a value.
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
### The access key of a label is the letter after the `&`: the dialog shows `(&F)` as `(F)`, and `&&` is an `&`. The
### dialogs 文字色統一 and 背景色統一 write it without the `&`: `(A)`.
###
### Nothing here goes into a file: the settings and the exported files have the names of the entries (`TXT`, `RK1`). A
### name on the list of colors is also read from a file of regular expression keywords, in every language, so the names
### of two colors must be different.

## カラー: the list of the colors and what the chosen one has (the dialog IDD_PROP_COLOR)

types-color-group-colors = 色指定(&L)
types-color-disp = 色分け/表示(&D)
types-color-bold = 太字(&B)
types-color-underline = 下線(&U)
types-color-text = 文字色(C)
types-color-back = 背景色(K)
types-color-same-text = 文字色統一(&<)...
types-color-same-back = 背景色統一(&>)...
types-color-import = インポート(&I)...
types-color-export = エクスポート(&X)...

## カラー: the keyword sets, the comments and the strings

types-color-group-keywords = 強調キーワード
types-color-keyword-select = &2～10...
types-color-keyword-edit = 共通設定(&C)...
types-color-group-comments = コメントスタイル
types-color-block1-from = ブロック型(&F)
types-color-block1-to = ～(&T)
types-color-block2-from = ブロック型(&A)
types-color-block2-to = ～(&Z)
types-color-line-comment1 = 行型(&M)
types-color-line-comment1-pos-on = 桁(&P)
types-color-line-comment2 = 行型(&E)
types-color-line-comment2-pos-on = 桁(&O)
types-color-line-comment3 = 行型(&G)
types-color-line-comment3-pos-on = 桁(&J)
types-color-group-strings = 文字列エスケープ(&Q)
types-color-string-c = C/C++言語風 \"
types-color-string-plsql = PL/SQL風    ""
types-color-string-html = HTML/XML風  =""
types-color-string-csharp = C#風        @""
types-color-string-python = Python風    """
types-color-string-line-only = 行内のみ(&\)
types-color-string-end-line = 終了文字がない場合行末まで色分け(&N)
types-color-vert-lines = 縦線桁指定(&3)
types-color-vert-lines-note = *桁またはStep(Begin, End)でコンマ区切り

## The names of the colors (the strings STR_COLOR_*), in the order of the list. The key ends with the
## name of the entry in the settings file.

types-color-item-txt = テキスト
types-color-item-rul = ルーラー
types-color-item-car = カーソル
types-color-item-ime = カーソル(IME ON)
types-color-item-cbk = カーソル行の背景色
types-color-item-und = カーソル行アンダーライン
types-color-item-cvl = カーソル位置縦線
types-color-item-not = ノート線
types-color-item-lno = 行番号
types-color-item-mod = 行番号(変更行)
types-color-item-ebk = 偶数行の背景色
types-color-item-tab = TAB記号
types-color-item-spc = 半角空白
types-color-item-zen = 日本語空白
types-color-item-ctl = コントロールコード
types-color-item-eol = 改行記号
types-color-item-rap = 折り返し記号
types-color-item-ver = 指定桁縦線
types-color-item-eof = EOF記号
types-color-item-num = 半角数値
types-color-item-brc = 対括弧の強調表示
types-color-item-sel = 選択範囲
types-color-item-fnd = 検索文字列
types-color-item-fn2 = 検索文字列2
types-color-item-fn3 = 検索文字列3
types-color-item-fn4 = 検索文字列4
types-color-item-fn5 = 検索文字列5
types-color-item-cmt = コメント
types-color-item-sqt = シングルクォーテーション文字列
types-color-item-wqt = ダブルクォーテーション文字列
types-color-item-hdc = ヒアドキュメント
types-color-item-url = URL
types-color-item-kw1 = 強調キーワード1
types-color-item-kw2 = 強調キーワード2
types-color-item-kw3 = 強調キーワード3
types-color-item-kw4 = 強調キーワード4
types-color-item-kw5 = 強調キーワード5
types-color-item-kw6 = 強調キーワード6
types-color-item-kw7 = 強調キーワード7
types-color-item-kw8 = 強調キーワード8
types-color-item-kw9 = 強調キーワード9
types-color-item-kwa = 強調キーワード10
types-color-item-rk1 = 正規表現キーワード1
types-color-item-rk2 = 正規表現キーワード2
types-color-item-rk3 = 正規表現キーワード3
types-color-item-rk4 = 正規表現キーワード4
types-color-item-rk5 = 正規表現キーワード5
types-color-item-rk6 = 正規表現キーワード6
types-color-item-rk7 = 正規表現キーワード7
types-color-item-rk8 = 正規表現キーワード8
types-color-item-rk9 = 正規表現キーワード9
types-color-item-rka = 正規表現キーワード10
types-color-item-dfa = DIFF差分表示(追加)
types-color-item-dfc = DIFF差分表示(変更)
types-color-item-dfd = DIFF差分表示(削除)
types-color-item-mrk = ブックマーク
types-color-item-pgv = 表示範囲(ミニマップ)

## The dialogs 文字色統一 and 背景色統一 (IDD_SAMECOLOR)

types-color-same-title-text = 文字色統一
types-color-same-title-back = 背景色統一
types-color-same-color = 統一色
types-color-same-targets = 変更対象の色(C)を選んでチェック状態にしてください
types-color-same-all = 全チェック(A)
types-color-same-none = 全解除(N)

## The message of インポート of the colors

types-color-import-old-format =
    色設定ファイルの形式が違います。古い形式はサポートされなくなりました。
    { $path }

## 正規表現キーワード (the dialog IDD_PROP_REGEX)

types-regex-use = 正規表現キーワードを使用する(&R)
types-regex-list = 正規表現キーワード(&K)
types-regex-list-keyword = キーワード
types-regex-list-keyword-edit = 正規表現(&N)
types-regex-list-color = 色指定
types-regex-list-color-edit = 色指定(&C)
types-regex-url-note = [色指定]で「URL」を選択するとマッチ文字列がクリッカブルになります
types-regex-import = インポート(&I)...
types-regex-export = エクスポート(&X)...

## 正規表現キーワード: the messages

types-regex-full = これ以上登録できません。
types-regex-not-framed =
    正規表現キーワードを / と /k で囲ってください。
    キーワードに / がある場合は m# と #k で囲ってください。
types-regex-already = 同じキーワードで登録済みです。
types-regex-not-compiled =
    書式が正しくないか、正規表現ライブラリが見つかりません。

    登録しますか？
types-regex-import-too-many = キーワード数が上限に達したため切り捨てました。
types-regex-import-list-full = キーワード領域がいっぱいなため切り捨てました。
types-regex-import-too-long = キーワードが長過ぎるため切り捨てました。
types-regex-import-invalid = 不正なキーワードを無視しました。

## Texts of MATSU Editor

# The dialogs that choose the file, and their buttons
types-color-import-title = 色設定のインポート
types-color-import-button = インポート
types-color-export-title = 色設定のエクスポート
types-color-export-button = 保存
types-regex-import-title = 正規表現キーワードのインポート
types-regex-import-button = インポート
types-regex-export-title = 正規表現キーワードのエクスポート
types-regex-export-button = 保存

# The library that searches (Sakura shows the version of its DLL here)
types-regex-engine = 正規表現エンジン: Onigmo

# Read aloud by a screen reader, not drawn: the names of controls that have their label beside or above them
types-color-sel-name = 色指定
types-color-string-type-name = 文字列エスケープ
types-color-line-comment1-pos-name = 行型コメント1の桁
types-color-line-comment2-pos-name = 行型コメント2の桁
types-color-line-comment3-pos-name = 行型コメント3の桁
types-color-same-list-name = 変更対象の色
types-color-same-items-name = 選択中の色を使っている項目
