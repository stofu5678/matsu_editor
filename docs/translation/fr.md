# フランス語（fr）

フランス語の言葉と形の決まり。どの言語にも当てはまる決まりは [表示の文言と翻訳](../translation.md) にある。サクラエディタにフランス語版はないので、文言はすべて MATSU Editor のために書いた。語は、Windows、VS Code、Notepad++ のフランス語で普通のものにする（文言は写さない）。

## 言葉の表

| 日本語 | 英語 | フランス語 | 注 |
|---|---|---|---|
| 共通設定 | Common Settings | Paramètres communs | |
| タイプ別設定、タイプ別設定一覧 | File Type Settings、File Type List | Paramètres du type de fichier、Types de fichiers | 前後で分かる所は type だけでよい |
| 設定（もの） | settings | paramètres | configuration にしない |
| 設定（一番上のメニュー） | Options | Options | |
| ツールバー、ステータスバー、タブバー、ミニマップ | Toolbar、Status Bar、Tab Bar、Minimap | barre d'outils、barre d'état、barre d'onglets、minicarte | |
| アウトプット | Output Window | fenêtre de sortie | 狭い所は Sortie |
| アウトライン解析 | Outline Analysis | Structure | VS Code と同じ語。plan にしない |
| 正規表現 | regex | expression régulière | 狭い所は regex |
| 折り返し、折り返し桁数 | wrap、Wrap Width | retour à la ligne、largeur des lignes | 「改行」の saut de ligne と分ける |
| 改行単位、折り返し単位 | whole lines、wrapped lines | lignes entières、lignes affichées | 省かない |
| 桁 | column | colonne | 狭い所は Col |
| 行番号 | Line Number | numéro de ligne | 狭い所は Ln |
| 番号（一覧の見出し） | No. | N° | |
| 改行、改行コード | line break、line ending | saut de ligne、fin de ligne | |
| 入力改行コード | Input Line Ending | fin de ligne à la saisie | Enter で入る改行 |
| 文字コード、文字コードセット | encoding | encodage | カーソル位置の文字の値だけは code du caractère |
| 選択範囲、矩形選択、矩形貼り付け | selection、box selection、box paste | sélection、sélection rectangulaire、collage rectangulaire | |
| カーソル、キャレット | cursor | curseur | |
| 単語単位、英大文字と小文字を区別 | Match Whole Word、Case Sensitive | Mot entier、Respecter la casse | |
| 前方(↓)、後方(↑) | forward、backward | vers le bas、vers le haut | suivant、précédent は「次」「前」 |
| 対括弧 | matching bracket | parenthèse correspondante | |
| 全角、半角 | full-width、half-width | pleine chasse、demi-chasse | |
| 禁則（行頭、行末） | Cannot start a line、Cannot end a line | interdit en début de ligne、interdit en fin de ligne | |
| 該当行、否該当行、該当部分（Grep） | matched line、non-matching line、matched part | ligne correspondante、ligne non correspondante、partie correspondante | trouvé は、見つかった数に使う |
| ぶら下げ | hang | laisser dépasser | 行の外に出すこと |
| 検索、置換 | find・search、replace | rechercher・recherche、remplacer・remplacement | |
| ブックマーク、該当行マーク | bookmark | signet | |
| タグジャンプ | Tag Jump | saut de tag | ctags の tag。balise は HTML のもの |
| タブ、TAB（文字） | tab、tab | onglet、tabulation | |
| 実行 | run | exécuter | |
| 中断、中止 | stop | arrêter | 日本語の Annuler（取り消し）と分ける |
| 元に戻す、やり直し | undo、redo | annuler、rétablir | |
| キャンセル、取り消し | cancel | annuler | Windows でも「元に戻す」と同じ語 |
| 削除 | delete | supprimer | プラグインの登録を外すときは retirer。effacer は、履歴の全部や欄を空にすること。履歴の 1 つを消すのは supprimer |
| 保存、上書き保存 | save | enregistrer | |
| 上書き | overwrite | écraser、remplacer | 入力のモードは refrappe。ステータスバーは RFP |
| 開き直す、再読み込み（再ロード） | Re-Open、reload | rouvrir、recharger | |
| 控え、一時の控え | copy、temporary copy | copie、copie temporaire | バックアップの設定で作るものは sauvegarde |
| 参照（ボタン） | Browse | Parcourir | |
| 登録（一覧に足す） | register | ajouter | enregistrer は「保存」と読める |
| 登録済み、未登録（マクロ、ワンライナー、生成 AI の送り先） | registered、unregistered | défini、non défini | 番号の枠に中身があるかどうか。枠は emplacement、番号だけのときは numéro |
| 排他制御 | Exclusive | verrouillage | ファイルのロック |
| インデント、逆インデント | indent、unindent | retrait、retrait négatif | VS Code と同じ語 |
| マージ（重複行の削除） | merge | supprimer les lignes répétées | fusionner は行をつなぐことに読める |
| 割り付け（印刷） | layout | pagination | |
| 除外 | exclude | exclure | 「〜以外」は sauf |
| お気に入り | favorites | favoris | |
| キー割り当て | key assignment | raccourcis clavier | |
| 機能、関数名（マクロ） | function、macro function | fonction、fonction de macro | |
| キーマクロ | key macro | macro clavier | |
| 入力補完 | Input Completion | complétion | |
| 候補（入力補完） | candidate | suggestion | タグジャンプの候補は candidat |
| キーワードヘルプ | Keyword Help | aide sur les mots-clés | |
| 強調キーワード | Keyword Highlight | mots-clés colorés | 1 つのまとまりは jeu de mots-clés |
| 辞書、単語ファイル | dictionary、lexicon file | dictionnaire、fichier de mots | |
| 支援 | Support | Assistance | |
| プロファイル | profile | profil | |
| コントロールコード | control code | caractère de contrôle | |
| 段（印刷） | column | colonne | |
| 印刷ページ設定 | Page Setup | Mise en page | |
| 常駐 | resident | résident | |
| 別のマツエディタ | another MATSU Editor | une autre instance de MATSU Editor | 同時に動いているもう 1 つ |
| Shift、Ctrl、Alt | Shift、Ctrl、Alt | Maj、Ctrl、Alt | Shift Out などの制御文字の名前は別 |
| Ins、Del、BkSp、Home、End、PgUp、PgDn、Esc、Enter、Space | Ins、Del、Backspace、Home、End、PgUp、PgDn、Esc、Enter、Space | Insérer、Suppr、Retour arrière、Origine、Fin、Pg. préc、Pg. suiv、Échap、Entrée、Espace | Home は Début にしない |
| 枠（ワンライナー、生成 AI） | slot | emplacement | |
| プラグイン、ジャック | plugin、jack | plugin、point d'accroche | |
| フォルダー、カレントフォルダー、カレントディレクトリ | folder、current folder、Current Directory | dossier、dossier actuel、répertoire courant | 外部コマンドの作業場所だけ répertoire |
| ワンライナー | one-liner | uniligne | 男性名詞 |
| 生成 AI、プロンプト | generative AI、prompt | IA générative、invite | |
| シェル | shell | shell | |
| 秘密、トークン | secret、token | secret、jeton | 「秘密に見える行」は lignes susceptibles de contenir des secrets |
| 送り先 | destination | destination | |
| 指示、ひな形 | instructions、template | instructions、modèle | |
| 結果の置き場所 | place of the result | emplacement du résultat | |
| 配布元 | distribution site | site de distribution | 「信頼できる配布元」は source |
| 有効にする、無効にする | enable、disable | activer、désactiver | |

