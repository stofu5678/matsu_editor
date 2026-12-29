### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー,
### 生成 AI.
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

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = 宏文件夹
settings-macro-python-dir = Python 文件夹
settings-macro-name = 名称(&N)
settings-macro-id = Id:
settings-macro-file = 文件(&F)
# Puts the boxes into the row of the list that has the number of the box Id
settings-macro-register = 应用(&A)
settings-macro-reload = 每次运行宏时重新加载文件（&L）
settings-macro-cancel-timer = 取消确认等待时间
settings-macro-cancel-timer-after = 秒
# Stands before the three check boxes that follow: when the macro runs by itself
settings-macro-auto-run = 自动运行:
settings-macro-on-opened = 新建/打开文件后(&O)
settings-macro-on-type-changed = 类型变更后(&T)
settings-macro-on-save = 保存文件前(&S)

# The titles of the list. The columns are narrow
settings-macro-list-number = 编号
settings-macro-list-name = 宏名称
settings-macro-list-file = 文件名
settings-macro-list-reload = 运行时加载
settings-macro-list-auto-run = 自动运行

# The title of the dialog that chooses the folder
settings-macro-choose-dir = 选择宏文件夹

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = 启用插件(&E)
settings-plugin-open-folder = 打开文件夹(&F)
settings-plugin-search-new = 添加新插件(&I)
settings-plugin-install-zip = 安装 ZIP 插件(&Z)
settings-plugin-list = 插件列表
settings-plugin-remove = 移除(&R)
settings-plugin-option = 设置(&P)
settings-plugin-readme = 自述文件(&M)
settings-plugin-url = 发布网站(&D)

# What is told of the selected plugin, under the list
settings-plugin-description = 描述
settings-plugin-author = 作者
settings-plugin-version = 版本

# The titles of the list
settings-plugin-list-number = 编号
settings-plugin-list-name = 插件名称
settings-plugin-list-state = 状态
settings-plugin-list-folder = 文件夹

# The state of a plugin that was added, updated or removed in this dialog: OK writes it
settings-plugin-state-added = 添加
settings-plugin-state-updated = 更新
settings-plugin-state-deleted = 移除

# The messages
settings-plugin-cannot-set-options =
    插件未在此窗口中加载，或文件夹不同，
    因此无法更改设置
settings-plugin-cannot-open-readme = 无法打开自述文件
settings-plugin-no-readme = 未找到自述文件{" "}
settings-plugin-cannot-create-folder = 无法创建插件文件夹
settings-plugin-no-folder = 没有插件文件夹
settings-plugin-nothing-new = 未找到新插件
settings-plugin-canceled = 已取消
settings-plugin-remove-question = 是否移除 { $folder }？
settings-plugin-same-id-question =
    相同的插件已以其他名称安装。是否覆盖？
    　是　→　使用新的“{ $new }”
    　否　→　使用已安装的“{ $old }”
settings-plugin-not-installed =
    无法安装插件“{ $folder }”
    原因：{ $reason }
settings-plugin-zip-not-installed =
    无法安装插件“{ $file }”
    原因：{ $reason }
settings-plugin-zip-question =
    “{ $file }”已安装
    是否覆盖？
settings-plugin-zip-not-unpacked =
    解压 ZIP 插件“{ $file }”失败
    { $reason }

# Why a plugin was not installed: the reason in the two messages above. Plugin.ID is an entry of plugin.def
settings-plugin-error-no-definition = 没有插件定义文件（plugin.def）
settings-plugin-error-no-id = 没有 Plugin.ID
settings-plugin-error-reserved-char = Plugin.ID 中不能使用“{ $characters }”
settings-plugin-error-id-digit = Plugin.ID 不能以数字开头
settings-plugin-error-table-full = 无法注册更多插件
settings-plugin-error-same-id = 用户取消

## Texts of MATSU Editor: マクロ

# The buttons that choose a folder, and their names, which are read aloud by a screen reader
settings-macro-dir-ref = ...
settings-macro-dir-ref-name = 浏览宏文件夹
settings-macro-python-ref = ...
settings-macro-python-ref-name = 浏览 Python 文件夹
# The name of the list
settings-macro-list = 已注册的宏

## Texts of MATSU Editor: プラグイン

settings-plugin-enable-one = 启用(&V)
settings-plugin-disable-one = 禁用(&N)
settings-plugin-run-test = 试运行(&T)
settings-plugin-list-id = ID
# The name of a list that is not shown: the files of the plugins that the user agreed to
settings-plugin-agreed = 已同意的文件

