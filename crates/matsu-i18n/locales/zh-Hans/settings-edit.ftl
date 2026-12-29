### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索,
### キー割り当て, 強調キーワード, 支援.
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

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = 复制
settings-edit-add-crlf-when-copy = 复制时在自动换行处加入换行(&C)
settings-edit-copy-and-disable-selection = 复制后取消选择(&R)
settings-edit-enable-no-select-copy = 未选择时也可复制(&E)
settings-edit-enable-line-mode-paste = 允许行模式粘贴(&L)
settings-edit-convert-eol-paste = 转换换行符后粘贴(&P)

settings-edit-group-drag-drop = 拖放
settings-edit-use-ole-drag-drop = 启用拖放编辑(&D)
settings-edit-use-ole-drop-source = 允许作为拖放源(&S)

settings-edit-group-overwrite = 覆盖模式
settings-edit-not-overwrite-crlf = 不覆盖换行符(&N)
settings-edit-overwrite-fix-mode = 按字符宽度补齐空格(&F)
settings-edit-overwrite-box-delete = 矩形输入时删除选中区域(&G)

settings-edit-group-clickable-url = 可点击的 URL
settings-edit-select-clicked-url = 单击选中 URL(&U)

settings-edit-group-open-dialog-dir = 文件对话框初始位置
settings-edit-open-dialog-dir-current = 当前文件夹(&U)
settings-edit-open-dialog-dir-recent = 最近使用的文件夹(&M)
settings-edit-open-dialog-dir-selected = 指定文件夹(&F)
# The button beside the box of the folder
settings-edit-open-dialog-sel-dir-browse = ...
# The title of the dialog that the button opens
settings-edit-open-dialog-sel-dir-title = 选择文件对话框的指定文件夹

settings-edit-vista-style-file-dialog = Vista 风格文件对话框(&I)

settings-edit-group-other = 其他
settings-edit-enable-ext-eol = 启用换行符 NEL, PS, LS(&O)
settings-edit-box-select-lock = 移动矩形选择时锁定选择(&B)

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = 文件独占控制
settings-file-share-mode = 独占控制(&H)
settings-file-share-mode-none = 不控制
settings-file-share-mode-deny-write = 禁止覆盖
settings-file-share-mode-deny-read-write = 禁止读写
settings-file-check-file-time-stamp = 监视文件更新(&W)
settings-file-autoload-delay = 自动加载时的延迟(&A)
settings-file-uneditable-if-unwritable = 检测到禁止覆盖时禁止编辑(&N)

settings-file-group-save = 文件保存
settings-file-enable-unmodified-overwrite = 无修改时也覆盖保存(&S)
settings-file-auto-save = 自动保存(&U)
settings-file-auto-save-interval-before = 间隔时间(&I)
settings-file-auto-save-interval-after = 分钟

settings-file-group-no-filter-save = “另存为”的文件类型为[用户指定]时的文件列表显示
settings-file-no-filter-save-new = 保存新建文件时显示所有文件(&O)
settings-file-no-filter-save-file = 保存非新建文件时显示所有文件(&F)

settings-file-group-open = 文件打开
settings-file-drop-file-and-close = 拖放文件时“关闭并打开”(&L)
settings-file-drop-file-and-close-note = ←注意：只有拖放的第 1 个文件有效
settings-file-drop-file-num-max-before = 一次最多拖放(&M)
settings-file-drop-file-num-max-after = 个文件
settings-file-restore-cur-position = 打开文件时恢复光标位置(&C)
settings-file-restore-bookmarks = 打开文件时恢复书签(&B)
settings-file-auto-mime-decode = 打开文件时解码 MIME 编码的邮件头(&D)
settings-file-query-if-code-change = 编码与上次不同时询问(&Q)
settings-file-alert-if-file-not-exist = 要打开的文件不存在时警告(&E)
settings-file-alert-if-large-file = 要打开的文件较大时警告(&T)
settings-file-alert-file-size-after = MB 起

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = 长路径省略显示(&L)
settings-file-name-short-path-max-width = 字符数(&N)
settings-file-name-group-list = 文件名简易显示(&I)
# The headings of the list, and the labels of the boxes under it
settings-file-name-list-from-title = 替换前
settings-file-name-list-to-title = 替换后
settings-file-name-list-from = 替换前(&F)
settings-file-name-list-to = 替换后(&R)
# What is said when the list is full
settings-file-name-list-full = 无法再注册。

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = 创建备份
settings-backup-on = 保存时创建备份(&K)
settings-backup-advanced = 详细设置(&A)
settings-backup-type-bak = 将扩展名改为 .bak (1 个版本)(&B)
settings-backup-type-numbered = 将扩展名改为连续编号 (.b00～b98)(&G)
settings-backup-retain-ext = 保留原扩展名(&R)
settings-backup-generations = 保留的版本数 (1-99)(&N)
settings-backup-type-date = 在文件名后追加保存时的日期和时间(&E)
settings-backup-type-previous-date = 在文件名后追加上次保存时的日期和时间(&U)
# The parts of the date and the time in the name
settings-backup-year = 年(&Y)
settings-backup-month = 月(&M)
settings-backup-day = 日(&D)
settings-backup-hour = 时(&H)
settings-backup-min = 分(&I)
settings-backup-sec = 秒(&S)
# What can be written in the box of the detailed settings. Only the words are translated, not `$x`, `*` and `%Y`.
settings-backup-advanced-help =
    详细设置
    $x : 向上第 x 级文件夹的名称(0-9)
    {"*"} : 扩展名

    %Y/%m/%d : 年月日 %y 年份(2 位)
    %H:%M:%S: 时分秒
    %% : '%'符号
