### The texts of the one-liners, of sending to a generative AI (the two windows before it, the log), of the options
### of a plugin, of running on a database, and of the shell tab.
###
### Those of the dialog of the options of a plugin, and the texts of the database with a comment that says so, are from
### Sakura Editor (https://github.com/sakura-editor/sakura, commit 48db6c7c25e2d98bdf47baab201826b4da8c7303),
### sakura_core/sakura_rc.rc, and were changed: the access keys are written `(X)`, not `(&X)`, and a database stands
### in the place of Oracle SQL*Plus. The others are not Sakura's.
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
### What a text says about what is sent, kept, run or changed is a promise to the user. Translate it so that it says
### exactly the same, no weaker and no stronger.
### $reason is why something failed: an error, or another text.

## ワンライナー: the dialog

oneliner-title = ワンライナーを入力して実行
oneliner-run = 実行(E)
oneliner-register = 登録...(T)
# The place of the result, and its three choices
oneliner-place = 結果の置き場所
oneliner-replace = 置き換える(R)
oneliner-next-line = 次の行に入れる(N)
oneliner-output = アウトプットに出す(O)
oneliner-input-note = 選んだ文字列 (なければ文書全体) が標準入力に渡されます。
# The hints in the empty boxes of the line and of the name
oneliner-line-hint = ワンライナー (例: sort -u)
oneliner-name-hint = 名前
oneliner-history = 履歴
oneliner-no-history = (履歴なし)
# Beside the box of the name
oneliner-register-ok = 登録
oneliner-register-back = 戻る
# What the dialog says under the choices
oneliner-no-line = ワンライナーを入力してください。
oneliner-no-line-to-register = 登録するワンライナーを入力してください。
oneliner-registered = ワンライナー { $number } に登録しました。
oneliner-error-full = 登録できるワンライナー ({ $max } 個) がすべて使われています。設定で空きを作ってください。
oneliner-error-empty = ワンライナーが空です。
oneliner-error-line-break = 名前とワンライナーは 1 行で書いてください。
oneliner-error-name-too-long = 名前が長すぎます。
oneliner-error-line-too-long = ワンライナーが長すぎます。
oneliner-error-cannot-register = 登録できません: { $reason }

## ワンライナー: the messages of a run

oneliner-not-registered = ワンライナー { $number } は登録されていません。
# 「枠」 is a numbered place for a one-liner in the settings, as in settings-oneliner-state-ai
oneliner-ai-slot = この枠は生成 AI の枠です。生成 AI の設定に移してください。
oneliner-cannot-edit = このウィンドウは編集できないので、ワンライナーを実行しません。
oneliner-canceled = ワンライナーを中断しました。
# $line: the command line
oneliner-failed =
    ワンライナーの実行に失敗しました。

    { $line }

    { $reason }
oneliner-error-shell =
    シェルの設定を使えません。
    { $reason }
oneliner-error-encoding = 入力に、シェル (cmd) の文字コードで表せない文字 (絵文字など) があります。実行しませんでした。
oneliner-error-input =
    入力を読めませんでした。
    { $reason }
oneliner-error-shell-start =
    シェル { $program } を起動できませんでした。
    { $reason }
oneliner-error-output-too-large = 出力が { $size } MiB を超えたので、止めました。文書は変えていません。
oneliner-error-input-unchanged =
    入力を読めませんでした。文書は変えていません。
    { $reason }
oneliner-error-cannot-insert =
    結果を文書に入れられませんでした。文書は変えていません。
    { $reason }
# Lines of the output window. The code writes a `#` before the first.
oneliner-stderr = 標準エラー出力
oneliner-truncated = (以降は省略しました)
# A hint that PowerShell writes after the error of a line that does not use $input. The code of a script has it in single
# quotation marks: no text can have a ' in it.
oneliner-powershell-hint = 選択範囲は $input で読めます（例: $input | ForEach-Object {"{"} $_.ToUpper() {"}"}）
oneliner-document-changed = 文書が変わったので、結果を入れませんでした。
# Why a run has no answer, in the AI log
oneliner-log-busy = 別のコマンドを実行中だったので、中断しました。
oneliner-log-closed = 文書が閉じられたので、中断しました。
oneliner-log-canceled = キャンセルで中断しました。

## 生成 AI: the menu and the messages

# The submenu of the destinations, for sending without instructions
ai-send-plain-menu = そのまま送る
# At the top of the window before sending, without instructions
ai-send-plain-notice = 選んだ文字列が、そのままプロンプトとして送られます
# The same when nothing is selected
ai-send-plain-notice-document = 文書全体が、そのままプロンプトとして送られます
ai-send-not-registered = 生成 AI の送り先 { $number } は登録されていません。
ai-send-no-destination = 生成 AI の送り先が登録されていません。
ai-send-cannot-edit = このウィンドウは編集できないので、生成 AI に送りません。
ai-send-no-text = 送る文字がありません。生成 AI に送りませんでした。
ai-send-cannot-read =
    送る文字を読めませんでした。
    { $reason }
