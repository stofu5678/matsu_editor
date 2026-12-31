# 表示の文言と翻訳

画面の文言を書くとき、訳すときの、言葉と形の決まり。しくみと、訳すもの・訳さないものは [ADR-0036](adr/0036-display-languages.md) にある。ここにあるのは、日本語と英語の言葉と、どの言語にも当てはまる決まり。言語ごとの言葉と形は、言語ごとのファイルにある。

- [簡体字中国語](translation/zh-Hans.md)
- [フランス語](translation/fr.md)
- [スペイン語](translation/es-ES.md)
- [韓国語](translation/ko.md)
- [ブラジルのポルトガル語](translation/pt-BR.md)
- [ドイツ語](translation/de.md)

## 置き場所と足し方

- 文言は `crates/matsu-i18n/locales/<言語>/<範囲>.ftl` にある。元は `ja`。`en` は、ほかの言語にない文言の代わりにも使う
- 足すときは、`ja` と `en` の同じ名前のファイルに同じキーで書き、コードから `tr!("キー")` で引く（使い方は `crates/matsu-i18n/src/lib.rs` の先頭）
- ほかの言語の画面は、`MATSU_LANGUAGE=<言語>`（`en`、`zh-Hans`、`fr` など）と `--separate-process` で起動して見る
- 途中の言語は、`Language::COMPLETE` に入れない。設定の画面では選べず、`MATSU_LANGUAGE` でだけ見られる。ない文言は英語で出る
- `defaults.ftl` の値は、利用者の設定ファイルやサクラの既定と比べるのに使う。言い回しを直すために変えない
- 色の名前（`types-color-item-*`）は、正規表現キーワードのファイルから、どの言語の名前でも読む。変えると、前に作ったファイルの色が既定に戻るので、下の表に合わなくても変えない
- 英語のヘルプ（`docs/help/en/`）も、画面と同じ名前と、下の表の語を使う。`en` か `ja` の文言を変えると、ヘルプの名前も直すことになる（`cargo xtask help-check` が見つける。書き方は [docs/help/README.md](help/README.md) の「英語のページ」）
- サクラにある文言は、サクラの訳を使う（ADR-0036 の決めたこと 9）。正しくて、日本語と同じことを言い、下の表の語を使っていれば、好みで書き換えない。直した理由が分かりにくいときは、`.ftl` のコメントに書く

### 言語を 1 つ仕上げるとき

ADR-0036 の 8 言語は、文言がそろっている。残りは、簡体字中国語、フランス語、スペイン語、韓国語、ポルトガル語、ドイツ語を話す人に読んでもらうこと（まだだれも読んでいない）。ヘルプは日本語と英語で、ほかの言語の画面からは英語のヘルプを開く（ADR-0037）。

新しい言語を足すときは、`Language` に言語を足し、空のファイルを作る。そのあとに書くのは次の 4 つで、言語どうしの変更は重ならない。

1. `crates/matsu-i18n/locales/<言語>/*.ftl` の文言
2. `docs/translation/<言語>.md`。言葉の表（日本語、英語、その言語、注）と、形の決まり。上の一覧にも足す
3. `crates/matsu-i18n/src/checks.rs` の、その言語の決まり（`FRENCH` など）。形の決まりのうち、機械で分かるもの
4. `crates/matsu-i18n/src/language.rs` の `Language::COMPLETE` の、その言語の行。これで設定の画面で選べるようになり、そろっているかと、画面に収まるかの検査が始まる

数で形が変わる文言（`{ $count ->`）は、英語に形が 1 つしかなくても、その言語に要れば分ける。フランス語とブラジルのポルトガル語は、0 も単数（`one`）になる。韓国語は分けない。

## テストが確かめること

`crates/matsu-i18n/src/checks.rs` が、次を確かめる（詳しくは ADR-0036 の「CI で確かめること」）。