settings-backup-advanced-type-now = 使用保存时的日期和时间
settings-backup-advanced-type-previous = 使用上次更新文件时的日期和时间
settings-backup-folder-on = 在指定文件夹中创建(&P)
settings-backup-folder-removable = 仅限可移动介质(&L)
settings-backup-folder = 文件夹名称(&F)
# The button beside the box of the folder
settings-backup-folder-browse = &...
settings-backup-dust-box = 备份文件放入回收站(&X)
settings-backup-dialog = 创建前确认(&V)

## 書式 (the dialog IDD_PROP_FORMAT)

settings-format-group-date = 日期格式
settings-format-date-standard = 标准(&S)
settings-format-date-custom = 自定义(&C)
# Before the box of the format: only the access key
settings-format-date = 日期(&D):
settings-format-group-time = 时间格式
settings-format-time-standard = 标准(&N)
settings-format-time-custom = 自定义(&U)
# As above
settings-format-time = 时间(&T):
settings-format-group-heading-marks = 标题符号(&R)
settings-format-group-quote-string = 引用符(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = 搜索/替换/Grep
settings-search-caret-text-for-search = 将光标处的字符串作为默认查找字符串(&C)
settings-search-inherit-key-other-view = 查找下一个/上一个时沿用其他视图中更改的查找条件(&I)
settings-search-regexp-lib = 指定正则表达式库(&L)

settings-search-group-grep = Grep
settings-search-grep-exit-confirm = Grep 模式下确认是否保存(&V)
settings-search-grep-real-time = 实时显示(&R)

settings-search-group-grep-tag-jump = 从 Grep 结果进行标签跳转
settings-search-gtjw-return = 按 Enter 键进行标签跳转(&E)
settings-search-gtjw-ldblclk = 双击进行标签跳转(&W)

settings-search-group-tag-jump = 标签跳转
settings-search-tag-jump-mode = 标签文件搜索(&T):
settings-search-tag-jump-mode-keyword = 指定关键字时的标签文件搜索(&K):
# The choices of the two
settings-search-tag-jump-mode-first = 不搜索下一个文件
settings-search-tag-jump-mode-hit = 匹配后不搜索下一个文件
settings-search-tag-jump-mode-exact = 完全匹配后不搜索下一个文件
settings-search-tag-jump-mode-all = 搜索下一个文件

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = 分类(&K)
settings-keys-functions = 功能(&F)
settings-keys-assigned = 已绑定到该功能的按键(&G)
# The keys of the keyboard
settings-keys-shift = Shift(&S)
settings-keys-ctrl = Ctrl(&C)
settings-keys-alt = Alt(&L)
settings-keys-assign = 绑定(&B)
settings-keys-release = 解除绑定(&R)
settings-keys-import = 导入(&I)...
settings-keys-export = 导出(&X)...
settings-keys-keys = 按键(&Y)
settings-keys-key-function = 绑定到该按键的功能
# In place of the function of a key that has none
settings-keys-unassigned = 未绑定
settings-keys-wrong-format =
    按键绑定文件格式错误。

    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

# Over the list of the sets
settings-keyword-set = 组名称
settings-keyword-add-set = 添加关键字组(&M)
settings-keyword-rename-set = 重命名(&H)
settings-keyword-delete-set = 删除关键字组(&R)...
settings-keyword-group-words = 关键字高亮(&K)
# How long a keyword can be, how many the set has, and how many more fit
settings-keyword-info = (最多 { $max } 个字符，已注册 { $count } 个，剩余 { $free } 个)
settings-keyword-edit-word = 编辑(&E)
settings-keyword-case = 区分大小写(&C)
settings-keyword-clean = 整理(&O)
settings-keyword-import = 导入(&I)...
settings-keyword-export = 导出(&X)...

# The messages
settings-keyword-sets-full =
    最多只能注册 { $count } 个关键字组。
    {""}
settings-keyword-words-full =
    可注册的关键字数量已达上限。
    {""}
settings-keyword-clean-question = 是否删除在当前设置下无法高亮显示的关键字？
settings-keyword-import-full = 关键字数量已达上限，部分关键字未能添加。
# `types` is a list with a line for each type
settings-keyword-delete-set-question =
    将删除关键字组“{ $name }”。
    是否继续？
    要删除的关键字组已分配给以下文件类型。
    删除后，该关键字组将失效。

    { $types }

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = 自动补全
# Before the three keys
settings-support-hokan-keys = 候选项确认键
settings-support-hokan-return = Enter 键(&E)
settings-support-hokan-tab = Tab 键(&T)
settings-support-hokan-right = →(&R)

settings-support-group-ext-help = 外部帮助设置(&L)
# The buttons beside the boxes of the files have only an access key
settings-support-ext-help-ref = (&1)...
settings-support-group-ext-html-help = 外部 HTML 帮助设置(&P)
settings-support-ext-html-help-ref = (&2)...
settings-support-html-help-single = 不打开多个查看器(&N)

settings-support-group-key-help = 关键字帮助
settings-support-font-button = 字体(&F)...

settings-support-group-migemo = migemo 设置
settings-support-migemo-dll = DLL(&M)
settings-support-migemo-dll-ref = (&3)...
settings-support-migemo-dict = 词典(&I)
settings-support-migemo-dict-ref = (&4)...
# The title of the dialog that the button opens
settings-support-migemo-dict-title = 请选择词典文件夹

## Texts of MATSU Editor

# ファイル: the copies of the documents that are not saved, and the files that are not read as a whole. The size is
# in the box before the text.
settings-file-keep-unsaved = 保留未保存的文档，下次启动时恢复(&K)
settings-file-keep-unsaved-no-ask = 退出时不确认是否保存(&Z)
settings-file-huge-file-size-mb-after = MB 以上的文件按范围读取并打开(&H)

# バックアップ: the title of the dialog that chooses the folder
settings-backup-folder-title = 选择创建备份的文件夹

# キー割り当て: the titles and the buttons of the file dialogs, and why the assignment of a key does nothing
settings-keys-import-title = 导入按键绑定
settings-keys-import-button = 导入
settings-keys-export-title = 导出按键绑定
settings-keys-export-button = 保存
settings-keys-unusable-mouse = MATSU Editor 不会从按键绑定中查找此操作。
settings-keys-unusable-pc98 = 此键位于 PC-98 键盘上，在 MATSU Editor 中无法按下。

# 強調キーワード: the two boxes, the titles and the button of the file dialogs, and a message
settings-keyword-name = 输入关键字组名称(&N)
settings-keyword-word = 输入关键字(&W)
settings-keyword-import-title = 导入关键字
settings-keyword-export-title = 导出关键字
settings-keyword-export-button = 保存
settings-keyword-changed-elsewhere =
    打开此对话框后，关键字组已在其他位置被更改，因此未保存关键字组。
    请重新打开此对话框。

# 支援: the titles of the file dialogs
settings-support-ext-help-title = 选择外部帮助文件
settings-support-ext-html-help-title = 选择外部 HTML 帮助文件
settings-support-migemo-dll-title = 选择 Migemo 库

# Read aloud by a screen reader, not drawn: the names of boxes and buttons whose label does not tell what they are for
settings-edit-open-dialog-sel-dir-name = 指定文件夹
settings-edit-open-dialog-sel-dir-browse-name = 浏览指定文件夹
settings-file-alert-file-size-name = 警告的文件大小（MB）
settings-file-huge-file-size-mb-name = 按范围读取的文件大小（MB）
settings-file-name-list-name = 文件名简易显示
settings-backup-file-name = 详细设置的格式
settings-backup-folder-browse-name = 浏览备份文件夹
settings-format-heading-marks-name = 标题符号
settings-format-quote-string-name = 引用符
settings-support-ext-help-name = 外部帮助设置
settings-support-ext-help-ref-name = 浏览外部帮助文件
settings-support-ext-html-help-name = 外部 HTML 帮助设置
settings-support-ext-html-help-ref-name = 浏览外部 HTML 帮助文件
settings-support-migemo-dll-ref-name = 浏览 DLL
settings-support-migemo-dict-ref-name = 浏览词典
