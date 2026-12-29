### The texts of these pages of the type settings: カラー (with the dialogs 文字色統一 and 背景色統一) and
### 正規表現キーワード. The names of the colors are the texts that both pages show.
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

## カラー: the list of the colors and what the chosen one has (the dialog IDD_PROP_COLOR)

types-color-group-colors = 颜色(&L)
types-color-disp = 高亮/显示(&D)
types-color-bold = 粗体(&B)
types-color-underline = 下划线(&U)
types-color-text = 文字颜色(C)
types-color-back = 背景颜色(K)
types-color-same-text = 统一文字颜色(&<)...
types-color-same-back = 统一背景颜色(&>)...
types-color-import = 导入(&I)...
types-color-export = 导出(&X)...

## カラー: the keyword sets, the comments and the strings

types-color-group-keywords = 关键字高亮
types-color-keyword-select = 第 2～10 组(&2)...
types-color-keyword-edit = 通用设置(&C)...
types-color-group-comments = 注释样式
types-color-block1-from = 块注释(&F)
types-color-block1-to = ～(&T)
types-color-block2-from = 块注释(&A)
types-color-block2-to = ～(&Z)
types-color-line-comment1 = 行注释(&M)
types-color-line-comment1-pos-on = 列(&P)
types-color-line-comment2 = 行注释(&E)
types-color-line-comment2-pos-on = 列(&O)
types-color-line-comment3 = 行注释(&G)
types-color-line-comment3-pos-on = 列(&J)
types-color-group-strings = 字符串转义(&Q)
types-color-string-c = C/C++ 风格 \"
types-color-string-plsql = PL/SQL 风格   ""
types-color-string-html = HTML/XML 风格 =""
types-color-string-csharp = C# 风格       @""
types-color-string-python = Python 风格   """
types-color-string-line-only = 仅限行内(&\)
types-color-string-end-line = 若无结束标记则高亮至行尾(&N)
types-color-vert-lines = 指定竖线所在列(&3)
types-color-vert-lines-note = *用逗号分隔列或 Step(Begin, End)

## The names of the colors (the strings STR_COLOR_*), in the order of the list. The key ends with the
## name of the entry in the settings file.

types-color-item-txt = 文本颜色
types-color-item-rul = 标尺颜色
types-color-item-car = 光标颜色
types-color-item-ime = 光标颜色(输入法开启)
types-color-item-cbk = 光标行背景色
types-color-item-und = 光标行下划线
types-color-item-cvl = 光标位置竖线
types-color-item-not = 笔记线颜色
types-color-item-lno = 行号颜色
types-color-item-mod = 行号颜色(已修改)
types-color-item-ebk = 偶数行背景色
types-color-item-tab = TAB 标记颜色
types-color-item-spc = 半角空格颜色
types-color-item-zen = 全角空格颜色
types-color-item-ctl = 控制字符颜色
types-color-item-eol = 换行符标记颜色
types-color-item-rap = 换行点标记颜色
types-color-item-ver = 指定位置竖线颜色
types-color-item-eof = 文件结束符颜色
types-color-item-num = 半角数字颜色
types-color-item-brc = 括号高亮颜色
types-color-item-sel = 选中区域颜色
types-color-item-fnd = 搜索词 1 颜色
types-color-item-fn2 = 搜索词 2 颜色
types-color-item-fn3 = 搜索词 3 颜色
types-color-item-fn4 = 搜索词 4 颜色
types-color-item-fn5 = 搜索词 5 颜色
types-color-item-cmt = 注释颜色
types-color-item-sqt = 单引号字符串颜色
types-color-item-wqt = 双引号字符串颜色
types-color-item-hdc = Here 文档颜色
types-color-item-url = URL 颜色
types-color-item-kw1 = 关键字高亮 1 颜色
types-color-item-kw2 = 关键字高亮 2 颜色
types-color-item-kw3 = 关键字高亮 3 颜色
types-color-item-kw4 = 关键字高亮 4 颜色
types-color-item-kw5 = 关键字高亮 5 颜色
types-color-item-kw6 = 关键字高亮 6 颜色
types-color-item-kw7 = 关键字高亮 7 颜色
types-color-item-kw8 = 关键字高亮 8 颜色
types-color-item-kw9 = 关键字高亮 9 颜色
types-color-item-kwa = 关键字高亮 10 颜色
types-color-item-rk1 = 正则关键字 1 颜色
types-color-item-rk2 = 正则关键字 2 颜色
types-color-item-rk3 = 正则关键字 3 颜色
types-color-item-rk4 = 正则关键字 4 颜色
types-color-item-rk5 = 正则关键字 5 颜色
types-color-item-rk6 = 正则关键字 6 颜色
types-color-item-rk7 = 正则关键字 7 颜色
types-color-item-rk8 = 正则关键字 8 颜色
types-color-item-rk9 = 正则关键字 9 颜色
types-color-item-rka = 正则关键字 10 颜色
types-color-item-dfa = 差异区域(新增)
types-color-item-dfc = 差异区域(修改)
types-color-item-dfd = 差异区域(删除)
types-color-item-mrk = 书签颜色
types-color-item-pgv = 可视范围(缩略图)

## The dialogs 文字色統一 and 背景色統一 (IDD_SAMECOLOR)

types-color-same-title-text = 统一文字颜色
types-color-same-title-back = 统一背景颜色
types-color-same-color = 统一颜色
types-color-same-targets = 请勾选要统一的颜色(C)
types-color-same-all = 全选(A)
types-color-same-none = 全部取消(N)

## The message of インポート of the colors

types-color-import-old-format =
    颜色设置文件的格式不符。已不再支持旧格式。
    { $path }

## 正規表現キーワード (the dialog IDD_PROP_REGEX)

types-regex-use = 使用正则表达式关键字(&R)
types-regex-list = 正则表达式关键字(&K)
types-regex-list-keyword = 关键字
types-regex-list-keyword-edit = 正则表达式(&N)
types-regex-list-color = 指定颜色
types-regex-list-color-edit = 指定颜色(&C)
types-regex-url-note = 在[指定颜色]中选择“URL”后，匹配的字符串将可以点击
types-regex-import = 导入(&I)...
types-regex-export = 导出(&X)...

## 正規表現キーワード: the messages

types-regex-full = 无法再注册。
types-regex-not-framed =
    正则表达式关键字需用 / 和 /k 包裹。
    若关键字含 /，请改用 m# 和 #k 包裹。
types-regex-already = 相同的关键字已注册。
types-regex-not-compiled =
    格式不正确，或未找到正则表达式库。

    是否注册？

types-regex-import-too-many = 关键字数量已达上限，其余已舍弃。
types-regex-import-list-full = 关键字区域空间不足，已舍弃放不下的关键字。
# Sakura says that the keyword is cut (截断), but it is left out as a whole.
types-regex-import-too-long = 关键字过长，已舍弃。
types-regex-import-invalid = 已忽略无效关键字。

## Texts of MATSU Editor

# The dialogs that choose the file, and their buttons
types-color-import-title = 导入颜色设置
types-color-import-button = 导入
types-color-export-title = 导出颜色设置
types-color-export-button = 保存
types-regex-import-title = 导入正则表达式关键字
types-regex-import-button = 导入
types-regex-export-title = 导出正则表达式关键字
types-regex-export-button = 保存

# The library that searches (Sakura shows the version of its DLL here)
types-regex-engine = 正则表达式引擎: Onigmo

# Read aloud by a screen reader, not drawn: the names of controls that have their label beside or above them
types-color-sel-name = 颜色
types-color-string-type-name = 字符串转义
types-color-line-comment1-pos-name = 行注释 1 的列
types-color-line-comment2-pos-name = 行注释 2 的列
types-color-line-comment3-pos-name = 行注释 3 的列
types-color-same-list-name = 要统一的颜色
types-color-same-items-name = 使用所选颜色的项目