# The state of a plugin
settings-plugin-state-enabled = 已启用
settings-plugin-state-disabled = 已禁用
settings-plugin-state-changed = 有更改（已停止）
settings-plugin-state-stopped = 已停止（连续失败）
settings-plugin-state-not-found = 未找到
# As settings-plugin-state-added and -updated, for a plugin that was enabled too, and for one that MATSU Editor cannot
# run, with the reason
settings-plugin-state-added-enabled = 添加、启用
settings-plugin-state-updated-enabled = 更新、启用
settings-plugin-state-added-with-reason = 添加（{ $reason }）
settings-plugin-state-updated-with-reason = 更新（{ $reason }）

# Why MATSU Editor cannot run a plugin
settings-plugin-unsupported-dll = 无法使用 DLL 插件
settings-plugin-unsupported-vbscript = 无法使用 VBScript
settings-plugin-unsupported-no-type = 没有指定类型
settings-plugin-unsupported-type = 无法使用类型“{ $kind }”

# Why a plugin was not installed
settings-plugin-error-id-too-long = Plugin.ID 最多 63 个字符
settings-plugin-error-folder-too-long = 文件夹名称最多 63 个字符

# The buttons of the questions
settings-plugin-box-yes = 是
settings-plugin-box-no = 否
settings-plugin-box-add = 添加
settings-plugin-box-skip = 不添加
settings-plugin-box-enable = 启用

# The title of the dialog that chooses the file
settings-plugin-choose-zip = 请选择 ZIP 文件

# The messages. 「プラグインを有効にする」 is settings-plugin-enable, 「有効にする」 is settings-plugin-enable-one
settings-plugin-add-question = 是否添加插件“{ $folder }”？（仅添加不会运行）
settings-plugin-enable-question = 是否启用插件“{ $name }”？
settings-plugin-definition-unreadable = 无法读取插件定义文件（plugin.def）
settings-plugin-folder-not-found = 未找到插件的文件夹
settings-plugin-files-unreadable =
    无法检查插件的文件
    原因：{ $reason }
settings-plugin-files-changed = 在您确认期间，插件的文件已改变。请再次按“启用”
settings-plugin-test-no-window = 没有可供插件运行的文档窗口
settings-plugin-test-not-enabled = 未勾选“启用插件”。请先勾选并按“确定”保存，然后再试
settings-plugin-test-not-saved = 请先按“确定”保存“启用插件”的设置，然后再试

# What the user reads before a plugin is added or enabled: each text is a line or a heading
settings-plugin-confirm-name = 名称: { $value }
settings-plugin-confirm-author = 作者: { $value }
settings-plugin-confirm-version = 版本: { $value }
settings-plugin-confirm-url = 发布网站: { $value }
settings-plugin-confirm-folder = 文件夹: { $value }
# In place of a value above that the plugin does not have
settings-plugin-confirm-none = （无）
settings-plugin-confirm-folder-not-found = （未找到）
settings-plugin-confirm-when = 运行时机:
settings-plugin-confirm-languages = 使用的语言（解释器）:
# A line under one of the two headings above
settings-plugin-confirm-item = ·{ $text }
settings-plugin-confirm-language = { $language }（{ $interpreter }）
settings-plugin-confirm-unknown-language = MATSU Editor 未知的类型（.{ $extension }）
settings-plugin-confirm-warning = 此插件将以您的权限不受限制地运行。请仅启用来自可信来源的插件。

# When the plugin runs
settings-plugin-when-command = 从菜单、工具栏或按键选择时（仅在您自己选择时）
settings-plugin-when-editor-start = 打开窗口时自动运行
settings-plugin-when-editor-end = 关闭窗口时自动运行
settings-plugin-when-document-open = 打开文件后自动运行
settings-plugin-when-document-close = 关闭文件前自动运行
settings-plugin-when-before-save = 保存文件前自动运行
settings-plugin-when-after-save = 保存文件后自动运行
settings-plugin-when-outline = 进行大纲分析时运行
settings-plugin-when-smart-indent = 输入换行等之后自动运行
settings-plugin-when-complement = 查找自动补全候选项时运行
settings-plugin-when-unknown = （定义中没有运行时机）

## シェル

settings-terminal-group-shell = Shell
settings-terminal-shell = 命令行(&C):
# The command lines are examples for the box above: on Windows, and on the other systems
settings-terminal-example-windows = 例: cmd.exe /K title "MATSU Editor"    pwsh.exe -NoLogo
settings-terminal-example-unix = 例: /bin/zsh -l    /usr/bin/fish --login
settings-terminal-shell-note =
    按命令行的写法填写程序和参数。
    留空时，使用此环境的默认 Shell
    (Windows 为 PowerShell，macOS 和 Linux 为登录 Shell)。
    在 macOS 和 Linux 上，不会展开 ~ 和 $HOME。
settings-terminal-group-scrollback = 滚动缓冲区
settings-terminal-scrollback = 保留的行数(&L):
settings-terminal-scrollback-note = 0 到 50000 行。每个标签页每 1 万行约使用 29 MB 内存。
settings-terminal-new-tabs-note =
    Shell 和行数从新打开的 Shell 标签页开始生效。
    已打开的标签页保持不变。
