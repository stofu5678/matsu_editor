### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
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

## Reading a file

# $name is the name of the file, $done and $total are MB
files-open-progress = 正在读取 { $name } { $percent }% ({ $done } / { $total } MB)
# STR_LOADAGENT_ERR_OPEN
files-open-unreadable =
    '{ $path }'
    无法打开此文件。
    没有读取权限。
# $reason is an error
files-open-failed =
    '{ $path }'
    无法打开此文件。
files-open-too-large = 文件太大（{ $size } 字节。最多可打开 { $max } 字节的文件）
# The warnings before a file is opened: it does not exist, and STR_LOADAGENT_BIG_WARNING with its two buttons
files-open-not-exist =
    { $path }
    此文件不存在。

    保存文件时，将在磁盘上创建此文件。
files-open-big-question =
    '{ $path }'
    文件大小达到或超过 { $size } MB。是否打开？
files-open-big-yes = 打开(Y)
files-open-big-no = 不打开(N)
# The question before a huge file is read whole, what that costs, and the button that reads it (the other one is Cancel)
files-open-whole-question =
    '{ $path }'
    是 { $size } MB 的 { $encoding } 文件。
files-open-whole-cost = 此编码无法按范围读取，因此将读取并转换整个文件。这需要较长时间，并使用文件大小 2～3 倍的内存。是否读取？
files-open-whole-yes = 读取(Y)
files-open-changed-meanwhile = 读取期间文档已被更改，因此未打开 { $path }
# STR_ERR_CEDITVIEW_CMD29, and the button that reads the file again (the other one is Cancel)
files-reload-question =
    { $title }

    此文件已被修改。
    重新加载将丢失这些修改，是否继续？
files-reload-yes = 重新加载
# STR_CMDLINE_PARSECMD1, after a line with the name. The blank at the end is Sakura's
files-open-invalid-name = 上述文件名不正确。文件名中不能使用以下字符：\ / : * ? " < > |{" "}
# The status bar, when the header of a source file (or the other way round) is to be opened
files-open-no-counterpart = 没有对应的头文件(源文件)
# STR_ERR_DLGEDITVWCMDNW12
files-insert-read-error = 读取文件时发生错误。

## Finding the line breaks of a huge file: the status bar, beside other cells

files-scan-progress = 正在检查换行位置 { $percent }% (约 { $lines } 行)
files-scan-failed = 无法检查换行位置，因此保持只读 ({ $reason })
# A reason for the text above
files-scan-stopped = 已停止
files-scan-done = 换行位置检查完毕 ({ $lines } 行)
files-scan-jump-waits = 换行位置检查完毕后再移动
# Why the document cannot be edited (the status bar) or saved (a message box)
files-scan-edit-refused = 正在检查换行位置，无法编辑
files-scan-save-refused = 正在检查换行位置，无法保存。
files-scan-edit-incomplete = 未能将文件读取到末尾，无法编辑
files-scan-save-incomplete = 未能将文件读取到末尾，无法保存。

## Closing a document or the editor

# STR_ERR_DLGEDITDOC31, and STR_CHANGE_CHARSET, with the first two buttons (the third one is Cancel). $title is the path
# or the name of the document
files-close-question =
    { $title }
    已被修改。是否在关闭前保存？
files-close-charset-question =
    { $title }
    文本没有修改，
    但编码已更改。
    是否在关闭前保存？
files-close-save = 保存(Y)
files-close-dont-save = 不保存(N)
# STR_TRAY_EXITALL. A document with changes is still asked about after this
files-close-exit-question = 是否关闭当前打开的所有编辑窗口并退出？
# STR_ERR_CSHAREDATA19
files-close-several-question = 即将同时关闭多个编辑窗口。是否关闭这些窗口？
files-close-grep-running = 正在进行 Grep 处理。
files-close-changed-meanwhile = 等待插件期间文档已更改，因此取消了关闭

## Saving

