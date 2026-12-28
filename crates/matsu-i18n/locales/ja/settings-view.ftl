### The texts of these pages of the common settings: 全般.
###
### They are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_core/sakura_rc.rc, and were
### changed: the name of the editor.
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
###
### A sentence that has a field in it, such as a box for a number, is cut into pieces: `-before` is what stands before
### the field and `-after` what stands after it, both named after the field. Translate the pieces so that they read as
### one sentence together with the field. A piece that your language does not need is `{ "" }`.
###
### A text of more lines is written with each line on a line of its own. `{""}` at the end keeps the line break before
### it: the text ends with an empty line.

## 全般 (the dialog IDD_PROP_GENERAL)

settings-general-group-cursor = カーソル
settings-general-free-caret = フリーカーソル(&F)
settings-general-stops-both-ends-word =
    単語単位で移動するときに
    単語の両端に止まる(&B)
settings-general-stops-both-ends-paragraph =
    段落単位で移動するときに
    段落の両端に止まる(&P)
settings-general-no-move-activate-by-mouse =
    マウスクリックでのアクティブ化では
    カーソルを移動しない(&O)

settings-general-group-caret-type = カーソル形状
settings-general-caret-type-windows = &Windows風
settings-general-caret-type-dos = MS-&DOS風

settings-general-group-tray = タスクトレイ
settings-general-use-tray-icon = タスクトレイを使う(&T)
settings-general-stay-task-tray = タスクトレイに常駐(&R)
settings-general-tray-menu-hot-key = 左クリックメニューのショートカットキー(&K)
settings-general-close-all-confirm =
    同時に複数の編集用ウィンドウを
    閉じるとき確認(&U)
settings-general-exit-confirm =
    マツエディタの全終了で編集用
    ウィンドウを閉じるとき確認(&V)

settings-general-group-scroll = スクロール
# The number of the lines that the text scrolls by while a key is held down
settings-general-repeated-scroll-lines = 行数(&N)
settings-general-repeated-scroll-smooth = 少し滑らかにする(&S)
settings-general-wheel-page-scroll =
    組み合わせてホイール操作した時
    ページスクロールする(&J)
settings-general-wheel-hscroll =
    組み合わせてホイール操作した時
    横スクロールする(&H)
settings-general-mem-dc = 画面キャッシュを使う(&G)

# What is held down while the wheel is turned: the choices of the two labels with the wheel
settings-general-wheel-none = 組み合わせなし
settings-general-wheel-middle-button = マウス中ボタン
settings-general-wheel-side-button-1 = マウスサイドボタン1
settings-general-wheel-side-button-2 = マウスサイドボタン2
settings-general-wheel-control-key = CONTROLキー
settings-general-wheel-shift-key = SHIFTキー

settings-general-group-history = 履歴
settings-general-max-mru-file = ファイルの履歴&MAX
settings-general-clear-mru-file = 履歴をクリア(&C)...
settings-general-max-mru-folder = フォルダーの履歴MA&X
settings-general-clear-mru-folder = 履歴をクリア(&L)...

# The questions of the two buttons (OK and キャンセル), and what is said afterwards
settings-general-clear-mru-file-question =
    最近使ったファイルの履歴を削除します。
    よろしいですか？
    {""}
settings-general-clear-mru-file-done =
    最近使ったファイルの履歴を削除しました。
    {""}
settings-general-clear-mru-folder-question =
    最近使ったフォルダーの履歴を削除します。
    よろしいですか？
    {""}
settings-general-clear-mru-folder-done =
    最近使ったフォルダーの履歴を削除しました。
    {""}
