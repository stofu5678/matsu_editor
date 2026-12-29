### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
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

## Texts of Sakura Editor

# $path: the file; $reason: the error of the system
macro-cannot-write = 无法创建宏文件。{ $path }: { $reason }
macro-nothing-to-save = 没有可保存的宏。只能保存键盘宏。
# A macro of the settings. $number: its number; $file: its file
macro-registered-failed = 宏 { $number } ({ $file }) 运行失败。
# Why a ZIP file of a plugin is not installed, as the plugin-zip texts below
plugin-zip-unreadable = 无法访问 ZIP 文件（{ $reason }）
# The question after a macro has run for some time, with common-box-cancel and macro-continue
macro-running = 正在运行宏...

## Texts of MATSU Editor: macros

# The button that lets the macro run on
macro-continue = 继续运行
# The title of the boxes and dialogs that a macro shows
macro-box-title = MATSU Editor 宏
# The buttons of MessageBox, with common-button-ok and common-box-cancel (the words of Windows)
macro-box-abort = 中止
macro-box-retry = 重试
macro-box-ignore = 忽略
macro-box-yes = 是
macro-box-no = 否
macro-box-try-again = 再试一次
macro-box-continue = 继续
# The dialogs that choose a file: the title and the button
macro-open-button = 打开
macro-save-title = 保存键盘宏
macro-save-button = 保存
macro-load-title = 加载键盘宏
macro-load-button = 加载
macro-run-title = 运行宏
macro-run-button = 运行
# The types of files in these dialogs
macro-type-every-macro = 所有支持的宏
macro-type-key-macro = 键盘宏
# The panel with what a macro prints
macro-output = 宏的输出
macro-output-running = 宏的输出 (正在运行)
macro-output-stop = 停止
macro-output-close = 关闭
# Read aloud by a screen reader, not drawn: the lines of the panel
macro-output-lines = 输出
# At the end of a line of the output panel of which only the first part is drawn. $count: a number
macro-output-line-rest = …（还有 { $count } 个字符）

## Texts of MATSU Editor: why a macro does not run

macro-busy = 正在运行宏
macro-no-temporary-folder = 无法创建临时文件夹: { $reason }
# A macro that is given as text and not as a file
macro-bad-text = 宏的字符串: { $reason }
# $kind: what the caller gave, in quotation marks
macro-unknown-kind = 无法使用宏类型 { $kind }。请使用 mac、mjs、js、cjs、ts、py、rb、php、ps1、pl、lua、mruby、upy 中的一种
macro-unknown-extension = { $path }: 宏的扩展名必须是 .mac、.mjs、.js、.cjs、.ts、.py、.rb、.php、.ps1、.pl、.el、.applescript、.lua、.mruby、.upy 中的一种
# As macro-unknown-extension, where a key macro (.mac) cannot run
macro-unknown-script-extension = { $path }: 宏的扩展名必须是 .mjs、.js、.cjs、.ts、.py、.rb、.php、.ps1、.pl、.el、.applescript、.lua、.mruby、.upy 中的一种
macro-calls-itself = { $path }: 宏正在调用自身
macro-nested-too-deep = { $path }: 宏的嵌套过深 (最多 { $max } 层)
# $language: AppleScript
macro-only-on-macos = { $language } 宏只能在 macOS 上运行 (需要 osascript)
macro-cannot-prepare = 宏的准备失败: { $reason }
# The file of a macro or of a plugin
macro-cannot-read = 无法读取 { $path } (请以 UTF-8 保存): { $reason }
# $language: such as Python; $program: the command that was started
macro-cannot-start = 无法启动 { $language } ({ $program }): { $reason }。请确认是否已安装，以及指定的位置是否正确
macro-cannot-choose-file = 无法选择文件: { $reason }

## Texts of MATSU Editor: the run of a macro, in the panel and the status bar

macro-started = 开始运行宏 { $name }
# $result: one of the macro-result texts
macro-ended = 宏 { $name }: { $result }
# How a macro or the call of a plugin ended. $seconds: the time limit
macro-result-timed-out = 因超时而停止 ({ $seconds } 秒)
macro-result-stopped = 已停止
macro-result-ended = 已正常结束 (退出代码 0)
macro-result-failed = 因错误而结束 (退出代码 { $code })
# $status: how the system describes the end, such as a signal
macro-result-crashed = 异常结束 ({ $status })
# $result: macro-result-failed
macro-result-no-python = { $result }。未找到 Python。请确认是否已安装
# A key macro stops at a call that fails. $count: the number of the call; $name: its function or macro
macro-key-stopped = 键盘宏在第 { $count } 个调用 ({ $name }) 处停止
macro-key-stopped-because = 键盘宏在第 { $count } 个调用 ({ $name }) 处停止: { $reason }

