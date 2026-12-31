# サクラエディタとの違い

MATSU Editor は、サクラエディタの操作感を目指しています。それでも、次のような違いがあります。機能の一覧と、まだ入っていないものは、`docs/sakura-gaps.md`（機能台帳）に記録しています。このページはその要点です。

## 名前と設定

| 項目 | サクラエディタ | MATSU Editor |
|---|---|---|
| 設定ファイル | `sakura.ini` | `matsu.ini`。書式は同じで、置き場所は別です（[設定ファイル matsu.ini](settings-file.md)） |
| 設定の置き場所 | 実行ファイルの隣が基本。`sakura.exe.ini` で利用者ごとの場所にもできる | 既定は OS ごとの決まった場所。プログラムの隣の `matsu.exe.ini`（Windows）・`matsu.app.ini`（macOS）・`matsu.bin.ini`（Linux）で、サクラエディタと同じように、プログラムの隣か利用者ごとの場所かを選べる（[設定ファイル matsu.ini](settings-file.md)） |
| `bIniReadOnly` | `[Other]` の `bIniReadOnly` が 1 のとき、設定ファイルを書かない | 同じに読む（[設定ファイル matsu.ini](settings-file.md)）。1 のとき `matsu.ini` を書かない |
| 新しい文書の改行コード | 設定による | 既定は OS に合わせる（Windows は CRLF、macOS と Linux は LF）。タイプ別設定にあれば、それに従う |

MATSU Editor は、サクラエディタの設定ファイルを読みも書きもしません。サクラエディタと同時に使っても、設定は混ざりません。

## 動きかたの違い

- **1 つのプロセス**: サクラエディタは、ウィンドウごとのプロセスと、常駐するコントロールプロセスで動きます。MATSU Editor は、使う設定ファイル 1 つにつき 1 つのプロセスです。2 回目以降の起動は、動いているプロセスに引数を渡して終わります
- **ダイアログ**: MATSU Editor の自前のダイアログの多くは、モーダルではありません。別のウィンドウとして開き、開いたまま後ろの編集を続けられます。GPUI にモーダルの子ウィンドウがないためです。ただし、バージョン情報と、文字列を 1 行入力するダイアログは、ウィンドウの中に重ねて出します。閉じるまで、後ろの本文にキーは届きません
- **ファイルのダイアログ**: 開く・保存のダイアログは、OS のものを使います。Windows の旧式のダイアログは使えません
- **印刷**: プリンターの選択は、OS の印刷ダイアログに任せます
- **ウィンドウの機能**: Linux では、OS が許さないため、ウィンドウの配置と「常に手前」が使えません

## まだない機能

次の機能は、今の MATSU Editor にないか、一部だけが動きます。

| 機能 | 状況 |
|---|---|
| タスクトレイへの常駐、トレイのショートカットキー | 設定の部品は灰色です。`-NOWIN` は読むだけで何もしません |
| 日本語、英語、簡体字中国語、フランス語、スペイン語、韓国語、ブラジルのポルトガル語、ドイツ語のほかの表示言語 | まだありません。この 8 つは、共通設定の「ウィンドウ」で選べます |
| ダークモード | 設定の部品は灰色です |
| 共通設定のうち、灰色の部品 | 効きません（灰色で表示します） |
| ベストフィット表 | 使いません。変換できない文字は `?` になります |
| コマンドラインの `-GROUP=` `-DEBUGMODE` | 受け付けて無視します。`-DEBUGMODE` は、文書のタイプだけを `output` にします |
| ダイアログのヘルプボタン | 一部のダイアログにありません |

このほか、サクラエディタの機能で、まだ入っていないものが残っています。詳しくは、機能台帳を見てください。

## 作りが違うもの

### 正規表現

サクラエディタは、`bregonig.dll`（中身は Onigmo）を使います。MATSU Editor は、Onigmo を自分の中に組み込んでいます。サクラエディタの正規表現に合わせて作っていますが、細部で違うことがあります。複数行の照合の細部は、サクラエディタとの比較をまだ続けています。

### マクロ

