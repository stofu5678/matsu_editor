### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示,
### ファイル内容比較, 履歴とお気に入りの管理 and ファイルツリー設定.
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

## アウトライン解析: the pane

# Its access keys are `(X)`
outline-button-settings = 设置(S)
outline-button-copy = 复制(C)
outline-check-ignore-blank = 忽略空行(B)
outline-button-update = 更新
outline-button-close = 关闭
outline-sort = 顺序
outline-sort-default = 默认
outline-sort-default-desc = 默认(降序)
outline-sort-alphabetical = 按字母顺序
outline-sort-alphabetical-desc = 按字母顺序(降序)
# The columns of a list. The column of the remarks shows no title.
outline-column-line = 行
outline-column-column = 列
outline-column-text = 文本
outline-column-function = 函数名

## アウトライン解析: the messages

# The jumps between the functions
outline-next-not-found = 正向(↓)未找到函数。
outline-prev-not-found = 反向(↑)未找到函数。
# $rule: the line of the rule file, $reason: what the regular expression engine says
outline-rule-regex-error =
    正则表达式规则
    { $rule }
    发生错误。
    { $reason }

## アウトライン解析: the titles

outline-title-c = C 函数列表
outline-title-cpp = C++ 方法树
outline-title-java = Java 方法树
outline-title-perl = Perl 函数列表
outline-title-visual-basic = Visual Basic 大纲
outline-title-text = 文本主题树
outline-title-wztxt = WZ 层级文本
outline-title-python = Python 方法树
outline-title-plsql = PL/SQL 函数列表
outline-title-cobol = COBOL 大纲
outline-title-asm = 汇编大纲
outline-title-bookmark = 书签
outline-title-rule-file = 规则文件
outline-title-erlang = Erlang 函数列表

## アウトライン解析: the words in the names of the items

# The names are split at `::` and `\`, so a word has none of `:`, `\`, `<` and `>` and no blank at its ends (tested in
# matsu-outline/src/words.rs). The code writes the `::` or the space before a word.
# What stands for a name: the place where a namespace or a class is defined, and what has no name
outline-name-def-pos = 定义位置
outline-name-unnamed = 匿名
outline-name-undefined = 名称未定
# After the name of a class of Python
outline-name-python-class = 类
outline-name-no-title = (无标题)
# After the names in the trees of C++ and Java
outline-append-declare = (声明)
outline-append-class = 类
outline-append-struct = 结构体
outline-append-enum = 枚举
outline-append-union = 联合体
outline-append-namespace = 命名空间
outline-append-interface = 接口
# The node of what is in no class
outline-append-global = 全局

## アウトライン解析: the remarks

outline-remark-declaration = 声明
outline-remark-function-declaration = 函数声明
outline-remark-procedure-declaration = 过程声明
outline-remark-function = 函数
outline-remark-procedure = 过程
outline-remark-package-specification = ■包规范
outline-remark-package-body = ■包体
outline-remark-label = 标签
# Visual Basic: $kind is one of the kinds, $access one of the accesses after them
outline-vb-remark = { $kind }（{ $access }）
outline-vb-function = 函数
outline-vb-function-declaration = 函数声明
outline-vb-procedure = 过程
outline-vb-procedure-declaration = 过程声明
outline-vb-property-get = 属性获取
outline-vb-property-get-declaration = 属性获取声明
outline-vb-property-let = 属性设置
outline-vb-property-let-declaration = 属性设置声明
outline-vb-property-set = 属性引用
outline-vb-property-set-declaration = 属性引用声明
outline-vb-constant = 常量
outline-vb-constant-declaration = 常量声明
outline-vb-enum = 枚举类型
outline-vb-enum-declaration = 枚举类型声明
outline-vb-type = 用户定义类型
outline-vb-type-declaration = 用户定义类型声明
outline-vb-event = 事件
outline-vb-event-declaration = 事件声明
outline-vb-private = 私有
outline-vb-private-static = 静态 私有
outline-vb-friend = 友元
outline-vb-friend-static = 静态 友元
outline-vb-public = 公共
outline-vb-public-static = 静态 公共

## DIFF差分表示: the dialog

diff-title = 显示差异
# $file: the name of the file of the window, with its marks
diff-own-file = 正在编辑的文件: { $file }
diff-compare-with = 要比较的文件
diff-external-file = 指定外部文件
diff-other-window = 其他正在编辑的文件
diff-button-browse = 浏览(R)...
diff-check-case = 不区分大小写(C)
diff-check-space = 忽略空白(W)
diff-check-space-change = 忽略空白变化(B)
diff-check-blank-lines = 忽略空行(L)
diff-check-tab-space = 将制表符转换为空格(T)
diff-own-is = 正在编辑的文件为...
diff-radio-new = 新文件(N)
diff-radio-old = 旧文件(D)
diff-jump = 移至下一处差异(上一处差异)时
diff-check-notify = 未找到时显示提示(M)
diff-check-wrap = 从开头（末尾）重新搜索(Z)
diff-check-notify-none = 没有差异时显示提示

