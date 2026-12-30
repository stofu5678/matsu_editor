# ブラジルのポルトガル語（pt-BR）

ブラジルのポルトガル語の言葉と形の決まり。どの言語にも当てはまる決まりは [表示の文言と翻訳](../translation.md) にある。サクラエディタにポルトガル語版はないので、文言はすべて MATSU Editor のために書いた。語は、Windows、VS Code、Notepad++ のブラジルのポルトガル語で普通のものにする（文言は写さない）。ポルトガルの語（`ficheiro`、`ecrã`、`guardar`、`rato`、`separador`）は使わない。

## 言葉の表

| 日本語 | 英語 | ポルトガル語 | 注 |
|---|---|---|---|
| 共通設定 | Common Settings | Configurações comuns | |
| タイプ別設定、タイプ別設定一覧 | File Type Settings、File Type List | Configurações do tipo de arquivo、Tipos de arquivo | 前後で分かる所は tipo だけでよい |
| 設定（もの） | settings | configurações | |
| 設定（一番上のメニュー） | Options | Opções | |
| ツールバー、ステータスバー、タブバー、ミニマップ | Toolbar、Status Bar、Tab Bar、Minimap | barra de ferramentas、barra de status、barra de guias、minimapa | |
| アウトプット | Output Window | janela de saída | 狭い所は Saída |
| アウトライン解析 | Outline Analysis | Estrutura | |
| 正規表現 | regex | expressão regular | 狭い所は regex（女性名詞） |
| 折り返し、折り返し桁数 | wrap、Wrap Width | quebra automática、largura das linhas | 「改行」の quebra de linha と分ける |
| 改行単位、折り返し単位 | whole lines、wrapped lines | linhas inteiras、linhas exibidas | 省かない |
| 桁 | column | coluna | 狭い所は Col |
| 初期化、初期設定に戻す | reset | voltar às configurações iniciais | ボタンは Redefinir、Restaurar padrão |
| 行番号 | Line Number | número da linha | 狭い所は Ln |
| 番号（一覧の見出し） | No. | Nº | |
| 改行、改行コード | line break、line ending | quebra de linha、fim de linha | |
| 入力改行コード | Input Line Ending | fim de linha ao digitar | Enter で入る改行 |
| 文字コード、文字コードセット | encoding | codificação | カーソル位置の文字の値だけは código do caractere |
| 選択範囲、矩形選択、矩形貼り付け | selection、box selection、box paste | seleção、seleção retangular、colagem retangular | |
| カーソル、キャレット | cursor | cursor | |
| 単語単位、英大文字と小文字を区別 | Match Whole Word、Case Sensitive | Palavra inteira、Diferenciar maiúsculas de minúsculas | |
| 前方(↓)、後方(↑) | forward、backward | para baixo、para cima | próximo、anterior は「次」「前」。「見つからなかった」は encontrado abaixo (↓)、acima (↑) |
| 対括弧 | matching bracket | parêntese correspondente | |
| 全角、半角 | full-width、half-width | largura total、meia largura | |
| 禁則（行頭、行末） | Cannot start a line、Cannot end a line | proibido no início da linha、proibido no fim da linha | |
| 該当行、否該当行、該当部分（Grep） | matched line、non-matching line、matched part | linha correspondente、linha não correspondente、parte correspondente | encontrado は、見つかった数に使う |
| ぶら下げ | hang | deixar ultrapassar o limite | 行の外に出すこと。印刷の設定は、幅がないので o limite を省く |
| 検索、置換 | find・search、replace | localizar・pesquisa、substituir・substituição | 文書の中を探す命令は Localizar、ファイル（Grep）・ヘルプ・辞書を探すのは Pesquisar、働きの名前は pesquisa |
| ブックマーク、該当行マーク | bookmark | marcador | お気に入りの favorito と分ける。外すのは remover |
| タグジャンプ | Tag Jump | salto de tag | ctags の tag |
| タブ、TAB（文字） | tab、tab | guia、tabulação | aba にしない |
| 実行 | run | executar | |
| 中断、中止 | stop | interromper | cancelar（取り消し）と分ける |
| 元に戻す、やり直し | undo、redo | desfazer、refazer | |
| キャンセル、取り消し | cancel | cancelar | |
| 削除 | delete | excluir | プラグインの登録を外すときは remover。履歴の全部や欄を空にするのは limpar。文字を消す命令も excluir |
| 除外 | exclude | ignorar | excluir は「削除」に読める。Grep の除外ファイルは arquivos ignorados。「〜以外」は exceto |
| 保存、上書き保存 | save | salvar | |
| 上書き | overwrite | sobrescrever | 入力のモードも同じ。ステータスバーは SOB |
| 開き直す、再読み込み（再ロード） | Re-Open、reload | reabrir、recarregar | |
| 控え、一時の控え | copy、temporary copy | cópia、cópia temporária | バックアップの設定で作るものは backup |
| 参照（ボタン） | Browse | Procurar | `...` だけのボタンの読み上げの名前は Selecionar ... |
| 登録（一覧に足す） | register | adicionar | |
| 登録済み、未登録（マクロ、ワンライナー、生成 AI の送り先） | registered、unregistered | definido、não definido | 番号の枠に中身があるかどうか |
| 枠（ワンライナー、生成 AI） | slot | slot | 番号だけのときは número |
| 排他制御 | Exclusive | bloqueio | ファイルのロック |
| インデント、逆インデント | indent、unindent | recuo、diminuir o recuo | |
| マージ（重複行の削除） | merge | excluir linhas repetidas | mesclar は行をつなぐことに読める |
| 割り付け（印刷） | layout | layout | |
| お気に入り | favorites | favoritos | |
| キー割り当て | key assignment | atalhos de teclado | |
| 機能、関数名（マクロ） | function、macro function | função、função de macro | |
| キーマクロ | key macro | macro de teclado | macro は女性名詞 |
| 入力補完 | Input Completion | preenchimento automático | |
| 候補（入力補完） | candidate | sugestão | タグジャンプの候補は destino |
| キーワードヘルプ | Keyword Help | ajuda de palavras-chave | |
| 強調キーワード | Keyword Highlight | palavras-chave destacadas | 設定のページ名は、1 行に収まらないので Palavras-chave。1 つのまとまりは conjunto de palavras-chave |
| 辞書、単語ファイル | dictionary、lexicon file | dicionário、arquivo de palavras | |
| 支援 | Support | Assistência | |
| プロファイル | profile | perfil | |
| コントロールコード | control code | caractere de controle | |
| 段（印刷） | column | coluna | |
| 印刷ページ設定 | Page Setup | Configurar página | |
| 常駐 | resident | residente | |
| 別のマツエディタ | another MATSU Editor | outra instância do MATSU Editor | 同時に動いているもう 1 つ |
| Shift、Ctrl、Alt | Shift、Ctrl、Alt | Shift、Ctrl、Alt | ブラジルのキーボードの刻印 |
| Ins、Del、BkSp、Home、End、PgUp、PgDn、Esc、Enter、Space | Ins、Del、Backspace、Home、End、PgUp、PgDn、Esc、Enter、Spacebar | Insert、Delete、Backspace、Home、End、Page Up、Page Down、Esc、Enter、Barra de espaços | |
| プラグイン、ジャック | plugin、jack | plugin、ponto de extensão | |
| フォルダー、カレントフォルダー、カレントディレクトリ | folder、current folder、Current Directory | pasta、pasta atual、diretório atual | 外部コマンドの作業場所だけ diretório |
| ワンライナー | one-liner | one-liner | 男性名詞。複数形は one-liners |
| 生成 AI、プロンプト | generative AI、prompt | IA generativa、prompt | |
| シェル | shell | shell | |
| 秘密、トークン | secret、token | segredo、token | 「秘密に見える行」は linhas que podem conter segredos |
| 送り先 | destination | destino | |
| 指示、ひな形 | instructions、template | instruções、modelo | |
| 結果の置き場所 | place of the result | local do resultado | |
| 配布元 | distribution site | site de distribuição | 「信頼できる配布元」は fonte |
| 有効にする、無効にする | enable、disable | ativar、desativar | |

