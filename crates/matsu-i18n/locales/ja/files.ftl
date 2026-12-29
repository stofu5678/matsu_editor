### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
###
### The texts with a comment that names a string (STR_...) or a dialog (IDD_...) are from Sakura Editor
### (https://github.com/sakura-editor/sakura, commit 48db6c7c25e2d98bdf47baab201826b4da8c7303),
### sakura_core/sakura_rc.rc, and were changed: the values have
### names, and the texts that Sakura joins are whole sentences here. The others are not Sakura's.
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
### What a text says about what is saved, overwritten, deleted or lost is a promise to the user. Translate it so that it
### says exactly the same, no weaker and no stronger, and so that two buttons cannot be mixed up.

## Reading a file

# $name is the name of the file, $done and $total are MB
files-open-progress = { $name } を読み込み中 { $percent }% ({ $done } / { $total } MB)
# STR_LOADAGENT_ERR_OPEN
files-open-unreadable =
    '{ $path }'
    というファイルを開けません。
    読み込みアクセス権がありません。
# $reason is an error
files-open-failed =
    '{ $path }'
    を開けませんでした。
files-open-too-large = ファイルが大きすぎる（{ $size } バイト。開けるのは { $max } バイトまで）
# The warnings before a file is opened: it does not exist, and STR_LOADAGENT_BIG_WARNING with its two buttons
files-open-not-exist =
    { $path }
    というファイルは存在しません。

    ファイルを保存したときに、ディスク上にこのファイルが作成されます。
files-open-big-question =
    '{ $path }'
    ファイルサイズが{ $size }MB以上あります。開きますか？
files-open-big-yes = 開く(Y)
files-open-big-no = 開かない(N)
# The question before a huge file is read whole, what that costs, and the button that reads it (the other one is Cancel)
files-open-whole-question =
    '{ $path }'
    は { $size } MB の { $encoding } のファイルです。
files-open-whole-cost = この文字コードは範囲ごとに読めないので、全体を読み込んで変換します。時間がかかり、ファイルの大きさの 2〜3 倍のメモリを使います。読み込みますか？
files-open-whole-yes = 読み込む(Y)
files-open-changed-meanwhile = 読み込み中に文書が変更されたので、{ $path } は開かなかった
# STR_ERR_CEDITVIEW_CMD29, and the button that reads the file again (the other one is Cancel)
files-reload-question =
    { $title }

    このファイルは変更されています。
    再ロードを行うと変更が失われますが、よろしいですか?
files-reload-yes = 再読み込みする
# STR_CMDLINE_PARSECMD1, after a line with the name. The blank at the end is Sakura's
files-open-invalid-name = 上記のファイル名は不正です。ファイル名に \ / : * ? " < > | の文字は使えません。{" "}
# The status bar, when the header of a source file (or the other way round) is to be opened
files-open-no-counterpart = 対応するヘッダー(ソース)ファイルがない
# STR_ERR_DLGEDITVWCMDNW12
files-insert-read-error = ファイルの読み込み中にエラーが発生しました。

## Finding the line breaks of a huge file: the status bar, beside other cells

files-scan-progress = 改行位置を調べています { $percent }% (約 { $lines } 行)
files-scan-failed = 改行位置を調べられなかったので、読み取り専用のままです ({ $reason })
# A reason for the text above
files-scan-stopped = 中断された
files-scan-done = 改行位置を調べ終えました ({ $lines } 行)
files-scan-jump-waits = 改行位置を調べ終えてから移動します
# Why the document cannot be edited (the status bar) or saved (a message box)
files-scan-edit-refused = 改行位置を調べている間は編集できません
files-scan-save-refused = 改行位置を調べている間は保存できません。
files-scan-edit-incomplete = ファイルを最後まで読めなかったので編集できません
files-scan-save-incomplete = ファイルを最後まで読めなかったので保存できません。

## Closing a document or the editor

# STR_ERR_DLGEDITDOC31, and STR_CHANGE_CHARSET, with the first two buttons (the third one is Cancel). $title is the path
# or the name of the document
files-close-question =
    { $title }
    は変更されています。 閉じる前に保存しますか？