ai-send-no-folder =
    作業用のフォルダーを作れませんでした。
    { $reason }
ai-send-declined = 生成 AI に送らないので、送信しませんでした。
# Another dialog is open. In the AI log too
ai-send-not-shown = 確認の窓を出せなかったので、送信しませんでした。
ai-send-changed = 文書か設定が変わったので、送信しませんでした。
ai-send-document-changed = 文書が変わったので、送信しませんでした。
ai-send-no-log = AI ログを開けないので、送信しませんでした。
# $command: command-f-ai-log-show. Short: it stands in the status bar beside the selection.
ai-send-recorded = AI ログに記録しました（「{ $command }」）
# A text was longer than the log keeps
ai-send-recorded-part = AI ログに先頭だけ記録しました（「{ $command }」）
# The log was closed meanwhile, or its limit dropped the record
ai-send-not-recorded = AI ログに記録は残っていません。
# In the AI log. $button: ai-confirm-dont-send
ai-send-log-declined = 送りませんでした。確認の窓で「{ $button }」が選ばれたか、窓が閉じられました。
# When the program starts: the 「枠」 of the one-liners that were for an AI move to the section [AI] of matsu.ini
ai-send-move-failed = ワンライナーの生成 AI の枠を、生成 AI の送り先（[AI]）に移せませんでした: { $reason }。その枠は、移せるまで動きません。
ai-send-moved = ワンライナーの生成 AI の枠 { $count } 個を、生成 AI の送り先（[AI]）に移しました。移した枠を呼んでいたキー割り当て・カスタムメニュー・ツールバー・マクロ（F_ONELINER_n、OneLinern）は、もう届きません。
ai-send-move-full = 生成 AI の送り先（[AI]）が満杯で、ワンライナーの生成 AI の枠 { $count } 個を移せませんでした。空きができるまで、その枠は動きません。

## 生成 AI: the window before sending

ai-confirm-title = AI に送る前の確認
# The two buttons, of the window with instructions too. They must be impossible to mix up.
ai-confirm-send = 送る
ai-confirm-dont-send = 送らない
ai-confirm-dont-ask = 次から聞かない（この送り先だけ）
ai-confirm-destination = 送り先: { $name }
ai-confirm-command = コマンド: { $command }
# The counts, as texts (`12,345`, `24 KB`); the second when there are at least $chars characters
ai-confirm-counts = { $chars } 文字 / { $lines } 行 / { $size }
ai-confirm-counts-at-least = { $chars } 文字以上 / { $lines } 行 / { $size }
# $button: ai-confirm-dont-send
ai-confirm-large = テキストが大きい（{ $size } を超えています）。本当に全部を送るか確かめてください。初めに選ばれているのは「{ $button }」です。
# $count: a number as a text (`1,234`)
ai-confirm-secrets = 警告: 秘密（API キー、トークン、秘密鍵など）に見える行が { $count } 行あります。一部を伏せて表示しています。
# $kinds: names of kinds of secrets, with ai-confirm-secret-separator between them; $text: the line
ai-confirm-secret-line = { $line } 行目 ({ $kinds }): { $text }
ai-confirm-secret-separator = 、
# The names of the kinds
ai-confirm-secret-api-key = API キー (sk-)
ai-confirm-secret-github = GitHub のトークン
ai-confirm-secret-gitlab = GitLab のトークン
ai-confirm-secret-aws = AWS のアクセスキー
ai-confirm-secret-private-key = 秘密鍵
ai-confirm-secret-slack = Slack のトークン
ai-confirm-secret-google = Google の API キー
ai-confirm-secret-stripe = Stripe のキー
ai-confirm-secret-jwt = JWT
ai-confirm-secret-bearer = Bearer トークン
ai-confirm-secret-url-password = URL の中のパスワード
ai-confirm-more-secrets = ほか { $count } 行
ai-confirm-text = 送る文字（最初と最後。秘密に見える部分は伏せています）
ai-confirm-empty = （空）
# Between the beginning and the end of the text. $count: a number as a text (`1,234`)
ai-confirm-omitted = （{ $count } 行を省略）
ai-confirm-partly-checked = 大きいので、秘密に見える行の検査は先頭の一部だけです。文字数は少なく数えています。
ai-confirm-tools-note = MATSU Editor は、このコマンドのフラグが AI のツールを本当に切るかを確かめられません。
ai-confirm-secrets-note = 秘密に見える行の検査は形によるものです。見つけられない秘密もあります。
# Said by a screen reader
ai-confirm-text-name = 送る文字
ai-confirm-secrets-name = 秘密に見える行

