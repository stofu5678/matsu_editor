### The texts of these dialogs: the page setup of printing and the print preview, the fonts, the position and size of the
### window, the control codes, the help, the version, the list of the document types, the profile manager.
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

## The dialog 印刷ページ設定

windows-print-title = 页面设置
# The labels before the lists and the numbers stand in a column that is 104 px wide
windows-print-setting = 页面设置(1)
windows-print-rename = 更改设置名称(2)...
windows-print-font-han = 半角字体(F)
windows-print-font-zen = 全角字体(K)
windows-print-font-height = 字体高度(P)
windows-print-line-spacing = 行间距(S)
# How many columns of text a page has, and the space between them
# 分栏 and 栏 for the columns of a page: 列 is the column of a character.
windows-print-columns = 分栏数(C)
windows-print-column-space = 栏间距(E)
windows-print-paper = 纸张尺寸(Z)
windows-print-orientation = 纸张方向
windows-print-portrait = 纵向(I)
windows-print-landscape = 横向(A)
# The four margins: the first label names the group too
windows-print-margin-top = 页边距／上(T)
windows-print-margin-bottom = 下(B)
windows-print-margin-left = 左(L)
windows-print-margin-right = 右(R)
windows-print-settings = 设置
windows-print-line-number = 打印行号(N)
windows-print-word-wrap = 英文按单词换行(W)
# The names of the same rules in the type settings (types-screen-kinsoku-head).
windows-print-kinsoku-head = 避头
windows-print-kinsoku-ret = 换行符悬挂
windows-print-kinsoku-tail = 避尾
windows-print-kinsoku-kuto = 标点悬挂
# The dialog shows how many cells (a full-width character takes two) a line has, so this is columns and not characters.
windows-print-chars-per-line = 每行列数：
windows-print-lines = 每栏行数：
windows-print-color = 彩色打印(V)
windows-print-header = 页眉(U)
windows-print-footer = 页脚(D)
# Whether the header (the footer) has a font of its own, and the button that chooses it
windows-print-use-font = 使用
windows-print-font = 字体
windows-print-rename-title = 更改设置名称
windows-print-rename-message = 请输入设置的名称。

## The print preview

# The code adds the access key to the texts of the buttons
windows-preview-print = 打印
windows-preview-prev = 上一页
windows-preview-next = 下一页
windows-preview-zoom-out = 缩小
windows-preview-zoom-in = 放大
windows-preview-printer = 打印机
windows-preview-page-setup = 页面设置
windows-preview-help = 帮助
windows-preview-close = 返回
windows-preview-page = { $page }/{ $pages } 页
windows-preview-portrait = 纵向
windows-preview-landscape = 横向
windows-preview-no-pages = 没有可打印的页面。

## The dialog 位置と大きさの設定

windows-size-title = 窗口的位置和大小
windows-size-group-position = 启动时的位置
windows-size-position-default = 不指定(&D)
windows-size-position-save = 沿用上次(&I)
windows-size-position-set = 直接指定(&S)
# The four labels before the boxes: 72 px wide
windows-size-x = X 坐标(&X)
windows-size-y = Y 坐标(&Y)
windows-size-group-size = 大小
windows-size-size-default = 不指定(&E)
windows-size-size-save = 沿用上次(&N)
windows-size-size-set = 直接指定(&T)
windows-size-width = 宽度(&W)
windows-size-height = 高度(&G)
windows-size-kind-normal = 普通
windows-size-kind-maximized = 最大化
windows-size-kind-minimized = (最小化)
windows-size-close = 关闭(&C)
windows-size-help = 帮助(&H)

## The dialog of コントロールコード入力