files-close-charset-question =
    { $title }
    はテキストの変更は有りませんが、
    文字コードセットが変更されています。
    閉じる前に保存しますか？
files-close-save = 保存する(Y)
files-close-dont-save = 保存しない(N)
# STR_TRAY_EXITALL. A document with changes is still asked about after this
files-close-exit-question = 現在開いている編集用のウィンドウをすべて閉じて終了しますか?
# STR_ERR_CSHAREDATA19
files-close-several-question = 同時に複数の編集用ウィンドウを閉じようとしています。これらを閉じますか?
files-close-grep-running = Grepの処理中です。
files-close-changed-meanwhile = プラグインを待つ間に文書が変わったので、閉じるのをやめた

## Saving

# The status bar while the work runs: saving, the check before it, and the backup before it; first without and then with
# a known size. $name is the name of the file, $done and $total are MB
files-save-save-running = { $name } を保存中 Esc で中止
files-save-save-progress = { $name } を保存中 { $percent }% ({ $done } / { $total } MB) Esc で中止
files-save-check-running = { $name } を検査中 Esc で中止
files-save-check-progress = { $name } を検査中 { $percent }% ({ $done } / { $total } MB) Esc で中止
files-save-backup-running = { $name } をバックアップ中 Esc で中止
files-save-backup-progress = { $name } をバックアップ中 { $percent }% ({ $done } / { $total } MB) Esc で中止
files-save-stopped = 保存を中止した
files-save-running = 保存中は使えない（Esc で中止）
files-save-dialog-open = 別の名前を付けて保存の設定を選んでいる途中
files-save-not-needed = 変更がないので保存しなかった
# The status bar after a save, and what may follow it
files-save-done = { $path } に保存した
files-save-note-substituted = （{ $count } 文字を ? にした）
files-save-note-hard-links = （ハードリンクの別の名前のファイルは、古い内容のまま）
# $note is one of the two below. They are also shown as lines of a message box
files-save-note = （{ $note }）
files-save-note-attributes = 作成日時・名前つきストリーム・ACL は、引き継げなかった
files-save-note-leftover = 一時の控え { $path } を消せなかった
# STR_SAVEAGENT_VIEW_FILE
files-save-view-mode = ビューモードでは同一ファイルへの保存はできません。
# STR_SAVEAGENT_OTHER and STR_SAVEAGENT_OTHER_APP
files-save-other-window =
    '{ $path }'
    ファイルを保存できません。
    他のウィンドウで使用中です。
files-save-other-app =
    '{ $path }'
    ファイルを保存できません。
    パスが存在しないか、他のアプリケーションで使用されている可能性があります。
# Shown under the path of a file: IDC_FILEUPDATEMSG
files-changed-outside =
    { $title }
    このファイルは外部のエディタ等で変更されています。
# The question under the text above, for a document that was brought back after a crash, and the button that overwrites the
# file (the other one is Cancel)
files-save-restored-question = 前回の未保存の内容で上書きしますか?
files-save-restored-yes = 上書きする(Y)
# STR_CODECHECKER_EOL_UNIFY, with the first two buttons (the third one is Cancel). $name is CRLF, LF ...
files-save-eol-question =
    改行コードが混在しています。
    現在の入力改行コード { $name } に統一しますか？
files-save-eol-unify = 統一する(Y)
files-save-eol-keep = そのまま保存(N)
# STR_CODECHECKER_CONFORM_LOSESOME, what stands under it, and the three buttons: only the first one saves
files-save-unmappable-question =
    文字エンコード { $encoding } で保存しようとしていますが、
    文字コード変換により一部の文字情報が失われます。
    保存処理を続行しますか？
files-save-unmappable-first =
    最初の場所 { $line }行 { $column }桁 文字[{ $char }] { $code }
    全部で { $total } 文字
    「該当位置に移動」を選ぶと、保存せずにその場所へ移る
files-save-unmappable-total = 全部で { $total } 文字
files-save-unmappable-continue = 続行(Y)
files-save-unmappable-stop = 中断(N)
files-save-unmappable-go = 該当位置に移動
# A save that failed, and why. $reason, $cause and $error are errors
files-save-failed =
    '{ $path }'
    を保存できませんでした。
