### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were changed: the access keys are written
### `(X)`, not `(&X)`, and the numbers and the names in a text are values.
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

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = 検索
search-replace-title = 置換
search-jump-title = 指定行へジャンプ
search-whole-word = 単語単位で探す(W)
search-match-case = 英大文字と小文字を区別する(C)
search-regex = 正規表現(E)
search-notify-not-found = 見つからないときにメッセージを表示(M)
search-wrap = 先頭（末尾）から再検索する(Z)
search-auto-close-find = 検索ダイアログを自動的に閉じる(L)
search-auto-close-replace = 置換ダイアログを自動的に閉じる(L)
search-consecutive = 「すべて置換」は置換の繰返し(I)
# What 置換 does with the match: the heading and its four choices
search-target = 置換対象
search-target-match = 選択文字(0)
search-target-before = 選択始点(1)挿入
search-target-after = 選択終点(2)追加
search-target-line = 行削除(3)
# Where すべて置換 replaces: the heading and its two choices
search-area = 範囲
search-area-selection = 選択範囲(S)
search-area-all = ファイル全体(O)
search-prev = 上検索(U)
search-next = 下検索(D)
# Sets a bookmark on every line that has a match
search-mark = 該当行マーク(B)
search-replace-one = 置換(R)
search-replace-all = すべて置換(A)
# The labels before the two boxes of 置換, and before the box of 指定行へジャンプ
search-before = 置換前(N)
search-after = 置換後(P)
search-line = 行番号(N)
# What the line number counts: the lines as they are wrapped on the screen, or the lines of the file
search-unit-rows = 折り返し単位の行番号(R)
search-unit-lines = 改行単位の行番号(W)

## Messages of the search

search-no-pattern = 検索条件を指定してください。
search-no-replace-pattern = 置換条件を指定してください。
search-replaced-to-end = 最後まで置換しました。
search-replaced-count = { $count }箇所を置換しました。
search-regex-error-title = 正規表現エラー
# $reason comes from the library of the regular expressions
search-regex-error =
    正規表現の構文に誤りがあります。
    詳細：{ $reason }
# The status bar: the triangle tells the direction (down, up)
search-wrapped-next = ▼先頭から再検索しました
search-wrapped-prev = ▲末尾から再検索しました
search-not-found-next = ▽見つかりませんでした
search-not-found-prev = △見つかりませんでした
# The box that tells it. $text is what was looked for
search-not-found-box-next = 前方(↓) に文字列 '{ $text }' が１つも見つかりません。
search-not-found-box-prev = 後方(↑) に文字列 '{ $text }' が１つも見つかりません。
search-bookmark-not-found-next = 前方(↓) にブックマークが見つかりません。
search-bookmark-not-found-prev = 後方(↑) にブックマークが見つかりません。
search-modified-line-not-found-next = 前方(↓) に変更行が見つかりません。
search-modified-line-not-found-prev = 後方(↑) に変更行が見つかりません。
# The incremental search: after what was typed, in the status bar
search-isearch-not-found = (見つかりません)
search-migemo-no-library = MIGEMO.DLLが使用できません。
search-migemo-no-dictionary = MIGEMOは使用できません。

## The dialogs Grep and Grep置換

grep-replace-title = Grep置換
grep-key = 条件(N)
grep-before = 置換前(N)
grep-after = 置換後(Z)
grep-file = ファイル(I)
grep-folder = フォルダー(L)
grep-exclude-file = 除外ファイル(J)
grep-exclude-folder = 除外フォルダー(K)
grep-browse = 参照(O)
grep-up = 上(U)
grep-current-folder = 現フォルダー(G)
grep-this-text = 編集中のテキストから検索(M)
# In the boxes ファイル and フォルダー while 編集中のテキストから検索 is on
grep-this-document = (現在のドキュメント)
grep-sub-folder = サブフォルダーからも検索する(S)
grep-match-case = 英大文字と小文字を区別する(C)
grep-whole-word = 単語単位で探す(W)
grep-regex = 正規表現(E)
grep-except-regex = 除外ファイルを正規表現で指定(Q)
grep-default-folder = フォルダーの初期値をカレントフォルダーにする(D)
grep-paste = クリップボードの内容で置換(V)
grep-backup = バックアップ作成(B)
# What is written for a hit: the heading and its three choices
grep-output = 結果出力
grep-output-line = 該当行(1)
grep-output-part = 該当部分(2)
grep-output-no-hit = 否該当行(3)
# How the result is arranged: the heading, its three choices, and three check boxes
grep-format = 出力形式
grep-format-normal = ノーマル(4)
grep-format-per-file = ファイル毎(5)
grep-format-result-only = 結果のみ(6)
grep-file-only = ファイル毎最初のみ検索(7)
grep-separate-folder = フォルダー毎に表示(8)
grep-base-folder = ベースフォルダー表示(9)
grep-charset = 文字コードセット(A)
# The encoding of each file is detected
grep-charset-auto = 自動選択
grep-find = 検索(F)
grep-replace = 置換(R)
# The title of the system's dialog that 参照 opens
grep-browse-title = 検索するフォルダーを選んでください
# The bar over the window while a Grep runs
grep-real-time = リアルタイム表示