## DIFF差分表示: the messages

# $reason: why, one of the texts below or an error
diff-failed =
    差异命令执行失败。

    { $reason }
diff-file-not-found =
    差异命令执行失败。

    未找到要比较的文件。
diff-binary-file = 要比较差异的文件是二进制文件。
diff-no-difference = 未找到差异。
diff-next-not-found = 正向(↓)未找到差异。
diff-prev-not-found = 反向(↑)未找到差异。

## ファイル内容比較

diff-compare-title = 文件内容比较
diff-compare-list = 要比较的文件
diff-compare-check-tile = 左右排列显示(T)
diff-compare-no-difference = 未找到差异。
diff-compare-found-difference = 找到差异。

## 履歴とお気に入りの管理: the dialog

history-title = 历史记录和收藏管理
# The tabs
history-tab-files = 文件
history-tab-folders = 文件夹
history-tab-except = 排除文件/文件夹
history-tab-search = 搜索
history-tab-replace = 替换
history-tab-grep-file = GREP 文件
history-tab-grep-folder = GREP 文件夹
history-tab-command = 命令
history-tab-cur-dir = 当前目录
history-column-favorite = 收藏
# After the access key of an item that the menu does not show
history-hidden = (隐藏)
history-button-add = 添加(I)
# Before the buttons that delete
history-delete = 删除:
history-button-all = 全部(A)
history-button-non-favorites = 未收藏项(F)
history-button-missing = 不存在的项目(N)
history-button-selected = 选中项(D)
history-button-close = 关闭(C)
# The menu of a right click
history-menu-edit = 编辑
history-menu-add = 新增
history-menu-add-except = 添加到排除列表
history-menu-delete-all = 全部删除
history-menu-delete-non-favorites = 删除未收藏的项目
history-menu-delete-missing = 删除不存在的项目
history-menu-delete-selected = 删除选中项
# The panel that asks for a text
history-add-title = 添加
history-add-message = 请输入要添加的字符串。
history-edit-title = 编辑
history-edit-message = 请输入要编辑的字符串。

## 履歴とお気に入りの管理: the messages

# $list: the name of a tab.
history-confirm-all-files =
    将删除最近使用的 文件 的历史记录。
    是否继续？
    {""}
history-confirm-all-folders =
    将删除最近使用的 文件夹 的历史记录。
    是否继续？
    {""}
history-confirm-all-except =
    将删除最近使用的 排除文件/文件夹 的历史记录。
    是否继续？
    {""}
history-confirm-all-search =
    将删除最近使用的 搜索 的历史记录。
    是否继续？
    {""}
history-confirm-all-replace =
    将删除最近使用的 替换 的历史记录。
    是否继续？
    {""}
history-confirm-all-grep-file =
    将删除最近使用的 GREP 文件 的历史记录。
    是否继续？
    {""}
history-confirm-all-grep-folder =
    将删除最近使用的 GREP 文件夹 的历史记录。
    是否继续？
    {""}
history-confirm-all-command =
    将删除最近使用的 命令 的历史记录。
    是否继续？
    {""}
history-confirm-all-cur-dir =
    将删除最近使用的 当前目录 的历史记录。
    是否继续？
    {""}
history-confirm-non-favorites-files =
    将删除最近使用的 文件 的历史记录中未收藏的项目。
    是否继续？
history-confirm-non-favorites-folders =
    将删除最近使用的 文件夹 的历史记录中未收藏的项目。
    是否继续？
history-confirm-missing-files =
    将删除最近使用的 文件 中不存在的路径。
    是否继续？
history-confirm-missing-folders =
    将删除最近使用的 文件夹 中不存在的路径。
    是否继续？
history-confirm-missing-grep-folder =
    将删除最近使用的 GREP 文件夹 中不存在的路径。
    是否继续？
history-confirm-missing-cur-dir =
    将删除最近使用的 当前目录 中不存在的路径。
    是否继续？
# $lists: names of tabs, with history-separator between them
history-refreshed = 历史记录({ $lists })已更新，因此已放弃正在编辑的内容并重新显示。
history-separator = 、
history-except-full = 排除列表已满，无法添加。
# Before a file is opened in another encoding than the last time: $new and $old are names of encodings. The buttons are
# common-box-yes and common-box-no.
history-code-change-question =
    { $path }

    即将以编码 { $new } 打开此文件，但上次是以另一编码 { $old } 打开的。
    是否使用与上次相同的编码？

    ·[是(Y)]＝{ $old }
    ·[否(N)]＝{ $new }
    {""}

## ファイルツリー設定: the dialog

