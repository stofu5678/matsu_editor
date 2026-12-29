### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー,
### 生成 AI.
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

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = 宏文件夹
settings-macro-python-dir = Python 文件夹
settings-macro-name = 名称(&N)
settings-macro-id = ID:
settings-macro-file = 文件(&F)
# Puts the boxes into the row of the list that has the number of the box Id
settings-macro-register = 应用(&A)
settings-macro-reload = 执行宏时重新加载文件(&L)
settings-macro-cancel-timer-after = 秒
# Stands before the three check boxes that follow: when the macro runs by itself
settings-macro-auto-run = 自动运行:
settings-macro-on-opened = 新建/打开文件后(&O)
settings-macro-on-type-changed = 类型变更后(&T)
settings-macro-on-save = 保存前(&S)

# The titles of the list. The columns are narrow
settings-macro-list-number = 编号
settings-macro-list-name = 宏名称
settings-macro-list-file = 文件名
settings-macro-list-reload = 执行时读取
settings-macro-list-auto-run = 自动执行

# The title of the dialog that chooses the folder
settings-macro-choose-dir = 选择宏目录

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = 启用插件功能(&E)
settings-plugin-open-folder = 打开文件夹(&F)
settings-plugin-search-new = 安装插件(&I)
settings-plugin-install-zip = 安装 ZIP 插件(&Z)
settings-plugin-list = 插件列表
settings-plugin-remove = 移除(&R)
settings-plugin-option = 属性(&P)
settings-plugin-readme = 自述文件(&M)
settings-plugin-url = 发布网站(&D)

# What is told of the selected plugin, under the list
settings-plugin-description = 描述
settings-plugin-author = 作者
settings-plugin-version = 版本

# The titles of the list
settings-plugin-list-number = 序号
settings-plugin-list-name = 插件名称
settings-plugin-list-state = 状态
settings-plugin-list-folder = 目录

# The state of a plugin that was added, updated or removed in this dialog: OK writes it
settings-plugin-state-added = 新增
settings-plugin-state-updated = 更新
settings-plugin-state-deleted = 已删除

# The messages
settings-plugin-cannot-set-options =
    当前窗口未加载插件或插件目录不同
    无法修改设置
settings-plugin-cannot-open-readme = 无法打开说明文件
settings-plugin-no-readme = 未找到说明文件{" "}
settings-plugin-cannot-create-folder = 创建插件文件夹失败
settings-plugin-no-folder = 未找到插件文件夹
settings-plugin-nothing-new = 未找到新插件
settings-plugin-canceled = 已取消
settings-plugin-remove-question = 确定要移除 { $folder } 吗？
settings-plugin-not-installed =
    安装 { $folder } 失败
    原因：{ $reason }
settings-plugin-zip-not-installed =
    无法安装插件 [{ $file }]
    原因：{ $reason }
settings-plugin-zip-question =
    已安装 [{ $file }]
    是否覆盖？
settings-plugin-zip-not-unpacked =
    解压 ZIP 插件 [{ $file }] 时出错
    { $reason }

# Why a plugin was not installed: the reason in the two messages above. Plugin.ID is an entry of plugin.def
settings-plugin-error-no-definition = 未找到插件定义文件(plugin.def)
settings-plugin-error-no-id = 未找到 Plugin.ID
settings-plugin-error-id-digit = 插件 ID 首字符不能为数字
settings-plugin-error-table-full = 无法注册更多插件
settings-plugin-error-same-id = 用户取消