## Messages of Grep

grep-error-no-pattern = 置換条件を指定してください。
grep-error-no-clipboard = クリップボードに有効なデータがありません！
grep-error-quotes = 対象ファイル・除外ファイル・除外フォルダーの指定は、引用符で正しく囲んでください。
grep-error-no-folder = 検索対象フォルダーを指定してください。
grep-error-folder = 検索対象フォルダーが正しくありません。
grep-error-wildcard = ファイル指定のフォルダー部分にはワイルドカードは使えません
grep-error-full-path = ファイル指定にはフルパスは使えません
# $reason comes from the library of the regular expressions
grep-error-exclude-regex =
    除外ファイルの正規表現が正しくありません。
    { $pattern }
    { $reason }
# A macro called Grep or GrepReplace without an argument
grep-macro-no-key = GREPパターンが指定されていません．
grep-macro-no-replacement = GREP置換後が指定されていません．
grep-macro-no-file = ファイル種別が指定されていません．
grep-macro-no-folder = 検索先フォルダーが指定されていません．

## The result of Grep, which is a text in a window of its own
##
## The headings of the first lines: the blanks at the end line the values up in a monospaced font. The program writes
## a □, which is two columns wide, before the first one.

grep-result-condition = 検索条件{"  "}
# In place of the condition: only the names of the files are looked for
grep-result-file-search = 「ファイル検索」
grep-result-replace-to = 置換後{"         "}
grep-result-paste = (クリップボードから貼り付け)
grep-result-target = 検索対象{"       "}
grep-result-folder = フォルダー{"       "}
grep-result-exclude-file = 除外ファイル{"   "}
grep-result-exclude-folder = 除外フォルダー{"   "}
# The options, each on a line of its own
grep-result-sub-folder-yes = (サブフォルダーも検索)
grep-result-sub-folder-no = (サブフォルダーを検索しない)
grep-result-except-regex = (除外ファイルは正規表現)
grep-result-whole-word = (単語単位で探す)
grep-result-case-yes = (英大文字小文字を区別する)
grep-result-case-no = (英大文字小文字を区別しない)
# $version is the name and the version of the library
grep-result-regex = (正規表現:{ $version })
grep-result-charset-auto = (文字コードセットの自動判別)
grep-result-charset = (文字コードセット：{ $name })
grep-result-lines = (一致した行を出力)
grep-result-no-hit-lines = (一致しなかった行を出力)
grep-result-first-part = (一致した行の最初の箇所のみ出力)
grep-result-parts = (一致した箇所のみ出力)
grep-result-file-only = (ファイル毎最初のみ検索)
# The last lines
grep-result-suspended = 中断しました。
grep-result-count = { $hits } 個が検索されました。
grep-result-replace-count = { $count } 個を置換しました。
# A file that went wrong, among the hits
grep-result-delete-failed = ファイルの削除に失敗しました。[{ $path }]
grep-result-replace-failed = ファイルの置き換えに失敗しました。[{ $path }]
grep-result-write-failed = 書き込めませんでした。 [{ $path }]
grep-result-read-failed = ファイルの読み込み中にエラーが発生しました。[{ $path }]

## The dialog of the tag jump

tags-list-title-direct = ダイレクトタグジャンプ一覧
tags-list-keyword-label = キーワード(K)
# In place of the label while the list is filled
tags-list-searching = キーワード 検索中...
tags-list-ignore-case = 大文字小文字の同一視(F)
tags-list-partial = 文字列の途中にマッチ(A)
tags-list-previous = 前へ(P)
tags-list-next = 次へ(N)
tags-list-jump = ジャンプ(J)
# The titles of the columns. 階層 is narrow: how many folders up the tags file is
tags-list-column-keyword = キーワード
tags-list-column-depth = 階層
tags-list-column-line = 行番号
tags-list-column-kind = 種類
tags-list-column-file = ファイル名
tags-list-column-note = 備考
# The row of an empty list: under キーワード, and under ファイル名
tags-list-notice = (通知)
tags-list-not-found = (候補は見つかりませんでした)

## The dialog タグファイルの作成

