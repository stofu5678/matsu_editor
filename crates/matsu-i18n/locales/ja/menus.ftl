### The texts of the popup menus, the tabs and the list of the windows.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the access keys are written `(X)`, not `(&X)`.
### The texts under "Texts of MATSU Editor" are not Sakura's.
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
menus-outline-copy = コピー(C)
menus-outline-expand-all = すべて展開(E)
menus-outline-collapse-all = すべて縮小(O)
menus-outline-delete-bookmark = ブックマーク削除(D)
menus-outline-delete-all-bookmarks = ブックマーク全削除(A)
menus-outline-position = ウィンドウの位置(W)
menus-outline-close = 閉じる(X)
menus-outline-dock-left = 左ドッキング(L)
menus-outline-dock-right = 右ドッキング(R)
menus-outline-dock-top = 上ドッキング(T)
menus-outline-dock-bottom = 下ドッキング(B)
menus-outline-float = フローティング(F)
menus-outline-no-docking = ドッキング禁止(I)
menus-outline-sync = ドッキング配置を同期(S)
menus-outline-inherit-common = ドッキング配置を共通継承(C)
menus-outline-inherit-type = ドッキング配置をタイプ別継承(Y)
menus-outline-unify = 継承情報を統一(U)

## The tab bar and its list

menus-tabs-show-all = すべて表示(A)
menus-tabs-show-names = タブ名一覧に切替える(W)
menus-tabs-show-paths = パス名一覧に切替える(W)

# The tip of the button ▼, two lines
menus-tabs-list-tip =
    左クリック: タブ名一覧
    右クリック: パス名一覧

# The tips of the button × at the right end
menus-tabs-close = タブを閉じる
menus-tabs-close-group = グループを閉じる
menus-tabs-close-all = 編集の全終了

## The list of the windows

menus-windows-name = ウィンドウ一覧
menus-windows-dialog-title = ウィンドウ一覧表示
menus-windows-save = 上書き保存(S)
menus-windows-close = ウィンドウを閉じる(C)

## The names of custom menus that the user has not named

menus-custom-right-click = 右クリックメニュー
menus-custom-tab = タブメニュー
menus-custom-numbered = メニュー{ $number }

## Texts of MATSU Editor

# In place of the items of a list that has none, such as the recent files
menus-list-empty = (なし)

# The menus of a preview
menus-preview-title = プレビュー(P)
menus-preview-refresh = 更新(R)
menus-preview-to-source = ソースに戻る(S)
menus-preview-as-markdown = Markdown として表示(M)
menus-preview-as-html = HTML として表示(H)
menus-preview-close = プレビューを閉じる(C)

# The menus of a shell tab
menus-shell-title = シェル(S)
menus-shell-close = シェルのタブを閉じる(C)
menus-shell-copy = コピー(O)
menus-shell-paste = 貼り付け(V)
menus-shell-settings = シェルの設定(T)...
menus-shell-open = シェルのタブを開く(S)
menus-shell-new = 新規作成(N)
menus-shell-next-window = 次のウィンドウ(W)
menus-shell-prev-window = 前のウィンドウ(P)

# The menus of the AI log
menus-ai-log-title = AI ログ(L)
menus-ai-log-copy = コピー(C)
menus-ai-log-select-all = すべて選択(A)
menus-ai-log-close = AI ログを閉じる(X)

# Read aloud by a screen reader, not drawn: the tab bar, the list of its tabs, the tab that is shown, and the
# button × of a tab
menus-tabs-name = タブ
menus-tabs-list = タブの一覧
menus-tabs-current = 現在のタブ
menus-tabs-close-named = タブを閉じる: { $tab }

# Read aloud too: the rows of the list of the windows, and the check box of a row
menus-windows-rows = ウィンドウ
menus-windows-select = { $window }を選択
