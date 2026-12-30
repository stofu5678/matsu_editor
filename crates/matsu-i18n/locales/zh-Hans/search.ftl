### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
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

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = 查找
search-replace-title = 替换
search-jump-title = 跳转到指定行
search-whole-word = 全词匹配(W)
search-match-case = 区分大小写(C)
search-regex = 正则表达式(E)
search-notify-not-found = 未找到时显示提示(M)
search-wrap = 从开头（末尾）重新搜索(Z)
search-auto-close-find = 自动关闭查找对话框(L)
search-auto-close-replace = 自动关闭替换对话框(L)
search-consecutive = “全部替换”重复执行替换(I)
# What 置換 does with the match: the heading and its four choices
search-target = 替换对象
search-target-match = 选中文字(0)
search-target-before = 在选中区域起点(1)插入
search-target-after = 在选中区域终点(2)追加
search-target-line = 删除行(3)
# Where すべて置換 replaces: the heading and its two choices
search-area = 范围
search-area-selection = 选中区域(S)
search-area-all = 整个文件(O)
search-prev = 向上查找(U)
search-next = 向下查找(D)
# Sets a bookmark on every line that has a match
search-mark = 为匹配行加书签(B)
search-replace-one = 替换(R)
search-replace-all = 全部替换(A)
# The labels before the two boxes of 置換, and before the box of 指定行へジャンプ
search-before = 查找内容(N)
search-after = 替换为(P)
search-line = 行号(N)
# What the line number counts: the lines as they are wrapped on the screen, or the lines of the file
search-unit-rows = 按自动换行计算的行号(R)
search-unit-lines = 按换行符计算的行号(W)

## Messages of the search

search-no-pattern = 请指定查找内容。
# The Japanese text says the condition to replace; the empty field is 查找内容.
search-no-replace-pattern = 请指定查找内容。
search-replaced-to-end = 已替换到末尾。
search-replaced-count = 已替换 { $count } 处。
search-regex-error-title = 正则表达式错误
# $reason comes from the library of the regular expressions
search-regex-error =
    正则表达式的语法有误。
    详细信息：{ $reason }
# The status bar: the triangle tells the direction (down, up)
search-wrapped-next = ▼已从开头重新搜索
search-wrapped-prev = ▲已从末尾重新搜索
search-not-found-next = ▽未找到
search-not-found-prev = △未找到
# The box that tells it. $text is what was looked for
search-not-found-box-next = 正向(↓)未找到字符串 '{ $text }'。
search-not-found-box-prev = 反向(↑)未找到字符串 '{ $text }'。
search-bookmark-not-found-next = 正向(↓)未找到书签。
search-bookmark-not-found-prev = 反向(↑)未找到书签。
search-modified-line-not-found-next = 正向(↓)未找到修改行。
search-modified-line-not-found-prev = 反向(↑)未找到修改行。
# The incremental search: after what was typed, in the status bar
search-isearch-not-found = (未找到)
search-migemo-no-library = 无法使用 MIGEMO.DLL。
search-migemo-no-dictionary = 无法使用 MIGEMO。

## The dialogs Grep and Grep置換

grep-replace-title = Grep 替换
grep-key = 查找内容(N)
grep-before = 查找内容(N)
grep-after = 替换为(Z)
grep-file = 文件(I)
grep-folder = 文件夹(L)
grep-exclude-file = 排除文件(J)
grep-exclude-folder = 排除文件夹(K)
grep-browse = 浏览(O)
grep-up = 上级(U)
grep-current-folder = 当前文件夹(G)
grep-this-text = 从正在编辑的文本中搜索(M)
# In the boxes ファイル and フォルダー while 編集中のテキストから検索 is on
grep-this-document = (当前文档)
grep-sub-folder = 同时搜索子文件夹(S)
grep-match-case = 区分大小写(C)
grep-whole-word = 全词匹配(W)
grep-regex = 正则表达式(E)
grep-except-regex = 用正则表达式指定排除文件(Q)
grep-default-folder = 以当前文件夹作为文件夹初始值(D)
grep-paste = 用剪贴板内容替换(V)
grep-backup = 创建备份(B)
# What is written for a hit: the heading and its three choices
grep-output = 结果输出
grep-output-line = 匹配行(1)
grep-output-part = 匹配部分(2)
grep-output-no-hit = 不匹配行(3)
# How the result is arranged: the heading, its three choices, and three check boxes. The first box limits what is
# written, not what is replaced
grep-format = 输出格式
grep-format-normal = 常规格式(4)
grep-format-per-file = 按文件分组(5)
grep-format-result-only = 仅结果(6)
# Not 查找: a replacing Grep replaces every match and shows the first.
grep-file-only = 每个文件仅显示第一处(7)
grep-separate-folder = 按文件夹显示(8)
grep-base-folder = 显示基准文件夹(9)
grep-charset = 编码(A)
# The encoding of each file is detected
grep-charset-auto = 自动选择
grep-find = 查找(F)
grep-replace = 替换(R)
# The title of the system's dialog that 参照 opens
grep-browse-title = 请选择要搜索的文件夹
# The bar over the window while a Grep runs
grep-real-time = 实时显示