tags-make-title = タグファイルの作成
tags-make-folder = タグ作成フォルダー
tags-make-up = 上(B)
tags-make-recursive = サブフォルダーも対象にする
tags-make-command-line = コマンドラインオプション
tags-make-create = 作成(O)
tags-make-running = タグファイルを作成中です。
tags-make-finished = タグファイルの作成が終了しました。
# $detail is what ctags or the system says
tags-make-failed =
    タグ作成コマンド実行は失敗しました。

    { $detail }

## Texts of MATSU Editor in the same dialogs

search-close = 閉じる(X)
# The hints in the empty boxes
search-text-hint = 検索する文字列
search-replacement-hint = 置換後の文字列
search-line-hint = 行番号
# Read aloud by a screen reader, not drawn: the boxes and the lists of what was used before
search-find-name = 検索する文字列
search-find-history = 検索する文字列の履歴
search-before-name = 置換前
search-before-history = 置換前の履歴
search-after-name = 置換後
search-after-history = 置換後の履歴
search-line-name = 行番号
# The status bar. $reason says why, in the words of another part of the program
search-failed = 検索できなかった: { $reason }
search-replace-failed = 置換できなかった: { $reason }
search-no-start-position = 検索開始位置がまだない
search-migemo-dictionary-path = MIGEMOの辞書の場所に、システムの文字コードで書けない文字があります。
# The hints in the empty boxes of Grep
grep-key-hint = 検索する文字列（空ならファイル名だけ探す）
grep-folder-hint = 検索するフォルダー
grep-exclude-file-hint = 除外するファイル
grep-exclude-folder-hint = 除外するフォルダー
grep-replacement-hint = 置換後の文字列
# Read aloud by a screen reader, not drawn
grep-key-name = 条件
grep-key-history = 条件の履歴
grep-file-name = ファイル
grep-file-history = ファイルの履歴
grep-folder-name = フォルダー
grep-folder-history = フォルダーの履歴
grep-exclude-file-name = 除外ファイル
grep-exclude-file-history = 除外ファイルの履歴
grep-exclude-folder-name = 除外フォルダー
grep-exclude-folder-history = 除外フォルダーの履歴
grep-after-name = 置換後
grep-after-history = 置換後の履歴
# The bar over the window while a Grep runs: the hits so far, and the file that is searched now
grep-progress = Grep 中  { $hits } 個  { $file }
grep-stop = 中断
# The status bar
grep-no-result-window = Grep の結果の窓を開けなかった: { $reason }
grep-result-not-written = Grep の結果を書き込めなかった
grep-text-changed = 編集中のテキストが検索の間に変わったので、置換しませんでした。もう一度実行してください。
grep-error-scanning = 巨大なファイルを読み込み中の編集中のテキストは、まだGrep置換できません。
# In the result, among the hits. $size and $limit are in MB
grep-result-changed = 置換中にファイルが変更されたため、置換しませんでした。[{ $path }]
grep-result-no-temp = フォルダーに一時ファイルを作れないため、置換しませんでした。[{ $path }]
grep-result-links = ハードリンクの別の名前のファイルは、古い内容のままです。[{ $path }]
grep-result-attributes = 作成日時・名前つきストリーム・ACL は、引き継げませんでした。[{ $path }]
grep-result-leftover = 一時の控え { $left } を消せませんでした。[{ $path }]
grep-result-line-too-long = { $line }行目が長すぎる（{ $size } MB。上限は { $limit } MB）ので検索しませんでした。 [{ $path }]
grep-result-line-too-long-kept = { $line }行目が長すぎる（{ $size } MB。上限は { $limit } MB）ので検索も置換もせず、そのまま残しました。 [{ $path }]
# Follows an error of a file, in brackets
grep-result-no-ranges = このファイルは範囲ごとに読めません
# The dialogs of the tag jump
tags-list-title-keyword = キーワードを指定してタグジャンプ
tags-list-keyword-hint = キーワード
# Read aloud by a screen reader, not drawn: the list, a row of it, the box and its list, and the "..." button
tags-list-name = タグ
tags-list-row = { $keyword }、{ $line }行、{ $kind }、{ $file }
tags-list-row-with-note = { $keyword }、{ $line }行、{ $kind }、{ $file }、{ $note }
tags-list-keyword-name = キーワード
tags-list-keyword-history = キーワードの履歴
tags-make-browse = タグ作成フォルダーを参照
# Stops ctags
tags-make-stop = 中断(X)
# $command is the name of the program, ctags
tags-make-no-ctags =
    タグ作成コマンド実行は失敗しました。

    { $command } が見つかりません。

    ctags (Universal Ctags など) をインストールして、PATH の通ったフォルダーか MATSU Editor と同じフォルダーに置いてください。MATSU Editor は ctags を同梱していません。