windows-ctrl-code-title = 控制字符
# The titles of the columns. The second one (`^[`) is 40 px wide
windows-ctrl-code-code = 代码
windows-ctrl-code-symbol = 符号
windows-ctrl-code-name = 名称
windows-ctrl-code-description = 描述
# What each code is: 180 px
windows-ctrl-code-00 = 空字符
windows-ctrl-code-01 = 标题开始
windows-ctrl-code-02 = 正文开始
windows-ctrl-code-03 = 正文结束
windows-ctrl-code-04 = 传输结束
windows-ctrl-code-05 = 询问符
windows-ctrl-code-06 = 确认符
windows-ctrl-code-07 = 响铃符
windows-ctrl-code-08 = 退格符
windows-ctrl-code-09 = 制表符
windows-ctrl-code-0a = 换行符
windows-ctrl-code-0b = 垂直制表符
windows-ctrl-code-0c = 换页符
windows-ctrl-code-0d = 回车符
windows-ctrl-code-0e = 移出符
windows-ctrl-code-0f = 移入符
windows-ctrl-code-10 = 数据链路转义符
windows-ctrl-code-11 = 设备控制 1
windows-ctrl-code-12 = 设备控制 2
windows-ctrl-code-13 = 设备控制 3
windows-ctrl-code-14 = 设备控制 4
windows-ctrl-code-15 = 否定应答符
windows-ctrl-code-16 = 同步空闲符
windows-ctrl-code-17 = 传输块结束符
windows-ctrl-code-18 = 取消符
windows-ctrl-code-19 = 介质结束符
windows-ctrl-code-1a = 替换符
windows-ctrl-code-1b = 转义符
windows-ctrl-code-1c = 文件分隔符
windows-ctrl-code-1d = 组分隔符
windows-ctrl-code-1e = 记录分隔符
windows-ctrl-code-1f = 单元分隔符
windows-ctrl-code-7f = 删除符

## The help functions and the completion

# The questions before 支援 of the common settings opens
windows-help-ext-not-set =
    未设置外部帮助 1。
    是否现在设置？
windows-help-ext-html-not-set =
    未设置外部 HTML 帮助。
    是否现在设置？
windows-completion-none = 没有可补全的内容

## The list of the document types

windows-type-list-title = 文件类型列表
windows-type-list-choose = 请从下方选择类型:
# The buttons at the right: 116 px
windows-type-list-settings = 更改设置(S)...
windows-type-list-apply = 临时应用(R)
windows-type-list-import = 导入(I)...
windows-type-list-export = 导出(E)...
windows-type-list-reset = 初始化(N)
windows-type-list-copy = 创建副本(C)
windows-type-list-add = 添加(A)
windows-type-list-delete = 删除(D)
windows-type-list-ask-delete = 将删除 { $name }。是否继续？
windows-type-list-ask-reset = 将初始化 { $name }。是否继续？
windows-type-list-was-reset = 已初始化 { $name }。
# The two check boxes under the list
windows-assoc-menu = 添加到右键菜单
windows-assoc-default = 双击打开
# Asked before the first change, on Windows
windows-assoc-ask-windows =
    即将更改 Windows 的关联设置。
    此操作可能会影响使用相同设置的其他软件。
    是否继续？
# $reason comes from the system
windows-assoc-failed =
    关联失败
    { $reason }
windows-assoc-remove-failed =
    解除关联失败
    { $reason }

## The question before a document type is imported

windows-import-title = 导入确认
# Where the type goes: a new one, or the selected one (its name follows)
windows-import-to = 导入到:
windows-import-add = 新建(A)
windows-import-type-name = 新类型名称: { $name }
# Where the colors come from
windows-import-color = 选择颜色(C):
windows-import-color-as-is = --原样导入--
windows-import-ask = 将按上述条件导入。是否继续？
windows-import-not-a-type-file =
    格式不正确。
    将停止导入
# $version is a version of MATSU Editor, $structure the number of the format of its settings
windows-import-other-version =
    与导出时的 MATSU Editor({ $version }/{ $structure }) 版本不同。

    是否导入？
windows-import-done =
    已成功导入文件。

    { $path }