files-save-error-read-only = 書き込みが禁止されている
files-save-error-no-space =
    ディスクの空き容量が足りない（最大 { $needed } MiB 必要。空きは { $available } MiB）
    元のファイルは変わっていない
files-save-error-no-temp =
    このファイルのフォルダーには一時ファイルを作れないので、保存できない（この保存は、巨大なファイルや、バイト列の書き出しのように、元のファイルの中へは書き込まない）
    元のファイルは変わっていない。別の名前で保存してください
files-save-error-put-back =
    書き込みに失敗した（{ $cause }）
    控えから元の内容に戻した。元のファイルは変わっていない
files-save-error-damaged =
    書き込みに失敗し（{ $cause }）、元に戻すことにも失敗した（{ $error }）
    ファイルは壊れている可能性がある。元の内容の控えが次の場所に残っている
    { $copy }
files-save-error-other =
    { $reason }
    元のファイルは変わっていない
# STR_ERR_CEDITVIEW_CMD14, for a selection that is written; for the whole document, with an error; STR_ERR_DLGEDITVWCMDNW11
files-write-failed =
    ファイルの書き込みに失敗しました。

    { $path }
files-write-failed-why =
    ファイルの書き込みに失敗しました。
    { $path }
    { $reason }
files-write-no-temp =
    '{ $path }'
    ファイルを保存できません。
    このファイルのフォルダーには一時ファイルを作れないので、書き込めません。別の名前で保存してください。
files-write-error = ファイルの書き込み中にエラーが発生しました。

## The backup before a save

# The question before the backup: STR_BACKUP_CONFORM_MSG1, whose second part stands under the two paths. No(N) saves without
# a backup
files-backup-question =
    変更される前に、バックアップファイルを作成します。
    よろしいですか？  [いいえ(N)] を選ぶと作成せずに上書き（または名前を付けて）保存になります。
files-backup-to-trash = 作成したバックアップファイルをごみ箱に放り込みます。
# STR_BACKUP_ERR_PATH_CRETE and STR_BACKUP_ERR_MSG: Yes(Y) saves without a backup, No(N) does not save
files-backup-bad-path =
    バックアップ先のパス作成中にエラーになりました。
    パスが長すぎるか不正な書式です。
    バックアップを作成せずに上書き保存してよろしいですか？
files-backup-failed = バックアップの作成に失敗しました．元ファイルへの上書きを継続して行いますか．
# STR_BACKUP_ERR_DELETE and STR_BACKUP_ERR_MOVE, over a path
files-backup-delete-failed = 削除失敗
files-backup-move-failed = 移動失敗

## The dialogs for files

files-dialog-open = ファイルを開く
files-dialog-folder = フォルダーの選択
# STR_DLGOPNFL3
files-dialog-save = 名前を付けて保存
# The lists of the recent files and folders: STR_FILEDIALOG_MRU, STR_FILEDIALOG_OPENFOLDER
files-dialog-recent-files = 最近のファイル(&F):
files-dialog-recent-folders = 最近のフォルダー(&D):
# The file types: STR_DLGOPNFL_EXTNAME1, 2 and 3
files-dialog-type-user = ユーザー指定
files-dialog-type-text = テキストファイル
files-dialog-type-all = すべてのファイル
# The name that is offered for a document without a file, before _20261009_030405: STR_NO_TITLE2. It becomes the name of a
# file, so it has only letters that one can have
files-dialog-untitled = 無題
# The encoding and the line ending: STR_FILEDIALOG_CODE and STR_FILEDIALOG_EOL on Windows, without the key elsewhere
files-dialog-encoding-key = 文字コードセット(&C):
files-dialog-encoding = 文字コードセット
files-dialog-eol-key = 改行コード(&E):
files-dialog-eol = 改行コード
# STR_DLGOPNFL1: the line endings stay as they are
files-dialog-eol-none = 変換なし
files-dialog-bom = BOM を付ける
# The title of IDD_SETCHARSET
files-dialog-charset-title = 文字コードの指定

## A file that another program changed