# The access keys are `(&X)`, shown as `(X)`
filetree-title = 文件树设置
# Where the items come from; with +ファイル when a project file is given
filetree-from-common = 设置: 通用设置
filetree-from-common-file = 设置: 通用设置+文件
filetree-from-type = 设置: 文件类型设置
filetree-from-type-file = 设置: 文件类型设置+文件
filetree-from-file = 设置: { $path }
filetree-check-load-ini = 加载各文件夹的设置(&I)
filetree-default-ini = 默认设置文件名(&J)
filetree-button-load = 加载(&V)
filetree-group-kind = 类型
filetree-radio-file = 文件(&F)
filetree-radio-folder = 文件夹(&2)
filetree-path = 路径(&T)
# Not 标签, which is a tag here: the text is the name that the tree shows.
filetree-label = 显示名称(&E)
filetree-file = 文件(&K)
filetree-group-hide = 按属性隐藏
filetree-check-hidden = 隐藏文件(&W)
filetree-check-read-only = 只读(&Z)
filetree-check-system = 系统文件(&S)
filetree-button-delete = 删除(&4)
filetree-button-insert-above = 上⇒(&Q)
filetree-button-insert-below = 下⇒(&A)
filetree-button-update = 更新(&P)
filetree-button-add-files = 插入文件(&C)...
filetree-button-replace = 批量替换路径(&N)...
filetree-button-import = 导入(&M)
filetree-button-export = 导出(&Y)
filetree-button-cancel = 取消(&X)
filetree-button-help = 帮助(&H)
# The menu ▼: folders that go into the path. Sakura's last one is "Sakura data".
filetree-menu-root = INI 根目录(I)
filetree-menu-documents = 我的文档(Y)
filetree-menu-music = 我的音乐(M)
filetree-menu-videos = 我的视频(V)
filetree-menu-desktop = 桌面(D)
filetree-menu-data = matsu 数据(A)
# A node of the current folder
filetree-current-folder = <当前文件夹>

## ファイルツリー設定: the messages

filetree-delete-question =
    将删除选中的项目及其下级项目。
    是否继续？
# Sakura shows "No Selected Text to Replace" over the boxes that ask for a text.
filetree-replace-title = 请指定字符串。
filetree-replace-from = 请指定要替换的路径
filetree-replace-to = 请指定替换后的字符串

## Texts of MATSU Editor

# アウトライン解析. The first is said by a screen reader for a pane without a title, the next two for the button ■ and for
# the column of the remarks, and the row for a line of a list ($text: the name of the item).
outline-pane-name = 大纲
outline-remember-name = 记住位置和大小
outline-column-remark-name = 备注
outline-row-name = { $line } 行 { $column } 列 { $text }
outline-analyzing = 正在分析...
outline-huge-file = 文件过大，无法使用大纲分析
outline-plugin-unavailable = 现在无法使用此大纲插件（已禁用或未注册）
outline-no-settings-folder = 无法得知设置文件的位置
# The question before 継承情報を統一
outline-unify-question =
    将当前窗口的停靠位置信息复制到所有通用设置和文件类型设置中，进行统一。
    （当前打开的其他窗口的状态也将统一。）
    {""}
# DIFF差分表示. $what is a side of the comparison: `own-window`, `other-window` or `other-file`.
diff-still-scanning =
    { $what ->
        [own-window] 此窗口的文本
        [other-window] 要比较的文本
       *[other-file] 要比较的文件
    }的换行位置仍在检查中，无法显示差异。请在检查完毕后重试。
# $size and $limit: numbers of megabytes
diff-too-big =
    { $what ->
        [own-window] 此窗口的文本
        [other-window] 要比较的文本
       *[other-file] 要比较的文件
    }过大（{ $size } MB，上限为 { $limit } MB），无法显示差异。计算差异需要将两个文本全部读入内存。
# In the status bar
diff-text-changed = 比较差异期间文档已改变，因此未显示差异
# ファイル内容比較
diff-compare-own-file = 源文件: { $file }
diff-compare-list-name = 要比较的文件
diff-compare-scanning = 有窗口仍在检查换行位置，无法比较。请在检查完毕后重试。
diff-compare-failed = 无法比较: { $reason }
# 履歴とお気に入りの管理. The names are said by a screen reader ($text: the item that the check box belongs to).
history-tabs-name = 对象
history-list-name = 列表
history-favorite-name = 收藏: { $text }
history-button-add-except = 添加到排除列表(X)
# ファイルツリー設定. The names are said by a screen reader.
filetree-default-ini-browse-name = 浏览默认设置文件名
filetree-path-browse-name = 浏览路径
filetree-path-menu-name = 填入路径
filetree-browse-title = 请选择要搜索的文件夹
filetree-cannot-write =
    无法写入设置文件。

    { $path }
filetree-too-many = 已超过最大数量({ $max })，其余已舍弃
