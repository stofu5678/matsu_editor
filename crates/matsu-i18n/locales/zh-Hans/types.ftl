### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and
### キーワードヘルプ, and the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and
### 正規表現キーワード are in types-color.ftl.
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

## The names of the pages

types-page-screen = 屏幕
types-page-color = 颜色
types-page-window = 窗口
types-page-support = 支持
types-page-regex = 正则表达式关键字
types-page-keyhelp = 关键字帮助

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = 名称(&N)
types-screen-type-exts = 文件扩展名(&X)

types-screen-group-layout = 布局
types-screen-wrap-method = 换行方式(&<)
types-screen-wrap-method-none = 不自动换行
types-screen-wrap-method-column = 按指定列换行
types-screen-wrap-method-window = 按窗口边缘换行
types-screen-max-line-ketas = 换行列(&R)
# The box for a number stands between a label and its -after
types-screen-column-space = 字符间距(&C)
types-screen-column-space-after = 点
types-screen-line-space = 行间距(&L)
types-screen-line-space-after = 点
types-screen-tab-space = 制表符宽度(&T)
types-screen-tab-arrow = 制表符符号(&A)
types-screen-tab-arrow-character = 字符
types-screen-tab-arrow-short = 短箭头
types-screen-tab-arrow-long = 长箭头
types-screen-ins-space = 插入空格(&P)
types-screen-tsv-mode-none = 普通模式
types-screen-tsv-mode-tsv = TSV 模式
types-screen-tsv-mode-csv = CSV 模式

types-screen-group-indent = 缩进
types-screen-auto-indent = 自动缩进(&U)
types-screen-auto-indent-zenspace = 全角空格字符(&Z)
types-screen-smart-indent = 智能缩进(&S)
types-screen-smart-indent-none = 无
types-screen-smart-indent-c-cpp = C/C++
types-screen-indent-layout = 折行缩进(&2)
types-screen-indent-layout-none = 无
types-screen-indent-layout-tx2x = tx2x
types-screen-rtrim-prev-line = 修剪行尾空白(&E)

types-screen-group-outline = 大纲分析方法
types-screen-outline-standard = 标准规则(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = 汇编语言
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = WZ 层级文本
types-screen-outline-html = HTML
types-screen-outline-tex = TeX
types-screen-outline-text = 纯文本
types-screen-outline-file = 规则文件(&D)

types-screen-group-font = 特定类型字体
types-screen-use-type-font = 启用(&G)
types-screen-type-font-button = 字体(&F)...

types-screen-word-wrap = ASCII 自动换行(&W)

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = 默认编码
types-window-default-eol = 换行符(&E)
types-window-default-bom = BOM(&B)
types-window-default-code = 编码(&C)
# The check box after which the list of the code pages can be used
types-window-code-page = 代码页(&P)
types-window-prior-cesu8 = 自动检测时优先 CESU-8(&U)

types-window-group-ime = 编辑器启动时 IME 状态
types-window-ime-switch = 开关(&M)
types-window-ime-switch-keep = 不设置
types-window-ime-switch-on = 开启
types-window-ime-switch-off = 关闭
types-window-ime-state = IME 输入模式(&D)
types-window-ime-state-default = 默认
types-window-ime-state-no-conversion = 无转换

types-window-group-window = 窗口设置
types-window-use-doc-icon = 使用文档图标(&O)

types-window-group-line-num = 行号显示

types-window-group-line-term = 行号分隔符
types-window-line-term-none = 无(&N)
types-window-line-term-line = 垂直线(&V)
types-window-line-term-other = 其他(&Y)

types-window-group-bg = 背景图片
types-window-bg-pos = 位置
types-window-bg-pos-top-left = 左上方
types-window-bg-pos-top-right = 右上方
types-window-bg-pos-bottom-left = 左下方
types-window-bg-pos-bottom-right = 右下方
types-window-bg-pos-center = 居中
types-window-bg-pos-top-center = 顶部居中
types-window-bg-pos-bottom-center = 底部居中
types-window-bg-pos-center-left = 居中靠左
types-window-bg-pos-center-right = 居中靠右
types-window-bg-transparency = 透明度

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = 输入自动完成支持
types-support-hokan-file = 词库文件(&W)
types-support-hokan-type-none = 无
types-support-hokan-lo-hi-case = 不区分大小写(&I)
# Before the two check boxes that say where the candidates come from
types-support-hokan-sources = 候选范围：
types-support-hokan-by-file = 当前文件(&F)
types-support-hokan-by-keyword = 关键字组(&K)

types-support-group-ext-help = 外部帮助设置(&L)
types-support-group-ext-html-help = 外部 HTML 帮助设置(&P)
types-support-html-help-single = 不重复打开查看器(&N)

types-support-chk-enter-at-end = 保存时检查换行符一致性(&E)

types-support-group-indent-cpp = C/C++ 缩进设置
types-support-indent-cpp-string = 忽略字符串内字符(&S)
types-support-indent-cpp-comment = 忽略注释内字符(&C)
types-support-indent-cpp-undo = 撤销操作独立处理(&U)

types-support-detect-indent = 文件载入时检测缩进风格(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = 使用关键字帮助(&K)
types-keyhelp-list = 词典文件列表(&L)
# The titles of the columns of the list, and the labels of the boxes under it (-edit)
types-keyhelp-list-path = 字典文件名
types-keyhelp-list-path-edit = 词典文件
types-keyhelp-list-about = 描述
types-keyhelp-list-about-edit = 描述

types-keyhelp-import = 导入(&I)...
types-keyhelp-export = 导出(&X)...
types-keyhelp-all-search = 继续搜索其他词典(&A)
types-keyhelp-key-disp = 同时显示关键字(&W)
types-keyhelp-rmenu = 右键菜单(&R)
types-keyhelp-rmenu-none = 隐藏
types-keyhelp-rmenu-top = 顶部显示
types-keyhelp-rmenu-bottom = 底部显示

# The messages
types-keyhelp-full = 无法继续注册更多字典。
types-keyhelp-already = 该字典已注册。

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = 关键字高亮设置
# The label of the list for each of the ten sets
types-keyword-slot = 关键字高亮 { $number }
