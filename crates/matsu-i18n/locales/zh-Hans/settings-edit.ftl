### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索,
### キー割り当て, 強調キーワード, 支援.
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

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = 复制/粘贴
settings-edit-copy-and-disable-selection = 复制后取消选择(&R)
settings-edit-enable-no-select-copy = 无选择复制时复制当前行(&E)
settings-edit-enable-line-mode-paste = 行模式粘贴时在行首粘贴(&L)
settings-edit-convert-eol-paste = 粘贴时转换换行符(&P)

settings-edit-group-drag-drop = 拖放设置
settings-edit-use-ole-drag-drop = 启用拖放编辑(&D)

settings-edit-group-overwrite = 覆盖模式设置
settings-edit-not-overwrite-crlf = 覆盖模式时不替换现有换行符(&N)

settings-edit-group-clickable-url = URL 选择
settings-edit-select-clicked-url = 单击选中完整 URL(&U)

settings-edit-group-open-dialog-dir = 文件对话框初始目录
settings-edit-open-dialog-dir-current = 当前目录(&U)
settings-edit-open-dialog-dir-recent = 最近使用目录(&M)
settings-edit-open-dialog-dir-selected = 指定目录(&F)
# The title of the dialog that the button opens
settings-edit-open-dialog-sel-dir-title = 选择文件对话框路径

settings-edit-vista-style-file-dialog = 启用 Vista 风格文件对话框(&I)

settings-edit-group-other = 其他功能

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = 文件独占控制
settings-file-share-mode = 独占模式(&H)
settings-file-share-mode-none = 非独占模式
settings-file-share-mode-deny-write = 拒绝写入访问模式
settings-file-share-mode-deny-read-write = 拒绝读写访问模式
settings-file-check-file-time-stamp = 监视文件更新(&W)
settings-file-autoload-delay = 自动加载延迟(&A)
settings-file-uneditable-if-unwritable = 检测到只读文件时禁止编辑(&N)

settings-file-group-save = 文件保存设置
settings-file-enable-unmodified-overwrite = 无修改时也允许保存(&S)
settings-file-auto-save = 自动保存(&U)
settings-file-auto-save-interval-before = 间隔时间(&I)
settings-file-auto-save-interval-after = 分钟

settings-file-group-no-filter-save = 文件对话框筛选器设置
settings-file-no-filter-save-new = 新建文件时显示所有文件类型(&O)
settings-file-no-filter-save-file = 保存文件时显示所有文件类型(&F)

settings-file-group-open = 文件打开设置
settings-file-drop-file-and-close = 拖放新文件时关闭现有文件(&L)
settings-file-drop-file-and-close-note = 注意：只能拖放 1 个文件
settings-file-restore-cur-position = 打开文件时恢复光标位置(&C)
settings-file-restore-bookmarks = 打开文件时恢复书签(&B)
settings-file-auto-mime-decode = 打开文件时自动解码 MIME 头(&D)
settings-file-alert-if-file-not-exist = 文件不存在时提示(&E)
settings-file-alert-if-large-file = 大文件警告(&T)
settings-file-alert-file-size-after = MB

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = 长路径省略显示(&L)
settings-file-name-short-path-max-width = 字符数(&N)
settings-file-name-group-list = 简单文件名显示(&I)
# The headings of the list, and the labels of the boxes under it
settings-file-name-list-from-title = 替换前
settings-file-name-list-to-title = 替换后
settings-file-name-list-from = 源路径(&F)
settings-file-name-list-to = 目标路径(&R)
# What is said when the list is full
settings-file-name-list-full = 无法继续注册。

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = 备份创建设置
settings-backup-on = 保存时创建备份(&K)
settings-backup-advanced = 详细设置(&A)
settings-backup-type-bak = 单次保存为.bak(&B)
settings-backup-type-numbered = 循环保存为.b00～b98(&G)
settings-backup-retain-ext = 保留原扩展名(&R)
settings-backup-generations = 备份数量 (1-99)(&N)
settings-backup-type-date = 在文件名后追加备份时间(&E)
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
    $x : 第 x 级父目录名(0-9)
    {"*"} : 扩展名

    %Y/%m/%d : 年月日 %y 两位年份
    %H:%M:%S: 时分秒
    %% : '%'符号