キーの名前の出典: Microsoft の「キーボード ショートカット」のページ（[Windows](https://support.microsoft.com/pt-br/accessibility/windows/keyboard-shortcuts-in-windows)、[Word](https://support.microsoft.com/pt-br/accessibility/word/keyboard-shortcuts-in-word)、[Excel](https://support.microsoft.com/pt-br/accessibility/excel/keyboard-shortcuts-in-excel)。2026-12-30 に見た）。名前だけを確かめ、文は写していない。

## 形

- ラベル、メニュー、題は、文の頭だけを大文字にする（`Palavra inteira`。`Palavra Inteira` にしない）。大文字にもアクセントを付ける
- 命令とボタンは不定形（`Salvar`、`Selecionar tudo`）。移る先を名前で言う命令は名詞のまま（`Cursor para cima`、`Próximo marcador`）。設定の窓を開くボタンも名詞（`Configurações`）。文では、代名詞が要る所だけ você を使う。「〜してください」は você の命令形（`Reduza o intervalo`）
- `:` `;` `?` `!` の前に空白を置かない。引用符はまっすぐな `"`。`“ ”` と `« »` は使わない。パスや入力した文字を囲む `'` と `[ ]` は残してよい
- 文には終わりの点を付ける。ラベルと、日本語に「。」のない短い知らせには付けない。省略の印は `...` で、日本語にあれば付ける
- 括弧の前には空白を置く（アクセスキーの `(F)` の前には置かない）。数と単位の間も空ける（`3 MB`）
- 「〜できませんでした」は `Não foi possível ...`、`Falha ao ...`。「見つかりません」は `... não foi encontrado` か `Não foi possível encontrar ...`
- 問いは、何がどうなるかを先に言い、`Deseja ...?` か `Deseja continuar?` で終える
- 数で形が変わる文は `{ $count ->` で分ける。0 は `[one]` になる
- 値に入る名前には冠詞を付けない（性が分からない）。`...: { $name }` か `"{ $name }"` にする。製品名は男性（`o MATSU Editor`）
- つづりは 2009 年の正書法（`ideia`、`frequente`）。「登録」の `registro`、`arquivo`、`tela`、`mouse`、`usuário` のようなブラジルの形
- 既定の書式（`defaults.ftl`）の日付は `dddd', 'd' de 'MMMM' de 'yyyy`（「quinta-feira, 15 de outubro de 2026」）、時刻は `HH:mm:ss`。曜日と月の名前は小文字
