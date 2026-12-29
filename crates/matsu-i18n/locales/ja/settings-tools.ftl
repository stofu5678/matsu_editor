### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー,
### 生成 AI.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the
### names and the reasons in a message are values.
### The texts under "Texts of MATSU Editor", and the pages シェル, ワンライナー and 生成 AI, are not Sakura's.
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

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = マクロフォルダー
settings-macro-python-dir = Pythonフォルダー
settings-macro-name = 名前(&N)
settings-macro-id = Id:
settings-macro-file = &File
# Puts the boxes into the row of the list that has the number of the box Id
settings-macro-register = 設定(&A)
settings-macro-reload = マクロを実行するたびにファイルを読み込みなおす（&L）
settings-macro-cancel-timer = キャンセル確認待ち時間
settings-macro-cancel-timer-after = 秒
# Stands before the three check boxes that follow: when the macro runs by itself
settings-macro-auto-run = 自動実行:
settings-macro-on-opened = 新規／開ファイル後(&O)
settings-macro-on-type-changed = タイプ変更後(&T)
settings-macro-on-save = ファイル保存前(&S)

# The titles of the list. The columns are narrow
settings-macro-list-number = 番号
settings-macro-list-name = マクロ名
settings-macro-list-file = ファイル名
settings-macro-list-reload = 実行時に読み込み
settings-macro-list-auto-run = 自動実行

# The title of the dialog that chooses the folder
settings-macro-choose-dir = Macroディレクトリの選択

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = プラグインを有効にする(&E)
settings-plugin-open-folder = フォルダーを開く(&F)
settings-plugin-search-new = 新規プラグインを追加(&I)
settings-plugin-install-zip = ZIPプラグインを導入(&Z)
settings-plugin-list = プラグイン一覧
settings-plugin-remove = 削除(&R)
settings-plugin-option = 設定(&P)
settings-plugin-readme = ReadMe(&M)
settings-plugin-url = 配布元(&D)

# What is told of the selected plugin, under the list
settings-plugin-description = 説明
settings-plugin-author = 作者
settings-plugin-version = バージョン

# The titles of the list
settings-plugin-list-number = 番号
settings-plugin-list-name = プラグイン名
settings-plugin-list-state = 状態
settings-plugin-list-folder = フォルダー

# The state of a plugin that was added, updated or removed in this dialog: OK writes it
settings-plugin-state-added = 追加
settings-plugin-state-updated = 更新
settings-plugin-state-deleted = 削除

# The messages
settings-plugin-cannot-set-options =
    プラグインはこのウィンドウで読み込まれていないか、フォルダーが異なるため
    設定を変更できません
settings-plugin-cannot-open-readme = ReadMeファイルが開けません
settings-plugin-no-readme = ReadMeファイルが見つかりません{" "}
settings-plugin-cannot-create-folder = プラグインフォルダーを作成出来ません
settings-plugin-no-folder = プラグインフォルダーがありません
settings-plugin-nothing-new = 新しいプラグインは見つかりませんでした
settings-plugin-canceled = キャンセルされました
settings-plugin-remove-question = { $folder } を削除しますか
settings-plugin-same-id-question =
    同じプラグインが別の名前でインストールされています。上書きしますか？
    　はい　→　新しい「{ $new }」を使用
    　いいえ→　インストール済みの「{ $old }」を使用
settings-plugin-not-installed =
    プラグイン「{ $folder }」をインストールできませんでした
    理由：{ $reason }
settings-plugin-zip-not-installed =
    プラグイン「{ $file }」をインストールできませんでした
    理由：{ $reason }
settings-plugin-zip-question =
    「{ $file }」は既にインストールされています
    上書きしますか？
settings-plugin-zip-not-unpacked =
    ZIPプラグイン「{ $file }」の解凍に失敗しました
    { $reason }

