### The texts of these pages of the common settings: 全般, ウィンドウ, メインメニュー, ツールバー, タブバー,
### ステータスバー, カスタムメニュー.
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

## 全般 (the dialog IDD_PROP_GENERAL)

settings-general-group-cursor = 光标设置
settings-general-free-caret = 自由光标(&F)
settings-general-stops-both-ends-word =
    在单词间移动时
    在边界处停止(&B)
settings-general-stops-both-ends-paragraph =
    在段落间移动时
    在边界处停止(&P)
settings-general-no-move-activate-by-mouse =
    点击窗口获取焦点时
    不移动光标位置(&O)

settings-general-group-caret-type = 光标样式
settings-general-caret-type-windows = Windows 风格(&W)
settings-general-caret-type-dos = MS-DOS 风格(&D)

settings-general-group-tray = 系统托盘
settings-general-use-tray-icon = 启用托盘图标(&T)
settings-general-stay-task-tray = 常驻系统托盘(&R)
settings-general-close-all-confirm =
    关闭多个编辑器窗口时
    需要确认(&U)
settings-general-exit-confirm =
    关闭所有 MATSU Editor 时
    确认退出(&V)

settings-general-group-scroll = 滚动设置
# The number of the lines that the text scrolls by while a key is held down
settings-general-repeated-scroll-lines = 滚动行数(&N)
settings-general-repeated-scroll-smooth = 平滑滚动(&S)
settings-general-mem-dc = 显示缓存(&G)

# What is held down while the wheel is turned: the choices of the two labels with the wheel
settings-general-wheel-none = 未使用
settings-general-wheel-middle-button = 中键
settings-general-wheel-side-button-1 = 侧边按钮 1
settings-general-wheel-side-button-2 = 侧边按钮 2
settings-general-wheel-control-key = Ctrl 键
settings-general-wheel-shift-key = Shift 键

settings-general-group-history = 历史记录
settings-general-max-mru-file = 最大文件记录数(&M)
settings-general-clear-mru-file = 清除记录(&C)...
settings-general-max-mru-folder = 最大文件夹记录数(&X)
settings-general-clear-mru-folder = 清除记录(&L)...

# The questions of the two buttons (OK and キャンセル), and what is said afterwards
settings-general-clear-mru-file-question =
    确定要清空最近文件历史记录吗？
    {""}
settings-general-clear-mru-file-done =
    已清除最近文件历史记录。
    {""}
settings-general-clear-mru-folder-question =
    确定要清空最近文件夹历史记录吗？
    {""}
settings-general-clear-mru-folder-done =
    已清除最近文件夹历史记录。
    {""}

## ウィンドウ (the dialog IDD_PROP_WIN)

settings-window-group-basic = 基本设置
settings-window-disp-toolbar = 显示工具栏(&T)
settings-window-disp-funckey-wnd = 显示功能键窗口(&K)
settings-window-disp-status-bar = 显示状态栏(&S)
settings-window-scroll-bar-horz = 水平滚动条(&R)
settings-window-dark-mode = 暗黑模式(&D)
# A note: whether the tab bar is shown is chosen on the page タブバー (settings-page-tab)
settings-window-tab-bar-note =
    注意：标签栏显示设置
    位于标签栏选项卡中
settings-window-menu-icon = 菜单图标(&I)
settings-window-win-size = 窗口位置和大小(&W)...

settings-window-group-ruler = 标尺/行号设置
settings-window-ruler-height = 标尺高度(&E)
settings-window-ruler-bottom-space = 标尺与文本间距(&P)
settings-window-line-number-right-space = 行号与文本间距(&L)

settings-window-group-splitter = 窗口分割设置
settings-window-splitter-v-scroll = 同步垂直滚动条(&V)
settings-window-splitter-h-scroll = 同步水平滚动条(&H)

settings-window-group-funckey = 功能键设置
settings-window-funckey-place-top = 顶部(&O)
settings-window-funckey-place-bottom = 底部(&B)

settings-window-group-language = 语言设置

settings-window-group-title-bar = 标题栏设置
settings-window-win-caption-active = 活动时(&1)
settings-window-win-caption-inactive = 非活动时(&2)

## メインメニュー (the dialog IDD_PROP_MAINMENU)

# The titles of the kinds of functions, the list of functions and the tree of the menu
settings-main-menu-kind = 分类(&K)
settings-main-menu-functions = 功能(&F)
settings-main-menu-tree = 菜单(&M)
settings-main-menu-parentheses = 在括号中显示访问键(&P)

