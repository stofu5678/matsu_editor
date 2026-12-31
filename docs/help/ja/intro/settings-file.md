# 設定ファイル matsu.ini

MATSU Editor の設定は、`matsu.ini` というテキストファイルに保存します。書式は、サクラエディタの `sakura.ini` と同じです。ファイルの名前と置き場所は、サクラエディタのものと取り違えないように変えてあります。MATSU Editor は、`sakura.ini` を読みも書きもしません。

## 置き場所 {#location}

MATSU Editor は、次の場所を上から順に探し、最初に見つかったファイルを使います。どれにもないときは、起動のときに、表の最後の場所へ作ります（[表示の言語](#language)を書きます）。

| OS | 探す場所（上から順） |
|---|---|
| Windows | 1. 実行ファイルと同じフォルダーの `matsu.ini`（持ち運び用）<br>2. `%APPDATA%\matsu-editor\matsu.ini` |
| macOS | `~/Library/Application Support/matsu-editor/matsu.ini` |
| Linux | `$XDG_CONFIG_HOME/matsu-editor/matsu.ini`。`XDG_CONFIG_HOME` が空か絶対パスでないときは `~/.config/matsu-editor/matsu.ini` |

Windows では、実行ファイルの隣に `matsu.ini` を置くと、それが使われます。ファイルごと持ち運べます。ただし、インストーラは、インストール先に `matsu.ini` を作りません。作ると、持ち運び用の動きに固定されるためです。

### プログラムの隣の設定ファイル（置き場所を選ぶ）

サクラエディタの `sakura.exe.ini` にあたるファイルを、プログラムの隣に置くと、`matsu.ini` の置き場所を選べます。名前は OS ごとに違います。

| OS | ファイルの名前と場所 |
|---|---|
| Windows | `matsu.exe` と同じフォルダーの `matsu.exe.ini` |
| macOS | `MATSU Editor.app` を入れたフォルダー（`.app` の中ではありません。中に置くと署名が壊れます）の `matsu.app.ini` |
| Linux | `matsu` の実行ファイルと同じフォルダーの `matsu.bin.ini`（`matsu.ini` だと設定ファイルとぶつかります） |

このファイルがなければ、上の表のとおりです。あるときは、次の `[Settings]` の値で決まります。読めないファイルは、ないものとして扱います。

```ini
[Settings]
MultiUser=1
UserRootFolder=0
UserSubFolder=matsu-editor
```

- `MultiUser`: 0（既定）なら、`matsu.ini` はプログラムの隣（macOS ではプログラムを入れたフォルダー）です。持ち運び用の置き方です。0 以外なら、利用者ごとの場所 `<ルート>/<UserSubFolder>/matsu.ini` です
- `UserRootFolder`: ルートです。0（既定。範囲外の値も 0 として扱います）は、Windows では `%APPDATA%`、macOS と Linux では上の表の設定のフォルダー（`~/Library/Application Support`、`$XDG_CONFIG_HOME` か `~/.config`）です。1 は利用者のフォルダー、2 は利用者の Documents（`Documents` という名前のフォルダーを、利用者のフォルダーの下で探します）、3 は利用者のフォルダーの下の `Desktop` です
- `UserSubFolder`: ルートの下のフォルダーの名前です。ないか空なら `matsu-editor` です

`MultiUser=1` で、利用者ごとの `matsu.ini` がまだなく、プログラムの隣に `matsu.ini` があるときは、最初の起動で、それを利用者ごとの場所へ一度だけコピーします（サクラエディタは、隣のファイルを読んで、保存は利用者ごとの方へ書くので、設定が引き継がれます。同じ結果になります）。元のファイルは残り、利用者ごとのファイルがすでにあれば、上書きしません。コピーは、ハードリンクで作ります（作りかけのファイルを、ほかの起動が読むことがないように、また、先に作られたファイルを上書きしないためです）。ハードリンクが使えないファイルシステム（exFAT など）や、ほかの理由でコピーできなかったときは、何もコピーせず、どちらのファイルも変えずに、初期の設定で始め、プログラムの隣の設定を引き継げなかったことを、両方の場所と一緒にステータスバーに知らせます。必要なら、手でコピーしてください。そのあとの書き込みは、ふだんどおりです（コピーを繰り返し試すことはしません。利用者ごとの `matsu.ini` ができたあとは、コピーしません）。コピーするのは `matsu.ini` だけです（プロファイルのときは、そのサブフォルダーの `matsu.ini`）。

このファイルは、MATSU Editor を起動したときに一度だけ読みます。書き換えたときは、MATSU Editor を終えて、起動し直すと効きます。キーと節の名前は、大文字と小文字を区別せず、`MultiUser = 1` のように前後に空白があっても読めます（Windows の `GetPrivateProfileString` と同じ規則です）。

### bIniReadOnly（設定ファイルを書かない）

`matsu.ini` の `[Other]` に `bIniReadOnly=1` があると、MATSU Editor は、その起動のあいだ、`matsu.ini` を書きません。設定の画面で変えたことも、履歴（最近使ったファイル、検索や外部コマンドの履歴）も、印刷の設定も、ウィンドウの位置も、終わると消えます。変えたことは、その起動のあいだは使えます（ほかのウィンドウにも見えます）。次の起動では、`matsu.ini` にあるとおりに戻ります。

```ini
[Other]
bIniReadOnly=1
```

- 起動のときに、`matsu.ini` を読んで一度だけ決めます。起動したあとで書き換えても、その起動には効きません。ファイルがない、読めない、キーがないときは、書きます
- 値の読み方はサクラエディタと同じです。値の先頭の数が 0 でなければ有効で（`1`、`2`、`-1`、`1abc`）、`0`、空、数で始まらない文字（`true` など）は無効です
- `matsu.ini` を書かないだけでなく、一時ファイルやロックのファイルも、設定のフォルダーに作りません
- 同じ `matsu.ini` の置き場所のフォルダーにある別のファイル（下の「同じフォルダーに置かれるもの」の表の `plugins.ini`、`plugins\`、`databases.ini`、`unsaved\` と、プロファイルの一覧 `matsu_prof.ini`）は、このキーの対象ではありません。サクラエディタでも、これらに当たるものは `sakura.ini` の外にあるか、サクラエディタにないものです。キーボードの割り当てやメニューなどを、利用者が選んだファイルへ書き出すこともできます
- 起動のときのコピー（プログラムの隣の `matsu.ini` の利用者ごとの場所へのコピー、前の名前の設定の引き継ぎ）は、`matsu.ini` を読む前に、ファイルがまだないときだけ新しく作るもので、このキーでは止まりません。すでにある `matsu.ini` は、書き換えません

### プロファイル

起動のときに `-PROF=名前` を付けると、上の場所のフォルダーの下に「名前」のサブフォルダーを作り、その中の `matsu.ini` を使います。

```text
matsu -PROF=work
```

プログラムの隣の設定ファイルがあるときも、プロファイルは同じようにサブフォルダーになります（`MultiUser=1` では `<ルート>/<UserSubFolder>/名前/matsu.ini`）。

Windows では、プログラムの隣の設定ファイルがないとき、探す順がプロファイルでも変わりません。実行ファイルのフォルダーの下の `work\matsu.ini` を先に探し、あればそれを使います。なければ `%APPDATA%\matsu-editor\work\matsu.ini` を使います。持ち運び用のプロファイルを使っているときは、`%APPDATA%` 側のファイルを間違えて編集しないようにしてください。保存するときも、見つかったファイルへ書きます。

macOS と Linux では、上の表のフォルダーの下の `work/matsu.ini` です。プロファイルが違えば、設定も、動くプロセスも別になります。

プロファイルを選ぶ画面は、プロファイルマネージャです。`-PROFMGR` を付けて起動するか、「ファイル」の機能 `F_PROFILEMGR`（キーやカスタムメニューに割り当てて使います）で開きます。使い方は、[ファイルの場所とシェル、保存、プロファイル](../help-other/file-shell.md) を見てください。

プロファイルの一覧は、設定ファイルの隣の `matsu_prof.ini` に書かれます（`matsu.ini` の拡張子を除いた名前に `_prof.ini` を付けた名前です）。`-PROF=` で起動したプロセスでも、`matsu_prof.ini` は、ひとつ上のフォルダー（プロファイルのサブフォルダーでない方）のものを使うので、どのプロファイルでも同じ一覧になります。形式はサクラエディタの `sakura_prof.ini` と同じで、`[Profile]` に `nCount`、`P[1]` から、`nDefaultIndex`、`szDllLanguage`、`bDefaultSelect` を持ちます。

## 同じフォルダーに置かれるもの

`matsu.ini` の隣に、MATSU Editor が使う別のファイルとフォルダーが置かれます。

| 名前 | 内容 |
|---|---|
| `unsaved\` | 保存していない文書の控え。次の起動で戻すために使います |
| `plugins.ini` | プラグインを有効にしてよいと、利用者が答えた記録 |
| `plugins\` | プラグインのフォルダーと、プラグインのオプションの値 |
| `databases.ini` | データベースの接続の設定（パスワードは書きません） |

これらはなくても動きます。必要になったときに作ります。

## ファイルの形

- 文字コードは、新しく作るファイルでは UTF-8（BOM 付き）です。BOM のないファイルは、Shift_JIS として読みます。すでにあるファイルは、今の文字コードのまま書き戻します。Shift_JIS で表せない文字を書くときだけ、UTF-8（BOM 付き）に変わります
- `[節の名前]` の下に `キー=値` を並べます
- `;` か `//` で始まる行は、コメントです
- 同じキーが 2 つあれば、先のものが使われます
- 改行コードは、新しく作るファイルでは OS に合わせます（Windows は CRLF、macOS と Linux は LF）。すでにあるファイルは、今の改行コードのまま書き戻します

MATSU Editor は、読んだだけで使わなかった行（コメント、知らない節やキー）を、書き戻すときに消しません。まだ作っていない機能の設定を失わないためです。

## MATSU Editor だけの項目

サクラエディタにない項目は、サクラエディタが使わない節 `[MATSU]` やキーに置きます。サクラエディタで `matsu.ini` を開いても、壊れません。

| 節 | キー | 内容 |
|---|---|---|
| `[MATSU]` | `nMacKeyLayout` | macOS でキー割り当てをどう読むか。`0` は標準、`1` はすべて Control、`2` は Cmd を Ctrl として扱う |
| `[MATSU]` | `KeepUnsaved`、`KeepUnsavedNoAsk`、`KeepUnsavedMaxMB` | 保存していない文書の控え。残すか、終了時に確認しないか、1 つの文書の上限（MB。`0` は上限なし。既定は 64） |
| `[MATSU]` | `Language` | 表示の言語。`ja` は日本語、`en` は英語、`zh-Hans` は簡体字中国語、`fr` はフランス語、`es-ES` はスペイン語、`ko` は韓国語、`pt-BR` はブラジルのポルトガル語、`de` はドイツ語。下の「表示の言語」を見てください |
| `[MainMenu]` | `nMatsuMainMenuVer` | メインメニューに MATSU だけの項目を足すための版 |
| `[CustMenu]` | `nMatsuCustomMenuVer` | 右クリックのメニューに MATSU だけの項目を足すための版 |
| `[Terminal]` | `Shell`、`ScrollbackLines`、`OptionAsMeta` | シェルのタブの設定 |

ツールバーのボタンも同じです。MATSU Editor だけのボタンには、サクラエディタの表の最後（481 番）より後の番号を使います（いまは 482 番が「LF改行でコピー」、483 番が「CR改行でコピー」）。サクラエディタは、表にない番号のボタンを、絵も働きもない灰色のボタンとして並べるだけで、壊れません。

これらは、設定の画面で変えられるものがほとんどです。手で書き換えるときは、MATSU Editor を終えてからにしてください。

### 表示の言語 {#language}

メニューやメッセージの言語は、起動のときに、次の順で決まります。

1. `matsu.ini` の `[MATSU]` の `Language`
2. それがないときは、サクラエディタの `[Common]` の `szLanguageDll`。`sakura_lang_en_US.dll` なら英語、`sakura_lang_zh_CN.dll` なら簡体字中国語です。このキーは読むだけで、書きません
3. どちらもなく、`matsu.ini` があるときは、日本語
4. `matsu.ini` がないとき（最初の起動）は、OS の言語。OS が日本語なら日本語、簡体字中国語なら簡体字中国語、フランス語ならフランス語、スペイン語ならスペイン語、韓国語なら韓国語、ポルトガル語ならブラジルのポルトガル語、ドイツ語ならドイツ語、MATSU Editor にない言語（繁体字中国語も）なら英語です

最初の起動で決まった言語は、すぐに `matsu.ini` へ `Language` として書きます。そのあとで OS の言語を変えても、MATSU Editor の言語は変わりません。変えるときは、共通設定の[「ウィンドウ」](../common-settings/page-window.md)のページで選びます。ファイルの `Language` を手で書き換えるときは、MATSU Editor を終えてからにしてください。手で書き換えたときは、保存してある既定の値（タイトルの書式やタイプの名前など）は、前の言語のまま残ります。知らない言語の名前は、ないものとして扱います（書き換えません）。

起動のときに出るプロファイルマネージャは、プロファイルを選ぶ前なので、先に `matsu_prof.ini` の `szDllLanguage`（`ja`、`en`、`zh-Hans`、`fr`、`es-ES`、`ko`、`pt-BR`、`de`、またはサクラエディタの DLL の名前）を見ます。なければ、既定のプロファイル（既定がなければ、名前のないプロファイル）の `matsu.ini` を、上の順で見ます。

## 前の名前の設定

以前の製品名の設定ファイルがあるときは、起動のときに引き継ぎます。新しい場所に `matsu.ini` がなく、前の名前の設定ファイルが前の場所にあれば、そのフォルダーの中身を新しい場所へコピーします。古いファイルは消さず、書き換えません。引き継いだときは、ステータスバーに知らせます。この仕組みは、1.0 の版で取り除く予定です。

## サクラエディタの設定を使うには

サクラエディタの `sakura.ini` を、そのまま読み込む機能は、まだありません。次の方法で、写し取ってください。

1. `sakura.ini` を、上の「置き場所」のフォルダーへコピーします
2. 名前を `matsu.ini` に変えます

書式が同じなので、MATSU Editor は `sakura.ini` の内容を読めます。ただし、使わない項目や、まだ作っていない機能の項目もあります。MATSU Editor が使わない項目は、書き戻すときも残します。Windows に固有の値（フォントの指定、ウィンドウの位置、パス）は、ほかの OS では読み替えが要ります。この手順での動きは、MATSU Editor が `sakura.ini` と同じ書式を読み書きする（`docs/adr/0010-sakura-compatible-settings.md`）という決めごとにもとづくもので、実際のサクラエディタの設定ファイルでの確認は、このページを書いたときにはしていません。

## 根拠

- 置き場所: `crates/matsu-config/src/location.rs`（`candidate_paths_named`、`write_path`）、試験は同じファイルの `tests`
- 書式と文字コード、改行コード: `crates/matsu-config/src/profile.rs` の先頭の説明、`docs/adr/0010-sakura-compatible-settings.md`
- サクラエディタの `sakura.ini` の置き場所と書式: `sakura_core/_main/CControlProcess.cpp`、`sakura_core/env/CProfile.cpp`
- プログラムの隣の設定ファイル: `crates/matsu-config/src/location.rs`（`ExeIni`、`exe_ini_path`）、サクラエディタの `sakura_core/_main/CControlProcess.cpp`（`GetIniFileName`、`GetPrivateIniFileName`）と `sakura_core/env/CShareData_IO.cpp`（`GetIniFileNameForIO`）
- `-PROF=`: `crates/matsu-config/src/location.rs`（`with_profile`）
- 同じフォルダーのもの: `crates/matsu-config/src/unsaved/store.rs`（`unsaved_dir`）、`crates/matsu-config/src/plugins.rs`、`crates/matsu-config/src/databases.rs`
- MATSU だけの項目: `crates/matsu-ui/src/settings/mac_key_layout.rs`、`crates/matsu-ui/src/unsaved/prefs.rs`、`crates/matsu-config/src/terminal.rs`、`docs/adr/0010-sakura-compatible-settings.md` の「メニューの MATSU の版」
- 表示の言語: `crates/matsu-ui/src/start_language.rs`、`crates/matsu-config/src/settings/display_language.rs`、`docs/adr/0036-display-languages.md`
- 前の名前の引き継ぎ: `crates/matsu-config/src/migrate_old_name.rs`、`docs/adr/0021-rename-to-matsu.md`
