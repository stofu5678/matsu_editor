# 上書き保存

文書を、今のファイルに保存します。

- 機能名: `F_FILESAVE`
- メニュー: 「ファイル」の「上書き保存」
- 既定のキー: `Ctrl+S`
- マクロ: `FileSave()`

## 動き

1. ファイルがない文書（無題）のときは、保存先を聞くダイアログが出ます。[名前を付けて保存](file-save-as.md)と同じです
2. ディスクにあるファイルで、テキストの変更がなく、文字コードと BOM も読んだときのままの文書は、何も書きません。「変更がないので保存しなかった」と出ます。名前はあるのにディスクにファイルがない文書（開こうとして、なかったファイルなど）は、変更がなくても、ファイルを作るために書きます
3. 改行コードが混在しているときは、「現在の入力改行コードに統一しますか」と聞きます
4. 今の文字コードで書けない文字があるときは、最初の場所を見せて、続けるか聞きます。続けると、その文字は `?` か、近い文字になります
5. 保存先のファイルが、ほかのウィンドウで開かれているときや、書き込めないとき（ほかのプログラムが使っているなど）は、理由を出して、保存しません。今のファイルへの保存では、ほかのウィンドウの確認はありません
6. 共通設定でバックアップを作る設定のときは、書く前にバックアップを作ります
7. 書きます。失敗したときは理由を出し、元のファイルはそのままです。例外が 1 つあります。ハードリンクのあるファイルと、一時ファイルを作れないフォルダーのファイル（巨大なファイルを除く）は、直接書きます。それに失敗し、元の内容にも戻せなかったときは、ファイルが壊れているかもしれないことと、元の内容の写しの場所を、メッセージで知らせます

ビューモードで開いている文書は、同じファイルには保存できません。「ビューモードでは同一ファイルへの保存はできません。」と出ます。別の名前での保存はできます。

### 設定で変わること

| 設定 | 動き |
|---|---|
| 共通設定「ファイル」の「無変更でも上書きする」 | 入れると、変更がなくても書きます（既定は切） |
| タイプ別設定「支援」の「保存時に改行コードの混在を警告する」 | 切にすると、手順 3 の確認を出しません（マクロの `FileSaveAs` は、この設定にかかわらず出しません） |

## マクロ `FileSaveAs`

ダイアログを出さずに、名前を指定して保存するマクロの関数です（機能名 `F_FILESAVEAS`）。

| 引数 | 意味 |
|---|---|
| 1 つ目 | 保存するファイル（必須） |
| 2 つ目 | 文字コードの番号。99 か省略で、今のまま |
| 3 つ目 | 改行コード。0 か省略で、変えない。1 が CRLF、2 が LF、3 が CR |

マクロは質問に答えられないので、改行コードの混在の確認と、書けない文字の確認は出しません。混在した行はそのまま書き、書けない文字は `?` か、近い文字にします。

文字コードを変えて保存したときの BOM は、変える前の文字コードの既定に従います。たとえば UTF-16 のファイルを UTF-8 で保存すると、BOM が付きます。サクラエディタの実機で同じ結果になることを確かめています。

## サクラエディタとの違い

- 動きはサクラエディタと同じです
- 大きい文書（8 MiB 以上）を保存している間は、ステータスバーに進み具合が出て、`Esc` で保存を止められます。残っている違いは、`docs/sakura-gaps.md` にあります

## 根拠

- サクラのソース: `sakura_core/cmd/CViewCommander_File.cpp` の `Command_FILESAVE`、`sakura_core/doc/CDocFileOperation.cpp` の `FileSave`・`DoSaveFlow`、`sakura_core/env/CCodeChecker.cpp` の `OnCheckSave`
- MATSU のコード: `crates/matsu-ui/src/ui_commands/file/file_save.rs`、`crates/matsu-ui/src/ui_commands/file/file_save_as.rs`、`crates/matsu-ui/src/file_ops/save.rs`（先頭のコメントに手順がある）、`crates/matsu-ui/src/file_ops/ask.rs`（確認の文）、`crates/matsu-ui/src/file_ops/save_job.rs`（`BACKGROUND_FROM`、進み具合と中止）、`crates/matsu-core/src/file/in_place.rs`（直接書く保存）、`crates/matsu-core/src/encoding/codepage.rs`（`write_lost`）
- 設定の名前: `crates/matsu-ui/src/common_settings/pages/file.rs`、`crates/matsu-ui/src/type_settings/pages/support.rs`
- サクラで確かめた結果: `crates/matsu-ui/src/ui_commands/file/file_save_as.rs` のコメントにある `save-utf16le-to-utf8`、`save-sjis-to-utf16le`、`save-mixed-eol-keeps`