# The buttons between the lists. -node is for a new submenu; -above, -below and -add put the chosen function before
# the selected row, after it, and at the end; -expand and -collapse are for the whole tree.
settings-main-menu-delete = 删除(&D)
settings-main-menu-node = 新建节点(&N)
settings-main-menu-separator = 分隔符(&S)
settings-main-menu-above = 插入前(&Q)
settings-main-menu-below = 插入后(&A)
settings-main-menu-add = 底部插入(&B)
settings-main-menu-up = 上移(&U)
settings-main-menu-down = 下移(&O)
settings-main-menu-right = 右移(&R)
settings-main-menu-left = 左移(&L)
settings-main-menu-expand = 展开(&H)
settings-main-menu-collapse = 折叠(&Z)

settings-main-menu-import = 导入(&I)...
settings-main-menu-export = 导出(&X)...
settings-main-menu-check = 验证(&T)
settings-main-menu-clear = 清除全部(&C)
settings-main-menu-initialize = 加载默认(&E)

# The line that stands for a separator in the tree
settings-main-menu-separator-row = --------------------

# The questions of the buttons (OK and キャンセル)
settings-main-menu-clear-question = 确认要清除菜单设置吗？
settings-main-menu-initialize-question = 确认要加载默认菜单设置吗？

# What 検査 found: one line for each problem, or that there is none
settings-main-menu-check-ok = 未检测到问题。
settings-main-menu-check-no-settings = 未包含[通用设置]
settings-main-menu-check-too-many-tops = 顶层菜单项过多。
settings-main-menu-check-too-many-rows = 菜单项过多。

settings-main-menu-wrong-format =
    主菜单设置文件格式不一致。

    { $path }

## ツールバー (the dialog IDD_PROP_TOOLBAR)

# The titles of the kinds of functions, the list of functions and the list of the buttons of the toolbar
settings-toolbar-kind = 分类(&K)
settings-toolbar-functions = 功能(&F)
settings-toolbar-buttons = 工具栏(&T)
settings-toolbar-flat = 平面按钮样式(&L)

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

## タブバー (the dialog IDD_PROP_TAB)

settings-tab-bar = 显示标签栏(&D)

settings-tab-retain-empty = 关闭最后一个文档后打开新空白文档(&R)
settings-tab-close-one-win = 关闭主窗口时仅关闭活动文件(&C)
settings-tab-open-new-win = 从外部启动时在新窗口打开(&O)

settings-tab-group-appearance = 标签外观
settings-tab-icon = 显示图标(&I)
settings-tab-same-width = 固定宽度(&E)
settings-tab-disp-close = 关闭按钮(&X)
settings-tab-disp-close-none = 无
settings-tab-disp-close-always = 始终显示
settings-tab-disp-close-auto = 自动显示
settings-tab-font = 字体(&F)...
settings-tab-sort-list = 排序标签列表(&S)
settings-tab-multi-line = 多行显示(&M)
settings-tab-position = 位置(&P)
settings-tab-position-top = 顶部
settings-tab-position-bottom = 底部
settings-tab-caption = 标题(&T)

settings-tab-group-others = 其他设置
settings-tab-change-by-wheel = 使用鼠标滚轮切换标签(&W)

## ステータスバー (the dialog IDD_PROP_STATUSBAR)

settings-status-bar-group-char-code = 字符编码
settings-status-bar-disp-unicode-in-sjis = 使用 SJIS、Latin1 时以 Unicode 显示字符编码(&S)
settings-status-bar-disp-unicode-in-jis = 使用 JIS 时以 Unicode 显示字符编码(&J)
settings-status-bar-disp-unicode-in-euc = 使用 EUC 时以 Unicode 显示字符编码(&E)
settings-status-bar-disp-utf8-codepoint = 使用 UTF-8/CESU-8 时显示代码点(&8)
settings-status-bar-disp-sp-codepoint = 显示代理对的代码点(&P)

settings-status-bar-group-char-count = 字符统计
settings-status-bar-disp-sel-count-by-byte = 按字节数统计字符（高负载）(&B)
settings-status-bar-disp-col-by-char = 按字符数显示列位置(&C)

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
settings-custom-menu-add = 底部添加(&B)
settings-custom-menu-up = 上移(&U)
settings-custom-menu-down = 下移(&O)

settings-custom-menu-import = 导入(&I)...
settings-custom-menu-export = 导出(&X)...

# The line that stands for a separator in the list
settings-custom-menu-separator-row = --------------------------

settings-custom-menu-wrong-format =
    自定义菜单设置文件格式错误。

    { $path }
