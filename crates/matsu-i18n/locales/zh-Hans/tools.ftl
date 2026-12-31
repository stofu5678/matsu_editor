### The texts of the one-liners, of sending to a generative AI (the two windows before it, the log), of the options
### of a plugin, of running on a database, and of the shell tab.
###
### The texts are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_zh-CN.rc, and were
### changed: the access keys are the letters of the Japanese texts, and the punctuation, the blanks and the values have
### the form of MATSU Editor (docs/translation.md).
### The texts that Sakura does not have, and those that say something else there than the Japanese ones here, were
### written for MATSU Editor.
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

## ワンライナー: the dialog

oneliner-title = 输入单行命令并执行
oneliner-run = 执行(E)
oneliner-register = 注册...(T)
# The place of the result, and its three choices
oneliner-place = 结果的位置
oneliner-replace = 替换(R)
oneliner-next-line = 插入到下一行(N)
oneliner-output = 输出窗口(O)
oneliner-input-note = 选中的字符串 (没有时为整个文档) 将传给标准输入。
# The hints in the empty boxes of the line and of the name
oneliner-line-hint = 单行命令 (例: sort -u)
oneliner-name-hint = 名称
oneliner-history = 历史记录
oneliner-no-history = (无历史记录)
# Beside the box of the name
oneliner-register-ok = 注册
oneliner-register-back = 返回
# What the dialog says under the choices
oneliner-no-line = 请输入单行命令。
oneliner-no-line-to-register = 请输入要注册的单行命令。
oneliner-registered = 已注册为单行命令 { $number }。
oneliner-error-full = 可注册的单行命令 ({ $max } 个) 已全部使用。请在设置中腾出空位。
oneliner-error-empty = 单行命令为空。
oneliner-error-line-break = 名称和单行命令请分别写成 1 行。
oneliner-error-name-too-long = 名称过长。
oneliner-error-line-too-long = 单行命令过长。
oneliner-error-cannot-register = 无法注册: { $reason }

## ワンライナー: the messages of a run

oneliner-not-registered = 单行命令 { $number } 未注册。
# 「枠」 is a numbered place for a one-liner in the settings, as in settings-oneliner-state-ai
oneliner-ai-slot = 此槽位是生成式 AI 槽位。请将其移到生成式 AI 设置中。
oneliner-cannot-edit = 此窗口无法编辑，因此不执行单行命令。
oneliner-canceled = 已停止单行命令。
# $line: the command line
oneliner-failed =
    执行单行命令失败。

    { $line }

    { $reason }
oneliner-error-shell =
    无法使用 Shell 的设置。
    { $reason }
oneliner-error-encoding = 输入中有 Shell (cmd) 的编码无法表示的字符 (表情符号等)。未执行。
oneliner-error-input =
    无法读取输入。
    { $reason }
oneliner-error-shell-start =
    无法启动 Shell { $program }。
    { $reason }
oneliner-error-output-too-large = 输出超过了 { $size } MiB，因此已停止。文档没有更改。
oneliner-error-input-unchanged =
    无法读取输入。文档没有更改。
    { $reason }
oneliner-error-cannot-insert =
    无法将结果放入文档。文档没有更改。
    { $reason }
# Lines of the output window. The code writes a `#` before the first.
oneliner-stderr = 标准错误输出
oneliner-truncated = (以下省略)
# A hint that PowerShell writes after the error of a line that does not use $input. The code of a script has it in single
# quotation marks: no text can have a ' in it.
oneliner-powershell-hint = 选中区域可用 $input 读取（例: $input | ForEach-Object {"{"} $_.ToUpper() {"}"}）
oneliner-document-changed = 文档已改变，因此未放入结果。
# Why a run has no answer, in the AI log
oneliner-log-busy = 正在执行另一个命令，因此已停止。
oneliner-log-closed = 文档已关闭，因此已停止。
oneliner-log-canceled = 已因取消而停止。

## 生成 AI: the menu and the messages

# The submenu of the destinations, for sending without instructions
ai-send-plain-menu = 原样发送
# At the top of the window before sending, without instructions
ai-send-plain-notice = 选中的字符串将原样作为提示词发送
# The same when nothing is selected
ai-send-plain-notice-document = 整个文档将原样作为提示词发送
ai-send-not-registered = 生成式 AI 发送目标 { $number } 未注册。
ai-send-no-destination = 没有注册生成式 AI 发送目标。
ai-send-cannot-edit = 此窗口无法编辑，因此不发送到生成式 AI。
ai-send-no-text = 没有要发送的文字。未发送到生成式 AI。
ai-send-cannot-read =
    无法读取要发送的文字。
    { $reason }
