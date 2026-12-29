### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and
### キーワードヘルプ, and the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and
### 正規表現キーワード are in types-color.ftl.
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

## The names of the pages

types-page-screen = 屏幕
types-page-color = 颜色
types-page-window = 窗口
types-page-support = 辅助
types-page-regex = 正则表达式关键字
types-page-keyhelp = 关键字帮助

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = 设置名称(&N)
types-screen-type-exts = 文件扩展名(&X)

types-screen-group-layout = 布局
types-screen-wrap-method = 自动换行方式(&<)
types-screen-wrap-method-none = 不自动换行
types-screen-wrap-method-column = 在指定列自动换行
types-screen-wrap-method-window = 在窗口右端自动换行
types-screen-max-line-ketas = 换行宽度(&R)
# The box for a number stands between a label and its -after
types-screen-column-space = 字符间距(&C)
types-screen-column-space-after = 像素
types-screen-line-space = 行间距(&L)
types-screen-line-space-after = 像素
types-screen-tab-space = 制表符宽度(&T)
types-screen-tab-arrow = 制表符显示(&A)
types-screen-tab-arrow-character = 指定字符
types-screen-tab-arrow-short = 短箭头
types-screen-tab-arrow-long = 长箭头
types-screen-ins-space = 插入空格(&P)
types-screen-tsv-mode-none = 普通
types-screen-tsv-mode-tsv = TSV
types-screen-tsv-mode-csv = CSV

types-screen-group-indent = 缩进
types-screen-auto-indent = 自动缩进(&U)
types-screen-auto-indent-zenspace = 包括全角空格(&Z)
types-screen-smart-indent = 智能缩进(&S)
types-screen-smart-indent-none = 无
types-screen-smart-indent-c-cpp = C/C++
types-screen-indent-chars = 其他缩进字符(&I)
types-screen-indent-layout = 自动换行后的行缩进(&2)
types-screen-indent-layout-none = 无
types-screen-indent-layout-tx2x = tx2x
types-screen-indent-layout-line-start = 逻辑行首
types-screen-rtrim-prev-line = 换行时删除行尾空白(&E)