# Why a plugin was not installed: the reason in the two messages above. Plugin.ID is an entry of plugin.def
settings-plugin-error-no-definition = プラグイン定義ファイル（plugin.def）がありません
settings-plugin-error-no-id = Plugin.IDがありません
settings-plugin-error-reserved-char = Plugin.IDに"{ $characters }"は使用できません
settings-plugin-error-id-digit = Plugin.IDの先頭に数字は使用できません
settings-plugin-error-table-full = プラグインをこれ以上登録できません
settings-plugin-error-same-id = ユーザーキャンセル

## Texts of MATSU Editor: マクロ

# The buttons that choose a folder, and their names, which are read aloud by a screen reader
settings-macro-dir-ref = ...
settings-macro-dir-ref-name = マクロフォルダーを参照
settings-macro-python-ref = ...
settings-macro-python-ref-name = Pythonフォルダーを参照
# The name of the list
settings-macro-list = 登録マクロ

## Texts of MATSU Editor: プラグイン

settings-plugin-enable-one = 有効にする(&V)
settings-plugin-disable-one = 無効にする(&N)
settings-plugin-run-test = 試しに実行(&T)
settings-plugin-list-id = ID
# The name of a list that is not shown: the files of the plugins that the user agreed to
settings-plugin-agreed = 同意したファイル

# The state of a plugin
settings-plugin-state-enabled = 有効
settings-plugin-state-disabled = 無効
settings-plugin-state-changed = 変更あり（停止）
settings-plugin-state-stopped = 停止（失敗が続きました）
settings-plugin-state-not-found = 見つかりません
# As settings-plugin-state-added and -updated, for a plugin that was enabled too, and for one that MATSU Editor cannot
# run, with the reason
settings-plugin-state-added-enabled = 追加・有効
settings-plugin-state-updated-enabled = 更新・有効
settings-plugin-state-added-with-reason = 追加（{ $reason }）
settings-plugin-state-updated-with-reason = 更新（{ $reason }）

# Why MATSU Editor cannot run a plugin
settings-plugin-unsupported-dll = DLL プラグインは使えません
settings-plugin-unsupported-vbscript = VBScript は使えません
settings-plugin-unsupported-no-type = 種別がありません
settings-plugin-unsupported-type = 種別「{ $kind }」は使えません

# Why a plugin was not installed
settings-plugin-error-id-too-long = Plugin.IDは63文字までです
settings-plugin-error-folder-too-long = フォルダー名は63文字までです

# The buttons of the questions
settings-plugin-box-yes = はい
settings-plugin-box-no = いいえ
settings-plugin-box-add = 追加
settings-plugin-box-skip = 追加しない
settings-plugin-box-enable = 有効にする

# The title of the dialog that chooses the file
settings-plugin-choose-zip = ZIPファイルを選んでください

# The messages. 「プラグインを有効にする」 is settings-plugin-enable, 「有効にする」 is settings-plugin-enable-one
settings-plugin-add-question = プラグイン「{ $folder }」を追加しますか？（追加しただけでは動きません）
settings-plugin-enable-question = プラグイン「{ $name }」を有効にしますか？
settings-plugin-definition-unreadable = プラグイン定義ファイル（plugin.def）を読めません
settings-plugin-folder-not-found = プラグインのフォルダーが見つかりません
settings-plugin-files-unreadable =
    プラグインのファイルを調べられませんでした
    理由：{ $reason }
settings-plugin-files-changed = 確認している間にプラグインのファイルが変わりました。もう一度「有効にする」を押してください
settings-plugin-test-no-window = プラグインを動かす文書のウィンドウがありません
settings-plugin-test-not-enabled = 「プラグインを有効にする」が入っていません。入れて OK で保存してから試してください
settings-plugin-test-not-saved = 「プラグインを有効にする」を OK で保存してから試してください

