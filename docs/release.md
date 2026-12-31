# リリース

[ADR-0014](adr/0014-development-process.md) の「バージョン」を実装したもの。仕組みは 3 つのワークフローと 2 つの設定ファイルでできている。

| ファイル | 役割 |
|---|---|
| `.github/workflows/release.yml` | main への push のたびに動く。リリース PR の更新、毎日版の公開、版のリリースへの添付 |
| `.github/workflows/package.yml` | ヘルプを 1 度作り、5 つの対象で `matsu` と `matsu-script` をリリースビルドして、ヘルプと一緒にアーカイブにする（再利用する部品。公開はしない） |
| `.github/workflows/package-check.yml` | リリース関係のファイルを変える PR で、`package.yml`、Windows のインストーラの試験、パッケージマネージャのファイルの検査を動かす（公開しない） |
| `release-please-config.json`・`.release-please-manifest.json` | release-please の設定と、今の版 |

## 毎日版（nightly）

- main に push（PR のマージ）するたびに、5 つの対象のパッケージを作り、プレリリース `nightly` に載せる。「毎日」と呼んでいるが、実際はマージのたび（ADR-0014 のとおり）
- `nightly` は動くタグ。push のたびにタグを新しいコミットに移し、アセットを同じ名前で置き換える。リリースの説明にコミットの SHA と件名を書く
- PR からは何も公開しない
- 同時に 2 つの実行は走らせない（`concurrency`）。新しい push が待ちに入ると、古い待ちは捨てられるので、`nightly` が古いコミットに戻ることはない

### アセットの名前

| 対象 | ファイル名 |
|---|---|
| Windows x64 | `matsu-<版>-windows-x64.zip`、`matsu-<版>-windows-x64-setup.exe`（インストーラ） |
| Windows ARM64 | `matsu-<版>-windows-arm64.zip`、`matsu-<版>-windows-arm64-setup.exe`（インストーラ） |
| macOS ARM64 | `matsu-<版>-macos-arm64.tar.gz`、`matsu-<版>-macos-arm64.dmg` |
| Linux x64 | `matsu-<版>-linux-x64.tar.gz` |
| Linux ARM64 | `matsu-<版>-linux-arm64.tar.gz` |
| Linux x64（パッケージ） | `matsu-<版>-linux-x64.deb`、`matsu-<版>-linux-x64.rpm` |
| Linux ARM64（パッケージ） | `matsu-<版>-linux-arm64.deb`、`matsu-<版>-linux-arm64.rpm` |

`<版>` は、毎日版では `nightly`、版のリリースではタグ（例: `v0.1.0`）。中身は `matsu-<対象>/` のディレクトリで、実行ファイル（`matsu` / `matsu.exe`）、同梱のマクロのエンジンを動かす `matsu-script`（`matsu-script.exe`。`matsu` は自分の隣にあるものを使う）、`LICENSE-MIT`、`LICENSE-APACHE`、`THIRD_PARTY_NOTICES.txt`（プログラムに入っている第三者のコードの著作権表示とライセンス。ライセンスが配布物に添えることを求める）、アイコンの絵（`icons/`。`assets/icons` の SVG・PNG・ICO。ライセンスはコードと同じ）、短い `README.txt` が入る。Linux では、FreeType を同梱してビルドしていないことを確かめる（同梱の FreeType のライセンスは `THIRD_PARTY_NOTICES.txt` に含まれないため。CI のテストと同じ確認）。署名はまだない。

Linux には、tar.gz のほかに `.deb` と `.rpm` を付ける（ADR-0032 の段階 A。`scripts/package-linux.sh`）。`matsu` と `matsu-script` は `/usr/lib/matsu-editor/` に並べ、`/usr/bin/matsu` はそこへのシンボリックリンク（`matsu` は `current_exe`、つまり実体のパスの隣の `matsu-script` を使う）。`.desktop`（`MimeType=` は、既定のタイプ一覧の拡張子のうち、shared-mime-info が定義している標準の MIME の種類だけ。MATSU 独自の種類は、パッケージに入れない: MATSU だけが扱う種類を宣言すると、押さなくても MATSU が既定になる環境があり、ADR-0032 の決定 3 に反する。「このアプリで開く」に出るだけで、既定のアプリは奪わない。`matsu-platform` の試験が、コードの対応表と `packaging/linux/` の `.desktop` が同じであることを確かめる。`.xml` は tar.gz の `install-user.sh --with-mime` が自分用に入れる分で、パッケージには入れない）、AppStream の metainfo、`hicolor` のアイコン、ライセンス類（`/usr/share/doc/matsu-editor/`）も入る。依存する共有ライブラリは、`.deb` は `dpkg-shlibdeps`、`.rpm` は rpm が実行ファイルから求める。インストール・削除のスクリプトは持たず、設定のフォルダー（`~/.config/matsu-editor`）に触れない（既定のアプリにするのは、利用者がタイプ一覧で押したときだけ。`~/.config/mimeapps.list` に書く）。tar.gz には `.desktop`、XML、`install-user.sh` を同梱し、`README.txt` に `./install-user.sh` の使い方を書く（`Exec=` のパスは、空白などを含んでも Desktop Entry の決まりどおりに引用する。CI の `.github/scripts/test-install-user.sh` が確かめる）。`.deb` は作った環境（Ubuntu 24.04）の glibc などを要求するので、それより古い配布版には入らない。CI（`package.yml`）が `.deb` を入れて外し、利用者のファイルが残ることを確かめ、`.rpm` は Fedora のコンテナで同じことを確かめる（`.github/scripts/test-linux-install.sh`）。署名はない。