## Messages of Grep

grep-error-no-pattern = 请指定查找内容。
grep-error-no-clipboard = 剪贴板中没有有效数据！
grep-error-quotes = 请用引号正确括起文件、排除文件和排除文件夹的指定内容。
grep-error-no-folder = 请指定要搜索的文件夹。
grep-error-folder = 要搜索的文件夹不正确。
grep-error-wildcard = 指定文件时，文件夹部分不能使用通配符
grep-error-full-path = 指定文件时不能使用完整路径
# $reason comes from the library of the regular expressions
grep-error-exclude-regex =
    排除文件的正则表达式不正确。
    { $pattern }
    { $reason }
# A macro called Grep or GrepReplace without an argument
grep-macro-no-key = 未指定 GREP 模式。
grep-macro-no-replacement = 未指定 GREP 替换后的内容。
grep-macro-no-file = 未指定文件类型。
grep-macro-no-folder = 未指定要搜索的文件夹。

## The result of Grep, which is a text in a window of its own
## The headings of the first lines: with the blanks at the end, each is 14 columns wide in a monospaced font. In the
## first one, two of them are the □ that the program writes before it.
##

grep-result-condition = 搜索条件{"    "}
# In place of the condition: only the names of the files are looked for
grep-result-file-search = <文件搜索>
grep-result-replace-to = 替换为{"        "}
grep-result-paste = (从剪贴板粘贴)
grep-result-target = 搜索目标{"      "}
grep-result-folder = 文件夹{"        "}
grep-result-exclude-file = 排除文件{"      "}
grep-result-exclude-folder = 排除文件夹{"    "}
# The options, each on a line of its own
grep-result-sub-folder-yes = (同时搜索子文件夹)
grep-result-sub-folder-no = (不搜索子文件夹)
grep-result-except-regex = (排除文件为正则表达式)
grep-result-whole-word = (全词匹配)
grep-result-case-yes = (区分大小写)
grep-result-case-no = (不区分大小写)
# $version is the name and the version of the library
grep-result-regex = (正则表达式:{ $version })
grep-result-charset-auto = (自动检测编码)
grep-result-charset = (编码：{ $name })
grep-result-lines = (输出匹配行)
grep-result-no-hit-lines = (输出不匹配行)
grep-result-first-part = (仅输出每个匹配行的第一处)
grep-result-parts = (仅输出匹配部分)
grep-result-file-only = (每个文件仅显示第一处)
# The last lines
grep-result-suspended = 已停止。
grep-result-count = 找到 { $hits } 个。
grep-result-replace-count = 已替换 { $count } 个。
# A file that went wrong, among the hits
grep-result-delete-failed = 文件删除失败。[{ $path }]
grep-result-replace-failed = 文件替换失败。[{ $path }]
grep-result-write-failed = 无法写入文件。[{ $path }]
grep-result-read-failed = 读取文件时发生错误。[{ $path }]

## The dialog of the tag jump

tags-list-title-direct = 直接标签跳转列表
tags-list-keyword-label = 关键字(K)
# In place of the label while the list is filled
tags-list-searching = 正在搜索关键字...
tags-list-ignore-case = 忽略大小写(F)
tags-list-partial = 匹配字符串的中间部分(A)
tags-list-previous = 上一个(P)
tags-list-next = 下一个(N)
tags-list-jump = 跳转(J)
# The titles of the columns. 階層 is narrow: how many folders up the tags file is
tags-list-column-keyword = 关键字
tags-list-column-depth = 层级
tags-list-column-line = 行号
tags-list-column-kind = 类型
tags-list-column-file = 文件名
tags-list-column-note = 备注
# The row of an empty list: under キーワード, and under ファイル名
tags-list-notice = (通知)
tags-list-not-found = (未找到候选项)

## The dialog タグファイルの作成