- コード、`ja`、ほかの言語のキーがそろっている。文法の誤りと、キーの重なりがない
- 埋め込む値（`{ $count }`）とアクセスキー（`(F)`、`(&F)`）が、日本語と同じ
- 英語に、日本語の約物（`「」、。（）：` など）、コロンや `?` の前の空白、語の間の 2 つの空白がない
- フランス語に、`:` `;` `?` `!` の前と `« »` の内側に U+00A0 のない所、U+202F、`“”` と `’` がない
- スペイン語に、`¿` `¡` と `?` `!` の片方だけの文、`:` `;` `?` `!` の前の空白、`« »` の内側の空白、`“”` と `’` がない
- 韓国語に、`: ; ? !` の前の空白、曲がった引用符、値の直後の、音で形の変わる助詞がない
- ポルトガル語に、`:` `;` `?` `!` の前の空白、`“”` `‘’` `« »`、U+00A0、U+202F がない
- ドイツ語に、対になっていない `„` と `“`、その内側の空白、`:` `;` `?` `!` の前の空白、U+202F、`ẞ`、`” ‘ ’ ‚ « »` がない
- フランス語、スペイン語、韓国語、ポルトガル語、ドイツ語に、日本語の字と約物、語の間の 2 つの空白、その言語の約物の決まりに合わない所がない（決まりは言語ごとの表で、`checks.rs` にある）
- 簡体字中国語に、仮名、`「」`、日本語の字形（検査が知っている字だけ）、漢字の後ろの半角の約物（コロンと括弧を除く）、全角の約物の隣の空白、漢字とラテン文字・数字がくっついた所、語の間の 2 つの空白がない（`defaults.ftl` を除く）

画面に収まるかは、`crates/matsu-ui/src/room_tests.rs` が確かめる。選べる言語のそれぞれと、語を 4 割長くした英語で、ダイアログと設定のページを開き、窓や箱からはみ出した字、切れた字、重なった字がなく、語の途中で行が変わる所（狭い列の見出し）と、終わりの見えない語（欄の中の薄い字）もないことを見る。字の幅はおよその値なので、長い所は実物でも見る。

意味と語の選び方は、テストでは分からない。読んで、画面で見る。

## 訳すときに気をつけること

フランス語を画面で見て分かったこと。ほかの言語でも同じことが起きる。

- 日本語の 1 語が、2 つのことを指す。訳す前に、どちらかをコードで見る
  - 削除: 一覧から外す（プラグイン。フォルダーは残る）、もの 1 つを消す、履歴の全部を空にする。言語によって動詞が違う
  - 候補: 入力補完の候補と、タグジャンプの行き先
  - 「別のマツエディタ」は、同時に動いているもう 1 つのプログラム（instance）。別の製品に読める語にしない
  - クライアント: データベースのクライアントはプログラム。「顧客」に読める語にしない
  - セット名: 強調キーワードのページには、選ぶ一覧の「セット名」（今のセット）と、入力する欄の「セット名の入力」がある。同じ語にしない
  - 登録: 一覧に足すこと、設定をファイルに書くこと、番号の枠に中身があること（登録済み）
- 問いは、答えのボタンと合わせて読む。「いいえ」でも先へ進む問い（`files-backup-question`）を「続けますか」にしない
- 別の文言に出てくるボタンや欄の名前は、その部品の文言と同じ字にする（`grep-error-quotes`、`settings-plugin-test-not-enabled` など）。同じ見出しは、どのページでも同じ語にする
- 後ろや前に別のものが付く文言がある。1 つだけで読まず、つないだ形で読む
  - アウトラインの木の `outline-append-*` と `outline-name-python-class` は、クラスの名前の後ろに空白を置いて付く（`A (class)`）。語だけだと、名前の一部に見える。括弧に入れるとよい
  - `outline-append-declare` は、名前のすぐ後ろに付く。空白が要る言語は、U+00A0 で始める（ふつうの空白だと、木の組み立てがクラスの名前と間違える）
  - `macro-result-*` は、マクロにもプラグインにも使う。`macro-result-no-python` などが後ろに続く