macOS だけ、実行ファイルを裸で置かず、アプリのバンドル `MATSU Editor.app` に入れる（`scripts/package-mac-app.sh`）。裸の実行ファイルを Finder で開くと Terminal.app が起動して黒い画面が出るため（ユーザーの依頼、2026-10-22）。`matsu` と `matsu-script` は `MATSU Editor.app/Contents/MacOS/` に並べる（`matsu` が自分の隣の `matsu-script` を使うので変わらない）。`.dmg`（ADR-0032 の段階 A。`scripts/package-mac-dmg.sh`）は、ボリューム名「MATSU Editor」で、`MATSU Editor.app` と `/Applications` へのリンクだけを入れる（UDZO。arm64 の macOS ならどれでも読め、他の OS の展開ツールも読める。ULFO は小さいが 10.11 以降だけ）。アプリはアドホック署名のまま、`.dmg` には署名しない。`.dmg` は何もインストールしないので、`~/Library/Application Support/matsu-editor` には触れない。ほかは同じで、`LICENSE-*`、`THIRD_PARTY_NOTICES.txt`、`icons/`、`README.txt`（初回の開き方つき）は `MATSU Editor.app` と同じ階層に置く。`Contents/Info.plist` の識別子は `io.github.stofu5678.matsu-editor`、最低の macOS は 11.0（arm64 が動く最も古い版）、アイコンは `assets/icons` の Mac 用の PNG（`matsu_editor_mac_*.png`）から作った `.icns`。ライセンス類（`LICENSE-*`、`THIRD_PARTY_NOTICES.txt`）は `Contents/Resources/` にも入れる（アプリだけを Applications に移しても、第三者のコードの表示が離れないように）。ターミナルからは `MATSU Editor.app/Contents/MacOS/matsu ファイル` で使える。`matsu.ini` の場所と多重起動の判定は、実行ファイルの場所に依らない（macOS は `~/Library/Application Support/matsu-editor/matsu.ini` だけ）ので変わらない。ファイルの種類の関連づけ（`CFBundleDocumentTypes`）は、テキストとソースコードを「別の選択肢」（`LSHandlerRank` が `Alternate`）として入れた。「このアプリで開く」に出るだけで、既定のアプリは奪わない。Finder から開く処理（`on_open_urls`）は `crates/matsu-ui/src/app.rs` にあるが、バンドルからの動作は Mac で確かめていない。`Info.plist` の開ける種類（`CFBundleDocumentTypes` と、macOS に種類がない拡張子の `UTImportedTypeDeclarations`）は、`packaging/macos/document-types.plist` から入れる（既定のタイプ一覧から試験が作る。ADR-0032 の macOS の追記）。宣言だけで、何も既定にしない。

## パッケージに入れるヘルプ

ADR-0031 のヘルプ（`docs/help/`。日本語の本の下の `en/` に英語の本。ADR-0037）は、`package.yml` の `help` ジョブが Linux で 1 度だけ作り（mdBook と Pagefind は `tools/help/install-tools.sh` の固定の版。`ci.yml` の `help` ジョブも同じ `tools/help/` の 3 つのスクリプトを呼ぶ）、artifact `help-site-<prefix>` にして、各パッケージのジョブが取り出す。名前を `package-*`・`release-*` にしないのは、`release.yml` がその名前の artifact をすべてパッケージとして公開するため。本の中身は OS によらないので、5 つの対象で同じファイルを入れる。置き場所は、本体（`index.html` が一番上にあるフォルダー）を `help` という名前で次のように置く。マツエディタは、この順に `index.html` を探す（`<実行ファイルの場所>/help`、`<実行ファイルの場所>/../Resources/help`、`<実行ファイルの場所>/../share/matsu-editor/help`）。

