### The texts of the window of the common settings and of the type settings: the names of the pages, the lists with
### buttons, the messages. The texts of the pages are in the other files settings-*.ftl.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the path in a message is
### a value.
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
###
### The access key of a label is the letter after the `&`: the dialog shows `(&F)` as `(F)`, and `&&` is an `&`.

## The titles of the windows

settings-dialog-common = 共通設定
settings-dialog-type = タイプ別設定

## The names of the pages of the common settings

settings-page-general = 全般
settings-page-window = ウィンドウ
settings-page-main-menu = メインメニュー
settings-page-toolbar = ツールバー
settings-page-tab = タブバー
settings-page-status-bar = ステータスバー
settings-page-edit = 編集
settings-page-file = ファイル
settings-page-file-name = ファイル名表示
settings-page-backup = バックアップ
settings-page-format = 書式
settings-page-search = 検索
settings-page-keys = キー割り当て
settings-page-custom-menu = カスタムメニュー
settings-page-keyword = 強調キーワード
settings-page-support = 支援
settings-page-macro = マクロ
settings-page-plugin = プラグイン

## The buttons beside a list: they move the selected row, or put the texts of the boxes under the list into it

settings-op-top = 先頭(&T)
settings-op-up = 上へ(&U)
settings-op-down = 下へ(&G)
settings-op-last = 最終(&B)
settings-op-insert = 挿入(&S)
settings-op-add = 追加(&A)
settings-op-update = 更新(&E)
settings-op-delete = 削除(&D)

## The messages of インポート and エクスポート

settings-transfer-cannot-open =
    ファイルを開けませんでした。

    { $path }
settings-transfer-cannot-export =
    エクスポート出来ませんでした。

    { $path }
settings-transfer-exported =
    ファイルをエクスポートしました。

    { $path }

## Texts of MATSU Editor

settings-page-terminal = シェル
settings-page-oneliner = ワンライナー
settings-page-ai = 生成 AI

# In place of a page, and after a control, that MATSU Editor does not have yet
settings-page-not-available = 「{ $page }」のページは MATSU Editor ではまだ使えません。
settings-not-available = （未対応）

# Beside the button that chooses a font, while none is chosen
settings-font-not-set = （既定）

# The buttons of a question
settings-box-no = いいえ(&N)
settings-box-yes = はい(&Y)

# Read aloud by a screen reader, not drawn: the list of the pages, the row with the titles of a list, a row without a
# text, what stands between the texts of a row, and a cell without a text
settings-name-pages = ページ
settings-name-header-row = 見出し
settings-name-row = 行 { $number }
settings-name-separator = 、
# A drop-down list and what is chosen in it
settings-name-chosen = { $list }: { $chosen }
settings-name-empty-cell = { $column }（空）
