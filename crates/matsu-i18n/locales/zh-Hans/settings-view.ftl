### The texts of these pages of the common settings: 全般, ウィンドウ, メインメニュー, ツールバー, タブバー,
### ステータスバー, カスタムメニュー.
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

## 全般 (the dialog IDD_PROP_GENERAL)

settings-general-group-cursor = 光标
settings-general-free-caret = 自由光标(&F)
settings-general-stops-both-ends-word =
    按单词移动时
    在单词两端停留(&B)
settings-general-stops-both-ends-paragraph =
    按段落移动时
    在段落两端停留(&P)
settings-general-no-move-activate-by-mouse =
    单击鼠标激活窗口时
    不移动光标(&O)

settings-general-group-caret-type = 光标形状
settings-general-caret-type-windows = Windows 风格(&W)
settings-general-caret-type-dos = MS-DOS 风格(&D)

settings-general-group-tray = 系统托盘
settings-general-use-tray-icon = 使用系统托盘(&T)
settings-general-stay-task-tray = 常驻系统托盘(&R)
settings-general-tray-menu-hot-key = 左键菜单的快捷键(&K)
settings-general-close-all-confirm =
    同时关闭多个编辑窗口时
    确认(&U)
settings-general-exit-confirm =
    完全退出 MATSU Editor 时，
    关闭编辑窗口前确认(&V)

settings-general-group-scroll = 滚动
# The number of the lines that the text scrolls by while a key is held down
settings-general-repeated-scroll-lines = 行数(&N)
settings-general-repeated-scroll-smooth = 稍微平滑(&S)
settings-general-wheel-page-scroll =
    与以下按键组合滚动滚轮时
    按页滚动(&J)
settings-general-wheel-hscroll =
    与以下按键组合滚动滚轮时
    横向滚动(&H)
settings-general-mem-dc = 使用屏幕缓存(&G)

# What is held down while the wheel is turned: the choices of the two labels with the wheel
settings-general-wheel-none = 无组合
settings-general-wheel-middle-button = 鼠标中键
settings-general-wheel-side-button-1 = 鼠标侧键 1
settings-general-wheel-side-button-2 = 鼠标侧键 2
settings-general-wheel-control-key = Ctrl 键
settings-general-wheel-shift-key = Shift 键

settings-general-group-history = 历史记录
settings-general-max-mru-file = 文件历史记录上限(&M)
settings-general-clear-mru-file = 清除历史记录(&C)...
settings-general-max-mru-folder = 文件夹历史记录上限(&X)
settings-general-clear-mru-folder = 清除历史记录(&L)...

# The questions of the two buttons (OK and キャンセル), and what is said afterwards
settings-general-clear-mru-file-question =
    将删除最近使用的文件的历史记录。
    是否继续？
    {""}
settings-general-clear-mru-file-done =
    已删除最近使用的文件的历史记录。
    {""}
settings-general-clear-mru-folder-question =
    将删除最近使用的文件夹的历史记录。
    是否继续？
    {""}
settings-general-clear-mru-folder-done =
    已删除最近使用的文件夹的历史记录。
    {""}

## ウィンドウ (the dialog IDD_PROP_WIN)

settings-window-group-basic = 基本设置
settings-window-disp-toolbar = 显示工具栏(&T)
settings-window-disp-funckey-wnd = 显示功能键(&K)
settings-window-disp-status-bar = 显示状态栏(&S)
settings-window-scroll-bar-horz = 水平滚动条(&R)
settings-window-dark-mode = 深色模式(&D)
# A note: whether the tab bar is shown is chosen on the page タブバー (settings-page-tab)
settings-window-tab-bar-note =
    标签栏的显示设置
    位于[标签栏]页面
settings-window-menu-icon = 带图标的菜单(&I)
settings-window-win-size = 窗口位置和大小(&W)...

settings-window-group-ruler = 标尺 / 行号
settings-window-ruler-height = 标尺高度(&E)
settings-window-ruler-bottom-space = 标尺与文本间距(&P)
settings-window-line-number-right-space = 行号与文本间距(&L)

settings-window-group-splitter = 分割窗口
settings-window-splitter-v-scroll = 同步垂直滚动(&V)
settings-window-splitter-h-scroll = 同步水平滚动(&H)