キーの名前の出典: Microsoft の「キーボード ショートカット」のページ（[Windows](https://support.microsoft.com/fr-fr/accessibility/windows/keyboard-shortcuts-in-windows)、[Word](https://support.microsoft.com/fr-fr/accessibility/word/keyboard-shortcuts-in-word)、[Excel](https://support.microsoft.com/fr-fr/accessibility/excel/keyboard-shortcuts-in-excel)。2026-12-30 に見た）。名前だけを確かめ、文は写していない。Home は Accueil とも書いてあるが、画面の名前と同じ語なので Origine にした。Windows がフランス語のキーボードで返す名前（`GetKeyNameText`）は INS、SUPPR、RET.ARR、ORIGINE、FIN、PG.PREC、PG.SUIV、ECHAP、ENTREE、ESPACE で、Ins のほかは同じ語。

## 形

- ラベル、メニュー、題は、文の頭だけを大文字にする（`Mot entier`。`Mot Entier` にしない）。大文字にもアクセントを付ける（`État`、`À propos`）
- 命令とボタンは不定形（`Enregistrer`、`Tout sélectionner`）。文では vous を使う。「〜してください」は命令形（`Réduisez la plage`）
- `:` `;` `?` `!` の前と、`«` の後ろ、`»` の前には、行を分けない空白 U+00A0 を置く。U+202F は字のない字体があるので使わない。アクセスキーの `(F)` の前には空白を置かない
- 引用符は `« »`。パスや入力した文字を囲む `'` と `[ ]` は残してよい。アポストロフィはまっすぐな `'`
- 文には終わりの点を付ける。ラベルと、日本語に「。」のない短い知らせには付けない。省略の印は `...` で、日本語にあれば付ける
- 括弧の前には空白を置く（アクセスキーを除く）。数と単位の間も空ける（`3 Mo`）。バイトは octet、KB・MB は Ko・Mo、KiB・MiB は Kio・Mio
- 「〜できませんでした」は `Impossible de ...`、`... a échoué`。「見つかりません」は `... introuvable`
- 問いは、何がどうなるかを先に言い、`Voulez-vous ... ?` か `Continuer ?` で終える
- 数で形が変わる文は `{ $count ->` で分ける。0 は `[one]` になる
- 値に入る名前には冠詞を付けない（性が分からない）。`… : { $name }` か `« { $name } »` にする
- 既定の書式（`defaults.ftl`）の日付は `dddd d MMMM yyyy`、時刻は `HH:mm:ss`。曜日と月の名前は小文字
