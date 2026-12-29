### The texts of the parts without a window of their own: the output of commands, printing, the dialogs and the
### windows of the system, and the settings of an older place.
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

# The title of the message boxes on Windows. $bits: 64bit or 32bit
system-box-title = MATSU Editor ({ $bits })
# At the end of the output of a command (外部コマンド実行, ワンライナー)
system-exec-stopped = 已停止。
system-exec-exit-code = 退出代码: { $code }

## Texts of MATSU Editor: the dialogs of the system for files

# $reason: the error of the system
system-dialog-unavailable = 无法使用文件对话框: { $reason }
system-dialog-failed = 文件对话框失败: { $reason }
# A portal is the service of a Linux desktop that shows the dialogs
system-portal-failed = 桌面门户返回失败
system-portal-no-name = D-Bus 连接没有名称
system-portal-no-answer = 桌面门户没有响应

## Texts of MATSU Editor: printing

system-print-no-dialog = 无法显示打印对话框
system-print-no-token = 打印门户的响应中没有 token
system-print-failed = 无法打印
# $reason: why there is no print portal
system-print-saved-instead = 无法使用打印门户（{ $reason }）。已将 PDF 保存到 { $path }
# $error: why the PDF was not saved
system-print-not-saved = 无法使用打印门户（{ $reason }）。也无法保存 PDF: { $error }
system-print-bad-paper = 纸张大小无效
system-print-no-pdf = 无法生成 PDF: { $reason }
system-print-unreadable-font = 无法读取字体
# $variable: the name of an environment variable
system-print-no-font = 未找到打印字体 { $font }（可用 { $variable } 指定）
# $code: the number of the error
system-print-dialog-error = 打印对话框错误 { $code }
system-print-no-printer = 无法打开打印机 { $printer }
system-print-no-resolution = 无法获取打印机的分辨率
system-print-cannot-make-font = 无法创建打印字体 { $font }
system-print-cannot-start = 无法开始打印
system-print-cannot-start-page = 无法开始打印页面
system-print-cannot-draw = 无法绘制文字
system-print-cannot-end-page = 无法结束页面的打印
system-print-cannot-end = 无法结束打印

## Texts of MATSU Editor: the association of file types (Linux)

# $file: the .desktop file of MATSU Editor
system-association-not-installed = 未找到 { $file }。请用 .deb 或 .rpm 安装 MATSU Editor，或按照 tar.gz 中 README.txt 的说明，将此文件放到 ~/.local/share/applications/。
system-association-busy = 另一个 MATSU Editor 正在更改相同的关联。请等它结束后再按一次。

## Texts of MATSU Editor: what the system cannot do with a window or an input method

# As the reason after another text
system-not-win32-window = 不是 Win32 窗口
system-doc-icon-unsupported = 在此操作系统中，无法为每个文档更改窗口图标
system-ime-unsupported = 在此操作系统中，程序无法设置 IME 的开关和输入模式
system-ime-no-context = 无法获取输入上下文
system-reconvert-unsupported = 在此操作系统中，程序无法开始重新转换 (请从日语输入法中开始)
system-reconvert-not-accepted = 正在使用的日语输入法不接受重新转换
system-reconvert-refused = 日语输入法未接受重新转换
# The next ones name what cannot be done: a macro gets them before " is not available here"
system-window-placement = 窗口的放置 (Wayland 合成器不允许程序移动窗口)
system-window-topmost = 窗口置顶
system-window-restore = 还原窗口大小
system-window-work-area = 获取工作区
system-window-position = 获取窗口位置
system-window-move = 移动窗口
system-window-change-topmost = 切换窗口置顶
system-window-not-appkit = 不是 AppKit 窗口
system-window-main-thread = 在主线程中获取屏幕
system-window-screen = 获取屏幕

## Texts of MATSU Editor: the settings of an older place, told once at the start
## $from and $to: a file or a folder

system-settings-copied = 已将程序旁边的设置复制到当前用户的位置（从 { $from } 到 { $to }。原文件保持不变）
system-settings-not-copied = 无法将程序旁边的设置（{ $from }）复制到当前用户的位置（{ $to }）: { $reason }。将以初始设置启动。如有需要，请手动复制
# $old: the name that MATSU Editor had before
system-settings-migrated = 已继承 { $old } 的设置（从 { $from } 复制到 { $to }。旧文件保持不变）
# $count: files that are not settings
system-settings-migrated-partly = 已继承 { $old } 的设置（从 { $from } 复制到 { $to }。旧文件保持不变）。设置文件以外有 { $count } 个文件无法复制
system-settings-not-migrated = 无法继承 { $old } 的设置: { $reason }（{ $from } 中的文件未作更改）
