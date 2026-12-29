### The texts of the popup menus, the tabs and the list of the windows.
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

## The right-click menu of the outline

menus-outline-update = 更新(U)
menus-outline-copy = 复制(C)
menus-outline-expand-all = 展开全部(E)
menus-outline-collapse-all = 折叠全部(O)
menus-outline-delete-bookmark = 删除书签(D)
menus-outline-delete-all-bookmarks = 删除全部书签(A)
menus-outline-position = 窗口位置(W)
menus-outline-close = 关闭(X)
menus-outline-dock-left = 左侧停靠(L)
menus-outline-dock-right = 右侧停靠(R)
menus-outline-dock-top = 顶部停靠(T)
menus-outline-dock-bottom = 底部停靠(B)
menus-outline-float = 浮动(F)
menus-outline-no-docking = 禁止停靠(I)
menus-outline-sync = 同步停靠位置(S)
menus-outline-inherit-common = 从通用设置继承停靠位置(C)
menus-outline-inherit-type = 从文件类型设置继承停靠位置(Y)
menus-outline-unify = 统一继承信息(U)

## The tab bar and its list

menus-tabs-show-all = 显示全部(A)
menus-tabs-show-names = 切换至标签页名称列表(W)
menus-tabs-show-paths = 切换至路径列表(W)

# The tip of the button ▼, two lines
menus-tabs-list-tip =
    左键: 标签页名称列表
    右键: 路径列表

# The tips of the button × at the right end
menus-tabs-close = 关闭标签页
menus-tabs-close-group = 关闭组
menus-tabs-close-all = 退出所有编辑器

## The list of the windows

menus-windows-name = 窗口列表
menus-windows-dialog-title = 显示窗口列表
menus-windows-save = 保存(S)
menus-windows-close = 关闭窗口(C)

## The names of custom menus that the user has not named

menus-custom-right-click = 右键菜单
menus-custom-tab = 标签页菜单
menus-custom-numbered = 菜单 { $number }

## Texts of MATSU Editor

# In place of the items of a list that has none, such as the recent files
menus-list-empty = (无)

# The menus of a preview
menus-preview-title = 预览(P)
menus-preview-refresh = 刷新(R)
menus-preview-to-source = 返回源文件(S)
menus-preview-as-markdown = 显示为 Markdown(M)
menus-preview-as-html = 显示为 HTML(H)
menus-preview-close = 关闭预览(C)

# The menus of a shell tab
menus-shell-title = Shell(S)
menus-shell-close = 关闭 Shell 标签页(C)
menus-shell-copy = 复制(O)
menus-shell-paste = 粘贴(V)
menus-shell-settings = Shell 设置(T)...
menus-shell-open = 打开 Shell 标签页(S)
menus-shell-new = 新建(N)
menus-shell-next-window = 下一个窗口(W)
menus-shell-prev-window = 上一个窗口(P)

# The menus of the AI log
menus-ai-log-title = AI 日志(L)
menus-ai-log-copy = 复制(C)
menus-ai-log-select-all = 全选(A)
menus-ai-log-close = 关闭 AI 日志(X)

# Read aloud by a screen reader, not drawn: the tab bar, the list of its tabs, the tab that is shown, and the
# button × of a tab
menus-tabs-name = 标签页
menus-tabs-list = 标签页列表
menus-tabs-current = 当前标签页
menus-tabs-close-named = 关闭标签页: { $tab }

# Read aloud too: the rows of the list of the windows, and the check box of a row
menus-windows-rows = 窗口
menus-windows-select = 选择 { $window }