ai-send-no-folder =
    无法创建工作文件夹。
    { $reason }
ai-send-declined = 不发送到生成式 AI，因此未发送。
# Another dialog is open. In the AI log too
ai-send-not-shown = 无法显示确认窗口，因此未发送。
ai-send-changed = 文档或设置已改变，因此未发送。
ai-send-document-changed = 文档已改变，因此未发送。
ai-send-no-log = 无法打开 AI 日志，因此未发送。
# $command: command-f-ai-log-show. Short: it stands in the status bar beside the selection.
ai-send-recorded = 已记录到 AI 日志（“{ $command }”）
# A text was longer than the log keeps
ai-send-recorded-part = 仅将开头部分记录到 AI 日志（“{ $command }”）
# The log was closed meanwhile, or its limit dropped the record
ai-send-not-recorded = AI 日志中没有留下记录。
# In the AI log. $button: ai-confirm-dont-send
ai-send-log-declined = 未发送。在确认窗口中选择了“{ $button }”，或窗口被关闭。
# When the program starts: the 「枠」 of the one-liners that were for an AI move to the section [AI] of matsu.ini
ai-send-move-failed = 无法将单行命令中的生成式 AI 槽位移到生成式 AI 发送目标（[AI]）: { $reason }。这些槽位在移动之前不会运行。
ai-send-moved = 已将单行命令中的 { $count } 个生成式 AI 槽位移到生成式 AI 发送目标（[AI]）。曾调用这些槽位的按键绑定、自定义菜单、工具栏和宏（F_ONELINER_n、OneLinern）将无法再调用它们。
ai-send-move-full = 生成式 AI 发送目标（[AI]）已满，单行命令中的 { $count } 个生成式 AI 槽位未能移动。在有空位之前，这些槽位不会运行。

## 生成 AI: the window before sending

ai-confirm-title = 发送到 AI 前的确认
# The two buttons, of the window with instructions too. They must be impossible to mix up.
ai-confirm-send = 发送
ai-confirm-dont-send = 不发送
ai-confirm-dont-ask = 以后不再询问（仅限此发送目标）
ai-confirm-destination = 发送目标: { $name }
ai-confirm-command = 命令: { $command }
# The counts, as texts (`12,345`, `24 KB`); the second when there are at least $chars characters
ai-confirm-counts = { $chars } 个字符 / { $lines } 行 / { $size }
ai-confirm-counts-at-least = 至少 { $chars } 个字符 / { $lines } 行 / { $size }
# $button: ai-confirm-dont-send
ai-confirm-large = 文本较大（超过 { $size }）。请确认是否真的要全部发送。初始选中的是“{ $button }”。
# $count: a number as a text (`1,234`)
ai-confirm-secrets = 警告: 有 { $count } 行疑似包含机密信息（API 密钥、令牌、私钥等）。显示时已遮盖一部分。
# $kinds: names of kinds of secrets, with ai-confirm-secret-separator between them; $text: the line
ai-confirm-secret-line = 第 { $line } 行 ({ $kinds }): { $text }
ai-confirm-secret-separator = 、
# The names of the kinds
ai-confirm-secret-api-key = API 密钥 (sk-)
ai-confirm-secret-github = GitHub 令牌
ai-confirm-secret-gitlab = GitLab 令牌
ai-confirm-secret-aws = AWS 访问密钥
ai-confirm-secret-private-key = 私钥
ai-confirm-secret-slack = Slack 令牌
ai-confirm-secret-google = Google API 密钥
ai-confirm-secret-stripe = Stripe 密钥
ai-confirm-secret-jwt = JWT
ai-confirm-secret-bearer = Bearer 令牌
ai-confirm-secret-url-password = URL 中的密码
ai-confirm-more-secrets = 另有 { $count } 行
ai-confirm-text = 要发送的文字（开头和结尾。疑似机密信息的部分已遮盖）
ai-confirm-empty = （空）
# Between the beginning and the end of the text. $count: a number as a text (`1,234`)
ai-confirm-omitted = （省略 { $count } 行）
ai-confirm-partly-checked = 文本较大，因此只检查了开头一部分是否有疑似机密信息的行。字符数的统计值偏少。
ai-confirm-tools-note = MATSU Editor 无法确认此命令的标志是否真的会关闭 AI 的工具。
ai-confirm-secrets-note = 对疑似机密信息的行的检查只依据其形式。有些机密信息无法发现。
# Said by a screen reader
ai-confirm-text-name = 要发送的文字
ai-confirm-secrets-name = 疑似机密信息的行