# What the user reads before a plugin is added or enabled: each text is a line or a heading
settings-plugin-confirm-name = 名前: { $value }
settings-plugin-confirm-author = 作者: { $value }
settings-plugin-confirm-version = バージョン: { $value }
settings-plugin-confirm-url = 配布元: { $value }
settings-plugin-confirm-folder = フォルダー: { $value }
# In place of a value above that the plugin does not have
settings-plugin-confirm-none = （なし）
settings-plugin-confirm-folder-not-found = （見つかりません）
settings-plugin-confirm-when = 動くとき:
settings-plugin-confirm-languages = 使う言語（処理系）:
# A line under one of the two headings above
settings-plugin-confirm-item = ・{ $text }
settings-plugin-confirm-language = { $language }（{ $interpreter }）
settings-plugin-confirm-unknown-language = MATSU Editor が知らない種類（.{ $extension }）
settings-plugin-confirm-warning = このプラグインはあなたの権限で、制限なしに動きます。信頼できる配布元のものだけを有効にしてください。

# When the plugin runs
settings-plugin-when-command = メニュー・ツールバー・キーで選んだとき（自分で選んだときだけ）
settings-plugin-when-editor-start = ウィンドウを開いたときに自動で動く
settings-plugin-when-editor-end = ウィンドウを閉じるときに自動で動く
settings-plugin-when-document-open = ファイルを開いた後に自動で動く
settings-plugin-when-document-close = ファイルを閉じる前に自動で動く
settings-plugin-when-before-save = ファイルを保存する前に自動で動く
settings-plugin-when-after-save = ファイルを保存した後に自動で動く
settings-plugin-when-outline = アウトライン解析のときに動く
settings-plugin-when-smart-indent = 改行などを入力した後に自動で動く
settings-plugin-when-complement = 入力補完の候補を探すときに動く
settings-plugin-when-unknown = （動くときが定義にありません）

## シェル

settings-terminal-group-shell = シェル
settings-terminal-shell = コマンドライン(&C):
# The command lines are examples for the box above: on Windows, and on the other systems
settings-terminal-example-windows = 例: cmd.exe /K title "マツエディタ"    pwsh.exe -NoLogo
settings-terminal-example-unix = 例: /bin/zsh -l    /usr/bin/fish --login
settings-terminal-shell-note =
    プログラムと引数を、コマンドラインのとおりに書きます。
    空のときは、この環境の既定のシェルです
    (Windows は PowerShell、macOS と Linux はログインシェル)。
    macOS と Linux では、~ や $HOME は展開されません。
settings-terminal-group-scrollback = スクロールバック
settings-terminal-scrollback = 保持する行数(&L):
settings-terminal-scrollback-note = 0 から 50000 行まで。タブ 1 枚あたり、1 万行で約 29 MB のメモリを使います。
settings-terminal-new-tabs-note =
    シェルと行数は、新しく開くシェルのタブから使われます。
    開いているタブは、そのままです。
# On macOS only. Option and Meta are keys
settings-terminal-group-keyboard = キーボード
settings-terminal-option-as-meta = Option を Meta として使う(&M)
settings-terminal-option-as-meta-note =
    オンのとき、Option+キーで ESC とそのキーを送ります。
    オフのときは、Option で入る文字を入力します。

# In red under the box, while its command line cannot be used
settings-terminal-problem-quote = 引用符が閉じていません。このままでは、既定のシェルを使います。
settings-terminal-problem-no-program = プログラムがありません。このままでは、既定のシェルを使います。

## ワンライナー