## Texts of MATSU Editor: why a plugin does not run
## 「有効にする」 is settings-plugin-enable-one, 「プラグインを有効にする」 is settings-plugin-enable, and OK is the button of the
## settings

plugin-waiting = 正在等待插件
plugin-command-unusable = 现在无法使用此插件命令（插件未启用或未加载）
plugin-not-registered = 此插件已不在注册列表中
plugin-not-saved = 此插件尚未保存。请先按“确定”保存，然后再试
plugin-no-definition = 无法读取 plugin.def
plugin-not-enabled = 尚未启用。请按“启用”，再按“确定”保存，然后再试
plugin-files-changed = 因文件已改变而停止。请再次按“启用”
plugin-no-command = 此插件没有命令
# A jack is an event that a plugin has a handler for; the word of plugin.def
plugin-jack-gone = 此插件已不再使用此事件接口
plugin-jack-needs-resident = 只有常驻插件（plugin.def 的 [Wsh] 中有 UseCache=1，或 [Matsu] 中有 Resident=1）才能使用此事件接口
# $handler: the file of the handler
plugin-unknown-handler = 无法运行 { $handler }。插件的处理程序必须是 .js、.cjs、.mjs、.ts、.py、.rb、.php、.ps1、.pl、.el、.applescript (仅限 macOS)、.lua、.mruby、.upy 中的一种
plugin-stopped = 因连续失败而停止。再次按“启用”即可恢复
# The next six stand after the name of the plugin (plugin-message)
plugin-stopped-short = 因连续失败而停止
plugin-call-running = 上一次调用尚未结束
plugin-handler-outside = { $handler } 位于插件文件夹之外。只能运行该文件夹中的文件
plugin-file-not-agreed = { $path } 与您同意时的文件不同。请再次按“启用”
plugin-files-too-large = 无法传递插件的文件: 超过 { $size } MiB
plugin-files-too-many = 无法传递插件的文件: 文件过多

## Texts of MATSU Editor: the call of a plugin, in the panel, the status bar and the outline
## $name: the name of the plugin; $jack: the event, or Command; $handler: the file of the handler

plugin-busy = 插件 { $name }: 其他插件或宏正在运行时无法运行
plugin-started = 开始运行插件 { $name } 的 { $jack } ({ $handler })
# The heading of what follows
plugin-call = 插件 { $name } 的 { $jack } ({ $handler })
plugin-result-ended = 已正常结束
plugin-result-failed = 因错误而结束
# $reason: how the process ended
plugin-result-died = 插件进程已结束 ({ $reason })
# $message: why the plugin does not run, or how its call ended
plugin-message = 插件 { $name }: { $message }
plugin-jack-message = 插件 { $name }: { $jack }: { $message }
# $result: plugin-result-failed or plugin-result-died; $reason: the first line of the error
plugin-failed-because = 插件 { $name }: { $result }: { $reason }
plugin-ended-early = 插件 { $name }: 在运行结束前已停止
plugin-now-stopped = 因连续失败，已停止此插件。再次按“启用”即可恢复

## Texts of MATSU Editor: why a ZIP file of a plugin is not installed
## They stand after a line of settings-plugin-zip-not-installed or settings-plugin-zip-not-unpacked.
## $name: a path in the ZIP file

plugin-zip-not-zip = 无法作为 ZIP 文件读取
plugin-zip-zip64 = 不支持 ZIP64 格式的 ZIP 文件
plugin-zip-split = 不支持分卷的 ZIP 文件
plugin-zip-encrypted = 不支持加密的 ZIP 文件
plugin-zip-method = 不支持此 ZIP 文件的压缩方式
plugin-zip-too-large = ZIP 文件过大（最大 { $size } MiB）
plugin-zip-too-many-files = ZIP 文件中的文件过多（最多 { $count } 个）
# $size: for one file; $total: for all of them
plugin-zip-contents-too-large = ZIP 文件的内容过大（每个文件最大 { $size } MiB，总计最大 { $total } MiB）
plugin-zip-not-one-folder = ZIP 文件的最上层只能放置一个插件文件夹
plugin-zip-bad-folder-name = 插件文件夹的名称最多 { $max } 个字符，且不能以 . 开头
plugin-zip-unsafe-path = 存在无法使用的路径：{ $name }
plugin-zip-special-file = 不能包含链接或设备文件：{ $name }
plugin-zip-duplicate = 存在两个相同的路径：{ $name }
plugin-zip-corrupt = ZIP 文件的内容已损坏：{ $name }
plugin-zip-cannot-write = 解压失败（{ $reason }）
plugin-zip-id-characters = Plugin.ID 中有不能使用的字符