- 一覧の列の見出しは、語の途中で切れないように、列が語の幅まで広がる。それでも、見出しは短い語にする。長い見出しは、ほかの列を狭くする
- 欄の中の薄い字（`-hint`）は、欄の幅で切れる。名前は欄の前にあるので、短い語でよい
- 修飾キーの名前（`keys-shift`、`keys-ctrl`、`keys-alt`）は、その言語のキーボードの刻印にする。設定のラベル（`settings-keys-shift`、`settings-general-wheel-shift-key` など）と文の中でも、同じ語を使う。設定ファイルとマクロには出ないので、訳してよい
- ほかのキーの名前（`keys-delete`、`keys-enter` など）も、その言語の Microsoft のページにある名前にし、文の中でも同じ語を使う。迷ったら、その言語のキーボードで Windows の `GetKeyNameText` が返す名前とも比べる（フランス語、スペイン語、ドイツ語のキーボードは、その言語の名前を返す）。PC-98 の名前の注記（`End(Help)`）は日本語だけ。`matsu.ini` とキー割り当てのファイルには、どの言語でもサクラの名前（`Key::name`）を書く。訳した名前を、読み戻すファイルに書いたり、コードで比べたりしない

## 言葉の表

1 つのものは、どの画面でも 1 つの語で書く。文の中では小文字にしてよい。

