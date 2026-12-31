# ヘルプ目次

マツエディタのヘルプを、ブラウザで開きます。

- 機能名: `F_HELP_CONTENTS`
- メニュー: 「ヘルプ」→「ヘルプ目次」
- 既定のキー: `Alt+F1`（macOS では `Option+F1`）
- マクロ: `HelpContents()`（引数なし。キーマクロには記録されません）

## 動き

ヘルプの目次を、既定のブラウザで開きます。画面の言語が日本語のときは日本語のヘルプ、ほかの言語のときは英語のヘルプです。開くものは、次の順で決まります。

1. プログラムに付いているヘルプ（`index.html`。英語のヘルプは、その隣のフォルダ `en` の中の `index.html`）。実行ファイルの置き場所を基準に、次の順で探し、最初に見つかったものを使います。

   | 探す場所 | 使う配布物 |
   |---|---|
   | 実行ファイルと同じフォルダの `help` | Windows の zip とインストーラー、macOS と Linux の tar.gz。Linux の `.deb` と `.rpm` では、ここが `/usr/share/matsu-editor/help` へのリンクです |
   | 実行ファイルの 1 つ上の `Resources/help` | macOS の `.app` |
   | 実行ファイルの 1 つ上の `share/matsu-editor/help` | Linux の `.deb` と `.rpm` |

2. 見つからなければ、GitHub Pages に公開しているヘルプの最初のページを開きます。

   ```
   https://stofu5678.github.io/matsu_editor/
   https://stofu5678.github.io/matsu_editor/en/
   ```

   下が英語のヘルプです。ネットにつながっていないと開けません。リポジトリの main の最新の内容なので、手元の版と合わないことがあります。

- どのページでも、上のバーの「English」と「日本語」で、もう一方の言語の同じページへ移れます。
- ウィンドウの中に、確認や設定の箱は出ません。ブラウザが開くだけです。
- `F1` と `Ctrl+F1` は、これではなく、設定した外部のヘルプを開きます（[外部HTMLヘルプ](ext-html-help.md)、[外部ヘルプ１](ext-help1.md)）。

## ダイアログのヘルプボタン

ダイアログの「ヘルプ」ボタンは、上と同じ探し方で、そのダイアログのページを開きます。

| ダイアログ | 開くページ |
|---|---|
| 共通設定 | 表示しているページの説明。タイプ別設定のシートでは、タイプ別設定の章の最初のページ |
| ファイルツリーの設定 | [ファイルツリー](../search/file-tree.md) |
| 文字色統一・背景色統一 | [タイプ別設定: 色](../type-settings-window/type-page-color.md) |

ほかのダイアログのボタンも、同じように、そのダイアログを説明するページを開きます。強調キーワードのセットを選ぶダイアログのボタンだけは、灰色で、まだ働きません。ページの途中の見出しまでは移らず、ページの先頭を開きます（`#見出し` がブラウザまで届くか、確かめていないため）。

## サクラエディタとの違い

サクラエディタは、自分のヘルプのファイル（`sakura.chm`）を目次のページで開きます。マツエディタのヘルプは、HTML のファイルの集まりで、ブラウザで開きます。

## 根拠

- サクラのソース: `sakura_core/cmd/CViewCommander_Support.cpp` の `CViewCommander::Command_HELP_CONTENTS`
- MATSU のコード: `crates/matsu-ui/src/ui_commands/support/help_contents.rs`、`crates/matsu-ui/src/support/help.rs`（`local_dir`、`Book`、`PAGES`、`common_settings_page`）、`crates/matsu-ui/src/type_settings/pages/keyword_select.rs`（働かないボタン）、`crates/matsu-ui/src/support/help_flow.rs`（`program_help`）
- 試験: `crates/matsu-ui/src/support/help.rs` の `the_local_help_is_looked_for_in_the_places_of_the_packages`、`the_contents_are_the_local_index_else_the_page_on_the_web`、`every_language_but_japanese_has_the_english_book_on_the_web`、`the_english_book_is_in_the_folder_en_of_the_help`、`each_page_of_the_common_settings_has_its_own_page`、`every_page_of_the_table_exists`
- 既定のキーとマクロ名: `crates/matsu-commands/src/sakura/key_bindings.rs`（`F1` の行）、`crates/matsu-commands/src/sakura/macro_functions.rs`（`HelpContents`）
- 計画: `docs/adr/0031-help.md`、`docs/adr/0037-english-help.md`
