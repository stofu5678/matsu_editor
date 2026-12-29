### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示,
### ファイル内容比較, 履歴とお気に入りの管理 and ファイルツリー設定.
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

## アウトライン解析: the pane

# Its access keys are `(X)`
outline-button-settings = 设置(S)
outline-button-copy = 复制(C)
outline-button-update = 更新
outline-button-close = 关闭
outline-sort = 排序方式
outline-sort-default = 默认
outline-sort-default-desc = 默认排序(降序)
outline-sort-alphabetical = 按字母顺序
outline-sort-alphabetical-desc = 按字母顺序(降序)
# The columns of a list. The column of the remarks shows no title.
outline-column-line = 行号
outline-column-column = 列号
outline-column-text = 文本
outline-column-function = 函数名

## アウトライン解析: the messages

# The jumps between the functions
outline-next-not-found = 未找到下一个(↓)函数标记。
outline-prev-not-found = 未找到上一个(↑)函数标记。
# $rule: the line of the rule file, $reason: what the regular expression engine says
outline-rule-regex-error =
    正则规则
    { $rule }
    错误信息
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

outline-name-unnamed = 未命名
outline-name-undefined = 未命名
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
outline-vb-remark-static = { $kind }（静态 { $access }）
outline-vb-remark-declaration = { $kind }声明（{ $access }）
outline-vb-remark-declaration-static = { $kind }声明（静态 { $access }）
outline-vb-function = 函数
outline-vb-procedure = 过程
outline-vb-property-get = 属性获取
outline-vb-property-let = 属性设置
outline-vb-property-set = 属性引用
outline-vb-constant = 常量
outline-vb-enum = 枚举类型
outline-vb-type = 用户定义类型
outline-vb-event = 事件
outline-vb-private = 私有
outline-vb-friend = 友元
outline-vb-public = 公共

## DIFF差分表示: the dialog

diff-title = 差异比较
# $file: the name of the file of the window, with its marks
diff-own-file = 当前编辑器文件: { $file }
diff-compare-with = 比较目标
diff-external-file = 使用外部文件
diff-other-window = 其他已打开的编辑器文件
diff-button-browse = 选择(R)...
diff-check-case = 不区分大小写(C)
diff-check-space = 忽略空白字符(W)
diff-check-space-change = 忽略空白差异(B)
diff-check-blank-lines = 忽略空行(L)
diff-check-tab-space = Tab 与空格视为相同(T)
diff-own-is = 当前编辑器文件为...
diff-radio-new = 新文件(N)
diff-radio-old = 旧文件(D)
diff-jump = 跳转到上一个/下一个差异
diff-check-notify = 未找到时显示提示信息(M)
diff-check-wrap = 循环查找(Z)
diff-check-notify-none = 无差异时显示提示信息

## DIFF差分表示: the messages

# $reason: why, one of the texts below or an error
diff-failed =
    DIFF 命令执行失败。

    { $reason }

diff-file-not-found =
    DIFF 命令执行失败。

    未找到用于比较的文件。

diff-binary-file = 用于比较的文件似乎是二进制文件。
diff-no-difference = DIFF 未检测到差异。
diff-next-not-found = 正向(↓)搜索未找到差异。
diff-prev-not-found = 反向(↑)搜索未找到差异。

## ファイル内容比較

diff-compare-title = 文件比较
diff-compare-no-difference = 未找到差异。
diff-compare-found-difference = 发现部分差异。

## 履歴とお気に入りの管理: the dialog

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
history-button-non-favorites = 排除收藏项(F)
history-button-missing = 缺失项(N)
history-button-selected = 删除选中项(D)
history-button-close = 关闭(C)
# The menu of a right click
history-menu-edit = 编辑
history-menu-add = 新增
history-menu-add-except = 添加到排除列表
history-menu-delete-all = 全部删除
history-menu-delete-non-favorites = 删除非收藏记录
history-menu-delete-missing = 删除无效路径
history-menu-delete-selected = 删除选中项
# The panel that asks for a text
history-add-title = 添加
history-add-message = 请输入要添加的字符串。
history-edit-title = 编辑
history-edit-message = 请输入要编辑的字符串。

## 履歴とお気に入りの管理: the messages

# $list: the name of a tab.
history-confirm-all =
    删除最近的 { $list } 历史记录。
    确定吗？
    {""}
history-confirm-non-favorites =
    删除最近的 { $list } 历史记录（收藏除外）。
    确定吗？
history-confirm-missing =
    删除最近的 { $list } 历史记录（路径不存在）。
    确定吗？
# $lists: names of tabs, with history-separator between them
history-refreshed = 历史记录（{ $lists }）已更新，将放弃编辑信息并重新显示。
# Before a file is opened in another encoding than the last time: $new and $old are names of encodings. The buttons are
# common-box-yes and common-box-no.
history-code-change-question =
    { $path }

    当前使用 { $new } 打开，但上次打开时使用的编码是 { $old }。
    是否使用上次的字符编码设置？

    ·[是(Y)]＝{ $old }
    ·[否(N)]＝{ $new }
    {""}

## ファイルツリー設定: the dialog

# The access keys are `(&X)`, shown as `(X)`
filetree-title = 文件树设置
# Where the items come from; with +ファイル when a project file is given
filetree-from-common = 设置：通用
filetree-from-type = 设置：类型
filetree-from-file = 设置：{ $path }
filetree-check-load-ini = 从文件夹加载 INI(&I)
filetree-default-ini = 默认配置文件(&J)
filetree-button-load = 加载(&V)
filetree-group-kind = 类型
filetree-radio-file = 文件(&F)
filetree-radio-folder = 文件夹(&2)
filetree-path = 路径(&T)
filetree-label = 标签(&E)
filetree-file = 文件(&K)
filetree-group-hide = 排除文件属性
filetree-check-hidden = 隐藏文件(&W)
filetree-check-read-only = 只读文件(&Z)
filetree-check-system = 系统文件(&S)
filetree-button-delete = 删除(&4)
filetree-button-insert-above = 前插(&Q)
filetree-button-insert-below = 后插(&A)
filetree-button-update = 更新(&P)
filetree-button-add-files = 插入文件(&C)...
filetree-button-replace = 替换路径(&N)...
filetree-button-import = 导入(&M)
filetree-button-export = 导出(&Y)
filetree-button-cancel = 取消(&X)
filetree-button-help = 帮助(&H)
# The menu ▼: folders that go into the path. Sakura's last one is "Sakura data".
filetree-menu-root = 配置根目录(I)
filetree-menu-documents = 我的文档(Y)
filetree-menu-music = 我的音乐(M)
filetree-menu-videos = 我的视频(V)
filetree-menu-desktop = 桌面(D)
# A node of the current folder
filetree-current-folder = <当前目录>

## ファイルツリー設定: the messages

filetree-replace-from = 请输入替换源路径
filetree-replace-to = 请输入替换目标路径
