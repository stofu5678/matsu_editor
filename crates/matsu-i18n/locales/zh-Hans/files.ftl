### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
###
### The texts are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_zh-CN.rc, and were
### changed: the access keys are the letters of the Japanese texts, and the punctuation, the blanks and the values have
### the form of MATSU Editor (docs/translation.md).
### A text that is not here yet is shown in English.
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

## Reading a file

# STR_LOADAGENT_ERR_OPEN
files-open-unreadable =
    '{ $path }'
    无法打开文件。
    您没有读取该文件的权限。
# The warnings before a file is opened: it does not exist, and STR_LOADAGENT_BIG_WARNING with its two buttons
files-open-not-exist =
    { $path }
    上述文件不存在。

    保存时将在磁盘上创建该文件。

files-open-big-question =
    '{ $path }'
    文件大小超过 { $size }MB。是否要打开？
# STR_ERR_CEDITVIEW_CMD29, and the button that reads the file again (the other one is Cancel)
files-reload-question =
    { $title }

    此文件已被更新。
    重新加载将导致所有更改丢失，确定继续？

# STR_CMDLINE_PARSECMD1, after a line with the name. The blank at the end is Sakura's
files-open-invalid-name = 上述文件名不正确。文件名不能包含以下字符：\ / : * ? " < > |{" "}
# STR_ERR_DLGEDITVWCMDNW12
files-insert-read-error = 文件读取过程中发生错误。

## Closing a document or the editor

# STR_ERR_DLGEDITDOC31, and STR_CHANGE_CHARSET, with the first two buttons (the third one is Cancel). $title is the path
# or the name of the document
files-close-question =
    { $title }
    已被修改。是否在关闭前保存？
# STR_ERR_CSHAREDATA19
files-close-several-question = 尝试关闭多个编辑器窗口，确定要继续吗？
files-close-grep-running = 正在执行 Grep 搜索。

## Saving

# STR_SAVEAGENT_VIEW_FILE
files-save-view-mode = 视图模式下无法覆盖文件。
# STR_SAVEAGENT_OTHER and STR_SAVEAGENT_OTHER_APP
files-save-other-window =
    '{ $path }'
    无法保存文件。
    其他编辑器正在打开此文件。
files-save-other-app =
    '{ $path }'
    无法保存文件。
    路径可能不正确或文件被其他应用程序占用。
# Shown under the path of a file: IDC_FILEUPDATEMSG
files-changed-outside =
    { $title }
    该文件已被外部编辑器或其他程序修改。
# STR_CODECHECKER_EOL_UNIFY, with the first two buttons (the third one is Cancel). $name is CRLF, LF ...
files-save-eol-question =
    检测到混合换行符。
    是否要统一换行符为（{ $name }）？
# STR_CODECHECKER_CONFORM_LOSESOME, what stands under it, and the three buttons: only the first one saves
files-save-unmappable-question =
    正在保存为 { $encoding } 编码，
    编码转换会导致部分字符信息丢失。
    是否继续保存？
# STR_ERR_CEDITVIEW_CMD14, for a selection that is written; for the whole document, with an error; STR_ERR_DLGEDITVWCMDNW11
files-write-failed =
    文件写入失败。

    { $path }

files-write-failed-why =
    文件写入失败。
    { $path }
    { $reason }
files-write-error = 文件写入过程中发生错误。

## The backup before a save

# The question before the backup (STR_BACKUP_CONFORM_MSG1); the two paths stand under it. No(N) saves without a backup
files-backup-question =
    更新前将创建备份。
    确定？  选择 [否(N)] 则不备份，直接覆盖（或另存为）。
files-backup-failed = 创建备份失败。是否继续覆盖原始文件？
# STR_BACKUP_ERR_DELETE and STR_BACKUP_ERR_MOVE, over a path
files-backup-delete-failed = 删除失败
files-backup-move-failed = 移动失败

## The dialogs for files

