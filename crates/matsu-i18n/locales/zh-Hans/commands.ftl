### The names of the functions and of their groups. The keys, and the Japanese texts, are generated
### (`cargo xtask sakura-tables`); this file is written by hand.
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

## The functions, by their names in Sakura Editor

command-f-default = -- 未知 --
command-f-window-list = 窗口列表
command-f-file-used-recently = 最近使用的文件
command-f-folder-used-recently = 最近使用的文件夹
command-f-custmenu-list = 自定义菜单列表
command-f-usermacro-list = 已注册宏列表
command-f-plugin-list = 插件命令列表
command-f-filenew = 新建
command-f-fileopen = 打开...
command-f-filesave = 保存
command-f-filesaveas-dialog = 另存为...
command-f-fileclose = 关闭并新建(无标题)
command-f-fileclose-open = 关闭并打开...
command-f-fileopen-dropdown = 打开(下拉菜单)...
command-f-filesaveclose = 保存并关闭
command-f-filenew-newwindow = 打开新窗口
command-f-file-reopen-sjis = 以 SJIS 重新打开
command-f-file-reopen-jis = 以 JIS 重新打开
command-f-file-reopen-euc = 以 EUC 重新打开
command-f-file-reopen-unicode = 以 UTF-16 重新打开
command-f-file-reopen-utf8 = 以 UTF-8 重新打开
command-f-file-reopen-utf7 = 以 UTF-7 重新打开
command-f-file-reopen-unicodebe = 以 UTF-16BE 重新打开
command-f-file-reopen-cesu8 = 以 CESU-8 重新打开
command-f-file-reopen = 重新打开
command-f-filesaveall = 全部保存
command-f-file-reopen-latin1 = 以 Latin1 重新打开
command-f-print = 打印...
command-f-print-preview = 打印预览
command-f-print-pagesetup = 页面设置...
command-f-open-hfromtoc = 打开同名的 C/C++ 头文件(源文件)
# MATSU's own
command-f-activate-sqlplus = 显示数据库输出
command-f-plsql-compile-on-sqlplus = 在数据库中执行
command-f-plsql-compile-on-database-choice = 选择连接并在数据库中执行...
# Sakura has "浏览", which is the button that chooses a file.
command-f-browse = 用默认应用打开
command-f-viewmode = 查看模式
command-f-property-file = 文件属性
command-f-profilemgr = 配置文件管理器
command-f-exitalleditors = 退出所有编辑器
command-f-exitall = 完全退出 MATSU Editor
command-f-open-folder-in-explorer = 打开文件所在位置
command-f-open-command-prompt = 打开命令提示符
command-f-open-command-prompt-as-admin = 以管理员身份打开命令提示符
command-f-open-powershell = 打开 PowerShell
command-f-open-powershell-as-admin = 以管理员身份打开 PowerShell
command-f-wchar = 字符输入
command-f-ime-char = 全角字符输入
command-f-undo = 撤销
command-f-redo = 重做
command-f-delete = 删除
command-f-delete-back = 删除光标前的字符
command-f-worddeletetostart = 删除至词首
# Sakura has "词尾", but the blanks after the word are deleted too.
command-f-worddeletetoend = 删除至下一个单词
command-f-wordcut = 剪切整个单词
command-f-worddelete = 删除整个单词
command-f-linecuttostart = 剪切至行首(按换行符)
command-f-linecuttoend = 剪切至行尾(按换行符)
command-f-linedeletetostart = 删除至行首(按换行符)
command-f-linedeletetoend = 删除至行尾(按换行符)
command-f-cut-line = 剪切行(按自动换行)
command-f-delete-line = 删除行(按自动换行)
command-f-duplicateline = 重复行(按自动换行)
command-f-indent-tab = 制表符缩进
command-f-unindent-tab = 反向制表符缩进
command-f-indent-space = 空格缩进
command-f-unindent-space = 反向空格缩进
command-f-ltrim = 删除左端(行首)空白
command-f-rtrim = 删除右端(行尾)空白
command-f-sort-asc = 对选中行升序排序
command-f-sort-desc = 对选中行降序排序
command-f-merge = 删除连续的重复行(uniq)
command-f-reconvert = 重新转换
command-f-up = 光标上移
command-f-down = 光标下移
command-f-left = 光标左移
command-f-right = 光标右移
command-f-up2 = 光标上移 2 行
command-f-down2 = 光标下移 2 行
command-f-wordleft = 移至词首
# Sakura has "词尾", but the cursor goes to the start of the next word (also in the two below).
command-f-wordright = 移至下一个单词
command-f-golinetop = 移至行首(按自动换行)
command-f-golineend = 移至行尾(按自动换行)
command-f-halfpageup = 向上翻半页
command-f-halfpagedown = 向下翻半页
command-f-1pageup = 向上翻页
command-f-1pagedown = 向下翻页
command-f-gofiletop = 跳至文件首
command-f-gofileend = 跳至文件尾
command-f-curlinecenter = 当前行移至窗口中央
command-f-curlinetop = 当前行移至窗口顶部
command-f-curlinebottom = 当前行移至窗口底部
command-f-jumphist-prev = 跳转历史: 上一位置
command-f-jumphist-next = 跳转历史: 下一位置
command-f-jumphist-set = 记录当前位置到跳转历史
# Sakura has 向上滚动, the way that the view goes, but the Japanese text says the way that the text goes.
command-f-wndscrolldown = 文本向下滚动 1 行
command-f-wndscrollup = 文本向上滚动 1 行
command-f-gonextparagraph = 下一段落
command-f-goprevparagraph = 上一段落
command-f-autoscroll = 自动滚动
command-f-wheelup = 滚轮上滚
command-f-wheeldown = 滚轮下滚
command-f-wheelleft = 滚轮左滚
command-f-wheelright = 滚轮右滚
command-f-wheelpageup = 滚轮向上翻页
command-f-wheelpagedown = 滚轮向下翻页
command-f-wheelpageleft = 滚轮向左翻页
command-f-wheelpageright = 滚轮向右翻页
command-f-modifyline-next = 下一修改行
command-f-modifyline-prev = 上一修改行
command-f-selectword = 选中光标处单词
command-f-selectall = 全选
command-f-selectline = 选中整行
command-f-begin-sel = 开始选择
command-f-up-sel = (选择)光标上移
command-f-down-sel = (选择)光标下移
command-f-left-sel = (选择)光标左移
command-f-right-sel = (选择)光标右移
command-f-up2-sel = 向上选择 2 行
command-f-down2-sel = 向下选择 2 行
command-f-wordleft-sel = 选中至词首
command-f-wordright-sel = 选中至下一个单词
command-f-golinetop-sel = 选中至行首(按自动换行)
command-f-golineend-sel = 选中至行尾(按自动换行)
command-f-halfpageup-sel = 向上选择半页
command-f-halfpagedown-sel = 向下选择半页
command-f-1pageup-sel = 向上选择 1 页
command-f-1pagedown-sel = 向下选择 1 页
command-f-gofiletop-sel = 选中至文件首
command-f-gofileend-sel = 选中至文件尾
command-f-gonextparagraph-sel = 选中至下一段落
command-f-goprevparagraph-sel = 选中至上一段落
command-f-modifyline-next-sel = 选中至下一修改行
command-f-modifyline-prev-sel = 选中至上一修改行
command-f-begin-box = 开始矩形选择
command-f-up-box = (矩形选择)光标上移
command-f-down-box = (矩形选择)光标下移
command-f-left-box = (矩形选择)光标左移
command-f-right-box = (矩形选择)光标右移
command-f-up2-box = (矩形选择)光标上移 2 行
command-f-down2-box = (矩形选择)光标下移 2 行
command-f-wordleft-box = (矩形选择)移至词首
command-f-wordright-box = (矩形选择)移至下一个单词
command-f-gologicallinetop-box = (矩形选择)移至行首(按换行符)
command-f-golinetop-box = (矩形选择)移至行首(按自动换行)
command-f-golineend-box = (矩形选择)移至行尾(按自动换行)
command-f-halfpageup-box = (矩形选择)向上翻半页
command-f-halfpagedown-box = (矩形选择)向下翻半页
command-f-1pageup-box = (矩形选择)向上翻页
command-f-1pagedown-box = (矩形选择)向下翻页
command-f-gofiletop-box = (矩形选择)跳至文件首
command-f-gofileend-box = (矩形选择)跳至文件尾
command-f-cut = 剪切
command-f-copy = 复制
command-f-copy-addcrlf = 复制并在自动换行处加入换行
command-f-copy-crlf = 以 CRLF 换行符复制
# MATSU's own
command-f-copy-lf = 以 LF 换行符复制
command-f-copy-cr = 以 CR 换行符复制
command-f-paste = 粘贴
command-f-pastebox = 矩形粘贴
command-f-instext-w = 粘贴文本
command-f-copylines = 复制选中区域内的所有行
command-f-copylinesaspassage = 加引用符复制选中区域内的所有行
command-f-copylineswithlinenumber = 带行号复制选中区域内的所有行
command-f-copy-color-html = 将选中区域复制为彩色 HTML
command-f-copy-color-html-linenumber = 将选中区域复制为带行号的彩色 HTML
command-f-copypath = 复制当前文件路径
command-f-copytag = 复制文件路径及光标位置
command-f-copyfname = 复制当前文件名
command-f-createkeybindlist = 复制按键绑定列表
command-f-copydirpath = 复制所在文件夹路径
command-f-ins-date = 插入日期
command-f-ins-time = 插入时间
command-f-ctrl-code-dialog = 输入控制字符...
command-f-ins-file-used-recently = 插入最近使用的文件
command-f-ins-folder-used-recently = 插入最近使用的文件夹
command-f-tolower = 转换为小写
command-f-toupper = 转换为大写
command-f-tohankaku = 全角→半角
command-f-tohankata = 全角片假名→半角片假名
command-f-tozenkakukata = 半角+全角平假名→全角、片假名
command-f-tozenkakuhira = 半角+全角片假名→全角、平假名
command-f-hankatatozenkata = 半角片假名→全角片假名
command-f-hankatatozenhira = 半角片假名→全角平假名
command-f-tozenei = 半角字母数字→全角字母数字
command-f-tohanei = 全角字母数字→半角字母数字
command-f-tabtospace = 制表符→空格
command-f-spacetotab = 空格→制表符
# MATSU's own
command-f-url-encode = URL 编码
command-f-url-decode = URL 解码
command-f-html-escape = HTML 转义
command-f-html-unescape = HTML 反转义
command-f-base64-encode = Base64 编码
command-f-base64-decode-text = Base64 解码
command-f-codecnv-auto2sjis = 自动检测→SJIS 编码转换
command-f-codecnv-email = 电子邮件(JIS→SJIS)编码转换
command-f-codecnv-euc2sjis = EUC→SJIS 编码转换
command-f-codecnv-unicode2sjis = UTF-16→SJIS 编码转换
command-f-codecnv-unicodebe2sjis = UTF-16BE→SJIS 编码转换
command-f-codecnv-utf82sjis = UTF-8→SJIS 编码转换
command-f-codecnv-utf72sjis = UTF-7→SJIS 编码转换
command-f-codecnv-sjis2jis = SJIS→JIS 编码转换
command-f-codecnv-sjis2euc = SJIS→EUC 编码转换
command-f-codecnv-sjis2utf8 = SJIS→UTF-8 编码转换
command-f-codecnv-sjis2utf7 = SJIS→UTF-7 编码转换
command-f-base64decode = Base64 解码并保存
command-f-uudecode = uudecode 解码并保存
command-f-search-dialog = 查找...
command-f-search-next = 查找下一个
command-f-search-prev = 查找上一个
command-f-replace-dialog = 替换...
command-f-replace = 替换
command-f-replace-all = 全部替换
command-f-search-clearmark = 切换搜索标记
command-f-jump-srchstartpos = 返回搜索起始位置
command-f-search-box = 查找(搜索框)
command-f-grep-dialog = Grep...
command-f-grep = Grep
command-f-grep-replace-dlg = Grep 替换...
command-f-grep-replace = Grep 替换
command-f-jump-dialog = 跳转到指定行...
command-f-jump = 跳转到指定行
command-f-outline = 大纲分析...
command-f-outline-toggle = 大纲分析(切换)...
command-f-tagjump = 标签跳转
command-f-tagjumpback = 返回标签跳转前的位置
command-f-tags-make = 生成标签文件...
command-f-direct-tagjump = 直接标签跳转
command-f-tagjump-close = 关闭并进行标签跳转
command-f-tagjump-keyword = 指定关键字进行标签跳转...
command-f-compare = 文件内容比较...
command-f-bracketpair = 查找匹配的括号
command-f-bookmark-set = 设置/删除书签
command-f-bookmark-next = 下一个书签
command-f-bookmark-prev = 上一个书签
command-f-bookmark-reset = 取消所有书签
command-f-bookmark-view = 书签列表...
command-f-bookmark-pattern = 为匹配行加书签
command-f-diff-dialog = 显示差异...
command-f-diff = 显示差异
command-f-diff-next = 下一处差异
command-f-diff-prev = 上一处差异
command-f-diff-reset = 取消所有差异显示
command-f-isearch-next = 正向增量搜索
command-f-isearch-prev = 反向增量搜索
command-f-isearch-regexp-next = 正则表达式正向增量搜索
command-f-isearch-regexp-prev = 正则表达式反向增量搜索
command-f-isearch-migemo-next = MIGEMO 正向增量搜索
command-f-isearch-migemo-prev = MIGEMO 反向增量搜索
command-f-funclist-next = 跳转至下一个函数标记
command-f-funclist-prev = 跳转至上一个函数标记
command-f-filetree = 文件树
command-f-chgmod-ins = 插入/覆盖模式切换
command-f-chg-charset = 选择编码...
command-f-chgmod-eol-crlf = 输入换行符(CRLF)
command-f-chgmod-eol-lf = 输入换行符(LF)
command-f-chgmod-eol-cr = 输入换行符(CR)
command-f-cancel-mode = 取消各种模式
command-f-showtoolbar = 显示/隐藏工具栏
command-f-showfunckey = 显示/隐藏功能键
command-f-showstatusbar = 显示/隐藏状态栏
command-f-showtab = 显示/隐藏标签栏
command-f-showminimap = 显示/隐藏缩略图
command-f-type-list = 文件类型列表...
command-f-option-type = 文件类型设置...
command-f-option = 通用设置...
command-f-favorite = 管理历史记录...
command-f-font = 字体设置...
command-f-setfontsize = 字体大小设置
command-f-setfontsizeup = 增大字体
command-f-setfontsizedown = 减小字体
command-f-wrapwindowwidth = 换行宽度
command-f-tmpwrapnowrap = 不自动换行
command-f-tmpwrapsetting = 在指定列自动换行
command-f-tmpwrapwindow = 在窗口右端自动换行
command-f-select-count-mode = 字符计数方式
command-f-reckeymacro = 开始/停止录制键盘宏
command-f-savekeymacro = 保存键盘宏
command-f-loadkeymacro = 加载键盘宏
command-f-execkeymacro = 运行键盘宏
command-f-execextmacro = 按名称运行宏...
command-f-execmd-dialog = 执行外部命令...
command-f-execmd = 执行外部命令
command-f-split-v = 上下分割/取消分割
command-f-split-h = 左右分割/取消分割
command-f-split-vh = 上下左右分割/取消分割
# MATSU's own
command-f-winmaximize = 最大化
command-f-winminimize = 最小化
command-f-winrestore = 还原
command-f-winclose = 关闭
command-f-win-closeall = 全部关闭
command-f-cascade = 层叠窗口
command-f-tile-v = 上下排列窗口
command-f-tile-h = 左右排列窗口
command-f-bind-window = 窗口分组
command-f-topmost = 窗口置顶
command-f-nextwindow = 下一窗口
command-f-prevwindow = 上一窗口
command-f-winlist = 窗口列表...
command-f-dlgwinlist = 显示窗口列表...
command-f-maximize-v = 垂直最大化
command-f-minimize-all = 最小化全部窗口
command-f-maximize-h = 水平最大化
command-f-redraw = 重绘界面
command-f-win-output = 输出窗口
# MATSU's own
command-f-preview-tab = 在另一个标签页中打开预览
command-f-shell-tab = 打开 Shell 标签页
command-f-oneliner-list = 已注册单行命令列表
command-f-oneliner-dialog = 输入单行命令并执行...
command-f-oneliner-settings = 单行命令设置...
command-f-ai-log-show = 显示 AI 日志
command-f-ai-prompt-list = 已注册生成式 AI 发送目标列表
command-f-ai-ask = 附加指令发送...
command-f-ai-settings = 生成式 AI 设置...
command-f-groupclose = 关闭组
command-f-nextgroup = 下一组
command-f-prevgroup = 上一组
command-f-tab-moveright = 向右移动标签页
command-f-tab-moveleft = 向左移动标签页
command-f-tab-separate = 新建标签页组
command-f-tab-jointnext = 移至下一组
command-f-tab-jointprev = 移至上一组
command-f-tab-closeother = 关闭其他标签页/窗口
command-f-tab-closeleft = 关闭左侧所有标签页
command-f-tab-closeright = 关闭右侧所有标签页
command-f-hokan = 自动补全
command-f-toggle-key-search = 自动显示关键字帮助
command-f-help-contents = 帮助目录
command-f-help-search = 按关键字搜索帮助
command-f-menu-allfunc = 命令列表
command-f-exthelp1 = 外部帮助 1
command-f-exthtmlhelp = 外部 HTML 帮助
command-f-about = 关于 MATSU Editor
command-f-menu-rbutton = 右键菜单
command-f-custmenu-24 = 标签页菜单
command-f-chgmod-eol = 输入换行符
command-f-textwrapmethod = 自动换行方式
command-f-tab-manip-submenu = 标签页操作
command-f-tab-groupize = 标签页分组
command-f-tab-groupdel = 取消标签页分组
command-f-topmost-rel = 取消窗口置顶
command-f-topmost-set = 设置窗口置顶
command-f-file-reopen-submenu = 重新打开
command-f-file-rcntfile-submenu = 最近使用的文件
command-f-file-rcntfldr-submenu = 最近使用的文件夹
command-f-edit-ins-submenu = 插入
command-f-edit-cos-submenu = 格式整理
command-f-edit-mov-submenu = 移动
command-f-edit-sel-submenu = 选择
command-f-edit-hlv-submenu = 高级操作
command-f-conv-encode-submenu = 编码转换
command-f-reckeymacro-rec = 开始录制键盘宏
command-f-savekeymacro-rec = 保存键盘宏
command-f-loadkeymacro-rec = 加载键盘宏
command-f-execkeymacro-rec = 运行键盘宏
command-f-reckeymacro-appe = 停止录制键盘宏
command-f-savekeymacro-appe = 停止录制并保存键盘宏
command-f-loadkeymacro-appe = 停止录制并加载键盘宏
command-f-execkeymacro-appe = 停止录制并运行键盘宏
command-f-execkeymacro-regd = 已注册宏
command-f-tool-custom-submenu = 自定义菜单
command-f-showtoolbar-on = 显示工具栏
command-f-showfunckey-on = 显示功能键
command-f-showtab-on = 显示标签栏
command-f-showstatusbar-on = 显示状态栏
command-f-showtoolbar-off = 隐藏工具栏
command-f-showfunckey-off = 隐藏功能键
command-f-showtab-off = 隐藏标签栏
command-f-showstatusbar-off = 隐藏状态栏
command-f-toggle-key-search-off = 不自动显示关键字帮助
command-f-toggle-key-search-on = 自动显示关键字帮助
command-f-split-v-on = 上下分割
command-f-split-v-off = 取消上下分割
command-f-split-h-on = 左右分割
command-f-split-h-off = 取消左右分割
command-f-chgmod-eol-submenu = 输入换行符
command-f-split-vh-on = 上下左右分割
command-f-split-vh-off = 取消上下左右分割
command-f-bookmark-submenu = 书签
command-f-isearch-submenu = 增量搜索
command-f-tab-closeother-tab = 关闭其他标签页
command-f-tab-closeother-window = 关闭其他窗口
command-f-edit-box-sel-submenu = 矩形选择
command-f-file-topmenu = 文件
command-f-edit-topmenu = 编辑
command-f-convert-topmenu = 转换
command-f-search-topmenu = 搜索
command-f-tool-topmenu = 工具
command-f-option-topmenu = 选项
command-f-window-topmenu = 窗口
command-f-help-topmenu = 帮助
command-f-window-list-submenu = 窗口列表
command-f-showminimap-off = 隐藏缩略图
command-f-showminimap-on = 显示缩略图

## The functions that differ only by a number

command-custom-menu = 自定义菜单 { $number }
# MATSU's own
command-oneliner = 单行命令 { $number }
command-ai-prompt = 发送到生成式 AI { $number }

## The groups of the functions

command-group-file = 文件相关
command-group-edit = 编辑相关
command-group-cursor = 光标相关
command-group-select = 选择相关
command-group-box-select = 矩形选择相关
command-group-clipboard = 剪贴板相关
command-group-insert = 插入相关
command-group-convert = 转换相关
command-group-search = 搜索相关
command-group-mode = 模式切换相关
command-group-settings = 设置相关
command-group-macro = 宏相关
command-group-window = 窗口相关
command-group-support = 辅助
command-group-other = 其他

## The other texts of the lists of functions

command-group-external-macro = 外部宏
command-group-custom-menu = 自定义菜单
command-group-plugin = 插件
command-group-special = 特殊功能
# MATSU's own
command-group-oneliner = 单行命令
command-group-ai = 生成式 AI
command-macro-unregistered = 宏 { $number } (未注册)
# MATSU's own
command-oneliner-unregistered = 单行命令 { $number } (未注册)
command-ai-prompt-unregistered = 发送到生成式 AI { $number } (未注册)
