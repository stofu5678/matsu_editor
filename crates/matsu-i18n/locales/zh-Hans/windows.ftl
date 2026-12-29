### The texts of these dialogs: the page setup of printing and the print preview, the fonts, the position and size of the
### window, the control codes, the help, the version, the list of the document types, the profile manager.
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

## The dialog 印刷ページ設定

windows-print-title = 打印机页面设置
# The labels before the lists and the numbers stand in a column that is 104 px wide
windows-print-setting = 配置预设(1)
windows-print-rename = 重命名(2)...
windows-print-font-han = 半角字体(F)
windows-print-font-zen = 全角字体(K)
windows-print-font-height = 字体高度(P)
windows-print-line-spacing = 行间距(S)
# How many columns of text a page has, and the space between them
windows-print-columns = 列数(C)
windows-print-column-space = 列间距(E)
windows-print-paper = 纸张尺寸(Z)
windows-print-orientation = 方向
windows-print-portrait = 纵向(I)
windows-print-landscape = 横向(A)
# The four margins: the first label names the group too
windows-print-margin-top = 上边距(T)
windows-print-margin-bottom = 下边距(B)
windows-print-margin-left = 左边距(L)
windows-print-margin-right = 右边距(R)
windows-print-settings = 页面设置
windows-print-line-number = 打印行号(N)
windows-print-word-wrap = ASCII 自动换行(W)
windows-print-chars-per-line = 每行列数：
windows-print-color = 彩色打印(V)
windows-print-header = 页眉(U)
windows-print-footer = 页脚(D)
# Whether the header (the footer) has a font of its own, and the button that chooses it
windows-print-use-font = 使用
windows-print-font = 字体
windows-print-rename-title = 页面设置配置名称
windows-print-rename-message = 请输入配置名称。

## The print preview

# The code adds the access key to the texts of the buttons
windows-preview-print = 打印
windows-preview-prev = 上一页
windows-preview-next = 下一页
windows-preview-zoom-out = 缩小
windows-preview-zoom-in = 放大
windows-preview-printer = 选择打印机
windows-preview-page-setup = 页面设置
windows-preview-help = 帮助
windows-preview-close = 关闭
windows-preview-page = { $page }/{ $pages } 页
windows-preview-portrait = 纵向
windows-preview-landscape = 横向
windows-preview-no-pages = 页面空白，无内容可打印。

## The dialog 位置と大きさの設定

windows-size-title = 窗口位置和大小
windows-size-group-position = 初始位置
windows-size-position-default = 默认(&D)
windows-size-position-save = 上次位置(&I)
windows-size-position-set = 自定义位置(&S)
# The four labels before the boxes: 72 px wide
windows-size-x = X 位置(&X)
windows-size-y = Y 位置(&Y)
windows-size-group-size = 大小
windows-size-size-default = 默认(&E)
windows-size-size-save = 上次大小(&N)
windows-size-size-set = 自定义大小(&T)
windows-size-width = 宽度(&W)
windows-size-height = 高度(&G)
windows-size-kind-normal = 正常
windows-size-kind-maximized = 最大化
windows-size-kind-minimized = (最小化)
windows-size-close = 关闭(&C)
windows-size-help = 帮助(&H)

## The dialog of コントロールコード入力

windows-ctrl-code-title = 控制代码
# The titles of the columns. The second one (`^[`) is 40 px wide
windows-ctrl-code-code = 代码
windows-ctrl-code-symbol = 符号
windows-ctrl-code-name = 名称
windows-ctrl-code-description = 描述
# What each code is: 180 px
windows-ctrl-code-00 = 空代码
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
windows-ctrl-code-1d = 组分隔符
windows-ctrl-code-1e = 记录分隔符
windows-ctrl-code-1f = 单元分隔符
windows-ctrl-code-7f = 删除符

## The help functions and the completion

# The questions before 支援 of the common settings opens
windows-help-ext-not-set =
    外部帮助-1 未设置。
    现在要设置吗？
windows-completion-none = 没有可用的自动补全项

## The list of the document types

windows-type-list-title = 文档类型列表
windows-type-list-choose = 从下方选择类型:
# The buttons at the right: 116 px
windows-type-list-settings = 设置(S)...
windows-type-list-apply = 临时应用(R)
windows-type-list-import = 导入(I)...
windows-type-list-export = 导出(E)...
windows-type-list-reset = 初始化(N)
windows-type-list-copy = 复制(C)
windows-type-list-add = 添加(A)
windows-type-list-delete = 删除(D)
windows-type-list-ask-delete = 确定要删除 { $name } 吗？
windows-type-list-ask-reset = 确定要初始化 { $name } 吗？
windows-type-list-was-reset = { $name } 已初始化完成。
# The two check boxes under the list
windows-assoc-menu = 添加到右键菜单
windows-assoc-default = 双击时打开
# Asked before the first change, on Windows
windows-assoc-ask-windows =
    确定要修改 Windows 关联设置吗？
    此操作可能影响其他使用相同设置的应用程序。
# $reason comes from the system
windows-assoc-failed =
    关联设置失败
    { $reason }
windows-assoc-remove-failed =
    重置关联设置失败
    { $reason }

## The question before a document type is imported

windows-import-title = 导入文档类型设置
# Where the type goes: a new one, or the selected one (its name follows)
windows-import-to = 导入到:
windows-import-add = 新建(A)
# Where the colors come from
windows-import-color = 颜色(C):
windows-import-color-as-is = --保持原样导入--
windows-import-ask = 点击确定以导入类型设置
windows-import-not-a-type-file =
    文件格式无效。
    已终止导入
# $version is a version of MATSU Editor, $structure the number of the format of its settings
windows-import-other-version =
    检测到 MATSU Editor({ $version }/{ $structure }) 版本差异

    确定要继续导入吗？

windows-import-done =
    已成功导入文件。

    { $path }

## The profile manager

windows-profile-title = 配置文件管理器
windows-profile-start = 启动(S)
windows-profile-close = 关闭(X)
# The buttons at the right: 140 px with their frame
windows-profile-create = 新建(N)
windows-profile-rename = 重命名(R)
windows-profile-delete = 删除(D)
windows-profile-set-default = 设为默认(F)
windows-profile-clear-default = 清除默认(C)
windows-profile-create-title = 新建配置名称
windows-profile-create-message = 输入新配置名称
windows-profile-rename-title = 重命名配置
windows-profile-rename-message = 输入配置名称
windows-profile-cannot-write = 配置文件写入失败。
windows-profile-invalid-char = 包含非法字符。
windows-profile-already = 已存在同名配置。
windows-profile-file-in-the-way = 存在同名文件无法创建。
windows-profile-cannot-rename =
    重命名失败。
    配置可能正在使用。