## 生成 AI: the window with instructions

ai-ask-title = AI に指示をつけて送る
ai-ask-instructions = 指示（どうするか）
ai-ask-hint = どうするかを書く（例: 英語に翻訳して）
ai-ask-history = これまでの指示（クリックで入れる。空の欄で ↑ ↓ でも選べます）
ai-ask-destinations = 送り先
# Above the text, with instructions and without
ai-ask-lead = 指示と選んだ文字列をつないだ内容が、そのまま標準入力で送られます
ai-ask-lead-empty = 指示が空です。指示を入れると、送る内容がここに出ます（いまは選んだ文字列だけを出しています）
# The same two when nothing is selected
ai-ask-lead-document = 指示と文書全体をつないだ内容が、そのまま標準入力で送られます
ai-ask-lead-empty-document = 指示が空です。指示を入れると、送る内容がここに出ます（いまは文書全体だけを出しています）
# Said by a screen reader
ai-ask-instructions-name = 指示
ai-ask-history-name = これまでの指示

## AI ログ

# The caption of the tab and the title of the window
ai-log-caption = AI ログ
ai-log-tooltip = AI ログ: 生成 AI に送った文と答え（メモリだけに持ち、タブを閉じると消えます）
# The line above the records
ai-log-header = AI ログ: 生成 AI に送った文と、その答え（メモリだけに持ち、ファイルには書きません。タブを閉じると消えます）
# The records are Markdown, and the code writes its marks (`**`, `*`). So a text here has none of these characters, and
# does not start like a list or a heading (tested in ai_log/records.rs).
ai-log-empty = まだ記録がありません。
# $time: `2026-11-13 09:05:07`
ai-log-started = 開始: { $time }
# $running: ai-log-running-word, in bold
ai-log-running = 状態: { $running }
ai-log-running-word = 実行中
# $code: the exit code; $time: ai-log-seconds or ai-log-minutes
ai-log-ended = 状態: 終了コード { $code }、{ $time }
ai-log-ended-without-code = 状態: 終了コードなし、{ $time }
# $seconds: a number as a text (`1.25`)
ai-log-seconds = { $seconds } 秒
ai-log-minutes = { $minutes } 分 { $seconds } 秒
ai-log-mode-a = モード: a（選んだ文字列をそのまま送った）
# Nothing was selected
ai-log-mode-a-document = モード: a（文書全体をそのまま送った）
ai-log-mode-b = モード: b（指示をつけて送った）
# Nothing was sent: the user declined, or the command did not start
ai-log-mode-a-not-sent = モード: a（送っていない）
ai-log-mode-b-not-sent = モード: b（送っていない）
# The headings of the texts of a record
ai-log-command-line = コマンド行
ai-log-instructions = 指示
ai-log-input = 入力
ai-log-answer = 答え（標準出力）
ai-log-stderr = 標準エラー
# Directly after a heading
ai-log-characters = （{ $count } 文字）
ai-log-cut = 長いので、先頭の { $size } KiB だけを残しました（元は { $original } バイト）。
# In place of a text that is empty
ai-log-none = （なし）

## プラグインの設定 (the dialog IDD_PLUGIN_OPTION)

# $name: the name of the plugin
plugin-option-title = { $name } プラグインの設定
plugin-option-note = プラグインのオプションを設定してください
plugin-option-none = 指定できるオプションがありません
plugin-option-item = 項目
plugin-option-value = 値
plugin-option-value-label = 値：
plugin-option-readme = ReadMe(M)
# The title of the system's dialog for a folder. $label: the name of the option
plugin-option-select-folder = { $label }の選択

## プラグインの設定: texts of MATSU Editor

plugin-option-cannot-save =
    オプションを保存できませんでした
    理由：{ $reason }
# Said by a screen reader: the list, a row of it, the words for a box that is checked or not, and buttons
plugin-option-list-name = オプション
plugin-option-row-name = { $label }、{ $value }
plugin-option-on = オン
plugin-option-off = オフ
plugin-option-browse-name = フォルダーの選択
plugin-option-up-name = 増やす
plugin-option-down-name = 減らす

## データベースで実行

# `Default=`, `Command=`, `Kind=`, [Database] and [Connection.…] are what stands in databases.ini. The name after
# `Connection.` is an example.
database-no-place = データベースの接続の設定ファイル（databases.ini）の場所が決められません。
# $path: the file
database-cannot-read =
    接続の設定ファイルを読めません。

    { $path }

    { $reason }
# $command: command-f-plsql-compile-on-database-choice
database-no-default =
    使うデータベースの接続が決まっていません。

    { $path }
    の [Database] の Default= に、[Connection.名前] の名前を書いてください。

    接続を選んで実行するだけなら、ツールメニューの「{ $command }」を使えます。