tags-make-title = 生成标签文件
tags-make-folder = 标签生成文件夹
tags-make-up = 上级(B)
tags-make-recursive = 包括子文件夹
tags-make-command-line = 命令行选项
tags-make-create = 生成(O)
tags-make-running = 正在生成标签文件。
tags-make-finished = 标签文件生成完毕。
# $detail is what ctags or the system says
tags-make-failed =
    标签生成命令执行失败。

    { $detail }

## Texts of MATSU Editor in the same dialogs

search-close = 关闭(X)
# The hints in the empty boxes. The box of the line number is narrow (35 pixels for the text)
search-text-hint = 要查找的字符串
search-replacement-hint = 替换后的字符串
search-line-hint = 行号
# Read aloud by a screen reader, not drawn: the boxes and the lists of what was used before
search-find-name = 要查找的字符串
search-find-history = 查找字符串的历史记录
search-before-name = 查找内容
search-before-history = “查找内容”的历史记录
search-after-name = 替换为
search-after-history = “替换为”的历史记录
search-line-name = 行号
# The status bar. $reason says why, in the words of another part of the program
search-failed = 无法搜索: { $reason }
search-replace-failed = 无法替换: { $reason }
search-no-start-position = 尚无搜索起始位置
search-migemo-dictionary-path = MIGEMO 词典的路径中有系统编码无法表示的字符。
# The hints in the empty boxes of Grep
grep-key-hint = 要查找的字符串（留空则仅查找文件名）
grep-folder-hint = 要搜索的文件夹
grep-exclude-file-hint = 要排除的文件
grep-exclude-folder-hint = 要排除的文件夹
grep-replacement-hint = 替换后的字符串
# Read aloud by a screen reader, not drawn
grep-key-name = 查找内容
grep-key-history = “查找内容”的历史记录
grep-file-name = 文件
grep-file-history = 文件的历史记录
grep-folder-name = 文件夹
grep-folder-history = 文件夹的历史记录
grep-exclude-file-name = 排除文件
grep-exclude-file-history = 排除文件的历史记录
grep-exclude-folder-name = 排除文件夹
grep-exclude-folder-history = 排除文件夹的历史记录
grep-after-name = 替换为
grep-after-history = “替换为”的历史记录
# The bar over the window while a Grep runs: the hits so far, and the file that is searched now
grep-progress = 正在 Grep  { $hits } 个  { $file }
grep-stop = 停止
# The status bar
grep-no-result-window = 无法打开 Grep 结果窗口: { $reason }
grep-result-not-written = 无法写入 Grep 的结果
grep-text-changed = 正在编辑的文本在搜索期间已改变，因此未进行替换。请重新执行。
grep-error-scanning = 正在编辑的文本所属的超大文件仍在读取中，尚不能进行 Grep 替换。
# In the result, among the hits. $size and $limit are in MB
grep-result-changed = 替换期间文件已被更改，因此未进行替换。[{ $path }]
grep-result-no-temp = 无法在文件夹中创建临时文件，因此未进行替换。[{ $path }]
grep-result-links = 该文件的其他硬链接仍为旧内容。[{ $path }]
grep-result-attributes = 未能保留创建时间、命名流和 ACL。[{ $path }]
grep-result-leftover = 未能删除临时副本 { $left }。[{ $path }]
grep-result-line-too-long = 第 { $line } 行过长（{ $size } MB，上限为 { $limit } MB），因此未搜索。[{ $path }]
grep-result-line-too-long-kept = 第 { $line } 行过长（{ $size } MB，上限为 { $limit } MB），因此既未搜索也未替换，保持原样。[{ $path }]
# Follows an error of a file, in brackets
grep-result-no-ranges = 此文件无法按范围读取
# The dialogs of the tag jump
tags-list-title-keyword = 指定关键字进行标签跳转
tags-list-keyword-hint = 关键字
# Read aloud by a screen reader, not drawn: the list, a row of it, the box and its list, and the "..." button
tags-list-name = 标签
tags-list-row = { $keyword }、第 { $line } 行、{ $kind }、{ $file }
tags-list-row-with-note = { $keyword }、第 { $line } 行、{ $kind }、{ $file }、{ $note }
tags-list-keyword-name = 关键字
tags-list-keyword-history = 关键字的历史记录
tags-make-browse = 浏览标签生成文件夹
# Stops ctags
tags-make-stop = 停止(X)
# $command is the name of the program, ctags
tags-make-no-ctags =
    标签生成命令执行失败。

    未找到 { $command }。

    请安装 ctags (Universal Ctags 等)，并将其放在 PATH 所含的文件夹或 MATSU Editor 所在的文件夹中。MATSU Editor 不附带 ctags。
