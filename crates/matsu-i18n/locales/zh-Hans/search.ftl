### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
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

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = 查找
search-replace-title = 替换
search-jump-title = 跳转到行
search-whole-word = 单词匹配(W)
search-match-case = 区分大小写(C)
search-regex = 正则表达式(E)
search-notify-not-found = 未找到时显示提示(M)
search-wrap = 循环查找(Z)
search-auto-close-find = 自动关闭对话框(L)
search-auto-close-replace = 自动关闭对话框(L)
search-consecutive = 连续替换全部(I)
# What 置換 does with the match: the heading and its four choices
search-target = 替换方式
search-target-match = 覆盖(0)
search-target-before = 前插入(1)
search-target-after = 后插入(2)
search-target-line = 删除行(3)
# Where すべて置換 replaces: the heading and its two choices
search-area = 范围
search-area-selection = 选定文本(S)
search-area-all = 全文(O)
search-prev = 向上查找(U)
search-next = 向下查找(D)
# Sets a bookmark on every line that has a match
search-mark = 书签(B)
search-replace-one = 替换(R)
search-replace-all = 全部替换(A)
# The labels before the two boxes of 置換, and before the box of 指定行へジャンプ
search-before = 查找内容(N)
search-after = 替换为(P)
search-line = 行号(N)

## Messages of the search

search-no-pattern = 请先输入搜索内容。
search-no-replace-pattern = 请先输入替换内容。
search-replaced-to-end = 已替换所有匹配项至文件末尾。
search-replaced-count = 已替换 { $count } 处。
search-regex-error-title = 正则表达式错误
# $reason comes from the library of the regular expressions
search-regex-error =
    正则表达式有误。
    详细信息：{ $reason }
# The status bar: the triangle tells the direction (down, up)
search-wrapped-next = ▼从顶部重新开始搜索
search-wrapped-prev = ▲从底部重新开始搜索
search-not-found-next = ▽未找到
search-not-found-prev = △未找到
# The box that tells it. $text is what was looked for
search-not-found-box-next = 正向搜索(↓) '{ $text }' 未找到更多结果。
search-not-found-box-prev = 反向搜索(↑) '{ $text }' 未找到更多结果。
search-bookmark-not-found-next = 未找到正向(↓)书签。
search-bookmark-not-found-prev = 未找到反向(↑)书签。
search-modified-line-not-found-next = 未找到下一个(↓)修改行。
search-modified-line-not-found-prev = 未找到上一个(↑)修改行。
# The incremental search: after what was typed, in the status bar
search-isearch-not-found = (无匹配项)
search-migemo-no-library = 无法加载 MIGEMO.DLL 或未找到。
search-migemo-no-dictionary = MIGEMO 不可用。

## The dialogs Grep and Grep置換

grep-replace-title = Grep 替换
grep-key = 查找内容(N)
grep-before = 查找内容(N)
grep-after = 替换为(Z)
grep-file = 文件(I)
grep-folder = 文件夹(L)
grep-exclude-file = 排除文件(J)
grep-exclude-folder = 排除文件夹(K)
grep-browse = 选择(O)
grep-up = 上级(U)
grep-current-folder = 当前文件夹(G)
grep-this-text = 当前文本(M)
# In the boxes ファイル and フォルダー while 編集中のテキストから検索 is on
grep-this-document = (当前文档)
grep-sub-folder = 包含子文件夹(S)
grep-match-case = 区分大小写(C)
grep-whole-word = 单词匹配(W)
grep-regex = 正则表达式(E)
grep-paste = 从剪贴板替换(V)
grep-backup = 创建备份(B)
# What is written for a hit: the heading and its three choices
grep-output = 结果输出
grep-output-line = 匹配行(1)
grep-output-part = 匹配部分(2)
grep-output-no-hit = 未匹配行(3)
# How the result is arranged: the heading, its three choices, and three check boxes. The first box limits what is
# written, not what is replaced
grep-format = 输出格式
grep-format-normal = 常规格式(4)
grep-format-per-file = 按文件分组(5)
grep-format-result-only = 仅结果(6)
grep-file-only = 每个文件仅首匹配(7)
grep-separate-folder = 分文件夹输出(8)
grep-base-folder = 相对路径输出(9)
grep-charset = 编码(A)
# The encoding of each file is detected
grep-charset-auto = 自动
grep-find = 查找(F)
grep-replace = 替换(R)
# The title of the system's dialog that 参照 opens
grep-browse-title = 请选择搜索文件夹
# The bar over the window while a Grep runs
grep-real-time = 实时查看