| 日本語 | 英語 | 注 |
|---|---|---|
| 共通設定 | Common Settings | 複数形。Setting にしない |
| タイプ別設定、タイプ別設定一覧 | File Type Settings、File Type List | Document Type にしない。前後で分かる所は type だけでよい |
| 設定（もの） | settings | Setup にしない |
| 設定（一番上のメニュー） | Options | サクラの英語版の Option に近い形 |
| ツールバー、ステータスバー、タブバー、ミニマップ | Toolbar、Status Bar、Tab Bar、Minimap | |
| アウトプット | Output Window | |
| アウトライン解析 | Outline Analysis | |
| 正規表現 | regex | 文の頭では Regex。RegEx、regular expression にしない（色の名前の `RegEx Keyword 1` だけは残す） |
| 折り返し、折り返し桁数 | wrap、Wrap Width | |
| 改行単位、折り返し単位 | whole lines、wrapped lines | 行番号の数え方と、移動・削除の範囲。同じ「行」でも結果が違うので、省かない。 |
| 桁 | column | 狭い所は Col |
| 行番号 | Line Number | 狭い所は Ln。Line nr. にしない |
| 番号（一覧の見出し） | No. | No は「いいえ」と読める |
| 改行、改行コード | line break、line ending | 文字としての改行と、CRLF・LF の種類。newline、end of line type にしない |
| 入力改行コード | Input Line Ending | |
| 文字コード、文字コードセット | encoding | カーソル位置の文字の値だけは character code |
| 選択範囲、矩形選択、矩形貼り付け | selection、box selection、box paste | |
| カーソル、キャレット | cursor | caret は画面に出さない |
| 単語単位、英大文字と小文字を区別 | Match Whole Word、Case Sensitive | |
| 前方(↓)、後方(↑) | forward、backward | next、previous は「次」「前」 |
| 対括弧 | matching bracket | |
| 全角、半角 | full-width、half-width | 印刷のページ設定だけは、幅が足りないので Fullwidth、Halfwidth |
| 禁則（行頭、行末） | Cannot start a line、Cannot end a line | |
| ぶら下げ | hang | 行の外に出すこと。「折り返さない」ではない |
| 検索、置換 | find（ボタンと欄）・search（働き）、replace | |
| 該当行マーク | bookmark（matching lines） | |
| タグジャンプ | Tag Jump | 2 語 |
| タブ、タブバー、TAB（文字） | tab、Tab Bar、tab | |
| 実行 | run | execute、exec にしない |
| 中断、中止 | stop | suspend は「一時停止」になる。Windows の「中止・再試行・無視」だけは Abort |
| キャンセル、取り消し | cancel | canceled（l は 1 つ） |
| 削除 | delete | プラグインの登録を外すときは remove |
| 上書き、上書きモード | overwrite | 上書き保存は Save |
| 開き直す、再読み込み（再ロード） | Re-Open、reload | |
| 控え、一時の控え | copy、temporary copy | バックアップの設定で作るものは backup |
| 参照（ボタン） | Browse | |
| 登録、登録済み | register、registered | |
| 除外 | exclude | except は「〜以外」だけ |
| お気に入り | favorites | |
| キー割り当て | key assignment | key binding にしない |
| Ins、Del、BkSp、Home、End、PgUp、PgDn、Esc、Enter、Space | Ins、Del、Backspace、Home、End、PgUp、PgDn、Esc、Enter、Space | [Microsoft のページ](https://support.microsoft.com/en-us/accessibility/windows/keyboard-shortcuts-in-windows)の名前（2026-12-30 に見た）。Ins、Del、PgUp、PgDn は短い形のまま。Space は、ページの Spacebar ではなく、サクラと Windows（`GetKeyNameText`）の名前 |
| 機能、関数名（マクロ） | function、macro function | |
| キーマクロ | key macro | keyboard macro にしない |
| 入力補完 | Input Completion | |
| 強調キーワード | Keyword Highlight | 1 つのまとまりは keyword set |
| 辞書、単語ファイル | dictionary、lexicon file | |
| キーワード | keyword | |
| 支援（ページの名前、機能の組） | Support | |
| プロファイル | profile | |
| コントロールコード | control code | |
| 段（印刷） | column | |
| 印刷ページ設定 | Page Setup | |
| 常駐 | resident | |
| 枠（ワンライナー、生成 AI） | slot | |
| ジャック（プラグイン） | jack | |
| ファイル名 | file name | 2 語 |
| フォルダー、カレントディレクトリ | folder、Current Directory | 外部コマンドの作業場所だけ directory |
| ワンライナー | one-liner | 題では One-liner |
| 生成 AI、プロンプト | generative AI、prompt | |
| シェル | shell | |
| 秘密、トークン | secret、token | |
| 送り先 | destination | |
| 指示、ひな形 | instructions、template | |
| 結果の置き場所 | place of the result | |
| 配布元 | distribution site | 欄の名前。「信頼できる配布元」は source（サイトとは限らない） |
| 有効にする、無効にする | enable、disable | |

## 英語の形

- つづりは米国式（color、canceled、while）
- 機能の名前、メニュー、窓の題、ボタン、見出しは、語の頭を大文字にする。`a`、`the`、`of`、`to`、`with` のような短い語は、先頭のほかは小文字（既定のメニューにある `Send as it is` は、`defaults.ftl` と同じ字のまま）
- チェックボックスとラジオボタンは、文のように書いてよい（`Close existing file when a new one is dropped`）。サクラの大文字のままでもよい。同じ選択肢は、どの窓でも同じ字にする
- 続けて入力を求める機能の `...` は、日本語にあれば付け、なければ付けない
- 文には終わりの点を付ける。ラベルと、日本語に「。」のない短い知らせには付けない
- 引用符はまっすぐな `"`。コロン、`?`、`!` の前に空白を置かない。文の間の空白は 1 つ。括弧の前には空白を置く（アクセスキーの `(F)` の前には置かない）
- 警告、確認、エラーの文では縮めない（`cannot`、`does not`）。ラベルとボタンは `Don't save` でよい
- 省略（`Prev`、`Col`、`Del`）は、幅が足りない所だけにする

### 尋ねる文と、失敗の文

- 消す、上書きする、閉じるの前の問いは、何がどうなるかを先に言い、`Are you sure you want to delete ...?` か `Do you want to ...?` で終える。`OK?` だけにしない
- 問いの答えのボタンは、することを書く（`Send` と `Do not send`、`Overwrite`）。似た 2 つにしない
- 日本語より弱くも強くもしない。保存・削除・送信・同意の文は、日本語と 1 文ずつ比べる
- 失敗は `Could not ...`、`Cannot ...`、`Failed to ...` で始める。ないものは `... was not found`

## 名前

- 製品名は、どの言語でも `MATSU Editor`（[ADR-0021](adr/0021-rename-to-matsu.md)）。`matsu.ini` のようなファイル名は小文字のまま
- サクラエディタは、画面では `SAKURA Editor`
- `F_*`、マクロの関数名、設定のキー（`plugin.def`、`Plugin.ID`）、コマンドの例は訳さない
