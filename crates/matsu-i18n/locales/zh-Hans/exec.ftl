### The texts of 外部コマンド実行.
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

## The dialog 「ファイル名を指定して実行」

exec-dialog-title = 执行外部命令
exec-dialog-name = 名称(N)
exec-dialog-note = [注意] $F=正在编辑的文件名，$$=$
exec-dialog-get-stdout = 捕获标准输出(S)
exec-dialog-redirect = 标准输出重定向位置
exec-dialog-to-output = 输出窗口(O)
exec-dialog-to-window = 当前编辑窗口(C)
exec-dialog-send-stdin = 发送到标准输入(I)
exec-dialog-cur-dir = 当前目录(R)
exec-dialog-run = 执行(E)

## Texts of MATSU Editor in the same dialog

# The hints in the empty boxes
exec-dialog-command-hint = 命令
exec-dialog-cur-dir-hint = 当前目录
# The button that opens the list of the commands or folders used before, and an empty list
exec-dialog-history = 历史记录
exec-dialog-no-history = (无历史记录)
# Read aloud by a screen reader, not drawn: the two lists and the two "..." buttons
exec-dialog-command-history = 命令历史记录
exec-dialog-cur-dir-history = 当前目录历史记录
exec-dialog-browse-command = 浏览命令
exec-dialog-browse-cur-dir = 浏览当前目录

## The box while a command runs (the first text is its name for a screen reader), and what stops a command from running

exec-running-name = 正在执行命令
exec-running-title = 正在执行命令...
exec-running-stopping = 正在停止...
exec-busy = 正在执行另一个命令。请等它结束后再执行。
# STR_EDITVIEW_EXECCMD_ERR, with the command line and an error
exec-failed =
    执行命令失败。

    { $command }

    { $reason }