## The profile manager

windows-profile-title = 配置文件管理器
# Makes the chosen profile the default one when 起動 is pressed
windows-profile-default-start = 启动时设为默认(E)
windows-profile-start = 启动(S)
windows-profile-close = 关闭(X)
# The buttons at the right: 140 px with their frame
windows-profile-create = 新建(N)
windows-profile-rename = 重命名(R)
windows-profile-delete = 删除(D)
windows-profile-set-default = 设为默认(F)
windows-profile-clear-default = 取消默认(C)
windows-profile-create-title = 新建配置文件名称
windows-profile-create-message = 请输入配置文件名称
windows-profile-rename-title = 更改配置文件名称
windows-profile-rename-message = 请输入配置文件名称
windows-profile-cannot-write = 写入配置文件的设置失败。
windows-profile-invalid-char = 包含不能使用的字符。
windows-profile-already = 已存在同名的配置文件。
windows-profile-file-in-the-way = 存在同名的文件，无法创建。
windows-profile-cannot-rename =
    更改名称失败。
    该配置文件可能正在使用。

## Texts of MATSU Editor

# Read aloud by a screen reader, not drawn: the numbers of 印刷ページ設定, the six boxes of its header and footer, the
# box of the kind of window, the lists
windows-print-name-font-height = 字体高度
windows-print-name-line-spacing = 行间距
windows-print-name-columns = 分栏数
windows-print-name-column-space = 栏间距
windows-print-name-margin-top = 页边距／上
windows-print-name-margin-bottom = 页边距／下
windows-print-name-margin-left = 页边距／左
windows-print-name-margin-right = 页边距／右
windows-print-name-header-left = 页眉左
windows-print-name-header-center = 页眉中央
windows-print-name-header-right = 页眉右
windows-print-name-footer-left = 页脚左
windows-print-name-footer-center = 页脚中央
windows-print-name-footer-right = 页脚右
windows-size-name-kind = 启动时的大小
windows-completion-name = 自动补全
windows-type-list-name = 类型
windows-type-list-name-choose = 请从下方选择类型
windows-import-name-color = 选择颜色
windows-profile-name-list = 配置文件列表
# A row of the list: the profile that starts when none is named
windows-profile-name-default = { $name }、默认
# What became of a print, in the status bar or in the bar of the preview
windows-print-done = 已打印
windows-print-cancelled = 已取消打印
windows-print-no-window = 无法获取要打印的窗口
windows-preview-wait = 请等待页面排版完成。
windows-preview-laying-out = 正在排版... { $percent } %
# The font dialog of macOS and Linux
windows-font-title = 字体
windows-font-family = 字体名称:
windows-font-style = 字形:
windows-font-size = 大小:
windows-font-sample = 示例
windows-font-name-family = 字体名称
windows-font-name-style = 字形
windows-font-name-size = 大小
windows-font-regular = 常规
windows-font-italic = 斜体
windows-font-bold = 粗体
windows-font-bold-italic = 粗体 斜体
# The version dialog
windows-about-title = 关于 MATSU Editor
windows-about-copy = 复制
# The word between the two licenses in $license
windows-about-or = or
# $license is `MIT or Apache-2.0`
windows-about-description =
    许可证为 { $license }
    MATSU Editor 是以 SAKURA Editor 为基础、用 Rust 重新实现的文本编辑器
    在 SAKURA Editor 的设计基础上，部分功能采用了自己的规格
    部分代码是在 zlib License 下移植的
    支持 Windows、Mac 和 Linux 多平台
# The status bar, after the help was opened. $key is Ctrl+F, or Command+F on macOS
windows-help-search-in-page = 已将整个帮助作为 1 个页面打开。请使用浏览器的查找功能（{ $key }）查找
windows-help-no-keyword-lookup = 在此环境中无法按关键字搜索帮助，因此打开了文件
# The list of the document types
windows-type-list-thirty = 类型数量不能为 30 个。因为设置文件中的 nTypesCount=30 会被读取为 36 个。
# $reason comes from the system
windows-type-list-cannot-write =
    无法写入设置文件。

    { $reason }