# The status bar while the work runs: saving, the check before it, and the backup before it; first without and then with
# a known size. $name is the name of the file, $done and $total are MB
files-save-save-running = 正在保存 { $name } 按 Esc 停止
files-save-save-progress = 正在保存 { $name } { $percent }% ({ $done } / { $total } MB) 按 Esc 停止
files-save-check-running = 正在检查 { $name } 按 Esc 停止
files-save-check-progress = 正在检查 { $name } { $percent }% ({ $done } / { $total } MB) 按 Esc 停止
files-save-backup-running = 正在备份 { $name } 按 Esc 停止
files-save-backup-progress = 正在备份 { $name } { $percent }% ({ $done } / { $total } MB) 按 Esc 停止
files-save-stopped = 已停止保存
files-save-running = 保存期间无法使用（按 Esc 停止）
files-save-dialog-open = 正在为另一次“另存为”选择设置
files-save-not-needed = 没有修改，因此未保存
# The status bar after a save, and what may follow it
files-save-done = 已保存到 { $path }
files-save-note-substituted = （{ $count } 个字符已替换为 ?）
files-save-note-hard-links = （该文件的其他硬链接仍为旧内容）
# $note is one of the two below. They are also shown as lines of a message box
files-save-note = （{ $note }）
files-save-note-attributes = 未能保留创建时间、命名流和 ACL
files-save-note-leftover = 未能删除临时副本 { $path }
# STR_SAVEAGENT_VIEW_FILE
files-save-view-mode = 查看模式下无法保存到同一文件。
# STR_SAVEAGENT_OTHER and STR_SAVEAGENT_OTHER_APP
files-save-other-window =
    '{ $path }'
    无法保存文件。
    该文件正在其他窗口中使用。
files-save-other-app =
    '{ $path }'
    无法保存文件。
    路径可能不存在，或文件可能正被其他应用程序使用。
# Shown under the path of a file: IDC_FILEUPDATEMSG
files-changed-outside =
    { $title }
    此文件已被外部编辑器等修改。
# The question under the text above, for a document that was brought back after a crash, and the button that overwrites the
# file (the other one is Cancel)
files-save-restored-question = 是否用上次未保存的内容覆盖？
files-save-restored-yes = 覆盖(Y)
# STR_CODECHECKER_EOL_UNIFY, with the first two buttons (the third one is Cancel). $name is CRLF, LF ...
files-save-eol-question =
    文件中混有不同的换行符。
    是否统一为当前的输入换行符 { $name }？
files-save-eol-unify = 统一(Y)
files-save-eol-keep = 原样保存(N)
# STR_CODECHECKER_CONFORM_LOSESOME, what stands under it, and the three buttons: only the first one saves
files-save-unmappable-question =
    即将以编码 { $encoding } 保存，
    但编码转换会丢失部分字符信息。
    是否继续保存？
files-save-unmappable-first =
    第一处 { $line } 行 { $column } 列 字符[{ $char }] { $code }
    共 { $total } 个字符
    选择“移至该位置”时，不保存并移至该处
files-save-unmappable-total = 共 { $total } 个字符
files-save-unmappable-continue = 继续保存(Y)
files-save-unmappable-stop = 停止保存(N)
files-save-unmappable-go = 移至该位置
# A save that failed, and why. $reason, $cause and $error are errors
files-save-failed =
    '{ $path }'
    无法保存此文件。
files-save-error-read-only = 禁止写入
files-save-error-no-space =
    磁盘可用空间不足（最多需要 { $needed } MiB，可用 { $available } MiB）
    原文件没有改变
files-save-error-no-temp =
    无法在此文件所在的文件夹中创建临时文件，因此无法保存（与保存超大文件或写出字节序列时一样，这种保存不会直接写入原文件）
    原文件没有改变。请以其他名称保存
files-save-error-put-back =
    写入失败（{ $cause }）
    已从副本恢复原内容。原文件没有改变
files-save-error-damaged =
    写入失败（{ $cause }），恢复原内容也失败（{ $error }）
    文件可能已损坏。原内容的副本保留在以下位置
    { $copy }
files-save-error-other =
    { $reason }
    原文件没有改变
# STR_ERR_CEDITVIEW_CMD14, for a selection that is written; for the whole document, with an error; STR_ERR_DLGEDITVWCMDNW11
files-write-failed =
    文件写入失败。

    { $path }
files-write-failed-why =
    文件写入失败。
    { $path }
    { $reason }
files-write-no-temp =
    '{ $path }'
    无法保存文件。
    无法在此文件所在的文件夹中创建临时文件，因此无法写入。请以其他名称保存。
files-write-error = 写入文件时发生错误。

## The backup before a save

# The question before the backup (STR_BACKUP_CONFORM_MSG1); the two paths stand under it. No(N) saves without a backup
files-backup-question =
    更改之前将创建备份文件。
    是否创建？选择 [否(N)] 时，不创建备份，直接覆盖保存（或另存为）。
files-backup-to-trash = 创建的备份文件将放入回收站。
# STR_BACKUP_ERR_PATH_CRETE and STR_BACKUP_ERR_MSG: Yes(Y) saves without a backup, No(N) does not save
files-backup-bad-path =
    生成备份路径时发生错误。
    路径过长或格式不正确。
    是否跳过备份并直接覆盖保存？
files-backup-failed = 创建备份失败。是否继续覆盖原文件？
# STR_BACKUP_ERR_DELETE and STR_BACKUP_ERR_MOVE, over a path
files-backup-delete-failed = 删除失败
files-backup-move-failed = 移动失败