settings-window-group-funckey = 功能键
settings-window-funckey-place-top = 顶部(&O)
settings-window-funckey-place-bottom = 底部(&B)
settings-window-funckey-group-num = 每组按钮数(&G)

settings-window-group-language = 语言

settings-window-group-title-bar = 标题栏
settings-window-win-caption-active = 活动时(&1)
settings-window-win-caption-inactive = 非活动时(&2)

## メインメニュー (the dialog IDD_PROP_MAINMENU)

# The titles of the kinds of functions, the list of functions and the tree of the menu
settings-main-menu-kind = 分类(&K)
settings-main-menu-functions = 功能(&F)
settings-main-menu-tree = 菜单(&M)
settings-main-menu-parentheses = 始终将访问键显示在 ( ) 中(&P)

# The buttons between the lists. -node is for a new submenu; -above, -below and -add put the chosen function before
# the selected row, after it, and at the end; -expand and -collapse are for the whole tree.
settings-main-menu-delete = 删除(&D)
settings-main-menu-node = ＋(&N)
settings-main-menu-separator = 分隔符(&S)
settings-main-menu-above = 上⇒(&Q)
settings-main-menu-below = 下⇒(&A)
settings-main-menu-add = 底部插入(&B)
settings-main-menu-up = 上移(&U)
settings-main-menu-down = 下移(&O)
settings-main-menu-right = 右移(&R)
settings-main-menu-left = 左移(&L)
settings-main-menu-expand = 全部展开(&H)
settings-main-menu-collapse = 全部折叠(&Z)

settings-main-menu-import = 导入(&I)...
settings-main-menu-export = 导出(&X)...
settings-main-menu-check = 检查(&T)
settings-main-menu-clear = 清除(&C)
settings-main-menu-initialize = 恢复初始设置(&E)

# The line that stands for a separator in the tree
settings-main-menu-separator-row = --------------------

# The questions of the buttons (OK and キャンセル)
settings-main-menu-clear-question =
    将清除菜单设置。
    是否继续？
settings-main-menu-initialize-question =
    将菜单设置恢复为初始状态。
    是否继续？
settings-main-menu-delete-question =
    将删除选中的项目及其下级项目。
    是否继续？

# What 検査 found: one line for each problem, or that there is none
settings-main-menu-check-ok = 没有问题。
settings-main-menu-check-no-settings = 没有“通用设置”。
settings-main-menu-check-too-many-tops = 顶层项目过多。
settings-main-menu-check-too-many-rows = 注册的项目过多。
settings-main-menu-check-duplicate-key = 存在重复的访问键。
settings-main-menu-check-no-key = 存在未设置的访问键。

settings-main-menu-wrong-format =
    主菜单设置文件的格式不符。

    { $path }

## ツールバー (the dialog IDD_PROP_TOOLBAR)

# The titles of the kinds of functions, the list of functions and the list of the buttons of the toolbar
settings-toolbar-kind = 分类(&K)
settings-toolbar-functions = 功能(&F)
settings-toolbar-buttons = 工具栏(&T)
settings-toolbar-flat = 平面按钮(&L)

# The buttons between the lists. -insert puts the chosen function before the selected row, -add at the end, and -wrap
# puts in a line break of the toolbar.
settings-toolbar-delete = 删除(&D)
settings-toolbar-separator = 分隔符(&S)
settings-toolbar-insert = 插入(&A)
settings-toolbar-add = 添加(&B)
settings-toolbar-up = 上移(&U)
settings-toolbar-down = 下移(&O)
settings-toolbar-wrap = 换行(&W)

# The rows of the list of buttons that are not a function: a separator, a line break, and a button that MATSU Editor does
# not know
settings-toolbar-separator-row = ---------------------
settings-toolbar-wrap-row = ――工具栏换行――
settings-toolbar-unknown-row = ────未　知────

## タブバー (the dialog IDD_PROP_TAB)

settings-tab-bar = 显示标签栏(&D)

settings-tab-group-mode = 运行模式
settings-tab-grouped = 将窗口合并为一组(&B)
settings-tab-retain-empty = 关闭最后一个文件时保留(无标题)文档(&R)
settings-tab-close-one-win = 窗口的关闭按钮仅关闭当前文件(&C)
settings-tab-open-new-win = 从外部启动时在新窗口中打开(&O)

