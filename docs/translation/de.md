# ドイツ語（de）

ドイツ語の言葉と形の決まり。どの言語にも当てはまる決まりは [表示の文言と翻訳](../translation.md) にある。サクラエディタにドイツ語版はないので、文言はすべて MATSU Editor のために書いた。語は、Windows、VS Code、Notepad++ のドイツ語で普通のものにする（文言は写さない）。

## 言葉の表

| 日本語 | 英語 | ドイツ語 | 注 |
|---|---|---|---|
| 共通設定 | Common Settings | Allgemeine Einstellungen | ページの「全般」は Allgemein |
| タイプ別設定、タイプ別設定一覧 | File Type Settings、File Type List | Dateityp-Einstellungen、Dateitypen | 前後で分かる所は Typ だけでよい |
| 設定（もの） | settings | Einstellungen | Konfiguration にしない |
| 設定（一番上のメニュー）、ツール | Options、Tool | Optionen、Extras | |
| ツールバー、ステータスバー、タブバー、ミニマップ | Toolbar、Status Bar、Tab Bar、Minimap | Symbolleiste、Statusleiste、Tab-Leiste、Minimap | |
| アウトプット | Output Window | Ausgabefenster | 狭い所は Ausgabe |
| アウトライン解析 | Outline Analysis | Gliederung | VS Code と同じ語 |
| 正規表現 | regex | regulärer Ausdruck | 狭い所と複合語は Regex |
| 折り返し、折り返し桁数 | wrap、Wrap Width | Umbruch・umbrechen、Umbruchbreite | Zeilenumbruch は「改行」とも読めるので使わない |
| 改行単位、折り返し単位 | whole lines、wrapped lines | ganze Zeilen、Anzeigezeilen | 省かない |
| 桁 | column | Spalte | 狭い所は Sp |
| 行番号 | Line Number | Zeilennummer | 狭い所は Z |
| 番号（一覧の見出し） | No. | Nr. | |
| 改行、改行コード | line break、line ending | Zeilenwechsel、Zeilenende | |
| 改行コードの混在 | mixed line endings | uneinheitliche Zeilenenden | |
| 入力改行コード | Input Line Ending | Zeilenende bei Eingabe | Enter で入る改行 |
| 文字コード、文字コードセット | encoding | Codierung | カーソル位置の文字の値だけは Zeichencode |
| 選択範囲、矩形選択、矩形貼り付け | selection、box selection、box paste | Auswahl、Rechteckauswahl、als Rechteck einfügen | |
| カーソル、キャレット | cursor | Cursor | |
| 単語単位、英大文字と小文字を区別 | Match Whole Word、Case Sensitive | Nur ganze Wörter、Groß-/Kleinschreibung beachten | |
| 前方(↓)、後方(↑) | forward、backward | abwärts、aufwärts | nächste、vorherige は「次」「前」 |
| 対括弧 | matching bracket | zugehörige Klammer | |
| 全角、半角 | full-width、half-width | vollbreit、halbbreit | |
| 禁則（行頭、行末） | Cannot start a line、Cannot end a line | nicht am Zeilenanfang、nicht am Zeilenende | |
| ぶら下げ | hang | überhängen lassen | 行の外に出すこと |
| 該当行、否該当行、該当部分（Grep） | matched line、non-matching line、matched part | Trefferzeile、Zeile ohne Treffer、Trefferstelle | |
| 検索、置換 | find・search、replace | suchen・Suche、ersetzen | |
| ブックマーク、該当行マーク | bookmark | Lesezeichen | |
| タグジャンプ | Tag Jump | Tag-Sprung | ctags の tag |
| 候補（タグジャンプ） | candidate | Sprungziel | |
| タブ、TAB（文字） | tab、tab | Tab、Tabulator | |
| 実行 | run | ausführen | |
| 中断、中止 | stop | abbrechen | 動いている処理をやめること。Windows でも「キャンセル」と同じ語。プラグインを止めておくことは anhalten |
| キャンセル、取り消し | cancel | Abbrechen | |
| 元に戻す、やり直し | undo、redo | rückgängig machen、wiederholen | |
| 削除 | delete | löschen | 一覧から外すだけのとき（プラグイン、ブックマークの解除）は entfernen |
| 保存、上書き保存 | save | speichern | |
| 上書き | overwrite | überschreiben | 入力のモードは Überschreibmodus。ステータスバーは EINF と ÜBER |
| 開き直す、再読み込み（再ロード） | Re-Open、reload | neu öffnen、neu laden | |
| 控え、一時の控え | copy、temporary copy | Kopie、temporäre Kopie | バックアップの設定で作るものは Sicherung |
| 参照（ボタン） | Browse | Durchsuchen | `...` だけのボタンの読み上げは「〜 auswählen」。suchen は検索に聞こえる |
| 右クリックメニュー | right-click menu | Kontextmenü | キーの「右クリック」は Rechtsklick |
| 論理行（タイプ別設定のインデント） | logical line | logische Zeile | |
| DIFF差分表示 | DIFF | Unterschiede mit DIFF anzeigen | ダイアログの題は DIFF-Vergleich |
| 編集中のファイル、テキスト | current file、text | aktuelle Datei、aktueller Text | bearbeitet は「変更した」とも読める |
| 文字コードの変換（SJIS→UTF-8） | SJIS to UTF-8 | SJIS in UTF-8 konvertieren | 矢印は使わない |
| 巨大なファイル | huge file | sehr große Datei | riesig にしない |
| 登録（一覧に足す） | register | hinzufügen | |
| 登録済み、未登録（マクロ、ワンライナー、生成 AI の送り先） | registered、unregistered | definiert、nicht belegt | 一覧の題は Definierte Makros、空いた番号の枠は nicht belegt |
| 枠（ワンライナー、生成 AI） | slot | Platz | 生成 AI の枠は KI-Platz |
| 排他制御 | Exclusive | Dateisperre | |
| インデント、逆インデント | indent、unindent | Einzug・einrücken、ausrücken | |
| マージ（重複行の削除） | merge | doppelte Zeilen löschen | 行をつなぐことに読める語にしない |
| 割り付け（印刷） | layout | Seitenaufteilung | |
| 除外 | exclude | ausschließen | 「〜以外」は außer |
| お気に入り | favorites | Favoriten | |
| キー割り当て | key assignment | Tastenbelegung | |
| 機能、関数名（マクロ） | function、macro function | Funktion、Makrofunktion | |
| キーマクロ、記録 | key macro、record | Tastaturmakro、aufzeichnen | |
| 入力補完、候補 | Input Completion、candidate | Vervollständigung、Vorschlag | |
| キーワードヘルプ | Keyword Help | Schlüsselwort-Hilfe | |
| 強調キーワード | Keyword Highlight | Schlüsselwörter | 1 つのまとまりは Schlüsselwortgruppe、ページの中では Gruppe |
| 辞書、単語ファイル | dictionary、lexicon file | Wörterbuch、Wortliste | |
| 支援 | Support | Unterstützung | |
| カスタムメニュー | Custom Menu | eigenes Menü | benutzerdefiniert は、書式の「カスタム」のような形容だけに使う |
| プロファイル | profile | Profil | 印刷のページ設定の 1 つは Druckprofil |
| コントロールコード | control code | Steuerzeichen | |
| 段（印刷） | column | Spalte | |
| 印刷ページ設定 | Page Setup | Seite einrichten | |
| 常駐 | resident | resident | タスクトレイでは im Infobereich aktiv bleiben |
| 別のマツエディタ | another MATSU Editor | eine andere Instanz von MATSU Editor | 同時に動いているもう 1 つ |
| Shift、Ctrl、Alt | Shift、Ctrl、Alt | Umschalt、Strg、Alt | Shift Out などの制御文字の名前は別 |
| Ins、Del、BkSp、Home、End、PgUp、PgDn、Esc、Enter、Space | Ins、Del、Backspace、Home、End、PgUp、PgDn、Esc、Enter、Space | Einfg、Entf、Rücktaste、Pos1、Ende、Bild-Auf、Bild-Ab、Esc、Eingabe、Leertaste | 文の中では Eingabetaste と書いてよい（Umschalt と Umschalttaste と同じ） |
| プラグイン、ジャック | plugin、jack | Plugin、Einhängepunkt | Plug-in にしない |
| フォルダー、カレントフォルダー、カレントディレクトリ | folder、current folder、Current Directory | Ordner、aktueller Ordner、Arbeitsverzeichnis | |
| ワンライナー | one-liner | Einzeiler | |
| 生成 AI、プロンプト | generative AI、prompt | generative KI、Prompt | 複合語は KI-（KI-Protokoll） |
| シェル | shell | Shell | |
| IME | IME | der IME | 男性（Eingabemethoden-Editor） |
| 上下・左右に分割 | horizontal・vertical split | horizontal・vertikal teilen | 上下が horizontal（英語と同じ） |
| 秘密、トークン | secret、token | vertrauliche Daten、Token | 「秘密に見える行」は Zeilen, die vertrauliche Daten enthalten könnten |
| 送り先 | destination | Sendeziel | Ziel だけだと「AI の目標」とも読める。欄の見出しは Ziel でよい |
| 指示、ひな形 | instructions、template | Anweisungen、Vorlage | |
| 結果の置き場所 | place of the result | Ausgabeort | |
| 配布元 | distribution site | Bezugsquelle | 「信頼できる配布元」は Quelle |
| クライアント（データベース） | client | Clientprogramm | |
| 有効にする、無効にする | enable、disable | aktivieren、deaktivieren | |