## 生成 AI: the window with instructions

ai-ask-title = 附加指令发送到 AI
ai-ask-instructions = 指令（要做什么）
ai-ask-hint = 填写要做什么（例: 翻译成英语）
ai-ask-history = 以往的指令（单击可填入。在空白栏中也可用 ↑ ↓ 选择）
ai-ask-destinations = 发送目标
# Above the text, with instructions and without
ai-ask-lead = 指令和选中的字符串连接后的内容，将原样通过标准输入发送
ai-ask-lead-empty = 指令为空。输入指令后，要发送的内容会显示在这里（现在仅显示选中的字符串）
# The same two when nothing is selected
ai-ask-lead-document = 指令和整个文档连接后的内容，将原样通过标准输入发送
ai-ask-lead-empty-document = 指令为空。输入指令后，要发送的内容会显示在这里（现在仅显示整个文档）
# Said by a screen reader
ai-ask-instructions-name = 指令
ai-ask-history-name = 以往的指令

## AI ログ

# The caption of the tab and the title of the window
ai-log-caption = AI 日志
ai-log-tooltip = AI 日志: 发送到生成式 AI 的文字和回答（仅保存在内存中，关闭标签页后消失）
# The line above the records
ai-log-header = AI 日志: 发送到生成式 AI 的文字及其回答（仅保存在内存中，不写入文件。关闭标签页后消失）
# The records are Markdown, and the code writes its marks (`**`, `*`). So a text here has none of these characters, and
# does not start like a list or a heading (tested in ai_log/records.rs).
ai-log-empty = 还没有记录。
# $time: `2026-11-13 09:05:07`
ai-log-started = 开始: { $time }
# $running: ai-log-running-word, in bold
ai-log-running = 状态: { $running }
ai-log-running-word = 正在执行
# $code: the exit code; $time: ai-log-seconds or ai-log-minutes
ai-log-ended = 状态: 退出代码 { $code }、{ $time }
ai-log-ended-without-code = 状态: 无退出代码、{ $time }
# $seconds: a number as a text (`1.25`)
ai-log-seconds = { $seconds } 秒
ai-log-minutes = { $minutes } 分 { $seconds } 秒
ai-log-mode-a = 模式: a（已原样发送选中的字符串）
# Nothing was selected
ai-log-mode-a-document = 模式: a（已原样发送整个文档）
ai-log-mode-b = 模式: b（已附加指令发送）
# Nothing was sent: the user declined, or the command did not start
ai-log-mode-a-not-sent = 模式: a（未发送）
ai-log-mode-b-not-sent = 模式: b（未发送）
# The headings of the texts of a record
ai-log-command-line = 命令行
ai-log-instructions = 指令
ai-log-input = 输入
ai-log-answer = 回答（标准输出）
ai-log-stderr = 标准错误
# Directly after a heading
ai-log-characters = （{ $count } 个字符）
ai-log-cut = 内容较长，因此仅保留了开头的 { $size } KiB（原为 { $original } 字节）。
# In place of a text that is empty
ai-log-none = （无）

## プラグインの設定 (the dialog IDD_PLUGIN_OPTION)

# $name: the name of the plugin
plugin-option-title = 插件 { $name } 的设置
plugin-option-note = 请设置插件选项
plugin-option-none = 没有可指定的选项
plugin-option-item = 项目
plugin-option-value = 值
plugin-option-value-label = 值：
plugin-option-readme = 自述文件(M)
# The title of the system's dialog for a folder. $label: the name of the option
plugin-option-select-folder = 选择 { $label }

## プラグインの設定: texts of MATSU Editor

plugin-option-cannot-save =
    无法保存选项
    原因：{ $reason }
# Said by a screen reader: the list, a row of it, the words for a box that is checked or not, and buttons
plugin-option-list-name = 选项
plugin-option-row-name = { $label }、{ $value }
plugin-option-on = 开
plugin-option-off = 关
plugin-option-browse-name = 选择文件夹
plugin-option-up-name = 增加
plugin-option-down-name = 减少

## データベースで実行

# `Default=`, `Command=`, `Kind=`, [Database] and [Connection.…] are what stands in databases.ini. The name after
# `Connection.` is an example.
database-no-place = 无法确定数据库连接设置文件（databases.ini）的位置。
# $path: the file
database-cannot-read =
    无法读取连接的设置文件。

    { $path }

    { $reason }
# $command: command-f-plsql-compile-on-database-choice
database-no-default =
    尚未确定要使用的数据库连接。

    { $path }
    请在此文件的 [Database] 的 Default= 中，写入 [Connection.名称] 的名称。

    如果只是选择连接并执行，可以使用“工具”菜单的“{ $command }”。