settings-tab-group-appearance = 标签页外观
settings-tab-icon = 显示图标(&I)
settings-tab-same-width = 等宽(&E)
settings-tab-disp-close = 关闭按钮(&X)
settings-tab-disp-close-none = 无
settings-tab-disp-close-always = 始终显示
settings-tab-disp-close-auto = 自动显示
settings-tab-font = 字体(&F)...
settings-tab-sort-list = 对标签页列表排序(&S)
settings-tab-multi-line = 多行(&M)
settings-tab-position = 显示位置(&P)
settings-tab-position-top = 顶部
settings-tab-position-bottom = 底部
settings-tab-caption = 标题(&T)

settings-tab-group-others = 其他
settings-tab-change-by-wheel = 用鼠标滚轮切换标签页(&W)

## ステータスバー (the dialog IDD_PROP_STATUSBAR)

settings-status-bar-group-char-code = 字符代码的显示
settings-status-bar-disp-unicode-in-sjis = 在 SJIS, Latin1 等编码中以 Unicode 显示字符代码值(&S)
settings-status-bar-disp-unicode-in-jis = 在 JIS 中以 Unicode 显示字符代码值(&J)
settings-status-bar-disp-unicode-in-euc = 在 EUC 中以 Unicode 显示字符代码值(&E)
settings-status-bar-disp-utf8-codepoint = 以代码点显示 UTF-8 和 CESU-8(&8)
settings-status-bar-disp-sp-codepoint = 以代码点显示代理对(&P)

settings-status-bar-group-char-count = 字符数的显示
settings-status-bar-disp-sel-count-by-byte = 以字节而非字符为单位显示选中字符数(&B)　※负载较高，不推荐
settings-status-bar-disp-col-by-char = 以字符而非标尺为单位显示当前列(&C)

## カスタムメニュー (the dialog IDD_PROP_CUSTMENU)

# The titles of the kinds of functions, the list of functions, the menu that is edited and the list of its items
settings-custom-menu-kind = 分类(&K)
settings-custom-menu-functions = 功能(&F)
settings-custom-menu-menu = 选择(&C)
settings-custom-menu-items = 菜单(&M)
settings-custom-menu-name = 菜单名称(&N)
# The button that takes the name from the box
settings-custom-menu-set-name = 设置(&R)
settings-custom-menu-submenu = 显示为子菜单(&S)

# The buttons between the lists. -insert puts the chosen function before the selected item, -add at the end.
settings-custom-menu-delete = 删除(&D)
settings-custom-menu-separator = 分隔符(&S)
settings-custom-menu-insert = 插入(&A)
settings-custom-menu-add = >>(&B)
settings-custom-menu-up = 上移(&U)
settings-custom-menu-down = 下移(&O)

settings-custom-menu-import = 导入(&I)...
settings-custom-menu-export = 导出(&X)...

# The line that stands for a separator in the list
settings-custom-menu-separator-row = --------------------------

settings-custom-menu-wrong-format =
    自定义菜单设置文件的格式不符。

    { $path }

## Texts of MATSU Editor

# Of the page メインメニュー: the box with the name of a node and the box with the access key of a row, each with the
# button that takes the text from the box
settings-main-menu-name = 节点名称(&V)
settings-main-menu-set-name = 设置(&J)
settings-main-menu-key = 访问键(&Y)
settings-main-menu-set-key = 设置(&G)
# A row with a command that MATSU Editor does not know, and what the file has for it
settings-main-menu-unknown-row = （未知）{ $text }
# The dialog that chooses the file to import, and its button
settings-main-menu-import-title = 导入主菜单设置
settings-main-menu-import-choose = 导入

# Of the page タブバー: why OK does nothing. Also in the status bar, when the function that shows the tab bar is refused
settings-tab-blocked = 正在读取文件，无法切换标签栏的显示

# Of the page カスタムメニュー: as those of the main menu
settings-custom-menu-key = 访问键(&Y)
settings-custom-menu-set-key = 设置(&G)
settings-custom-menu-unknown-row = （未知）{ $text }
settings-custom-menu-import-title = 导入自定义菜单设置
settings-custom-menu-import-choose = 导入