キーの名前の出典: Microsoft の「キーボード ショートカット」のページ（[Windows](https://support.microsoft.com/de-de/accessibility/windows/keyboard-shortcuts-in-windows)、[Word](https://support.microsoft.com/de-de/accessibility/word/keyboard-shortcuts-in-word)、[Excel](https://support.microsoft.com/de-de/accessibility/excel/keyboard-shortcuts-in-excel)。2026-12-30 に見た）。名前だけを確かめ、文は写していない。ページは大文字で書いている（`EINFG`、`BILD-AUF`）。Einfügen とも書いてあるが、命令の名前と同じ語なので Einfg にした。Windows がドイツ語のキーボードで返す名前（`GetKeyNameText`）は EINFG、ENTF、RÜCK、POS1、ENDE、BILD-NACH-OBEN、BILD-NACH-UNTEN、ESC、EINGABE、LEER。

## 形

- 命令とボタンは、不定形を最後に置く（`Datei öffnen`、`Alles auswählen`）。ラベルは文の頭と名詞だけを大文字にする
- 文では Sie を使う。「〜してください」は `Geben Sie ... ein`。bitte は付けない
- 引用符は `„…“`。パスや入力した文字を囲む `'` と `[ ]` は残してよい。`:` `;` `?` `!` の前に空白を置かない
- `ẞ` は、出せないフォントがあるので使わない。ß のある語を大文字だけで書かない
- 長い複合語は、狭い所ではハイフンで分けるか（`Schlüsselwort-Hilfe`）、短い語にする。略して点を付けるのは、`Nr.`、`max.`、`Std.` のような普通の形だけ
- 数と `%` の間、`z. B.` の間には、行を分けない空白 U+00A0 を置く。バイトは Byte、KB・MB・KiB・MiB はそのまま
- 文には終わりの点を付ける。ラベルと、日本語に「。」のない短い知らせには付けない。省略の印は `...` で、日本語にあれば付ける
- `:` や括弧の中に入る理由（`{ $reason }`）は、文になっているものは大文字で始める（`Das Portal antwortet nicht`）。数語だけのものは、名詞でなければ小文字のままにする（`kein AppKit-Fenster`、`abgebrochen`）。どちらも終わりの点は付けない
- 1 文字だけを `„ “` で囲まない（macOS で、閉じる引用符だけが次の行に落ちた）。`Modus a`、`Prozentzeichen` のように書く
- 括弧の前には空白を置く（アクセスキーの `(F)` を除く）
- 「〜できませんでした」は `... konnte nicht ... werden`、`... fehlgeschlagen`。「見つかりません」は `... wurde nicht gefunden`
- 問いは、何がどうなるかを先に言い、`Möchten Sie ...?` で終える
- 数で形が変わる文は `{ $count ->` で分ける。`[one]` は 1 だけ。Zeichen のように形の変わらない名詞は分けなくてよい
- 値に入る名前には冠詞を付けない（性が分からない）。`…: { $name }`、`Das Plugin „{ $name }“` のように、性の分かる語を前に置く
- 既定の書式（`defaults.ftl`）の日付は `dddd, d. MMMM yyyy`、時刻は `HH:mm:ss`

## 狭い所

- 設定のページ名は 1 行（176 px）に収める（`Eigene Menüs`、`Schlüsselwörter`）
- メニューとツールバーのページの細いボタンは、日本語と同じ矢印と記号にする
- 一覧の見出しは 1 語にする（`Automatisch`、`Nachfrage`、`Ausgabeort`）
