# MATSU Editor

サクラエディタの操作感を、macOS・Windows・Linux で使えるように作り直すテキストエディタです。

> 開発中（0.x 版）です。Windows・macOS・Linux 版を[リリース](https://github.com/stofu5678/matsu_editor/releases)で公開しています。サクラエディタの機能には、まだないものがあります（[機能台帳](docs/sakura-gaps.md)）。配布物には、まだ署名していません。

サクラエディタとは別のプロジェクトです。サクラエディタのソースとヘルプ（zlib License）を仕様の参考にしています。

## 目指すもの

- サクラエディタのキー割り当てと操作感
- 巨大なファイルでも軽快に開く（大きさに上限はなく、とても大きなファイルは範囲ごとに読み込む）
- サクラエディタと同じ正規表現エンジン（Onigmo）
- Python や Ruby で書けるマクロとプラグイン
- 日本語のほか、英語、簡体字中国語、フランス語、スペイン語、韓国語、ブラジルのポルトガル語、ドイツ語の画面（訳は AI が作ったもので、中国語、フランス語、スペイン語、韓国語、ポルトガル語、ドイツ語はまだ話者が読んでいません）

## インストール

[リリース](https://github.com/stofu5678/matsu_editor/releases)のページから、使う OS のファイルを取ります（`<版>` は `v0.14.0` のような版）。署名はまだないので、初回は OS の警告が出ます。インストールのあとの使い方は、[ヘルプ](https://stofu5678.github.io/matsu_editor/)（[英語](https://stofu5678.github.io/matsu_editor/en/)）にあります。

| OS | ファイル | 入れ方 |
|---|---|---|
| Windows | `matsu-<版>-windows-x64-setup.exe`（ARM64 は `windows-arm64`） | インストーラ。既定は利用者ごと（管理者権限は要りません）。最初のダイアログで全利用者も選べます。Windows の表示言語が日本語なら、画面も日本語です。SmartScreen が止めたら「詳細情報」から実行します |
| Windows | `matsu-<版>-windows-x64.zip` | 好きなフォルダーに展開して `matsu.exe` を起動します（持ち運び用） |
| macOS（Apple Silicon） | `matsu-<版>-macos-arm64.dmg` | 開いて、`MATSU Editor.app` を `Applications` にドラッグします。アドホック署名だけなので、初回は OS が止めます。一度開こうとしてから、「システム設定」の「プライバシーとセキュリティ」で「このまま開く」を選ぶか（[手順](docs/release.md#署名されていない-macos-版の開き方)）、`xattr -dr com.apple.quarantine "/Applications/MATSU Editor.app"` で隔離属性を外します。（`.tar.gz` も同じ中身です） |
| Linux | `matsu-<版>-linux-x64.deb`（ARM64 は `linux-arm64`） | `sudo apt install ./matsu-<版>-linux-x64.deb` |
| Linux | `matsu-<版>-linux-x64.rpm` | `sudo dnf install ./matsu-<版>-linux-x64.rpm` |
| Linux | `matsu-<版>-linux-x64.tar.gz` | 展開して `matsu` を起動します |

Homebrew・Scoop・winget での入れ方は、公開の準備ができてから載せます（そのためのファイルは `packaging/` にあります）。

アンインストールしても、設定（`matsu.ini` など）と未保存の文書は残ります。Windows は `%APPDATA%\matsu-editor`、macOS は `~/Library/Application Support/matsu-editor`、Linux は `~/.config/matsu-editor` にあります。消したいときは、そのフォルダーを自分で消してください。インストールで入れたファイルの一覧と、何に触れるかは [docs/release.md](docs/release.md) にあります。

## 起動のしかた

```sh
matsu [--separate-process] [サクラエディタのオプション] [--] [path...]
```

MATSU Editor は、使う設定ファイル（`matsu.ini`）1 つにつき、1 つのプロセスで動きます（[ADR-0016](docs/adr/0016-single-instance.md)）。`matsu` をもう一度起動すると、開くファイルと作業フォルダーを、動いている MATSU Editor に渡して、すぐに終わります。もう開いているファイルは、そのウィンドウが前に出ます。ファイルを付けないと、空のウィンドウが 1 つ開きます。

- `--separate-process`: 動いている MATSU Editor を探さず、見つけられもしない、独立したプロセスとして動かします（試験や開発のため）
- `--`: これ以降は、`-` で始まる名前でもファイルとして扱います

サクラエディタのコマンドラインオプション（`help/sakura/res/HLP000109.html`）も使えます。名前の大文字小文字は区別せず、値は `=` か `:` に続けて書きます。`-X=` `-Y=` `-VX=` `-VY=` は開いた直後のキャレットと表示の位置、`-CODE=` は文字コード（サクラの番号）、`-TYPE=` は拡張子でタイプ別設定を強制、`-R` はビューモード、`-SX=` `-SY=` `-WX=` `-WY=` は新しいウィンドウの大きさと位置、`-GREPMODE` `-GREPDLG` `-GKEY=` `-GREPR=` `-GFILE=` `-GFOLDER=` `-GOPT=` `-GCODE=` は Grep、`-M=` は読み込み後に実行するマクロのファイル、`-PROF=` は設定のプロファイル（設定ファイルのサブフォルダー）、`-@=` はレスポンスファイルです。`-PROFMGR` は起動のときにプロファイルマネージャを開きます。`-NOWIN` `-GROUP=` `-DEBUGMODE` は受け付けて何もしません。

### macOS で Finder や Dock から起動したときの PATH

Finder・Dock・Launchpad から起動したアプリはシェルを通らないので、`PATH` が最小のもの（`/usr/bin:/bin:/usr/sbin:/sbin`）になり、`~/.zshrc` も読まれません。そのままだと、Homebrew（`/opt/homebrew/bin`）や、自分で `PATH` に足した場所にあるプログラムが見つかりません。そこで MATSU Editor は、起動したときにログインシェル（環境変数 `SHELL`、無ければ `/bin/zsh`）を裏で 1 回動かして（`~/.zshrc` も読まれます）`PATH` を読み取り、外部コマンド実行・データベースのクライアント・マクロの言語（node・python3・ruby・php・pwsh・perl・emacs）・ctags・PowerShell を開く操作を、その `PATH` で探して動かします。

- 読み取りは起動を待たせません。プログラムを動かすときに、まだ読み終わっていなければ、読み終わるまで待ちます。
- 10 秒で読めなかったときは、MATSU Editor が起動したときの `PATH` のままで動かします（標準エラーに 1 行出します）。起動した直後に動くマクロ（`-M=` など）が、読み終わる前に動いたときも、起動したときの `PATH` で動きます。
- 渡すのは `PATH` だけです。ほかの環境変数は渡しません。`PATH` の相対パスの項目（`.` など）は使いません。起動したときの `PATH` にある場所は、後ろに足します。
- 重い設定を飛ばしたいときは、ログインシェルには環境変数 `MATSU_RESOLVING_ENVIRONMENT=1` が付いているので、`~/.zshrc` で見分けられます。

  ```sh
  [ -n "$MATSU_RESOLVING_ENVIRONMENT" ] && return
  ```

- 端末から `matsu` を起動したときは、端末の `PATH` をそのまま使います（シェルは動かしません）。`>` で出力をファイルに向けたり、`&` や `nohup` を付けたりしても同じです（制御端末があるかで見分けます）。Windows と Linux では何もしません。

### フォント

本文の既定のフォントは、Windows と macOS では BIZ UDGothic、Linux では Noto Sans Mono CJK JP です。macOS には BIZ UDGothic が最初から入っていないので、フォントブックでダウンロードすると、既定のフォントで描きます。入っていない（設定で選んだフォントも入っていない）ときは、Menlo とヒラギノ角ゴシックで描きます（設定のファイルは書き換えません）。

本文のフォントは、等幅でない書体（Yu Gothic UI や Noto Sans JP など）も選べます。MATSU Editor は、等幅でない書体のときは 1 文字ずつ、その書体の幅で並べます（折り返し、タブ、検索の強調、クリックした位置、ミニマップも同じ幅に従います）。シェルのタブは、そのときも等幅の書体で描きます。印刷は、まだ桁の格子で並べます。詳しくは、ヘルプの「フォント設定...」にあります。

### フォントの選び方を調べる

文字が思ったフォントで描かれないときは、環境変数 `MATSU_FONT_DIAGNOSTICS=1` を付けて起動します。付けたときだけ、標準エラーに次を出します（付けないときの動きは変わらず、ファイルには何も書きません）。

- GPUI と MATSU の記録（warn・error のほか、GPUI・MATSU とフォントのライブラリの info・debug）。時刻が付きます
- 起動したときのフォントの診断: OS と版、MATSU の版、言語、設定のフォントと GPUI に頼む家族名、OS が持つ家族名の件数と、頼む名前が入っているか（大文字小文字を無視した場合も）、`BIZ`・`UD`・`ゴシック`・`Osaka`・`Hiragino`・`ヒラギノ` を含む名前、頼んだフォントが読み込めたか（GPUI が別のフォントに替えたか）、本文を描くフォントと選んだ理由（macOS で頼んだフォントが無いときの代わり）、`0`・`M`・`あ`・`漢` の送り幅と全角÷半角の比（2.0 なら 1:2）。macOS では、Spotlight が見つける BIZ UDGothic のファイルの場所も出します

すでに MATSU Editor が動いていると、後から起動したものはファイルを渡して終わるので、診断は出ません。先に動いている MATSU Editor を終えるか、`--separate-process` を付けて起動します。

```sh
# macOS
MATSU_FONT_DIAGNOSTICS=1 "/Applications/MATSU Editor.app/Contents/MacOS/matsu" 2>&1 | tee ~/Desktop/matsu-font.txt

# Linux
MATSU_FONT_DIAGNOSTICS=1 matsu 2>&1 | tee matsu-font.txt

# Windows（PowerShell。リリース版はコンソールを持たないので、標準エラーをファイルへ流す）
$env:MATSU_FONT_DIAGNOSTICS = "1"; .\matsu.exe 2> matsu-font.txt
```

## ドキュメント

- [MATSU Editor ヘルプ](https://stofu5678.github.io/matsu_editor/)と、その英語版の [MATSU Editor Help](https://stofu5678.github.io/matsu_editor/en/)（使い方。ブラウザーで読めます。アプリの「ヘルプ目次」も、配布物にヘルプがなければここを開きます。日本語でない画面からは英語版を開きます）
- [開発の計画](docs/roadmap.md)
- [決定事項（ADR）](docs/adr/README.md)
- [表示の文言と翻訳](docs/translation.md)（言葉の表と、言語ごとの形）

## Code signing policy

**今の配布物は、まだ署名していません。** Windows は SignPath Foundation への申請の前、macOS は Apple Developer Program への登録の前で、始める時期は決めていません。この節は、署名の方針です。署名の有無の確かめ方と手順は [docs/release.md の「署名」](docs/release.md#署名) にあります。

### 署名と証明書の提供者

- Windows（予定。SignPath Foundation に受け入れられた場合）: Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org)
- macOS: 当面は署名しません。予定は、個人の Apple Developer Program のアカウントの Developer ID で署名し、Apple の公証を受けることです。署名の証明書には、開発者の名前が出ます
- Linux の配布物には、署名しません

### 役割（Team roles）

- Committers and reviewers: [stofu5678](https://github.com/stofu5678)
- Approvers: [stofu5678](https://github.com/stofu5678)

コードの多くは、stofu5678 の指示で AI エージェントが書きます。変更は、次のようにマージします。署名の依頼は、1 回ごとに stofu5678 本人が承認します。

- AI エージェントが作った PR は、条件を満たせば AI がマージします（[ADR-0019](docs/adr/0019-auto-merge-trial.md)）。条件を満たさないものは stofu5678 がマージします
- ほかの人の変更は、stofu5678 がレビューしてからマージします
- 依存の更新（Dependabot）は、確かめを通したあと、stofu5678 の指示でマージします
- リリースの PR（版の番号、変更履歴、ロックファイルなど）は、人のレビューなしでマージすることがあります（CI が通ったあとの自動マージか、stofu5678 の指示）

### プライバシー（Privacy policy）

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

MATSU Editor には、利用状況の送信、更新の確認、クラッシュの報告の仕組みはありません。インストーラとパッケージも、通信しません。データが外に出る可能性があるのは、次の場合です。

| 場合 | 何が出るか | いつ |
|---|---|---|
| [生成 AI に送る](docs/help/ja/matsu-only/ai-send.md) | 選んだ文字列（選んでいなければ文書全体）と指示が、利用者が登録したコマンドの標準入力に渡ります。送り先は、そのコマンドが決めます。MATSU Editor は AI のツールも API キーも持ちません | 利用者が実行したとき。送る前に確認の窓が出ます。そのまま送る形では、送り先ごとに確認を切ると、窓なしで送ります。指示を書いて送る形では、設定に関係なく、いつも窓が出ます |
| 外部コマンド実行、ワンライナー、[データベースで実行](docs/help/ja/matsu-only/database.md)、[シェルのタブ](docs/help/ja/matsu-only/shell.md) | 利用者が指定したプログラムやシェルに、入力した内容や文書の内容が渡ります。通信するかは、そのプログラムによります | 利用者が実行したとき |
| マクロとプラグイン | マクロやプラグインは、他のプログラムを動かすなどして通信できます | 利用者が実行したとき。有効にしたプラグインや、設定した自動実行のマクロは、ファイルを開く・保存するなどのときに自動で動きます |
| URL やリンクを開く | その URL が、既定のブラウザー（メールアドレスはメールのアプリ）に渡ります | 本文の URL のダブルクリック、プレビューのリンクのクリック、シェルのタブのリンク（開く前に確認します）、「バージョン情報」のリンク、プラグインの「配布元」のボタン |
| オンラインのヘルプ | GitHub Pages のページをブラウザーで開きます。ヘルプの検索では、選んだ文字列かキャレット位置の単語が URL に入ります | 配布物に入っているヘルプに開くページがないときに、ヘルプを開いたとき。ヘルプの検索では、1 ページ版（`search.html`）がないときも含みます |
| 別の PC のファイル | ネットワーク上の場所にあるファイルは、OS を通して読み書きします | 利用者がそのファイルを指定したとき |

プレビューは、URL（`http://` など）や別の PC の名前（`\\server\…`）で書かれた画像を読みません。ファイルのパスで書かれた画像は読むので、文書や画像がネットワークドライブにあるときは、OS を通して読みます。

関係する第三者の方針: オンラインのヘルプは GitHub Pages にあり、訪問者の IP アドレスが記録されます（[GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement)）。利用者が選んだ AI のサービス、データベース、プログラム、マクロ、プラグインには、それぞれの提供元の方針が当たります。

## ライセンス

次のどちらかを選んで利用できます。

- MIT License（[LICENSE-MIT](LICENSE-MIT)）
- Apache License 2.0（[LICENSE-APACHE](LICENSE-APACHE)）

サクラエディタのコードを移植した部分には、そのファイルに元の著作権表示と zlib License を残します。

### サードパーティの著作権表示（Third-party notices）

プログラム（`matsu`、`matsu-script`）には、Rust のクレートや、クレートが同梱する C のソース（MicroPython、mruby、Onigmo、Lua、QuickJS など）、アイコンが入っています。これらのライセンスは、配布物に著作権表示とライセンス本文を添えることを求めています。その写しが [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt) です。プログラムを配布するときは、このファイルをプログラムの隣に置きます。

- 形式はプレーンテキストにしました。どの OS の標準の道具でも開けて、梱包にもそのまま入れられるためです。
- `Cargo.lock` から [cargo-about](https://github.com/EmbarkStudios/cargo-about)（0.9.2）で作る生成物なので、手で直しません。設定は [about.toml](about.toml)（受け入れるライセンスは `deny.toml` と同じ一覧、対象は CI が作る 5 つのターゲット、ライセンスファイルの検出が足りないクレートの補正）、テンプレートは [about.hbs](about.hbs) です。
- 依存を更新したら、次のコマンドで作り直してコミットします。`cargo install --locked cargo-about --version 0.9.2 --features cli` で入れられます。

  ```sh
  cargo about generate --locked --all-features --workspace --fail about.hbs -o THIRD_PARTY_NOTICES.txt
  ```

- このリポジトリ自身のクレートは、リストに載せません（先頭の文で足ります）。新しいクレートを足しても、表示は変わりません。ただし、第三者のコード（C のソースなど）を同梱するクレート（今は `matsu-regex`、`matsu-micropython-sys`、`matsu-mruby-sys`）は載せます。そういうクレートを足すときは、`about.toml` に補正を足し、`about.hbs` に名前を足します。
- 作り直すにはネットワークが要ります（クレートの取得と、パッケージにライセンスファイルがないクレートの補正で、リポジトリからライセンスファイルを取るため）。補正はライセンスファイルのチェックサムを持っていて、ファイルが変わると使われなくなります。
- Linux 版は、OS の FreeType（`libfreetype-dev` など）にリンクします。OS に無いまま Linux でビルドすると、`freetype-sys` が FreeType を同梱してビルドします。同梱の FreeType は FreeType License（FTL）で、この表示には含まれていません。CI の Linux のテストジョブが、同梱ビルドの成果物（`libfreetype2.a`）がないことを確かめます。
- Wayland のプロトコル定義（`wayland-protocols-plasma`、LGPL-2.1-or-later）については、`THIRD_PARTY_NOTICES.txt` に LGPL の本文と事情を載せています（[CLAUDE.md](CLAUDE.md) に判断を記録）。
- CI の `lint` ジョブ（`notices` の段階）が同じコマンドで作り直し、コミット済みのファイルと違えば失敗します。

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