files-dialog-open = 打开文件
# STR_DLGOPNFL3
files-dialog-save = 另存为
# The lists of the recent files and folders: STR_FILEDIALOG_MRU, STR_FILEDIALOG_OPENFOLDER
files-dialog-recent-files = 最近文件(&F):
files-dialog-recent-folders = 最近目录(&D):
# The file types: STR_DLGOPNFL_EXTNAME1, 2 and 3
files-dialog-type-user = 用户设置
files-dialog-type-text = 文本文件
files-dialog-type-all = 所有文件
# The name that is offered for a document without a file, before _20261009_030405: STR_NO_TITLE2. It becomes the name of a
# file, so it has only letters that one can have
files-dialog-untitled = 未命名
# The encoding and the line ending: STR_FILEDIALOG_CODE and STR_FILEDIALOG_EOL on Windows, without the key elsewhere
files-dialog-encoding-key = 编码(&C):
files-dialog-encoding = 编码
files-dialog-eol-key = 换行符(&E):
files-dialog-eol = 换行符
# The title of IDD_SETCHARSET
files-dialog-charset-title = 选择编码

## A file that another program changed

# Under files-changed-outside: STR_ERR_DLGUPQRY1 for a document with changes, STR_ERR_DLGUPQRY2 for one without
files-watch-reload-modified = 重新加载将导致更改丢失，确定继续吗？
files-watch-reload = 重新加载？
# The buttons of IDD_FILEUPDATEQUERY. (C) closes the question and not the file, the last three say what happens from now on
files-watch-button-reload = 重新加载(R)
files-watch-button-close = 关闭(C)
files-watch-button-auto-load = 未修改时自动加载(L)
files-watch-button-stop = 不再提醒(N)
# STR_AUTORELOAD_.... $time is 12:34:56
files-watch-updated = ★文件于 { $time } 被更新

## Locking a file

# STR_FILE_LOCK_ERR, with STR_EXCLU_DENY_READWRITE and STR_EXCLU_DENY_WRITE in it
files-lock-failed-read-write =
    { $path }
    {"["}拒绝读写访问模式] 无法获取文件锁。
    当前文件的独占锁已失效。
files-lock-failed-write =
    { $path }
    {"["}拒绝写入访问模式] 无法获取文件锁。
    当前文件的独占锁已失效。
# Lines of the file property: STR_DLGFLPROP_W_LOCK, STR_DLGFLPROP_RW_LOCK and STR_DLGFLPROP_NOT_LOCK
files-lock-line-write = 您对此文件设置了写锁，阻止其他进程访问。
files-lock-line-none = 您未锁定此文件。

## The file property (STR_DLGFLPROP_...)

# One line each: a name, two blanks and the value
files-property-name = 文件名  { $path }
files-property-encoding = 字符编码  { $encoding }
files-property-encoding-bom = 字符编码  { $encoding } 带 BOM
files-property-lines = 总行数  { $count }
files-property-rows = 包含换行的总行数  { $count }
files-property-view-mode = 以查看模式打开。
files-property-modified = 自上次保存后有修改。
files-property-not-modified = 自上次保存后未修改。
files-property-file-info = --文件信息-----------------
files-property-attributes = 文件属性{"  "}
files-property-attributes-read-only = 文件属性  /只读
files-property-created = 创建时间  { $time }
files-property-updated = 修改时间  { $time }
files-property-accessed = 访问时间  { $time }
files-property-size = 文件大小  { $size } 字节
# A time in the lines above: STR_DLGFLPROP_YMDHMS. The numbers of the day have no 0 before them, $time is 09:05:03
files-property-time = { $year } 年 { $month } 月 { $day } 日 { $time }

## The status bar and the message boxes of a window

# STR_ERR_TAGJMP1 and STR_ERR_TAGJMPBK1
files-tag-jump-failed = 无法进行标签跳转

## Editing: the message boxes and the status bar

# STR_ERR_DLGEDITVWCMDNW7 and STR_ERR_DLGEDITVWCMDNW8
edit-merged = 成功合并了 { $count } 行。
edit-nothing-to-merge = 所选范围内没有可合并的文本行。
# STR_ERR_UNINDENT1
edit-unindent-selection-only = ★反向缩进仅对选中文本有效

## The right-click menu of the help for keywords

# STR_MENU_KEYWORDINFO and STR_MENU_OPENKEYWORDDIC
keyhelp-copy = 复制关键字描述到剪贴板
keyhelp-open = 打开关键字词典

## The header and the footer of a page, the title of a window

# STR_NOT_SAVED: in the place of the date and the time of the file
print-not-saved = (未保存)
# STR_PREVIEW_ONLY: in the place of the number of the page
print-preview-only = (仅打印预览可用)
# STR_ERR_DLGPRNPRVW3_1, and a layout that was stopped
print-no-printable-area = 打印页面设置错误：无可打印区域

## Read aloud by a screen reader, not drawn

a11y-print-preview = 打印预览