# On macOS only. Option and Meta are keys
settings-terminal-group-keyboard = 键盘
settings-terminal-option-as-meta = 将 Option 用作 Meta(&M)
settings-terminal-option-as-meta-note =
    开启时，Option+按键会发送 ESC 和该按键。
    关闭时，输入 Option 对应的字符。

# In red under the box, while its command line cannot be used
settings-terminal-problem-quote = 引号没有闭合。如果保持这样，将使用默认 Shell。
settings-terminal-problem-no-program = 没有程序。如果保持这样，将使用默认 Shell。

## ワンライナー

settings-oneliner-name = 名称(&N)
settings-oneliner-id = Id:
settings-oneliner-command = 命令(&C)
# Puts the boxes into the row of the list that has the number of the box Id
settings-oneliner-register = 应用(&A)
settings-oneliner-output = 结果的位置(&O)
settings-oneliner-output-replace = 替换
settings-oneliner-output-next-line = 插入到下一行
settings-oneliner-output-window = 输出窗口
# 「シェル」 and 「生成 AI」 are pages of this window, 「生成 AI の枠」 is settings-oneliner-state-ai
settings-oneliner-note =
    将选中的字符串(未选择时为整个文档)传给标准输入，并将输出放到结果的位置。
    命令请写成 1 行。使用“Shell”页面中的 Shell。
    没有命令的编号视为未注册。
    要发送到生成式 AI，请使用“生成式 AI”页面。
    状态为“生成式 AI 槽位”的槽位不会执行。这是未能移到生成式 AI 页面的槽位，无法在此处更改(在“生成式 AI”页面中腾出空位后，下次启动时会移动)。

# The list: its name, which is read aloud by a screen reader, the titles, and the state of a row
settings-oneliner-list = 已注册的单行命令
settings-oneliner-list-number = 编号
settings-oneliner-list-name = 名称
settings-oneliner-list-command = 命令
settings-oneliner-list-output = 结果的位置
settings-oneliner-list-state = 状态
settings-oneliner-state-ai = 生成式 AI 槽位

# Why the boxes cannot be put into the list (生成 AI has these messages too)
settings-oneliner-problem-name-break = 名称中不能使用换行。
settings-oneliner-problem-command-break = 命令中不能使用换行。请写成 1 行。
settings-oneliner-problem-name-too-long = 名称过长。最多 { $max } 个字符(表情符号等按 2 个字符计算)。
settings-oneliner-problem-command-too-long = 命令过长。最多 { $max } 个字符(表情符号等按 2 个字符计算)。
settings-oneliner-problem-no-command = 没有命令，无法注册。请填写命令，或删除名称。
settings-oneliner-problem-ai-slot = 此槽位仍是生成式 AI 槽位，无法更改。在“生成式 AI”页面中腾出空位后，下次启动时会移动。

## 生成 AI

settings-ai-modes-note =
    模式 a 将选中的字符串(未选择时为整个文档)原样发送。模式 b 附加输入的指令后发送。
    请填写能从标准输入读取提示词的命令。
settings-ai-name = 名称(&N)
settings-ai-id = Id:
settings-ai-command = 命令(&C)
# Puts the boxes into the row of the list that has the number of the box Id
settings-ai-register = 应用(&A)
settings-ai-output = 结果的位置(&O)
settings-ai-output-replace = 替换
settings-ai-output-next-line = 插入到下一行
settings-ai-output-log-only = 仅日志标签页
settings-ai-ask = 发送前确认(&K)

settings-ai-template = 模板(&T)
settings-ai-template-none = (请选择)
settings-ai-template-claude-code = Claude Code
settings-ai-template-codex-cli = Codex CLI
settings-ai-put-template = 插入模板(&I)
# 「次の行に入れる」 is settings-ai-output-next-line
settings-ai-template-note =
    模板会在命令中填入示例，并将结果的位置设为“插入到下一行”。模板中没有指令。
    选中的字符串将原样作为提示词，通过标准输入传递。
    模板的内容可能因 AI 工具的版本而变化。

# 「シェル」 is a page of this window
settings-ai-log-note =
    发送的内容和回答会保留在只读的日志标签页中。正文可能会传到外部服务。
    MATSU Editor 无法得知命令是否已关闭 AI 的工具。
    命令请写成 1 行。使用“Shell”页面中的 Shell。没有命令的编号视为未注册。

# The list: its name, which is read aloud by a screen reader, the titles, and the texts of the last column
settings-ai-list = 生成式 AI 发送目标
settings-ai-list-number = 编号
settings-ai-list-name = 名称
settings-ai-list-command = 命令
settings-ai-list-output = 结果的位置
settings-ai-list-ask = 发送前确认
settings-ai-ask-yes = 是
settings-ai-ask-no = 否