## The dialogs for files

files-dialog-open = 打开文件
files-dialog-folder = 选择文件夹
# STR_DLGOPNFL3
files-dialog-save = 另存为
# The lists of the recent files and folders: STR_FILEDIALOG_MRU, STR_FILEDIALOG_OPENFOLDER
files-dialog-recent-files = 最近使用的文件(&F):
files-dialog-recent-folders = 最近使用的文件夹(&D):
# The file types: STR_DLGOPNFL_EXTNAME1, 2 and 3
files-dialog-type-user = 用户指定
files-dialog-type-text = 文本文件
files-dialog-type-all = 所有文件
# The name that is offered for a document without a file, before _20261009_030405: STR_NO_TITLE2. It becomes the name of a
# file, so it has only letters that one can have
files-dialog-untitled = 无标题
# The encoding and the line ending: STR_FILEDIALOG_CODE and STR_FILEDIALOG_EOL on Windows, without the key elsewhere
files-dialog-encoding-key = 编码(&C):
files-dialog-encoding = 编码
files-dialog-eol-key = 换行符(&E):
files-dialog-eol = 换行符
# STR_DLGOPNFL1: the line endings stay as they are
files-dialog-eol-none = 不转换
files-dialog-bom = 添加 BOM
# The title of IDD_SETCHARSET
files-dialog-charset-title = 指定编码

## A file that another program changed

# Under files-changed-outside: STR_ERR_DLGUPQRY1 for a document with changes, STR_ERR_DLGUPQRY2 for one without
files-watch-reload-modified = 重新加载将丢失修改，是否继续？
files-watch-reload = 是否重新加载？
# The buttons of IDD_FILEUPDATEQUERY. (C) closes the question and not the file, the last three say what happens from now on
files-watch-button-reload = 重新加载(R)
files-watch-button-close = 关闭(C)
files-watch-button-auto-load = 以后未修改时重新加载(L)
files-watch-button-notify = 以后仅显示通知消息(M)
files-watch-button-stop = 以后不再监视更新(N)
# STR_AUTORELOAD_.... $time is 12:34:56
files-watch-updated = ★文件已更新 { $time }

## Locking a file

# STR_FILE_LOCK_ERR, with STR_EXCLU_DENY_READWRITE and STR_EXCLU_DENY_WRITE in it
files-lock-failed-read-write =
    { $path }
    未能以“禁止读写”方式锁定此文件。
    当前对此文件的独占控制无效。
files-lock-failed-write =
    { $path }
    未能以“禁止覆盖”方式锁定此文件。
    当前对此文件的独占控制无效。
# Lines of the file property: STR_DLGFLPROP_W_LOCK, STR_DLGFLPROP_RW_LOCK and STR_DLGFLPROP_NOT_LOCK
files-lock-line-write = 您已锁定此文件，禁止其他进程覆盖。
files-lock-line-read-write = 您已锁定此文件，禁止其他进程读写。
files-lock-line-none = 您没有锁定此文件。

## The file property (STR_DLGFLPROP_...)

# One line each: a name, two blanks and the value
files-property-name = 文件名  { $path }
files-property-encoding = 编码  { $encoding }
files-property-encoding-bom = 编码  { $encoding } 带 BOM
files-property-eol = 换行符  { $name }
files-property-lines = 行数  { $count } 行
files-property-rows = 自动换行后的行数  { $count } 行
files-property-view-mode = 以查看模式打开。
files-property-modified = 已修改。
files-property-not-modified = 未修改。
files-property-file-info = --文件信息-----------------
files-property-attributes = 文件属性{"  "}
files-property-attributes-read-only = 文件属性  /只读
files-property-created = 创建时间  { $time }
files-property-updated = 修改时间  { $time }
files-property-accessed = 访问时间  { $time }
files-property-size = 文件大小  { $size } 字节
# A time in the lines above: STR_DLGFLPROP_YMDHMS. The numbers of the day have no 0 before them, $time is 09:05:03
files-property-time = { $year } 年 { $month } 月 { $day } 日 { $time }

## Keeping the documents that are not saved

# The question when the function was turned off: what is kept can be deleted or kept
files-unsaved-off = 已关闭保留未保存文档的功能。
files-unsaved-clear-question = 是否删除此前保留的内容（用于下次启动时恢复的副本）？
files-unsaved-clear-delete = 删除
files-unsaved-clear-keep = 保留
# The status bar, so they are short. $count is a number of documents
files-unsaved-copy-failed = 有些未保存文档的副本无法写入或无法删除。
files-unsaved-locked = 另一个 MATSU Editor 正在使用该文件夹，因此不保留未保存的文档。
files-unsaved-no-folder = 无法使用保留未保存文档的文件夹。
files-unsaved-clear-failed = 该文件夹正被另一个 MATSU Editor 使用，或无法使用，因此未能删除保留的副本。
files-unsaved-too-big = 内容过大，因此不保留未保存的内容。
files-unsaved-restored = 已恢复上次未保存的 { $count } 个文档。
files-unsaved-restored-changed = 其中 { $count } 个在磁盘上的文件已改变。
files-unsaved-restored-rejected = 有 { $count } 个无法读取，已移至 rejected 文件夹。
# Between two of the three sentences above
files-unsaved-restored-separator = {""}