settings-backup-advanced-type-now = 使用文件保存时间
settings-backup-advanced-type-previous = 使用文件最后修改时间
settings-backup-folder-on = 指定备份目录(&P)
settings-backup-folder = 目录名称(&F)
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
settings-format-group-quote-string = 引号字符(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = 搜索/替换/Grep
settings-search-caret-text-for-search = 使用当前光标处的词作为默认搜索词(&C)
settings-search-inherit-key-other-view = 上下搜索时共享编辑器搜索条件(&I)
settings-search-regexp-lib = 正则表达式库名称(&L)

settings-search-group-grep = Grep 设置
settings-search-grep-exit-confirm = 退出 Grep 结果时确认(&V)
settings-search-grep-real-time = 实时显示结果(&R)

settings-search-group-grep-tag-jump = Grep 结果标签跳转
settings-search-gtjw-return = 使用 Enter 键跳转标签(&E)
settings-search-gtjw-ldblclk = 使用双击跳转标签(&W)

settings-search-group-tag-jump = 标签跳转设置
settings-search-tag-jump-mode = 标签文件搜索(&T):
settings-search-tag-jump-mode-keyword = 按关键词搜索标签文件(&K):
# The choices of the two
settings-search-tag-jump-mode-first = 不搜索下一个文件
settings-search-tag-jump-mode-hit = 匹配后不搜索下一个文件
settings-search-tag-jump-mode-exact = 精确匹配后不搜索下一个文件
settings-search-tag-jump-mode-all = 继续搜索下一个文件

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = 分类(&K)
settings-keys-functions = 功能(&F)
settings-keys-assigned = 已分配功能的按键(&G)
# The keys of the keyboard
settings-keys-shift = Shift(&S)
settings-keys-ctrl = Ctrl(&C)
settings-keys-alt = Alt(&L)
settings-keys-assign = 分配(&B)
settings-keys-release = 释放(&R)
settings-keys-import = 导入(&I)...
settings-keys-export = 导出(&X)...
settings-keys-keys = 按键(&Y)
settings-keys-key-function = 按键分配的功能
# In place of the function of a key that has none
settings-keys-unassigned = 未分配
settings-keys-wrong-format =
    按键绑定文件格式错误。

    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

# Over the list of the sets
settings-keyword-set = 名称
settings-keyword-add-set = 新建集合(&M)
settings-keyword-rename-set = 重命名(&H)
settings-keyword-delete-set = 删除集合(&R)...
settings-keyword-group-words = 关键字高亮(&K)
settings-keyword-edit-word = 编辑(&E)
settings-keyword-case = 区分大小写(&C)
settings-keyword-import = 导入(&I)...
settings-keyword-export = 导出(&X)...

# The messages
settings-keyword-sets-full =
    最多可注册 { $count } 组关键字。
    {""}
settings-keyword-words-full =
    已达到最大可注册关键字数量限制。
    {""}
settings-keyword-import-full = 已达到上限，部分关键词无法注册。

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = 输入自动补全
# Before the three keys
settings-support-hokan-keys = 候选选择键
settings-support-hokan-return = 回车键(&E)
settings-support-hokan-tab = Tab 键(&T)
settings-support-hokan-right = 右方向键(&R)

settings-support-group-ext-help = 外部帮助设置(&L)
settings-support-group-ext-html-help = 外部 HTML 帮助设置(&P)
settings-support-html-help-single = 不打开多个查看器(&N)

settings-support-group-key-help = 关键字帮助
settings-support-font-button = 字体(&F)...

settings-support-group-migemo = migemo 设置
settings-support-migemo-dll = DLL 文件(&M)
settings-support-migemo-dict = 词典(&I)
# The title of the dialog that the button opens
settings-support-migemo-dict-title = 请选择文件夹
