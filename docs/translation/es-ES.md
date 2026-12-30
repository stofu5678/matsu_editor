# スペイン語（es-ES）

スペイン語の言葉と形の決まり。スペインのスペイン語で書く。どの言語にも当てはまる決まりは [表示の文言と翻訳](../translation.md) にある。サクラエディタにスペイン語版はないので、文言はすべて MATSU Editor のために書いた。語は、Windows、VS Code、Notepad++ のスペイン語で普通のものにする（文言は写さない）。

## 言葉の表

| 日本語 | 英語 | スペイン語 | 注 |
|---|---|---|---|
| 共通設定 | Common Settings | Configuración común | |
| タイプ別設定、タイプ別設定一覧 | File Type Settings、File Type List | Configuración del tipo de archivo、Tipos de archivo | 前後で分かる所は tipo だけでよい |
| 設定（もの） | settings | configuración | 単数。ajustes にしない |
| 設定（一番上のメニュー） | Options | Opciones | |
| ツールバー、ステータスバー、タブバー、ミニマップ | Toolbar、Status Bar、Tab Bar、Minimap | barra de herramientas、barra de estado、barra de pestañas、minimapa | |
| アウトプット | Output Window | ventana de salida | 狭い所は Salida |
| アウトライン解析 | Outline Analysis | Esquema | VS Code と同じ語 |
| 正規表現 | regex | expresión regular | 狭い所は regex |
| 折り返し、折り返し桁数 | wrap、Wrap Width | ajuste de línea、ancho de línea | 「改行」の salto de línea と分ける |
| 改行単位、折り返し単位 | whole lines、wrapped lines | líneas completas、líneas visuales | 省かない |
| 桁 | column | columna | 狭い所は Col |
| 行番号 | Line Number | número de línea | 狭い所は N.º de línea、Ln |
| 番号（一覧の見出し） | No. | N.º | |
| 改行、改行コード | line break、line ending | salto de línea、fin de línea | |
| 入力改行コード | Input Line Ending | fin de línea al escribir | Enter で入る改行 |
| 文字コード、文字コードセット | encoding | codificación | カーソル位置の文字の値だけは código del carácter |
| 選択範囲、矩形選択、矩形貼り付け | selection、box selection、box paste | selección、selección rectangular、pegado rectangular | |
| カーソル、キャレット | cursor | cursor | |
| 単語単位、英大文字と小文字を区別 | Match Whole Word、Case Sensitive | Solo palabras completas、Distinguir mayúsculas | |
| 前方(↓)、後方(↑) | forward、backward | hacia abajo、hacia arriba | siguiente、anterior は「次」「前」 |
| 対括弧 | matching bracket | paréntesis correspondiente | |
| 全角、半角 | full-width、half-width | ancho completo、medio ancho | |
| 禁則（行頭、行末） | Cannot start a line、Cannot end a line | no permitido al principio de línea、no permitido al final de línea | |
| 該当行、否該当行、該当部分（Grep） | matched line、non-matching line、matched part | línea coincidente、línea no coincidente、parte coincidente | |
| ぶら下げ | hang | dejar sobresalir | 行の外に出すこと |
| 検索、置換 | find・search、replace | buscar・búsqueda、reemplazar・reemplazo | |
| ブックマーク、該当行マーク | bookmark | marcador | 検索マークは resaltado、Grep の印などの marca と分ける |
| タグジャンプ | Tag Jump | salto a tag | ctags の tag。etiqueta は HTML のもの |
| タブ、TAB（文字） | tab、tab | pestaña、tabulación | |
| 実行 | run | ejecutar | |
| 中断、中止 | stop | detener | 取り消しの cancelar と分ける |
| 元に戻す、やり直し | undo、redo | deshacer、rehacer | |
| キャンセル、取り消し | cancel | cancelar | |
| 削除 | delete | eliminar | プラグインの登録を外すときは quitar。borrar は、履歴の全部や欄を空にすること。履歴の 1 つを消すのは eliminar |
| 保存、上書き保存 | save | guardar | |
| 上書き | overwrite | sobrescribir | 入力のモードは sobrescritura。ステータスバーは SOB |
| 開き直す、再読み込み（再ロード） | Re-Open、reload | volver a abrir、recargar | |
| 控え、一時の控え | copy、temporary copy | copia、copia temporal | バックアップの設定で作るものは copia de seguridad |
| 参照（ボタン） | Browse | Examinar | |
| 登録（一覧に足す） | register | añadir | registrar にしない |
| 登録済み、未登録（マクロ、ワンライナー、生成 AI の送り先） | registered、unregistered | definido、no definido | 番号の枠に中身があるかどうか。前の名詞に合わない所は sin definir |
| 排他制御 | Exclusive | bloqueo | ファイルのロック |
| インデント、逆インデント | indent、unindent | sangría、reducir sangría | |
| マージ（重複行の削除） | merge | eliminar las líneas repetidas | combinar は行をつなぐことに読める |
| 割り付け（印刷） | layout | maquetación | |
| 無視する | ignore | ignorar | 読み飛ばして残りだけを扱ったときは omitir。pasar por alto にしない |
| 上下に分割、左右に分割 | split | dividir la ventana (arriba y abajo)、(izquierda y derecha) | horizontal、vertical は、線の向きか並ぶ向きか分からない |
| 除外 | exclude | excluir | 「〜以外」は salvo |
| お気に入り | favorites | favoritos | |
| キー割り当て | key assignment | atajos de teclado | |
| 機能、関数名（マクロ） | function、macro function | función、función de macro | |
| キーマクロ | key macro | macro de teclado | macro は女性名詞 |
| 入力補完 | Input Completion | autocompletado | |
| 候補（入力補完） | candidate | sugerencia | タグジャンプの候補は candidato |
| キーワードヘルプ | Keyword Help | ayuda de palabras clave | |
| 強調キーワード | Keyword Highlight | palabras clave resaltadas | 1 つのまとまりは conjunto de palabras clave |
| 辞書、単語ファイル | dictionary、lexicon file | diccionario、archivo de palabras | |
| 支援 | Support | Asistencia | |
| プロファイル | profile | perfil | |
| コントロールコード | control code | carácter de control | |
| 段（印刷） | column | columna | |
| 印刷ページ設定 | Page Setup | Configurar página | |
| 常駐 | resident | residente | |
| 別のマツエディタ | another MATSU Editor | otra instancia de MATSU Editor | 同時に動いているもう 1 つ |
| Shift、Ctrl、Alt | Shift、Ctrl、Alt | Mayús、Ctrl、Alt | macOS の Option は Opción。Shift Out などの制御文字の名前は別 |
| Ins、Del、BkSp、Home、End、PgUp、PgDn、Esc、Enter、Space | Ins、Del、Backspace、Home、End、PgUp、PgDn、Esc、Enter、Space | Insert、Supr、Retroceso、Inicio、Fin、Re Pág、Av Pág、Esc、Entrar、Barra espaciadora | Enter は Intro にしない |
| 枠（ワンライナー、生成 AI） | slot | posición | 番号の付いた置き場所 |
| プラグイン、ジャック | plugin、jack | plugin、punto de extensión | 複数形は plugins |
| フォルダー、カレントフォルダー、カレントディレクトリ | folder、current folder、Current Directory | carpeta、carpeta actual、directorio actual | 外部コマンドの作業場所だけ directorio |
| ワンライナー | one-liner | comando de una línea | |
| 生成 AI、プロンプト | generative AI、prompt | IA generativa、prompt | |
| シェル | shell | shell | 男性名詞（el shell） |
| 秘密、トークン | secret、token | secreto、token | 「秘密に見える行」は líneas que podrían contener secretos |
| 送り先 | destination | destino | |
| 指示、ひな形 | instructions、template | instrucciones、plantilla | |
| 結果の置き場所 | place of the result | ubicación del resultado | 狭い所は Ubicación |
| 配布元 | distribution site | sitio de distribución | 「信頼できる配布元」は origen |
| 常に手前に表示 | Always on Top | mostrar siempre en primer plano | |
| 有効にする、無効にする | enable、disable | activar、desactivar | |