# Under files-changed-outside: STR_ERR_DLGUPQRY1 for a document with changes, STR_ERR_DLGUPQRY2 for one without
files-watch-reload-modified = 再ロードを行うと変更が失われますがよろしいですか?
files-watch-reload = 再ロードしますか?
# The buttons of IDD_FILEUPDATEQUERY. (C) closes the question and not the file, the last three say what happens from now on
files-watch-button-reload = 再読込(R)
files-watch-button-close = 閉じる(C)
files-watch-button-auto-load = 以後未編集で再読込(L)
files-watch-button-notify = 以後通知メッセージのみ(M)
files-watch-button-stop = 以後更新を監視しない(N)
# STR_AUTORELOAD_.... $time is 12:34:56
files-watch-updated = ★ファイル更新 { $time }

## Locking a file

# STR_FILE_LOCK_ERR, with STR_EXCLU_DENY_READWRITE and STR_EXCLU_DENY_WRITE in it
files-lock-failed-read-write =
    { $path }
    を読み書きを禁止するでロックできませんでした。
    現在このファイルに対する排他制御は無効となります。
files-lock-failed-write =
    { $path }
    を上書きを禁止するでロックできませんでした。
    現在このファイルに対する排他制御は無効となります。
# Lines of the file property: STR_DLGFLPROP_W_LOCK, STR_DLGFLPROP_RW_LOCK and STR_DLGFLPROP_NOT_LOCK
files-lock-line-write = あなたはこのファイルを、他プロセスからの上書き禁止モードでロックしています。
files-lock-line-read-write = あなたはこのファイルを、他プロセスからの読み書き禁止モードでロックしています。
files-lock-line-none = あなたはこのファイルをロックしていません。

## The file property (STR_DLGFLPROP_...)

# One line each: a name, two blanks and the value
files-property-name = ファイル名  { $path }
files-property-encoding = 文字コード  { $encoding }
files-property-encoding-bom = 文字コード  { $encoding } BOM 付
files-property-eol = 改行コード  { $name }
files-property-lines = 行数  { $count }行
files-property-rows = レイアウト行数  { $count }行
files-property-view-mode = ビューモードで開いています。
files-property-modified = 変更されています。
files-property-not-modified = 変更されていません。
files-property-file-info = --ファイル情報-----------------
files-property-attributes = ファイル属性{"  "}
files-property-attributes-read-only = ファイル属性  /読み取り専用
files-property-created = 作成日時  { $time }
files-property-updated = 更新日時  { $time }
files-property-accessed = アクセス日時  { $time }
files-property-size = ファイルサイズ  { $size } バイト
# A time in the lines above: STR_DLGFLPROP_YMDHMS. The numbers of the day have no 0 before them, $time is 09:05:03
files-property-time = { $year }年{ $month }月{ $day }日 { $time }

## Keeping the documents that are not saved

# The question when the function was turned off: what is kept can be deleted or kept
files-unsaved-off = 保存していない文書を残す機能をオフにしました。
files-unsaved-clear-question = 今まで残した内容（次の起動で戻すためのコピー）を消しますか。
files-unsaved-clear-delete = 消す
files-unsaved-clear-keep = 残す
# The status bar, so they are short. $count is a number of documents
files-unsaved-copy-failed = 保存していない文書のコピーを書けない、または消せないものがあります。
files-unsaved-locked = 別のマツエディタが使っているため、保存していない文書を残しません。
files-unsaved-no-folder = 保存していない文書を残すフォルダーを使えません。
files-unsaved-clear-failed = 別のマツエディタが使っているか、フォルダーを使えないため、残したコピーを消せませんでした。
files-unsaved-too-big = 大きいため、保存していない内容を残しません。
files-unsaved-restored = 前回の未保存の文書を{ $count }件戻しました。
files-unsaved-restored-changed = { $count }件はディスク上のファイルが変わっています。
files-unsaved-restored-rejected = { $count }件は読めなかったため rejected フォルダーに移しました。
# Between two of the three sentences above
files-unsaved-restored-separator = {""}

## The status bar and the message boxes of a window