database-cannot-use =
    无法使用连接。

    { $path }

    { $reason }
# What is wrong with a connection. $name in the first is in quotation marks.
database-problem-name = 无法使用连接名称 { $name }。
database-problem-kind = 连接 { $name } 的 Kind={ $value } 是未知的类型。
database-problem-encoding = 连接 { $name } 的编码 { $value } 是未知的名称。
database-problem-no-command = 连接 { $name } 中没有 Command=。
database-problem-no-default = 文件中没有 Default={ $name } 的连接。
# The file is not there yet: the question, its buttons and the answer
database-example-question =
    没有数据库连接的设置文件。

    { $path }

    是否创建带有示例的文件？
database-example-create = 创建
database-example-dont-create = 不创建
database-example-made =
    已创建。

    { $path }

    请选择要使用的连接，并将其名称写入 [Database] 的 Default=。psql、mysql 和 sqlite3 的示例已用实际的客户端确认过，sqlplus、sqlcmd 和 bq 的示例未确认过。无论使用哪个示例，都请将主机名和数据库名等改为自己的。请不要写入密码。
database-example-failed =
    无法创建文件。

    { $path }

    { $reason }
# The dialog that chooses a connection
database-choose-title = 选择连接并在数据库中执行
database-choose-message = 请选择执行时使用的连接。
# In place of the command of a connection. $word: how it gives the password (`-p`, `--password=`)
database-choose-password = （其中似乎写有密码: { $word }。无法执行）
# Under the list. $problems: sentences, the texts database-problem-…
database-choose-problems = 有无法使用的连接。{ $problems }
# A row of the list, said by a screen reader
database-choose-row-name = { $name }、{ $kind }、{ $command }
database-choose-none =
    没有可选择的连接。

    { $path }
    请在此文件中写入 [Connection.名称]。
# Before a run. $word: as in database-choose-password
database-password =
    连接 { $name } 的命令中似乎写有密码（{ $word }）。

    请不要将密码写在命令中，而应交给客户端自身的机制（~/.pgpass、mysql_config_editor、Oracle Wallet、gcloud auth、Windows 集成身份验证等）。不会执行。
database-save-question =
    { $title }
    已被修改。在数据库中执行前是否保存？
database-save-yes = 是
database-save-no = 否
database-not-saved = 必须先将 SQL 保存到文件，才能在数据库中执行。
database-file-name-unreadable = 无法将文件名读取为文字，因此无法执行。
database-cannot-run =
    无法使用连接 { $name } 执行。

    { $reason }
database-error-no-file = 没有要执行的文件。
# $character: the character, the name of a blank (database-error-character-…), or a code (U+000A)
database-error-file-name = 文件名中有无法安全传给命令的字符（{ $character }）。请更改名称后再执行。如果连接的命令是以 psql 或 mysql 等客户端开头的单个命令，也可以使用含有空格等字符的名称。
# $character of database-error-file-name when it is a blank, which cannot be seen
database-error-character-space = 空格
database-error-character-wide-space = 全角空格
database-error-escape = 在连接的命令中，$F 的前面紧接着 \ 或 ^。无法安全地传递文件名，请重新编写。
database-error-too-long = 命令过长（最多 { $max } 个字符）。请缩短文件的路径，或缩短连接的命令。

## シェルのタブ

# The title of the window, and what a screen reader says. $title: the title or the name of the shell
terminal-title = Shell: { $title }
# The caption of the tab when the shell has ended
terminal-caption-ended = { $title } (已结束)
# In place of the name of a shell that has none
terminal-no-name = Shell
# In the status bar; the code writes the size of the terminal after it
terminal-ended = Shell 已结束
terminal-ended-with-code = Shell 已结束（退出代码 { $code }）
# The questions have the buttons common-box-yes and common-box-no
terminal-close-one = Shell 正在运行。关闭后，Shell 及其中运行的程序将结束。是否关闭？
# $count: 2 or more
terminal-close-many = 有 { $count } 个 Shell 正在运行。关闭后，这些 Shell 及其中运行的程序将结束。是否关闭？
# $lines: 2 or more
terminal-paste-question = 将粘贴 { $lines } 行文本。在 Shell 中，粘贴的行可能会在每个换行处作为命令执行。是否粘贴？
# $address: the address of the link
terminal-link-question =
    是否在浏览器中打开以下链接？
    { $address }
terminal-link-refused =
    无法打开此链接。只能打开 http 和 https 链接（也不会打开带用户名的地址）。
    { $address }