types-screen-group-outline = 大纲分析方法
types-screen-outline-standard = 标准规则(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-cpp = C++
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = 汇编
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = WZ 层级文本
types-screen-outline-html = HTML
types-screen-outline-xml = XML
types-screen-outline-tex = TeX
types-screen-outline-text = 文本
types-screen-outline-file = 规则文件(&D)
types-screen-outline-rule-browse = (&1)...

types-screen-group-font = 文件类型专用字体
types-screen-use-type-font = 使用(&G)
types-screen-type-font-button = 字体(&F)...

types-screen-group-kinsoku = 避头尾处理
types-screen-word-wrap = 英文按单词换行(&W)
types-screen-kinsoku-ret = 换行符悬挂(&^)
types-screen-kinsoku-hide = 隐藏悬挂字符(&-)
types-screen-kinsoku-kuto = 标点悬挂(&\)
types-screen-kinsoku-head = 避头(&[)
types-screen-kinsoku-tail = 避尾(&])

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = 默认编码
types-window-default-eol = 换行符(&E)
types-window-default-bom = BOM(&B)
types-window-default-code = 编码(&C)
# The check box after which the list of the code pages can be used
types-window-code-page = 代码页(&P)
types-window-prior-cesu8 = 自动检测时优先 CESU-8(&U)

types-window-group-ime = 启动时的 IME (日语输入转换)
types-window-ime-switch = 开/关状态(&M)
types-window-ime-switch-keep = 保持不变
types-window-ime-switch-on = 始终开启
types-window-ime-switch-off = 始终关闭
types-window-ime-state = 输入模式(&D)
types-window-ime-state-default = 标准设置
types-window-ime-state-full = 全角
types-window-ime-state-hiragana = 全角平假名
types-window-ime-state-katakana = 全角片假名
types-window-ime-state-no-conversion = 无转换

types-window-group-window = 窗口
types-window-use-doc-icon = 使用文档图标(&O)

types-window-group-line-num = 行号显示
types-window-line-num-rows = 按自动换行(&R)
types-window-line-num-lines = 按换行符(&W)
types-window-line-num-width = 位数

types-window-group-line-term = 行号分隔符
types-window-line-term-none = 无(&N)
types-window-line-term-line = 竖线(&V)
types-window-line-term-other = 任意(&Y)
types-window-line-term-char = 半角(&S)

types-window-group-bg = 背景图片
types-window-bg-browse = ...
types-window-bg-pos = 显示位置
types-window-bg-pos-top-left = 左上方
types-window-bg-pos-top-right = 右上方
types-window-bg-pos-bottom-left = 左下方
types-window-bg-pos-bottom-right = 右下方
types-window-bg-pos-center = 居中
types-window-bg-pos-top-center = 顶部居中
types-window-bg-pos-bottom-center = 底部居中
types-window-bg-pos-center-left = 居中靠左
types-window-bg-pos-center-right = 居中靠右
# The Japanese display has English here; these say what each setting does.
types-window-bg-offset-x = 水平偏移
types-window-bg-offset-y = 垂直偏移
types-window-bg-repeat-x = 水平平铺
types-window-bg-repeat-y = 垂直平铺
types-window-bg-scroll-x = 水平滚动
types-window-bg-scroll-y = 垂直滚动
types-window-bg-transparency = 透明度

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = 自动补全
types-support-hokan-file = 单词文件(&W)
types-support-hokan-file-browse = (&1)...
types-support-hokan-type-none = 无
types-support-hokan-lo-hi-case = 不区分大小写(&I)
# Before the two check boxes that say where the candidates come from
types-support-hokan-sources = 候选：
types-support-hokan-by-file = 当前文件(&F)
types-support-hokan-by-keyword = 关键字高亮(&K)

types-support-group-ext-help = 外部帮助设置(&L)
types-support-ext-help-browse = (&2)...
types-support-group-ext-html-help = 外部 HTML 帮助设置(&P)
types-support-ext-html-help-browse = (&3)...
types-support-html-help-single = 不打开多个查看器(&N)

types-support-chk-enter-at-end = 保存时对混用的换行符发出警告(&E)

types-support-group-indent-cpp = C/C++ 缩进详细设置
types-support-indent-cpp-string = 忽略字符串(&S)
types-support-indent-cpp-comment = 忽略注释(&C)
types-support-indent-cpp-undo = 分开撤销缓冲区(&U)

types-support-detect-indent = 读取文件时检测缩进风格(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = 使用关键字帮助(&K)
types-keyhelp-list = 词典文件列表(&L)
# The titles of the columns of the list, and the labels of the boxes under it (-edit)
types-keyhelp-list-path = 词典文件
types-keyhelp-list-path-edit = 词典文件
types-keyhelp-list-about = 词典说明
types-keyhelp-list-about-edit = 词典说明

types-keyhelp-import = 导入(&I)...
types-keyhelp-export = 导出(&X)...
types-keyhelp-all-search = 匹配后继续搜索下一个词典(&A)
types-keyhelp-key-disp = 同时显示关键字(&W)
types-keyhelp-prefix = 用选中区域进行前缀匹配(&P)
types-keyhelp-rmenu = 右键菜单(&R)
types-keyhelp-rmenu-none = 不显示
types-keyhelp-rmenu-top = 显示在开头
types-keyhelp-rmenu-bottom = 显示在末尾

# The messages
types-keyhelp-full = 无法再注册。
types-keyhelp-already = 该词典已注册。
types-keyhelp-import-invalid-lines =
    部分数据无法读取
    无效行数: { $count }

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = 关键字高亮设置
# The label of the list for each of the ten sets
types-keyword-slot = 关键字高亮 { $number }

## Texts of MATSU Editor

# A choice of a list that stands for a plugin which is off or gone, and one whose plugin does not stay in memory
# (UseCache is the name of a setting of the plugin)
types-plugin-not-usable = （无法使用的插件 { $number }）
types-plugin-not-resident = { $plugin }（需要常驻: UseCache=1）

types-window-code-page-number = 代码页
types-window-code-page-note = “代码页”中只能选择 MATSU Editor 具有转换表的代码页。无法选择 437、850 等 OEM 代码页，以及 ISO-2022-KR 等没有转换表的代码页。这是为了不使用 Windows 的转换功能，在任何操作系统上都得到相同的结果。
types-window-ime-note = 在此操作系统中，应用程序无法设置 IME 的开关和输入模式，因此不可用。(只有 Windows 的 IMM32 允许应用程序控制 IME。)
# The names are those of settings-page-tab and settings-tab-icon
types-window-doc-icon-note = 在此操作系统中，无法为每个文档更改窗口图标，因此不可用。(标签页的图标由“标签栏”的“显示图标”决定。)

# The column that tells whether a dictionary is used. The user types ○ or × in its box: both stay as they are.
types-keyhelp-list-use = 使用
types-keyhelp-list-use-edit = 使用(○/×)

# The titles of the dialogs that choose a file, and the button of the one for インポート
types-screen-outline-rule-title = 选择大纲分析规则文件
types-window-bg-title = 选择背景图片文件
types-support-hokan-file-title = 选择单词文件
types-support-ext-help-title = 选择外部帮助文件
types-support-ext-html-help-title = 选择外部 HTML 帮助文件
types-keyhelp-import-title = 导入关键字帮助
types-keyhelp-import-choose = 导入

# Read aloud by a screen reader, not drawn: the names of what has no label of its own
types-screen-tab-view-string-name = 制表符显示用的字符串
types-screen-tsv-mode-name = TSV 模式
types-screen-outline-name = 标准规则的类型
types-screen-outline-rule-file-name = 规则文件
types-screen-outline-rule-browse-name = 浏览规则文件
types-screen-kinsoku-kuto-chars-name = 标点悬挂的字符
types-screen-kinsoku-head-chars-name = 避头的字符
types-screen-kinsoku-tail-chars-name = 避尾的字符
types-window-bg-path-name = 背景图片文件
types-window-bg-browse-name = 浏览背景图片文件
types-support-hokan-file-browse-name = 浏览单词文件
types-support-hokan-type-name = 自动补全的类型
types-support-ext-help-name = 外部帮助设置
types-support-ext-help-browse-name = 浏览外部帮助文件
types-support-ext-html-help-name = 外部 HTML 帮助设置
types-support-ext-html-help-browse-name = 浏览外部 HTML 帮助文件
# The list of a slot and the set that is chosen in it; types-keyword-none is in the place of the set when there is none
types-keyword-slot-name = 关键字高亮 { $number }: { $set }
types-keyword-none = 无