windows-type-list-import-title = 导入文件类型设置
windows-type-list-import-button = 导入
windows-type-list-export-title = 导出文件类型设置
windows-type-list-export-button = 保存
windows-type-list-export-gone = 要导出的类型已不存在。
windows-import-gone = 导入目标或颜色来源的类型已不存在。
# The file associations: asked before the first change, on Linux and on macOS
windows-assoc-ask-linux =
    即将更改文件的关联设置（mimeapps.list）。
    该设置按 MIME 类型进行，因此可能会影响同类型的其他扩展名和其他软件。
    是否继续？
windows-assoc-ask-mac =
    即将更改文件的关联设置（默认应用）。
    该设置按类型进行，因此可能会影响同类型的其他扩展名和其他软件。
    macOS 可能会要求您确认更改。
    是否继续？
# 「情報を見る」 and the others are the words of Finder in the language
windows-assoc-not-off-mac =
    macOS 没有取消默认应用的操作，因此无法在此处取消。
    要用其他应用打开，请在 Finder 中选择该扩展名的文件，在“显示简介”的“打开方式”中选择应用，然后按“全部更改…”。
windows-assoc-cannot-read =
    无法读取关联的状态
    { $reason }
# $list is one or more extensions (`.c .h`). 「既定のアプリ」 is a page of the settings of Windows
windows-assoc-chosen = { $list }：由于在 Windows 的“默认应用”中选择了 MATSU Editor，无论是否勾选此项，双击时都会用 MATSU Editor 打开。要更改，请在 Windows 设置的“应用”的“默认应用”中，为每个扩展名选择其他应用。
windows-assoc-overridden = { $list }：由于在 Windows 的“默认应用”中选择了其他应用，双击时会用该应用打开。要用 MATSU Editor 打开，请在 Windows 设置的“应用”的“默认应用”中，为每个扩展名选择 MATSU Editor。
windows-assoc-inactive = { $list } 的类型已写入，但未找到 update-mime-database，因此尚未生效。请安装 shared-mime-info 后再按一次。
# A line of the lists below: $type is a type of the system, such as `public.plain-text` or `text/plain`
windows-assoc-no-default-app = { $type }: 没有默认应用
windows-assoc-other-apps =
    双击时不用 MATSU Editor 打开的类型:
    { $lines }
windows-assoc-done =
    已将 MATSU Editor 设为默认应用的类型:
    { $lines }
windows-assoc-refused =
    未能设为默认应用的类型（被拒绝或失败）:
    { $lines }
windows-assoc-confirm-mac = macOS 可能会要求您确认更改。未允许的类型不会改变。
windows-assoc-other-default =
    设置已写入，但桌面的其他设置优先，因此默认应用不是 MATSU Editor（桌面环境返回的结果）。
    { $lines }
    MATSU Editor 不会改写各桌面的设置文件和系统的设置文件。
windows-assoc-not-installed-mac = MATSU Editor 不是从“MATSU Editor.app”启动的，因此 macOS 不知道 MATSU Editor 是可以打开文件的应用。请从放在 /Applications 等位置的应用启动。
# $file is matsu-editor.desktop or the like
windows-assoc-not-installed-linux = 未找到 { $file }。请用 .deb 或 .rpm 安装，或按照 tar.gz 中 README.txt 的说明，将此文件放到 ~/.local/share/applications/。
# The profile manager
windows-profile-in-use =
    此配置文件正在使用。
    无法重命名或删除正在使用的配置文件。
windows-profile-gone =
    所选的配置文件不在列表中。
    列表已被另一个配置文件管理器更改，因此已重新读取。
windows-profile-folder-exists = 存在同名的文件夹