キーの名前の出典: Microsoft の「キーボード ショートカット」のページ（[Windows](https://support.microsoft.com/es-es/accessibility/windows/keyboard-shortcuts-in-windows)、[Word](https://support.microsoft.com/es-es/accessibility/word/keyboard-shortcuts-in-word)、[Excel](https://support.microsoft.com/es-es/accessibility/excel/keyboard-shortcuts-in-excel)。2026-12-30 に見た）。名前だけを確かめ、文は写していない。Ins は Insertar とも書いてあるが、命令の名前と同じ語なので Insert にした。Windows がスペイン語のキーボードで返す名前（`GetKeyNameText`）も同じ語（INSERT、SUPR、RETROCESO、INICIO、FIN、RE PAG、AV PAG、ESC、ENTRAR、BARRA ESPACIADORA）。

## 形

- ラベル、メニュー、題は、文の頭だけを大文字にする（`Palabra completa`。`Palabra Completa` にしない）。大文字にもアクセントを付ける（`Última`、`Índice`）
- 命令とボタンは不定形（`Guardar`、`Seleccionar todo`）。文では usted を使い、「〜してください」は usted の命令形（`Reduzca el intervalo`）。tú の形（`Reduce`、`Haz`）にしない
- スペインの語を使う: `archivo`（fichero を混ぜない）、`ordenador`、`ratón`、`Examinar`。ボタンは `hacer clic en`、キーは `pulsar`
- 問いと感嘆は、始まりにも印を付ける（`¿…?`、`¡…!`）。`:` `;` `?` `!` の前に空白を置かない
- 引用符は `« »` で、内側に空白を置かない。パスや入力した文字を囲む `'` と `[ ]` は残してよい。`“”` と曲がったアポストロフィは使わない
- 文には終わりの点を付ける。ラベルと、日本語に「。」のない短い知らせには付けない。省略の印は `...` で、日本語にあれば付ける
- 括弧の前には空白を置く（アクセスキーの `(F)` を除く）。数と単位の間も空ける（`3 MB`、`50 %`）
- 「〜できませんでした」は `No se ha podido ...`、「〜できません」は `No se puede ...`。「見つかりません」は `No se ha encontrado ...`。終わったことは現在完了（`se ha guardado`）で書く
- 問いは、何がどうなるかを先に言い、`¿Desea ...?` か `¿Desea continuar?` で終える
- 数で形が変わる文は `{ $count ->` で分ける。`[one]` は 1 だけで、0 は `*[other]`
- 値に入る名前には冠詞を付けない（性が分からない）。`…: { $name }` か `«{ $name }»` にする
- 既定の書式（`defaults.ftl`）の日付は `dddd, d 'de' MMMM 'de' yyyy`、時刻は `HH:mm:ss`。曜日と月の名前は小文字