database-cannot-use =
    接続を使えません。

    { $path }

    { $reason }
# What is wrong with a connection. $name in the first is in quotation marks.
database-problem-name = 接続の名前 { $name } は使えません。
database-problem-kind = 接続 { $name } の Kind={ $value } は知らない種類です。
database-problem-encoding = 接続 { $name } の文字コード { $value } は知らない名前です。
database-problem-no-command = 接続 { $name } に Command= がありません。
database-problem-no-default = Default={ $name } の接続が、ファイルにありません。
# The file is not there yet: the question, its buttons and the answer
database-example-question =
    データベースの接続の設定ファイルがありません。

    { $path }

    例の入ったファイルを作りますか？
database-example-create = 作る
database-example-dont-create = 作らない
database-example-made =
    作りました。

    { $path }

    使う接続を選んで、[Database] の Default= にその名前を書いてください。psql、mysql、sqlite3 の例は実物のクライアントで確かめましたが、sqlplus、sqlcmd、bq の例は確かめていません。どの例も、ホスト名やデータベース名は自分のものに直してください。パスワードは書かないでください。
database-example-failed =
    ファイルを作れません。

    { $path }

    { $reason }
# The dialog that chooses a connection
database-choose-title = 接続を選んでデータベースで実行
database-choose-message = 実行する接続を選んでください。
# In place of the command of a connection. $word: how it gives the password (`-p`, `--password=`)
database-choose-password = （パスワードが書かれているようです: { $word }。実行できません）
# Under the list. $problems: sentences, the texts database-problem-…
database-choose-problems = 使えない接続があります。{ $problems }
# A row of the list, said by a screen reader
database-choose-row-name = { $name }、{ $kind }、{ $command }
database-choose-none =
    選べる接続がありません。

    { $path }
    に [Connection.名前] を書いてください。
# Before a run. $word: as in database-choose-password
database-password = 接続 { $name } のコマンドにパスワードが書かれているようです（{ $word }）。

    パスワードはコマンドに書かず、クライアントの仕組み（~/.pgpass、mysql_config_editor、Oracle Wallet、gcloud auth、Windows の統合認証など）に任せてください。実行しません。
# STR_ERR_CEDITVIEW_CMD18 of Sakura. $title: the document
database-save-question =
    { $title }
    は変更されています。 データベースで実行する前に保存しますか？
database-save-yes = はい
database-save-no = いいえ
# STR_ERR_CEDITVIEW_CMD21 of Sakura
database-not-saved = SQLをファイルに保存しないとデータベースで実行できません。
database-file-name-unreadable = ファイルの名前が文字として読めないので、実行できません。
database-cannot-run =
    接続 { $name } を実行できません。

    { $reason }
database-error-no-file = 実行するファイルがありません。
# $character: the character, the name of a blank (database-error-character-…), or a code (U+000A)
database-error-file-name = ファイルの名前に、コマンドに安全に渡せない文字（{ $character }）があります。名前を変えてから実行してください。接続のコマンドが psql や mysql などのクライアントで始まる 1 つのコマンドなら、空白などの入った名前も使えます。
# $character of database-error-file-name when it is a blank, which cannot be seen
database-error-character-space = 空白
database-error-character-wide-space = 全角の空白
database-error-escape = 接続のコマンドで、$F の直前に \ か ^ があります。ファイルの名前を安全に渡せないので、書き直してください。
database-error-too-long = コマンドが長すぎます（{ $max } 文字まで）。ファイルの場所を短くするか、接続のコマンドを短くしてください。

## シェルのタブ

# The title of the window, and what a screen reader says. $title: the title or the name of the shell
terminal-title = シェル: { $title }
# The caption of the tab when the shell has ended
terminal-caption-ended = { $title } (終了)
# In place of the name of a shell that has none
terminal-no-name = シェル
# In the status bar; the code writes the size of the terminal after it
terminal-ended = シェルが終了しました
terminal-ended-with-code = シェルが終了しました（終了コード { $code }）
# The questions have the buttons common-box-yes and common-box-no
terminal-close-one = シェルが動いています。閉じると、シェルとその中で動いているプログラムが終わります。閉じますか?
# $count: 2 or more
terminal-close-many = シェルが { $count } 個動いています。閉じると、シェルとその中で動いているプログラムが終わります。閉じますか?
# $lines: 2 or more
terminal-paste-question = { $lines } 行のテキストを貼り付けます。シェルでは、貼り付けた行が改行ごとにコマンドとして実行されることがあります。貼り付けますか?
# $address: the address of the link
terminal-link-question =
    次のリンクをブラウザーで開きますか?
    { $address }
terminal-link-refused =
    このリンクは開けません。開けるのは http と https のリンクだけです（ユーザー名つきのアドレスも開きません）。
    { $address }