- キーマクロ（`.mac`）は、本体で動かします
- サクラエディタが WSH 経由で動かす VBScript と JScript は、そのままでは動きません。MATSU Editor は、Lua、JavaScript（QuickJS）、Ruby（mruby）、Python（MicroPython）の処理系を同梱しています。利用者が入れた Node.js、Python、Ruby、PHP なども使えます
- JScript で書いたマクロは、`WScript` や `ActiveXObject` を使わない部分なら、JavaScript として動く見込みです
- VBScript のマクロは、別の言語に書き換える必要があります

### プラグイン

プラグインの定義ファイル（`plugin.def`）は、サクラエディタと同じ形で読みます。違いは次のとおりです。

- 「新規プラグインを追加」を押しても、すぐには有効になりません。追加のときに確認の画面が出て、一覧で「有効」にしたときに初めて動きます
- プラグインは、別のプロセスで動きます。スマートインデントのプラグインは、サクラエディタが文字ごとに同期で呼ぶのに対して、MATSU Editor は改行と、プラグインが宣言した文字のときだけ、コマンドのあとに呼びます

### Migemo

インクリメンタルサーチで使えます。ライブラリと辞書は、利用者が置きます（付いていません）。辞書は `utf-8` のものだけです。

### ファイルの関連付け

タイプ別設定一覧で、Windows、Linux、macOS の関連付けを変えられます。Linux は、ファイルの種類（MIME）ごとに、自分用の `mimeapps.list` に書きます。macOS は、アプリが種類を宣言し、種類（UTI）ごとに macOS に既定のアプリを頼みます（外す操作は macOS にないので、外せません）。

## 直したサクラエディタの不具合

サクラエディタの明らかな不具合は、MATSU Editor では正しく動く形にしています。たとえば、次のものです。

- UTF-16 を指定した保存を、サクラエディタが無視してしまう動き
- コードページ 51932 を指定した保存を、サクラエディタ 2.4.2 が無視してしまう動き（Windows が 51932 を使えないコードページと答えるため、保存した文書の文字コードのままになります）。MATSU Editor は 51932（MS-CP51932 の EUC）で保存します。20932（JIS X 0208 と JIS X 0212 の EUC）は、サクラエディタと同じバイトで保存します

## MATSU Editor だけの機能

サクラエディタにない機能があります。シェルのタブ、プレビュー、巨大なファイルの扱い、保存していない文書の自動保存、データベース、エンコードとデコードなどです。それぞれのページは、「MATSU Editor だけの機能」の章にあります。

## 根拠

- ダイアログ: `crates/matsu-ui/src/support/about.rs`、`crates/matsu-ui/src/input_dialog/mod.rs`、`docs/sakura-gaps.md` の「ダイアログとプロパティシート」
- 違いの一覧: `docs/sakura-gaps.md`（「要約」「止まっているもの」と、領域ごとの表）
- 設定の場所と書式: `crates/matsu-config/src/location.rs`、`docs/adr/0010-sakura-compatible-settings.md`
- 1 つのプロセス: `docs/adr/0016-single-instance.md`。サクラエディタ側は `sakura_core/_main/CControlProcess.cpp`
- 改行コードの既定: `docs/adr/0010-sakura-compatible-settings.md` の「影響」
- 正規表現: `docs/adr/0006-regex-engine.md`、`docs/sakura-gaps.md` の「検索と置換、Grep」
- マクロの言語: `docs/adr/0007-macros-and-plugins.md`、`docs/adr/0025-script-languages.md`。サクラエディタ側は `sakura_core/macro/CWSHManager.cpp`
- Migemo: `crates/matsu-ui/src/search/migemo.rs`、`crates/matsu-platform/src/migemo/`
- ファイルの関連付け: `crates/matsu-ui/src/doc_types/list_assoc.rs`、`docs/sakura-gaps.md`
- コマンドライン: `crates/matsu-ui/src/command_line.rs`
- プラグイン: `docs/adr/0026-resident-plugins.md`、`docs/sakura-gaps.md` の「プラグイン」
- サクラエディタの不具合を直したもの: `docs/sakura-gaps.md` の「サクラとの違いのうち、わざと合わせないもの」（`savecode-sjis-crlf-to-cp1200`）、`CLAUDE.md` の判断の型 A