# $name is the name of a function in macros
files-function-not-ready = { $name } はまだ使えない
files-no-file = ファイルがないので使えない
# Opening the command prompt or the like. $what is the program, in English; $reason is an error
files-shell-unavailable = { $what } はこの環境では使えない
files-shell-failed = 開けなかった: { $reason }
# The shell of a tab
files-shell-tab-failed = シェルを起動できません: { $reason }
# $first is the first problem of the settings file, $count the number of the others
files-settings-problems = matsu.ini: { $first } (ほか { $count } 件)
# STR_ERR_TAGJMP1 and STR_ERR_TAGJMPBK1
files-tag-jump-failed = タグジャンプできません
files-tag-jump-back-failed = タグジャンプバックできません
files-reconvert-failed = 再変換できない: { $reason }
files-pane-macro-running = マクロの実行中は、その画面の分割を解除できない
files-no-profile-place = プロファイルの一覧を置く場所がありません
# STR_ERR_DLGEDITWND13, the first line of the codes of a character. Two tabs and the character follow
files-codes-character = 文字:

## The preview of a document in a tab

# $title is the title of the window, the name of the document or its path
preview-caption = プレビュー: { $title }
# The line above the preview. $format is Markdown ...
preview-header = { $format } のプレビュー: { $name }
preview-header-too-large = （大きいので、プレビューしません。{ $max } MiB までのファイルを表示します）
preview-header-cut = （大きいので、先頭の { $size } KiB だけを表示しています）
preview-too-large = 大きいので、プレビューしません（{ $max } MiB までのファイルを表示します）。

## Editing: the message boxes and the status bar

# A selection that is too large to copy or to cut, in MB
edit-copy-too-big = 選択範囲が大きすぎる（{ $size } MB。上限は { $max } MB）ので、コピーできません。範囲を小さくしてやり直してください。
edit-cut-too-big = 選択範囲が大きすぎる（{ $size } MB。上限は { $max } MB）ので、切り取りできません。文字は削除していません。範囲を小さくしてやり直してください。
edit-copy-html-long-line = 選択範囲に長すぎる行（{ $size } MB。上限は { $max } MB）があるので、色付きHTMLをコピーできません。範囲を小さくしてやり直してください。
# The same for the functions that change a range
edit-sort-too-big = 対象の範囲が大きすぎる（{ $size } MB。上限は { $max } MB）ので、並べ替えできません。文字は変更していません。範囲を小さくしてやり直してください。
edit-merge-too-big = 対象の範囲が大きすぎる（{ $size } MB。上限は { $max } MB）ので、マージできません。文字は変更していません。範囲を小さくしてやり直してください。
edit-trim-too-big = 対象の範囲が大きすぎる（{ $size } MB。上限は { $max } MB）ので、トリムできません。文字は変更していません。範囲を小さくしてやり直してください。
edit-convert-too-big = 対象の範囲が大きすぎる（{ $size } MB。上限は { $max } MB）ので、変換できません。文字は変更していません。範囲を小さくしてやり直してください。
# STR_ERR_DLGEDITVWCMDNW7 and STR_ERR_DLGEDITVWCMDNW8
edit-merged = { $count }行をマージしました。
edit-nothing-to-merge = マージ可能な行がみつかりませんでした。
# STR_ERR_UNINDENT1
edit-unindent-selection-only = ★逆インデントは選択時のみ

## The right-click menu of the help for keywords

# STR_MENU_KEYWORDINFO and STR_MENU_OPENKEYWORDDIC
keyhelp-copy = キーワードの説明をクリップボードにコピー
keyhelp-open = キーワード辞書を開く

## The header and the footer of a page, the title of a window

# STR_NOT_SAVED: in the place of the date and the time of the file
print-not-saved = (保存されていません)
# STR_PREVIEW_ONLY: in the place of the number of the page
print-preview-only = (印刷プレビューでのみ使用できます)
# STR_ERR_DLGPRNPRVW3_1, and a layout that was stopped
print-no-printable-area = 印刷ページ設定エラー:印字可能領域がありません
print-layout-stopped = 割り付けを中止しました

## Read aloud by a screen reader, not drawn

# The view of the text, and the print preview in its place
a11y-editor = テキストエディタ
a11y-print-preview = 印刷プレビュー
# An item of a menu: its name, its shortcut and its state
a11y-separator = 、
a11y-checked = チェック済み
a11y-unavailable = 使用不可
