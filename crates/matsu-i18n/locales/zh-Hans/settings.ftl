### The texts of the window of the common settings and of the type settings: the names of the pages, the lists with
### buttons, the messages. The texts of the pages are in the other files settings-*.ftl.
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

## The titles of the windows

settings-dialog-common = 通用设置
settings-dialog-type = 文件类型设置

## The names of the pages of the common settings

settings-page-general = 常规
settings-page-window = 窗口
settings-page-main-menu = 主菜单
settings-page-toolbar = 工具栏
settings-page-tab = 标签栏
settings-page-status-bar = 状态栏
settings-page-edit = 编辑
settings-page-file = 文件
settings-page-file-name = 文件名显示
settings-page-backup = 备份
settings-page-format = 格式
settings-page-search = 搜索
settings-page-keys = 按键绑定
settings-page-custom-menu = 自定义菜单
settings-page-keyword = 关键字高亮
settings-page-support = 辅助
settings-page-macro = 宏
settings-page-plugin = 插件

## The buttons beside a list: they move the selected row, or put the texts of the boxes under the list into it

settings-op-top = 移至顶部(&T)
settings-op-up = 上移(&U)
settings-op-down = 下移(&G)
settings-op-last = 移至底部(&B)
settings-op-insert = 插入(&S)
settings-op-add = 添加(&A)
settings-op-update = 更新(&E)
settings-op-delete = 删除(&D)

## The messages of インポート and エクスポート

settings-transfer-cannot-open =
    无法打开文件。

    { $path }
settings-transfer-cannot-export =
    导出失败。

    { $path }
settings-transfer-exported =
    已成功导出到文件。

    { $path }

## Texts of MATSU Editor

settings-page-terminal = Shell
settings-page-oneliner = 单行命令
settings-page-ai = 生成式 AI

# In place of a page, and after a control, that MATSU Editor does not have yet
settings-page-not-available = MATSU Editor 尚不能使用“{ $page }”页面。
settings-not-available = （不支持）

# Beside the button that chooses a font, while none is chosen
settings-font-not-set = （默认）

# The buttons of a question
settings-box-no = 否(&N)
settings-box-yes = 是(&Y)

# Read aloud by a screen reader, not drawn: the list of the pages, the row with the titles of a list, a row without a
# text, what stands between the texts of a row, and a cell without a text
settings-name-pages = 页面
settings-name-header-row = 标题
settings-name-row = 第 { $number } 行
settings-name-separator = 、
# A drop-down list and what is chosen in it
settings-name-chosen = { $list }: { $chosen }
settings-name-empty-cell = { $column }（空）