## Messages of Grep

grep-error-no-pattern = 请先输入替换内容。
grep-error-no-clipboard = 剪贴板中没有有效数据！
grep-error-quotes = 请用引号正确括起文件过滤、排除文件和排除文件夹中的内容。
grep-error-no-folder = 请定义目标搜索文件夹。
grep-error-folder = 目标文件夹不正确。
grep-error-wildcard = 不能在文件指定的目录中使用通配符。
grep-error-full-path = 不能在文件指定中使用完整路径。
# $reason comes from the library of the regular expressions
grep-error-exclude-regex =
    排除文件的正则表达式无效。
    { $pattern }
    { $reason }
# A macro called Grep or GrepReplace without an argument
grep-macro-no-key = 未定义 GREP 模式
grep-macro-no-replacement = 未定义 Grep 替换目标。
grep-macro-no-file = 未定义文件类型
grep-macro-no-folder = 未设置目标搜索目录

## The result of Grep, which is a text in a window of its own
##
## The headings of the first lines: with the blanks at the end, each is 14 columns wide in a monospaced font. The
## program writes a □, which is two columns wide, before the first one, so that one is 12 columns wide by itself.

grep-result-condition = 搜索条件{"    "}
# In place of the condition: only the names of the files are looked for
grep-result-file-search = <文件搜索>
grep-result-replace-to = 替换为{"        "}
grep-result-paste = (从剪贴板粘贴)
grep-result-target = 搜索目标{"      "}
grep-result-folder = 目录{"          "}
grep-result-exclude-file = 排除文件{"      "}
grep-result-exclude-folder = 排除文件夹{"    "}
# The options, each on a line of its own
grep-result-sub-folder-yes = (包含子目录 = 是)
grep-result-sub-folder-no = (包含子目录 = 否)
grep-result-except-regex = (排除文件 = 正则表达式)
grep-result-whole-word = (全词匹配)
grep-result-case-yes = (区分大小写 = 是)
grep-result-case-no = (区分大小写 = 否)
# $version is the name and the version of the library
grep-result-regex = (正则表达式:{ $version })
grep-result-charset-auto = (编码 = 自动检测)
grep-result-charset = (编码:{ $name })
grep-result-lines = (显示匹配行)
grep-result-no-hit-lines = (显示不匹配行)
grep-result-first-part = (仅显示匹配行首位置)
grep-result-parts = (仅显示匹配区域)
grep-result-file-only = (每个文件仅显示首个匹配区域)
grep-result-replace-count = 已替换 { $count } 个项目。
# A file that went wrong, among the hits
grep-result-delete-failed = 文件删除失败。[{ $path }]
grep-result-replace-failed = 文件替换失败。[{ $path }]
grep-result-write-failed = 文件写入错误 [{ $path }]
grep-result-read-failed = 文件读取错误 [{ $path }]

## The dialog of the tag jump

tags-list-title-direct = 标签跳转列表
tags-list-keyword-label = 关键字(K)
# In place of the label while the list is filled
tags-list-searching = 正在搜索关键词...
tags-list-ignore-case = 忽略大小写(F)
tags-list-partial = 任意位置匹配(A)
tags-list-previous = 上一个(P)
tags-list-next = 下一个(N)
tags-list-jump = 跳转(J)
# The titles of the columns. 階層 is narrow: how many folders up the tags file is
tags-list-column-keyword = 关键词
tags-list-column-depth = 层级
tags-list-column-line = 行号
tags-list-column-kind = 类型
tags-list-column-file = 文件名
tags-list-column-note = 备注
tags-list-not-found = (未找到)

## The dialog タグファイルの作成

tags-make-title = 生成标签文件
tags-make-folder = 标签生成目录
tags-make-up = 上级(B)
tags-make-recursive = 递归子目录
tags-make-command-line = 命令行选项
tags-make-create = 创建(O)
tags-make-running = 正在创建标签文件。
tags-make-finished = 标签文件创建完成。
# $detail is what ctags or the system says
tags-make-failed =
    标签创建命令执行失败。

    { $detail }