## The status bar and the message boxes of a window

# $name is the name of a function in macros
files-function-not-ready = { $name } 尚不能使用
files-no-file = 没有文件，无法使用
# Opening the command prompt or the like. $what is the program, in English; $reason is an error
files-shell-unavailable = 在此环境中无法使用 { $what }
files-shell-failed = 无法打开: { $reason }
# The shell of a tab
files-shell-tab-failed = 无法启动 Shell: { $reason }
# $first is the first problem of the settings file, $count the number of the others
files-settings-problems = matsu.ini: { $first } (另有 { $count } 个)
# STR_ERR_TAGJMP1 and STR_ERR_TAGJMPBK1
files-tag-jump-failed = 无法进行标签跳转
files-tag-jump-back-failed = 无法返回标签跳转前的位置
files-reconvert-failed = 无法重新转换: { $reason }
files-pane-macro-running = 宏正在运行，无法取消该窗格的分割
files-no-profile-place = 没有存放配置文件列表的位置
# STR_ERR_DLGEDITWND13, the first line of the codes of a character. Two tabs and the character follow
files-codes-character = 字符:

## The preview of a document in a tab

# $title is the title of the window, the name of the document or its path
preview-caption = 预览: { $title }
# The line above the preview. $format is Markdown ...
preview-header = { $format } 的预览: { $name }
preview-header-too-large = （文件较大，不预览。可显示不超过 { $max } MiB 的文件）
preview-header-cut = （文件较大，仅显示开头的 { $size } KiB）
preview-too-large = 文件较大，不预览（可显示不超过 { $max } MiB 的文件）。

## Editing: the message boxes and the status bar

# A selection that is too large to copy or to cut, in MB
edit-copy-too-big = 选中区域过大（{ $size } MB，上限为 { $max } MB），无法复制。请缩小范围后重试。
edit-cut-too-big = 选中区域过大（{ $size } MB，上限为 { $max } MB），无法剪切。文字没有被删除。请缩小范围后重试。
edit-copy-html-long-line = 选中区域中有过长的行（{ $size } MB，上限为 { $max } MB），无法复制彩色 HTML。请缩小范围后重试。
# The same for the functions that change a range
edit-sort-too-big = 目标范围过大（{ $size } MB，上限为 { $max } MB），无法排序。文字没有被更改。请缩小范围后重试。
edit-merge-too-big = 目标范围过大（{ $size } MB，上限为 { $max } MB），无法合并。文字没有被更改。请缩小范围后重试。
edit-trim-too-big = 目标范围过大（{ $size } MB，上限为 { $max } MB），无法删除空白。文字没有被更改。请缩小范围后重试。
edit-convert-too-big = 目标范围过大（{ $size } MB，上限为 { $max } MB），无法转换。文字没有被更改。请缩小范围后重试。
# STR_ERR_DLGEDITVWCMDNW7 and STR_ERR_DLGEDITVWCMDNW8
edit-merged = 已合并 { $count } 行。
edit-nothing-to-merge = 未找到可合并的行。
# STR_ERR_UNINDENT1
edit-unindent-selection-only = ★反向缩进仅在选中时有效

## The right-click menu of the help for keywords

# STR_MENU_KEYWORDINFO and STR_MENU_OPENKEYWORDDIC
keyhelp-copy = 将关键字说明复制到剪贴板
keyhelp-open = 打开关键字词典

## The header and the footer of a page, the title of a window

# STR_NOT_SAVED: in the place of the date and the time of the file
print-not-saved = (未保存)
# STR_PREVIEW_ONLY: in the place of the number of the page
print-preview-only = (仅在打印预览中可用)
# STR_ERR_DLGPRNPRVW3_1, and a layout that was stopped
print-no-printable-area = 打印页面设置错误：没有可打印区域
print-layout-stopped = 已停止排版

## Read aloud by a screen reader, not drawn

# The view of the text, and the print preview in its place
a11y-editor = 文本编辑器
a11y-print-preview = 打印预览
# An item of a menu: its name, its shortcut and its state
a11y-separator = 、
a11y-checked = 已选中
a11y-unavailable = 不可用
