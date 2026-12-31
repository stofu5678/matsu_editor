# マクロの関数（1）: スクロール

ページ単位でキャレットを動かす関数、キャレットの行を画面の決まった位置に置く関数、1 行ずつ動かす関数、マウスのホイールと同じ動きをする関数の表です。共通の決まりは[この章の最初](index.md)にあります。

- 「戻り値」は、どの行も「なし」です。
- 選択を広げながら動く形（`PageUp_Sel` など）と、矩形選択の形は、「マクロの関数（2）」にあります。

## 半ページ・1 ページ

次の 6 つの名前（4 行）は、引数の読み方が同じです。

- 1 行数（数。省くと 0）。1 以上なら、その行数だけ動く。0 以下か省略なら、既定の行数で動く

| マクロ名 | 引数 | 戻り値 | 動き | キーマクロに記録 | MATSU での違い |
|---|---|---|---|---|---|
| `HalfPageUp` | 1 行数（数） | なし | キャレットを、表示している段数の半分だけ上へ。画面は、キャレットに必要なだけ付いていく。行数を指定すると、その行数 | する | 違いなし |
| `HalfPageDown` | 1 行数（数） | なし | キャレットを、表示している段数の半分だけ下へ | する | 違いなし |
| `PageUp` `1PageUp` | 1 行数（数） | なし | キャレットと画面を、表示している段数より 1 段少ない行数だけ上へ。キャレットの画面上の位置は変わらない。キャレットが動けなくても、画面は動く | する | 違いなし。2 つの名前は同じ関数 |
| `PageDown` `1PageDown` | 1 行数（数） | なし | 上の逆向き。下へ | する | 違いなし。2 つの名前は同じ関数 |

## キャレットの行を、画面の決まった位置へ

| マクロ名 | 引数 | 戻り値 | 動き | キーマクロに記録 | MATSU での違い |
|---|---|---|---|---|---|
| `CurLineCenter` | なし | なし | キャレットの段が画面の中ほどに来るよう、スクロールする。キャレットは動かない。画面の先頭は、キャレットの段から画面の半分を引いた段（0 より小さくならない） | する | 違いなし。文書の終わりに近いときも、スクロールの範囲を越えて、キャレットの段を中ほどに置く |
| `CurLineTop` | なし | なし | キャレットの段を、画面の先頭に置く | する | 違いなし |
| `CurLineBottom` | なし | なし | キャレットの段を、画面の末尾に置く | する | サクラエディタは、キャレットの段が画面のすぐ下に出るところまでスクロールする。MATSU Editor は、全体が見えている最後の段に置く |

## 1 行ずつスクロール

| マクロ名 | 引数 | 戻り値 | 動き | キーマクロに記録 | MATSU での違い |
|---|---|---|---|---|---|
| `F_WndScrollDown` | なし | なし | テキストを 1 行下へ動かす（画面の先頭の段が 1 つ上がる）。キャレットが画面の端の余白に入るときは、キャレットも一緒に動く。選択があるときは、キャレットを動かさない | しない | 違いなし。名前は `F_` で始まる（`WndScrollDown` ではない） |
| `F_WndScrollUp` | なし | なし | テキストを 1 行上へ動かす。ほかは上と同じ | しない | 上と同じ |

## ホイール

次の 8 つは、マウスのホイールを回したのと同じスクロールをします。キャレットは動きません。引数は、8 つとも同じです。

- 1 ホイールの回転量（数。省くか 0 で 120）。120 が 1 目盛り。数の大きさだけを使い、符号は無視する（方向は関数が決める）。60 なら半目盛りで、端数は次の呼び出しに持ち越す

| マクロ名 | 引数 | 戻り値 | 動き | キーマクロに記録 | MATSU での違い |
|---|---|---|---|---|---|
| `WheelUp` | 1 回転量（数） | なし | 1 目盛りにつき 3 行、上へスクロール | しない | 1 目盛りの行数は 3 で固定。サクラエディタは、Windows の設定を読む（なければ 3） |
| `WheelDown` | 1 回転量（数） | なし | 1 目盛りにつき 3 行、下へ | しない | 同上 |
| `WheelLeft` | 1 回転量（数） | なし | 1 目盛りにつき 3 桁、左へ | しない | 同上 |
| `WheelRight` | 1 回転量（数） | なし | 1 目盛りにつき 3 桁、右へ | しない | 同上 |
| `WheelPageUp` | 1 回転量（数） | なし | 1 目盛りにつき、表示している段数より 1 段少ない行数、上へ | しない | 違いなし |
| `WheelPageDown` | 1 回転量（数） | なし | 同じ行数、下へ | しない | 違いなし |
| `WheelPageLeft` | 1 回転量（数） | なし | 1 目盛りにつき、表示している桁数より 1 桁少ない桁数、左へ | しない | 違いなし |
| `WheelPageRight` | 1 回転量（数） | なし | 同じ桁数、右へ | しない | 違いなし |

## 根拠

- サクラのソース: `sakura_core/cmd/CViewCommander_Cursor.cpp`（`Command_HalfPageUp`、`Command_1PageUp`、`Command_CURLINECENTER`、`Command_CURLINEBOTTOM`、`Command_WndScrollUp`、`Command_WHEELUP` など）、`sakura_core/macro/CSMacroMgr.cpp` の `CanFuncIsKeyMacro`
- MATSU のコード: `crates/matsu-ui/src/ui_commands/cursor/`（`half_page_*.rs`、`one_page_*.rs`、`cur_line_*.rs`、`wnd_scroll_*.rs`、`wheel*.rs`）、`crates/matsu-ui/src/view/paging.rs`（`rows_arg`、`page_by`、`half_page_by`、`scroll_window_by`、`run_wheel_function`、`scroll_by_wheel_function`、`WHEEL_ROWS_PER_NOTCH`）
- スクリプトから引数を付けて呼ぶ道: `crates/matsu-ui/src/macros/ui_calls.rs`（この 6 つの名前は、引数を拒む一覧に入っていない）
- 試験: `crates/matsu-ui/src/view/paging_tests.rs` の `the_wheel_functions_run_as_commands`、`the_horizontal_wheel_functions_run_as_commands`、`crates/matsu-ui/src/macros/tests/wait_tests.rs` の `a_script_gives_the_row_count_to_the_paging_functions`