| パッケージ | 置き場所 |
|---|---|
| Windows の zip・インストーラ | `matsu.exe` の隣の `help\`（インストーラは zip と同じファイルを入れ、アンインストールで消す） |
| macOS の `.app`（tar.gz・`.dmg`） | `MATSU Editor.app/Contents/Resources/help/`（署名の前に入れる）。tar.gz にも `.dmg` にも `.app` の外の `help/` は置かない（隣に実行ファイルがなく、同じものが二重になるため） |
| Linux の tar.gz | 実行ファイルの隣の `help/` |
| Linux の `.deb`・`.rpm` | `/usr/share/matsu-editor/help/`。実行ファイルは `/usr/lib/matsu-editor/` にあり、`../share/...` は `/usr/lib/share/...` になってしまうため、`/usr/lib/matsu-editor/help` から `../../share/matsu-editor/help` へのシンボリックリンクを置く（実行ファイルの隣の `help` として見つかる） |

- 各パッケージのジョブは、`help-site` の `index.html` と `en/index.html` があることを確かめる。macOS は `.app` の署名の確認の前に `Contents/Resources/help/index.html` と `en/index.html` を、Linux は `.deb`・`.rpm` を入れて、`/usr/lib/matsu-editor/help/index.html` と検索の索引があること、外したあとに `/usr/share/matsu-editor` が残らないことを確かめる。Windows のインストーラの試験は、インストール先に `help\index.html` と `help\en\index.html` があることと、アンインストールで `help\` が消えることを確かめる
- 大きさ（ヘルプと各パッケージ）は、ジョブの要約（Step Summary）に出る。ヘルプが約 30 MB を超えると、`help` ジョブが警告を出す

## Windows のインストーラ

[ADR-0032](adr/0032-install.md) の段階 A。zip と同じ中身を、Inno Setup 6.7.4 で `matsu-<対象>-setup.exe` にまとめる（定義は `packaging/windows/matsu.iss`、作る手順は `package.yml` の「Install Inno Setup」「Build the installer」）。署名はまだない。

- 既定は利用者ごと（`%LOCALAPPDATA%\Programs\MATSU Editor`、管理者権限なし）。最初のダイアログで「全利用者」（`Program Files`）も選べる。コマンドラインでは `/CURRENTUSER`・`/ALLUSERS`。静かに入れるには `/VERYSILENT /SUPPRESSMSGBOXES`
- 画面の言語は Windows の表示言語に従う（日本語の Windows では日本語、それ以外は英語。Inno Setup 付属の `Japanese.isl` と、選択肢の日本語の文言を使う。言語を聞くダイアログは出さない。`/LANG=ja`・`/LANG=en` で決められる）
- スタートメニューの項目と、「アプリ」（アンインストール）の項目を作る。`AppId` は固定で、同じ `AppId` の古い版の上に入れると更新になる（x64 と ARM64 も同じ `AppId`）
- 選択肢（`/TASKS="openwith,associatetxt,addtopath"` のように名前でも指定できる）
  - `openwith`（既定でオン）: 「プログラムから開く」の一覧に `matsu.exe` を出す（`Applications\matsu.exe`）
  - `associatetxt`（既定でオフ）: `.txt` を開くプログラムとして登録し、「既定のアプリ」に出す。Windows 10 以降は、既定のプログラムを決められるのは利用者だけ（ハッシュで守られている）ので、`.txt` を奪うことはしない。サクラの拡張子の一覧に合わせるのは、別の PR
  - `addtopath`（既定でオフ）: インストール先のフォルダーを PATH に足す。アンインストールで取り除く
- 利用者のデータには触れない（ADR-0032 の決めたこと 3）。インストール・更新・アンインストールは、`matsu.ini`、`unsaved\`、`plugins.ini`、`databases.ini`、`plugins\`、履歴、設定のフォルダー（`%APPDATA%\matsu-editor`）を作らず、書き換えず、消さない。インストール先にも `matsu.ini` を作らない（作ると持ち運び用の動きに固定されるため）。アンインストールはインストーラが入れたファイルだけを消すので、利用者がインストール先に置いた持ち運び用の `matsu.ini` は残り、そのフォルダーも残る。「設定も消す」という選択肢はない
- `.github/scripts/test-windows-installer.ps1` が、`package-check.yml` の `installer-test`（`windows-2025` と `windows-11-arm`）で、利用者ごとの静かなインストール、更新、アンインストール、選択肢、全利用者を試し、`%APPDATA%\matsu-editor` の `matsu.ini` と `unsaved\x.txt` がハッシュも更新日時も変わらないことを確かめる
- `matsu.exe` と `matsu-script.exe` には版情報（製品名「MATSU Editor」、版、発行元、ライセンス）が入る（`build-support/version.rc`。それぞれの `build.rs` が `Cargo.toml` の版を入れる）。発行元は、`LICENSE-MIT` の著作権者と同じ `stofu5678`

## インストールの方法ごとに触れるもの

ADR-0032 の決めたこと 3 のとおり、どの方法も、利用者のデータ（`matsu.ini`、`unsaved/`、`plugins.ini`、`databases.ini`、`plugins/`、履歴、設定のフォルダー）を作らず、書き換えず、消さない。アンインストールの後も、設定と未保存の文書は残る（消したいときは、利用者が設定のフォルダーを自分で消す）。

| 方法 | 入れるもの | 外すと |
|---|---|---|
| Windows のインストーラ（`-setup.exe`） | インストール先（既定は `%LOCALAPPDATA%\Programs\MATSU Editor`、全利用者は `Program Files`）、スタートメニューの項目、「アプリ」の項目（レジストリの `Uninstall`）。選択で、`Applications\matsu.exe`・`.txt` の登録・PATH | 入れたファイルと上の項目だけを消す。持ち運び用の `matsu.ini` を置いたなら、それとフォルダーは残る |
| Windows の zip | なし（展開するだけ） | フォルダーを消す。持ち運び用の `matsu.ini` もそこにあれば消える |
| macOS の `.dmg` | なし（`MATSU Editor.app` を `Applications` に置くのは利用者） | アプリを捨てる。設定は `~/Library/Application Support/matsu-editor` に残る |
| macOS の tar.gz | なし | 同上 |
| Linux の `.deb`・`.rpm` | `/usr/lib/matsu-editor/`、`/usr/bin/matsu`、`.desktop`、metainfo、アイコン、`/usr/share/doc/matsu-editor/` | パッケージが入れたファイルだけを消す。`~/.config/matsu-editor` は残る |
| Linux の tar.gz | なし | フォルダーを消す |

## パッケージマネージャのファイル

ADR-0032 の決めたこと 5 のとおり、Homebrew・Scoop・winget のファイルは `packaging/` に置くだけで、まだ公開していない。tap・bucket のリポジトリを作ることと、winget-pkgs への最初の PR は、オーナーが行う（段階 B）。

| 方法 | ファイル | 何を使うか |
|---|---|---|
| Homebrew（自分の tap） | `packaging/homebrew/matsu-editor.rb` | `.dmg`（macOS ARM64）。`MATSU Editor.app` を `/Applications` に置き、`matsu` コマンドは、アプリの中の `matsu` を呼ぶ小さなシェルスクリプトとして入れる（`matsu` は自分の実体の隣の `matsu-script` を使うので、アプリの中へのシンボリックリンクにはしない）。アドホック署名なので、`caveats` に隔離属性の外し方を書く。`zap` は書かない（設定を消してしまうため）。`livecheck` は GitHub のリリース |
| Scoop（自分の bucket） | `packaging/scoop/matsu-editor.json` | 持ち運び用の zip（x64・ARM64）。`bin` は `matsu.exe`。`checkver` と `autoupdate` は GitHub のリリース |
| winget | `packaging/winget/stofu5678.MATSUEditor*.yaml`（マニフェスト 1.28.0。バージョン・インストーラ・既定の言語 `en-US`・`ja-JP` の 4 ファイル） | Inno Setup のインストーラ（`InstallerType: inno`）。x64・ARM64 のそれぞれに、利用者ごと（`/CURRENTUSER`）と全利用者（`/ALLUSERS`）。`ProductCode` は `matsu.iss` の `AppId` に `_is1` を付けたもの |

- **Scoop に `persist` を付けない。** Scoop は版ごとのフォルダー（`apps\matsu-editor\<版>`）に展開し、更新で古い版のフォルダーを消す。`matsu.ini` を `persist` すると、インストール先に `matsu.ini` ができて、持ち運び用の動きに固定される（設定の置き場が `%APPDATA%\matsu-editor` からインストール先に移る）。付けなければ、設定は `%APPDATA%\matsu-editor` に置かれ、更新・アンインストールでも残る。代償は、利用者が Scoop のフォルダーに持ち運び用の `matsu.ini` を置くと、更新で消えること（`notes` に書いてある）
- 4 つのファイルとも、版は `0.0.0`、SHA-256 は 0 だけの見本になっている。新しい版のリリースを出したら、`tools/packaging/update-manifests.py <版>` が、リリースのアセットを `gh release download` で取り（読むだけで、何も送らない）、5 つの SHA-256（`.dmg`・zip 2 つ・`-setup.exe` 2 つ）と版、URL を、すべてのファイルに書く。ファイルが想定と違えば、何も書かずに止まる。`--assets-dir` を付けると、ダウンロードの代わりに手元のファイルを使う
- `tools/packaging/check-manifests.py` が、ファイルの構文、winget のスキーマ（Microsoft の `winget-cli` の固定したコミットから取り、SHA-256 を確かめる）、ファイル同士と `matsu.iss` の食い違い（版、`ProductCode`、アセット名）、`zap` と `persist` が無いことを確かめる。CI（`package-check.yml` の `manifests`）が動かす。Homebrew の cask は `ruby -c` で構文だけ確かめる（`brew style` は macOS の実行機に Homebrew を入れる必要があり、軽くないため）
- 段階 B で、tap・bucket に置くとき: Homebrew は `Casks/matsu-editor.rb`、Scoop は `bucket/matsu-editor.json` に、更新したファイルをコピーする。winget は、更新した 4 つのファイルを `manifests/s/stofu5678/MATSUEditor/<版>/` に置いて、`wingetcreate` か手で PR にする

## リリースビルドのプロファイル

`Cargo.toml` の `[profile.release]` は `strip = true`（シンボルを取り除く）だけを指定している。Linux x64 で測った大きさ（表の大きさと時間は Linux x64 だけの値）と、リリースビルド 1 回の時間（`cargo build --release -p matsu -p matsu-script`、依存を含めて全部作り直す。測定中は同じ計算機で他のビルドも動いていたので、時間は目安）は次のとおり。

| 設定 | `matsu` | `matsu-script` | 時間 |
|---|---|---|---|
| 既定 | 74.0 MB | 5.9 MB | 623 秒 |
| `strip = true` | 50.8 MB | 4.6 MB | 675 秒 |
| `strip = "debuginfo"` | 74.0 MB | 5.9 MB | 583 秒 |
| `lto = "thin"` | 75.2 MB | 5.9 MB | 597 秒 |
| `codegen-units = 1` | 56.0 MB | 5.6 MB | 583 秒 |
| `strip` + `lto = "thin"` | 52.1 MB | 4.6 MB | 454 秒 |
| `strip` + `lto = "thin"` + `codegen-units = 1` | 42.4 MB | 4.5 MB | 390 秒 |

- `strip = true` で約 31% 小さくなる。ビルド時間はほぼ変わらない。`strip = "debuginfo"` は、リリースの既定ではデバッグ情報がもともと入っていないので、効かない（大きさが変わるのはシンボル表）
- 代償: Linux では、パニックのバックトレースに関数名が出ず、アドレスだけになる（Windows と macOS の挙動は確かめていない）。パニックのメッセージ（場所と理由）は変わらない。`panic` は `unwind` のまま
- `lto = "thin"` だけでは小さくならない。`codegen-units = 1` を足すと、さらに小さくなる。ただし CI のビルドが長くなる恐れがあるので、今は入れていない（測定では遅くならなかったが、測定の条件がそろっていない）。入れるかどうかは、5 つの対象の CI の時間を見て決める

### シンボル付きのビルド

バックトレースに関数名が要るときは、取り除かずにビルドする。

```sh
CARGO_PROFILE_RELEASE_STRIP=none cargo build --release --locked -p matsu -p matsu-script
```

配布物と同じコミットで作れば、同じコードのシンボル付きが得られる（バイナリのビットまで同じになるとは限らない）。

## 版のリリース

- 版は main のコミットから決める。PR は squash でマージするので、PR のタイトル（Conventional Commits）がコミットになる。`feat` で minor、`fix` で patch を上げる。0.x のあいだは、破壊的変更（`!` や `BREAKING CHANGE`）も minor を上げる。1.0 にする時期は人が決める（1.0 にするときは、`release-please-config.json` の `bump-minor-pre-major` を外し、`Release-As: 1.0.0` を付けたコミットを入れる）
- [release-please](https://github.com/googleapis/release-please) が、前のリリースからのコミットを見て、リリース PR（`chore: release x.y.z`）を作って更新し続ける。PR には `Cargo.toml` の `[workspace.package] version`、`CHANGELOG.md`、`version.txt` の変更が入る
- 版を上げると `Cargo.lock` のワークスペースのクレートの版も変わる（変わらないと `--locked` のビルドが落ちる）ので、同じワークフローが `cargo update --workspace` と `cargo about generate`（`THIRD_PARTY_NOTICES.txt` にも版が載るため）を回して、リリース PR のブランチに足す
- リリース PR をマージすると、release-please がタグ `vX.Y.Z` とリリースを作り、そのコミットから作った 5 つのパッケージを、同じ実行の中でリリースに添付する
- 最初のリリースは、これまでの全コミットを拾うので、`CHANGELOG.md` が長くなる。`initial-version` で `0.1.0` にしてある（指定しないと release-please は最初を 1.0.0 にする。最初のリリース PR の版は、マージの前に確かめる）

### なぜ release-please か

| 候補 | 評価 |
|---|---|
| release-please | Conventional Commits から版・変更履歴・リリース PR を作る。Rust の `Cargo.toml` を `toml` の更新で直せ、crates.io に出さない構成に合う。squash マージと相性が良い。ADR-0014 に名前がある。採用 |
| release-plz | Rust 向けで `Cargo.lock` の更新も自動。ただし crates.io への公開と、クレートごとの版を前提にしていて、ワークスペース全体で 1 つの版（`version.workspace`）を持つこの構成には合わせにくい |
| cargo-release・自作のスクリプト | リリース PR とマージの自動化を自分で作ることになる |

release-please の Rust 向けの種類（`rust`）は、クレートごとの `Cargo.toml` の `version` を書き換える。このワークスペースは版を 1 か所（`[workspace.package]`）に持つので、種類は `simple` にして、`Cargo.toml` の 1 か所だけを `toml` の更新で直している。`Cargo.lock` は上のとおりワークフローで直す。

## 人が設定すること

**リリース PR を自動でマージするには、次の設定が要る。** 設定しなくても、リリース PR を人が手でマージすれば動く。

`GITHUB_TOKEN` で作った PR では、ワークフロー（CI）が動かない。main は CI が通らないとマージできないので、リリース PR は止まる。次のどちらかで、CI が動くトークンを用意する。

1. GitHub App（おすすめ）: App を作り、リポジトリに入れる。権限は Contents（Read & write）、Pull requests（Read & write）。App の ID と秘密鍵を secrets に入れ、`actions/create-github-app-token` でトークンを作る形に `release.yml` を直す
2. 細かい権限を指定した個人用トークン（fine-grained PAT）: このリポジトリだけ、Contents と Pull requests の Read & write

どちらでも、できたトークンを secret `RELEASE_PLEASE_TOKEN` に入れると、`release.yml` が自動で使う（`GITHUB_TOKEN` より優先する）。このとき `release.yml` は、リリース PR に `gh pr merge --auto --squash` を付ける。そのために次も要る。

- リポジトリの設定で「Allow auto-merge」を有効にする
- main のブランチ保護で、必須のチェック（CI の各ジョブ）を指定してある（`--auto` はチェックが通るまで待つ）

このリポジトリの設定や secrets は、AI は変えない。

## 手でリリースするとき

自動化が壊れたとき、または急ぐとき。

1. 版を決める。`Cargo.toml` の `[workspace.package] version` を直し、`.release-please-manifest.json` の版も同じにして、`cargo update --workspace` で `Cargo.lock` を直し、PR にして main にマージする
2. 「Actions」の「Release」を見て、そのコミットのパッケージ（artifact `package-*`）を取る
3. タグとリリースを作る

   ```sh
   gh release create vX.Y.Z --target <SHA> --title vX.Y.Z --generate-notes
   gh release upload vX.Y.Z matsu-vX.Y.Z-*.zip matsu-vX.Y.Z-*.tar.gz matsu-vX.Y.Z-*.dmg matsu-vX.Y.Z-*.deb matsu-vX.Y.Z-*.rpm
   ```

   ファイル名は上の表のとおり（artifact の中の名前は `matsu-<対象>.zip` / `.tar.gz` / `.dmg` / `.deb` / `.rpm` なので、`matsu-vX.Y.Z-<対象>` に付け替える）
4. release-please が混乱したら、`.release-please-manifest.json` を最後のリリースの版に合わせる

毎日版だけが壊れたときは、`nightly` のリリースを消してから main に push し直すと作り直される。

## Windows の C の実行時ライブラリ

Windows 版の `matsu.exe` と `matsu-script.exe` には、C の実行時ライブラリ（MSVC の CRT と Universal CRT）を組み込む（静的リンク）。Visual C++ 再頒布可能パッケージ（`VCRUNTIME140.dll`）が入っていない Windows でも、そのまま起動できるようにするため（2026-10-21 にユーザーが判断）。

- 何も入れていない Windows（Windows サンドボックス）で、動的リンクの版が「VCRUNTIME140.dll が見つからない」で起動しなかったことがきっかけ
- 指定は `.cargo/config.toml` の `target-feature=+crt-static`。手元のビルドと `package.yml` のビルドに効く
- 環境変数の `RUSTFLAGS` は `.cargo/config.toml` の指定を置き換える。`ci.yml` と `e2e.yml` は `RUSTFLAGS` を使うので、テスト用のビルドは DLL を使ったままになる
- `package.yml` は、macOS では `MATSU Editor.app` の `Info.plist`（`plutil -lint`、識別子、実行ファイル）、`matsu-script`、`.icns` があることと、署名が壊れていないこと（`codesign --verify --deep --strict`）を確かめる。続けて `.dmg` を作り、読み取り専用でマウントして（`scripts/check-mac-dmg.sh`）、アプリ（署名が通る）と `/Applications` へのリンクがあることを確かめて外す。`package-check.yml` は `scripts/package-mac-app.sh` と `assets/icons/` の変更でも動く
- `package.yml` は、配る `matsu.exe` と `matsu-script.exe` が C の実行時ライブラリの DLL を読み込んでいないことを確かめる（`.github/scripts/pe_imports.py`）

## 署名

配布物にはまだ署名していない。macOS のバンドルに、アドホック署名（`codesign -s -`）を付けているだけである（Developer ID も公証もない）。そのため、macOS では「開発元を確認できない」、Windows では SmartScreen の警告が出る。

2026-11-29 にユーザーが、Windows は SignPath Foundation だけを使うと決めた。macOS は、2026-12-29 にユーザーが、個人の Apple Developer Program のアカウントで署名する予定と決めた。始める時期は決めていない。SignPath への申請も Apple への登録もユーザーが行い、今はどちらも始めない。公開する方針は [README の「Code signing policy」](../README.md#code-signing-policy)。**この章の CI の部分は、これから作る予定で、まだワークフローにない**（別の PR）。SignPath と Apple などの条件は、下の「出典」のページによる。

### 人が 1 回だけすること

#### SignPath Foundation（Windows）

1. GitHub と SignPath の両方で、多要素認証を使う
2. <https://signpath.org/apply> から申請する。条件は <https://signpath.org/terms>。受け入れるかは SignPath の判断で、異議の仕組みはない
3. 受け入れられたら、SignPath で次を設定する
   - GitHub.com を Trusted Build System としてプロジェクトに結び、SignPath の GitHub App をリポジトリに入れる
   - 署名の方針（signing policy）: 承認を必須にし、承認者を自分にする。origin verification を有効にし、ブランチを `main` に限る
   - artifact configuration: 署名するファイルを指定し、製品名を `MATSU Editor`、版をその版に固定する
   - 署名の依頼を出すだけの CI 用のユーザーを作り、API トークンを発行する
4. 下の secret と variable を登録する

#### Apple Developer Program（macOS。始める時期は未定）

個人で登録するのに要るもの（Apple の登録ページ）:

- 二要素認証を有効にした Apple アカウントと、住んでいる地域の成人年齢であること
- 本名（別名や会社名を入れると、承認が遅れる）、メール、電話番号、住所（私書箱は不可）
- 年会費 99 USD（地域の通貨で表示される）

Apple の登録ページは、App Store の販売者名が本名になると説明している。Developer ID の証明書にも開発者の名前が入り、署名した配布物から読める見込み（証明書では確かめていない）。

始めるときの手順:

1. <https://developer.apple.com/programs/enroll/> から個人で入る
2. Developer ID Application の証明書を作る。作れるのは Account Holder だけ。Mac の「キーチェーンアクセス」で証明書署名要求（CSR）を作り、Apple の「Certificates, Identifiers & Profiles」にアップロードする。できた証明書を秘密鍵ごと `.p12` に書き出し、パスワードを付ける
3. App Store Connect の「Users and Access」→「Integrations」で、**Team** の API キーを作る（下の CI は、Issuer ID の要る Team のキーを使う）。秘密鍵（`.p8`）は 1 回しかダウンロードできない。ロールは、公証ができるいちばん弱いものにする（Developer で足りる見込みだが、確かめていない）
4. 下の secret と variable を登録する。`.p12` は `base64 -i 証明書.p12` の出力を入れる。登録したら、手元の `.p12` と `.p8` は、リポジトリの外の安全な場所に移す

##### 代わりの道（予定ではない）

組織のアカウントで署名することもできる。組織の登録には、法人であること（屋号は不可）と契約する権限、D-U-N-S 番号、組織のドメインのメールと公開している Web サイトが要る。非営利団体などは、アプリで何も売らず、個人や一人の事業でなければ、年会費の免除を申請できる。その場合は、署名に組織の名前が出る。

- 日本の NPO法人: 設立には、社員 10 人以上を含む書類での[所轄庁の認証](https://www.npo-homepage.go.jp/about/npo-kisochishiki/ninshouseido)と登記が要る。NPO法人が年会費の免除の対象になるかは、確かめていない
- オープンソースの受け皿の団体（fiscal host）。例: [Software in the Public Interest](https://www.spi-inc.org/projects/associated-project-howto/)（参加は無料で、理事会が受け入れを判断する）。Apple の開発者アカウントを持てるかは、[サービスの説明](https://www.spi-inc.org/projects/services/)に書かれていない
- ほかの組織のアカウント: その組織が、MATSU を自分の名前で署名することを引き受ける場合

#### 登録する secret と variable

GitHub の「Settings」→「Environments」で、environment `release-signing` を作る。Required reviewers に自分を入れ、デプロイできるブランチを `main` だけにする。secret は、リポジトリ全体ではなく、この environment に登録する（名前は案。CI の PR で使う）。

| 名前 | 種類 | 中身 |
|---|---|---|
| `SIGNPATH_API_TOKEN` | secret | 署名の依頼を出すユーザーのトークン |
| `APPLE_CERTIFICATE_P12_BASE64` | secret | Developer ID Application の証明書と秘密鍵（`.p12` を base64 にしたもの） |
| `APPLE_CERTIFICATE_PASSWORD` | secret | `.p12` のパスワード |
| `APPLE_API_KEY_P8` | secret | App Store Connect の API キー（`.p8` の中身） |
| `APPLE_API_KEY_ID` | secret | そのキーの ID |
| `APPLE_API_ISSUER_ID` | secret | 発行者 ID |
| `SIGNPATH_ORGANIZATION_ID` | variable | SignPath の組織の ID |
| `SIGNPATH_PROJECT_SLUG` | variable | プロジェクトの slug |
| `SIGNPATH_SIGNING_POLICY_SLUG` | variable | 署名の方針の slug |
| `APPLE_TEAM_ID` | variable | チーム ID |

variable は、ジョブを動かすかを先に決めるのに使うので、リポジトリの variable にする。`MATSU_` で始まる名前は使わない（ADR-0028）。

### リリースごとに CI がすること（予定）

署名するのは版のリリースだけで、毎日版（nightly）は署名しない。macOS の行は、Apple に登録して secret を入れるまで動かない。SignPath は署名のたびに人の承認が要る。macOS も、秘密を使う回数を減らすために版だけにする。

| 順 | ジョブ | 実行機 | すること |
|---|---|---|---|
| 1 | `package-release` | GitHub の実行機だけ（macOS も自前の VM を使わない） | 今と同じビルドとパッケージ。SignPath の origin verification のため、ビルドのキャッシュは使わない |
| 2 | Windows のプログラムの署名 | GitHub の実行機 | 未署名の `matsu.exe`・`matsu-script.exe`（x64・ARM64）とアンインストーラを artifact にして、SignPath に依頼する。**人が SignPath で承認する** |
| 3 | Windows の詰め直し | `windows-2025` | 署名済みのファイルで、zip と `-setup.exe` を作り直す |
| 4 | インストーラの署名 | GitHub の実行機 | `-setup.exe` を SignPath に依頼する。**人が承認する**（2 回目） |
| 5 | macOS の署名と公証 | `macos-15` | 一時的なキーチェーンに `.p12` を取り込む。`.app` を内側から署名する（`matsu-script`、`matsu`、`.app` の順。`--options runtime --timestamp`）。`.app` を公証して staple し、tar.gz と `.dmg` を作る。`.dmg` を署名して公証し、staple する。終わったらキーチェーンと `.p8` を消す |
| 6 | `release` | `ubuntu-24.04` | 署名の確認をしてから、リリースに添付する |

- secret を読むジョブ（2・4・5）は、environment `release-signing` を使う。GitHub で人が承認するまで secret を読めない
- 人の操作は、版のリリースごとに、SignPath の承認 2 回と、GitHub の environment の承認（ジョブが順に待つので、Windows だけなら 2 回、macOS も署名するなら最大 3 回）になる
- `package.yml` は PR でも動く（`package-check.yml`）ので、署名のジョブは `release.yml` の側に置き、PR からは secret を読めないようにする
- Linux の配布物は変えない

CI の PR で決める、または実機で確かめること:

- `matsu-script.exe` には版情報がない。SignPath は、署名する全ファイルに製品名と版を求めるので、足す
- アンインストーラは、Inno Setup の `SignedUninstaller`（`SignTool` を指定しないとき、1 回目のコンパイルでアンインストーラを書き出し、署名してから 2 回目で埋め込む）を使う。アンインストーラの版情報が SignPath の制限に通るかは、確かめていない
- 承認を待つ間、`release.yml` の `concurrency` が次の実行（nightly）を止めないようにする。`signpath/github-action-submit-signing-request` の待ち時間（既定 600 秒）と `timeout-minutes` も、承認の時間に合わせる
- SignPath は、OSS では署名の依頼までの全ジョブが GitHub の実行機で動くことを求める
- Hardened Runtime を有効にした版で、シェルのタブ、外部コマンド、AppleScript のマクロ、プラグインが動くか。エンタイトルメントは空から始め、要るものだけ足す（Apple Events などが要る可能性がある。確かめていない）
- ダウンロードのページ（リリースの説明）にも「Code signing policy」へのリンクを載せる

### 何も登録していないとき

署名のジョブは飛ばし、配布物は今と同じ（未署名。macOS はアドホック署名）になる。Windows と macOS は別々に判定するので、片方だけでも始められる。登録したあとに署名が失敗したときの扱いは、CI の PR で決める（案: そのリリースには未署名のファイルを添付せず、直してから失敗したジョブをやり直す）。

### 秘密をどこで使うか

| 署名する場所 | その場所が持つ秘密 | 手元の PC との関係 |
|---|---|---|
| Windows: SignPath のサービス | 証明書の秘密鍵は SignPath の HSM の中にあり、こちらには渡らない。GitHub の実行機が持つのは API トークンだけ | 手元の PC には何も置かない |
| macOS: GitHub の `macos-15` | `.p12`、そのパスワード、API キー。ジョブの間だけで、実行機は使い捨て | 手元の PC には渡らない |
| macOS: ユーザーの Mac の VM | 同じものがすべて VM に渡る | 秘密が手元の Mac の上に来る。VM は、このリポジトリの PR と main のコードをビルドする実行機でもある（ADR-0027） |

GitHub の文書は、自前の実行機は environment を使っても隔離されないので、environment の secret もリポジトリの secret と同じ注意で扱うように、と書いている。案は、macOS も GitHub の実行機で署名し、署名する版は macOS のビルドも GitHub の実行機で行うこと（手元の VM で作ったバイナリに署名しないため）。

このリポジトリで作業する AI エージェントは、ユーザーの `gh` の認証を使うことがある。environment の承認と SignPath の承認は、AI には任せない（SignPath の承認は、多要素認証のある Web の画面で行う）。

### 署名されていない macOS 版の開き方

今の macOS では、署名と公証のないアプリは、右クリックの「開く」では開けない（macOS Sequoia から）。次のようにする。

1. `MATSU Editor.app` を `Applications` に置いて、開こうとする。警告が出るので閉じる
2. アップルメニューの「システム設定」を開き、サイドバーの「プライバシーとセキュリティ」を選んで、「セキュリティ」まで下にスクロールする
3. 「このまま開く」（英語では Open Anyway）を押す。このボタンは、開こうとしてから約 1 時間だけ出る
4. ログインパスワードを入れて「OK」を押す

一度この操作をすると、次からはダブルクリックで開ける。アプリが「壊れている」と出るなど、この方法で開けないときは、ターミナルで `xattr -dr com.apple.quarantine "/Applications/MATSU Editor.app"` を実行して、隔離属性を外す。どちらも OS の保護を外す操作なので、このリポジトリのリリースから取ったファイルだけにする。

Homebrew の公式の cask は、利用者が回避せずに Gatekeeper の検査を通ることを求める。そのため、署名するまで MATSU は公式の cask に入れられない（`packaging/homebrew/` は自分の tap 用）。

### 署名の確かめ方

署名を始める前の版は、Windows では `NotSigned` と出る。macOS では、アプリは `Signature=adhoc` と出て、`.dmg` は署名がないと出る（`code object is not signed at all`）。どちらも、壊れているのではない。

Windows（PowerShell）。`Status` が `Valid` で、署名者が SignPath Foundation であること。この証明書は SignPath Foundation のほかのプロジェクトと共通なので、ファイルをこのリポジトリの[リリース](https://github.com/stofu5678/matsu_editor/releases)から取ったことも確かめる:

```powershell
Get-AuthenticodeSignature .\matsu-<版>-windows-x64-setup.exe | Format-List Status, SignerCertificate, TimeStamperCertificate
# Windows SDK があれば
signtool verify /pa /v .\matsu-<版>-windows-x64-setup.exe
```

macOS。`spctl` が `accepted` と出るだけでは、誰かの Developer ID で署名されて公証されたことしか分からない。アプリと `.dmg` の両方で、`codesign -dv` の出力の `TeamIdentifier` と `Authority`（証明書の名前）が、次の MATSU のものと同じことを確かめる。

- チーム ID: （未定。Apple に登録したらここに書く）
- 証明書の名前: `Developer ID Application: （未定）`（証明書の表記のとおりに書く）

```sh
codesign --verify --deep --strict --verbose=2 "/Applications/MATSU Editor.app"
codesign -dv --verbose=4 "/Applications/MATSU Editor.app"
codesign -dv --verbose=4 matsu-<版>-macos-arm64.dmg
spctl --assess --type execute -vv "/Applications/MATSU Editor.app"
spctl --assess --type open --context context:primary-signature -vv matsu-<版>-macos-arm64.dmg
xcrun stapler validate matsu-<版>-macos-arm64.dmg
```

### 出典（SignPath、証明書、API キー、公証、GitHub、Inno Setup は 2026-12-28、それ以外は 2026-12-29 に読んだ）

- Apple の個人の登録: <https://developer.apple.com/programs/enroll/>、<https://developer.apple.com/help/account/membership/program-enrollment>
- SignPath Foundation の条件: <https://signpath.org/terms>
- SignPath の GitHub との連携: <https://docs.signpath.io/trusted-build-systems/github>
- origin verification: <https://docs.signpath.io/origin-verification>
- 承認の設定: <https://docs.signpath.io/projects>
- 年会費の免除: <https://developer.apple.com/help/account/membership/fee-waivers/>
- NPO法人の認証制度: <https://www.npo-homepage.go.jp/about/npo-kisochishiki/ninshouseido>
- SPI の参加の手順とサービス: <https://www.spi-inc.org/projects/associated-project-howto/>、<https://www.spi-inc.org/projects/services/>
- 署名のないアプリの開き方: <https://support.apple.com/guide/mac-help/mh40616/mac>
- Sequoia で右クリックの「開く」が効かなくなったこと: <https://developer.apple.com/news/?id=saqachfa>
- Homebrew の cask の条件: <https://docs.brew.sh/FAQ>
- Developer ID の証明書: <https://developer.apple.com/help/account/certificates/create-developer-id-certificates>
- 証明書署名要求: <https://developer.apple.com/help/account/certificates/create-a-certificate-signing-request>
- API キー: <https://developer.apple.com/documentation/appstoreconnectapi/creating-api-keys-for-app-store-connect-api>
- 公証: <https://developer.apple.com/documentation/security/customizing-the-notarization-workflow>
- GitHub の environment: <https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments>
- Inno Setup の `SignedUninstaller`: <https://jrsoftware.org/ishelp/topic_setup_signeduninstaller.htm>

## 費用

- `package.yml` は 5 つの対象でリリースビルドする。`Swatinem/rust-cache` の `shared-key: release` で、リリースビルドのキャッシュを `ci.yml` のテスト用とは分けている
- パッケージは main の push のたびに作るので、マージが続くと実行時間が増える。`concurrency` で待ちは 1 つに絞っている。足りなければ、毎日 1 回（`schedule`）に変える案がある
