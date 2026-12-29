### The texts of the menu bar, the toolbar, the status bar and the command list.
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

## The status bar

# The line and the column of the caret. The values have blanks in front, so that they stay in their places.
bars-status-position = { $line } 行 { $column } 列
bars-status-charset-bom = { $charset } 带 BOM
bars-status-insert = 插入
bars-status-overwrite = 覆盖

# Not shown: the widest text of a part of the bar, which makes its width: the position with five and four
# digits, the character encoding with a BOM, and the wider one of the two input modes
# (Sakura has them only in Japanese, in CEditWnd.cpp.)
bars-status-width-position = 99999 行 9999 列
bars-status-width-charset = UTF-16 带 BOM
bars-status-width-mode = 覆盖

# The menu of the line endings, after the ones for CRLF, LF and CR
bars-status-eol-nel = 输入换行符(&NEL)
bars-status-eol-ls = 输入换行符(L&S)
bars-status-eol-ps = 输入换行符(&PS)

## Names of the bars and the command list, read aloud by a screen reader

bars-toolbar-name = 工具栏
bars-status-name = 状态栏
bars-command-list-name = 命令列表

## Texts of MATSU Editor

# The item of the application menu of macOS
bars-app-quit = 退出 MATSU Editor

# The number of a line that is only estimated yet, in a huge file
bars-status-line-about = 约 { $line }

# The rest is read aloud by a screen reader and not drawn.
bars-funckeys-name = 功能键
bars-menu-bar-name = 菜单栏

# The arrow beside a button of the toolbar
bars-toolbar-menu-of = { $function } 的菜单
bars-search-box-name = 搜索框
bars-search-box-history = 搜索历史
bars-command-list-groups = 组
bars-command-list-functions = 功能

# The parts of the status bar, and a part with the text it shows
bars-status-name-message = 消息
bars-status-name-position = 光标位置
bars-status-name-eol = 换行符
bars-status-name-char-code = 光标处的字符代码
bars-status-name-charset = 编码
bars-status-name-rec = 键盘宏录制
bars-status-name-mode = 输入模式
bars-status-name-zoom = 缩放比例
bars-status-part = { $part }: { $text }