settings-oneliner-name = 名前(&N)
settings-oneliner-id = Id:
settings-oneliner-command = コマンド(&C)
# Puts the boxes into the row of the list that has the number of the box Id
settings-oneliner-register = 設定(&A)
settings-oneliner-output = 結果の置き場所(&O)
settings-oneliner-output-replace = 置き換える
settings-oneliner-output-next-line = 次の行に入れる
settings-oneliner-output-window = アウトプットに出す
# 「シェル」 and 「生成 AI」 are pages of this window, 「生成 AI の枠」 is settings-oneliner-state-ai
settings-oneliner-note =
    選んだ文字列(選んでいないときは文書全体)を標準入力に渡し、出力を結果の置き場所に入れます。
    コマンドは 1 行で書きます。シェルは「シェル」のページのものです。
    コマンドのない番号は、登録されていません。
    生成 AI に送るには、「生成 AI」のページを使います。
    状態が「生成 AI の枠」の枠は、実行されません。生成 AI のページへ移せなかった枠で、ここでは変えられません(「生成 AI」のページに空きを作ると、次の起動で移ります)。

# The list: its name, which is read aloud by a screen reader, the titles, and the state of a row
settings-oneliner-list = 登録ワンライナー
settings-oneliner-list-number = 番号
settings-oneliner-list-name = 名前
settings-oneliner-list-command = コマンド
settings-oneliner-list-output = 結果の置き場所
settings-oneliner-list-state = 状態
settings-oneliner-state-ai = 生成 AI の枠

# Why the boxes cannot be put into the list (生成 AI has these messages too)
settings-oneliner-problem-name-break = 名前に改行は使えません。
settings-oneliner-problem-command-break = コマンドに改行は使えません。1 行で書いてください。
settings-oneliner-problem-name-too-long = 名前が長すぎます。{ $max } 文字までです(絵文字などは 2 文字に数えます)。
settings-oneliner-problem-command-too-long = コマンドが長すぎます。{ $max } 文字までです(絵文字などは 2 文字に数えます)。
settings-oneliner-problem-no-command = コマンドがないので、登録できません。コマンドを書くか、名前を消してください。
settings-oneliner-problem-ai-slot = この枠は生成 AI の枠のままです。変えられません。「生成 AI」のページに空きを作ると、次の起動で移ります。

## 生成 AI

settings-ai-modes-note =
    モード a は、選んだ文字列(選んでいないときは文書全体)をそのまま送ります。モード b は、入れた指示をつけて送ります。
    コマンドは、標準入力からプロンプトを読めるものを書きます。
settings-ai-name = 名前(&N)
settings-ai-id = Id:
settings-ai-command = コマンド(&C)
# Puts the boxes into the row of the list that has the number of the box Id
settings-ai-register = 設定(&A)
settings-ai-output = 結果の置き場所(&O)
settings-ai-output-replace = 置き換える
settings-ai-output-next-line = 次の行に入れる
settings-ai-output-log-only = ログのタブだけ
settings-ai-ask = 送る前に確認する(&K)

settings-ai-template = ひな形(&T)
settings-ai-template-none = (選んでください)
settings-ai-template-claude-code = Claude Code
settings-ai-template-codex-cli = Codex CLI
settings-ai-put-template = ひな形を入れる(&I)
# 「次の行に入れる」 is settings-ai-output-next-line
settings-ai-template-note =
    ひな形は、コマンドに例を入れ、結果の置き場所を「次の行に入れる」にします。ひな形に指示はありません。
    選んだ文字列が、そのままプロンプトとして標準入力で渡ります。
    ひな形の内容は、AI ツールの版で変わることがあります。

# 「シェル」 is a page of this window
settings-ai-log-note =
    送る内容と答えは、読み取り専用のログのタブに残ります。本文が外のサービスに出ることがあります。
    コマンドで AI のツールが切られているかは、MATSU Editor には分かりません。
    コマンドは 1 行で書きます。シェルは「シェル」のページのものです。コマンドのない番号は、登録されていません。

# The list: its name, which is read aloud by a screen reader, the titles, and the texts of the last column
settings-ai-list = 生成 AI の送り先
settings-ai-list-number = 番号
settings-ai-list-name = 名前
settings-ai-list-command = コマンド
settings-ai-list-output = 結果の置き場所
settings-ai-list-ask = 送る前の確認
settings-ai-ask-yes = する
settings-ai-ask-no = しない
