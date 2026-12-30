### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and
### キーワードヘルプ, and the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and
### 正規表現キーワード are in types-color.ftl.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## The names of the pages

types-page-screen = Tela
types-page-color = Cores
types-page-window = Janela
types-page-support = Assistência
types-page-regex = Palavras-chave regex
types-page-keyhelp = Ajuda de palavras-chave

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = Nome da configuração(&N)
types-screen-type-exts = Extensões(&X)
types-screen-group-layout = Layout
types-screen-wrap-method = Quebra automática(&<)
types-screen-wrap-method-none = Nenhuma
types-screen-wrap-method-column = Na coluna definida
types-screen-wrap-method-window = Na borda direita da janela
types-screen-max-line-ketas = Largura das linhas(&R)
types-screen-column-space = Espaço entre caracteres(&C)
types-screen-column-space-after = pixels
types-screen-line-space = Espaço entre linhas(&L)
types-screen-line-space-after = pixels
types-screen-tab-space = Largura da tabulação(&T)
types-screen-tab-arrow = Símbolo de tabulação(&A)
types-screen-tab-arrow-character = Caractere
types-screen-tab-arrow-short = Seta curta
types-screen-tab-arrow-long = Seta longa
types-screen-ins-space = Inserir espaços(&P)
types-screen-tsv-mode-none = Normal
types-screen-tsv-mode-tsv = TSV
types-screen-tsv-mode-csv = CSV
types-screen-group-indent = Recuo
types-screen-auto-indent = Recuo automático(&U)
types-screen-auto-indent-zenspace = Incluir espaços de largura total(&Z)
types-screen-smart-indent = Recuo inteligente(&S)
types-screen-smart-indent-none = Nenhum
types-screen-smart-indent-c-cpp = C/C++
types-screen-indent-chars = Outros caracteres de recuo(&I)
types-screen-indent-layout = Recuo após a quebra automática(&2)
types-screen-indent-layout-none = Nenhum
types-screen-indent-layout-tx2x = tx2x
types-screen-indent-layout-line-start = Início da linha lógica
types-screen-rtrim-prev-line = Excluir os espaços no fim da linha ao pressionar Enter(&E)
types-screen-group-outline = Análise da estrutura
types-screen-outline-standard = Regra padrão(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-cpp = C++
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = Assembler
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = Texto hierárquico WZ
types-screen-outline-html = HTML
types-screen-outline-xml = XML
types-screen-outline-tex = TeX
types-screen-outline-text = Texto
types-screen-outline-file = Arquivo de regras(&D)
types-screen-outline-rule-browse = (&1)...
types-screen-group-font = Fonte específica do tipo
types-screen-use-type-font = Usar(&G)
types-screen-type-font-button = Fonte(&F)...
types-screen-group-kinsoku = Regras de quebra
types-screen-word-wrap = Não quebrar palavras ASCII(&W)
types-screen-kinsoku-ret = Deixar as quebras de linha ultrapassarem o limite(&^)
types-screen-kinsoku-hide = Ocultar o que ultrapassa o limite(&-)
types-screen-kinsoku-kuto = Deixar a pontuação ultrapassar o limite(&\)
types-screen-kinsoku-head = Proibido no início da linha(&[)
types-screen-kinsoku-tail = Proibido no fim da linha(&])

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = Codificação padrão
types-window-default-eol = Fim de linha(&E)
types-window-default-bom = BOM(&B)
types-window-default-code = Codificação(&C)
types-window-code-page = CP(&P)
types-window-prior-cesu8 = Dar preferência a CESU-8 na detecção automática(&U)
types-window-group-ime = IME ao iniciar (entrada em japonês)
types-window-ime-switch = Estado ligado/desligado(&M)
types-window-ime-switch-keep = Não alterar
types-window-ime-switch-on = Sempre ligado
types-window-ime-switch-off = Sempre desligado
types-window-ime-state = Modo de entrada(&D)
types-window-ime-state-default = Padrão
types-window-ime-state-full = Largura total
types-window-ime-state-hiragana = Hiragana de largura total
types-window-ime-state-katakana = Katakana de largura total
types-window-ime-state-no-conversion = Sem conversão
types-window-group-window = Janela
types-window-use-doc-icon = Usar o ícone do documento(&O)
types-window-group-line-num = Números das linhas
types-window-line-num-rows = Linhas exibidas(&R)
types-window-line-num-lines = Linhas inteiras(&W)
types-window-line-num-width = Dígitos
types-window-group-line-term = Separador dos números das linhas
types-window-line-term-none = Nenhum(&N)
types-window-line-term-line = Linha vertical(&V)
types-window-line-term-other = Outro(&Y)
types-window-line-term-char = Meia largura(&S)
types-window-group-bg = Imagem de fundo
types-window-bg-browse = ...
types-window-bg-pos = Posição
types-window-bg-pos-top-left = Superior esquerda
types-window-bg-pos-top-right = Superior direita
types-window-bg-pos-bottom-left = Inferior esquerda
types-window-bg-pos-bottom-right = Inferior direita
types-window-bg-pos-center = Centro
types-window-bg-pos-top-center = Superior central
types-window-bg-pos-bottom-center = Inferior central
types-window-bg-pos-center-left = Central esquerda
types-window-bg-pos-center-right = Central direita
types-window-bg-offset-x = Deslocamento X
types-window-bg-offset-y = Deslocamento Y
types-window-bg-repeat-x = Repetição X
types-window-bg-repeat-y = Repetição Y
types-window-bg-scroll-x = Rolagem X
types-window-bg-scroll-y = Rolagem Y
types-window-bg-transparency = Transparência

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = Preenchimento automático
types-support-hokan-file = Arquivo de palavras(&W)
types-support-hokan-file-browse = (&1)...
types-support-hokan-type-none = Nenhum
types-support-hokan-lo-hi-case = Não diferenciar maiúsculas de minúsculas(&I)
types-support-hokan-sources = Origem das sugestões:
types-support-hokan-by-file = Arquivo em edição(&F)
types-support-hokan-by-keyword = Palavras-chave destacadas(&K)
types-support-group-ext-help = Ajuda externa(&L)
types-support-ext-help-browse = (&2)...
types-support-group-ext-html-help = Ajuda HTML externa(&P)
types-support-ext-html-help-browse = (&3)...
types-support-html-help-single = Não abrir vários visualizadores(&N)
types-support-chk-enter-at-end = Avisar ao salvar se os fins de linha estiverem misturados(&E)
types-support-group-indent-cpp = Configurações detalhadas de recuo C/C++
types-support-indent-cpp-string = Ignorar strings(&S)
types-support-indent-cpp-comment = Ignorar comentários(&C)
types-support-indent-cpp-undo = Desfazer o recuo separadamente da digitação(&U)
types-support-detect-indent = Detectar o estilo de recuo ao ler um arquivo(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = Usar a ajuda de palavras-chave(&K)
types-keyhelp-list = Lista de arquivos de dicionário(&L)
types-keyhelp-list-path = Arquivo de dicionário
types-keyhelp-list-path-edit = Arquivo de dicionário
types-keyhelp-list-about = Descrição
types-keyhelp-list-about-edit = Descrição
types-keyhelp-import = Importar(&I)...
types-keyhelp-export = Exportar(&X)...
types-keyhelp-all-search = Ao encontrar a palavra, pesquisar também nos dicionários seguintes(&A)
types-keyhelp-key-disp = Mostrar também a palavra-chave(&W)
types-keyhelp-prefix = Pesquisar a seleção no início das palavras(&P)
types-keyhelp-rmenu = Menu de contexto(&R)
types-keyhelp-rmenu-none = Não mostrar
types-keyhelp-rmenu-top = Mostrar no início
types-keyhelp-rmenu-bottom = Mostrar no fim
types-keyhelp-full = Não é possível adicionar mais itens.
types-keyhelp-already = Este dicionário já foi adicionado.
types-keyhelp-import-invalid-lines =
    Não foi possível ler uma parte dos dados
    Linhas inválidas: { $count }

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = Configurações das palavras-chave destacadas
types-keyword-slot = Palavras-chave destacadas { $number }

## Texts of MATSU Editor

types-plugin-not-usable = (plugin indisponível { $number })
types-plugin-not-resident = { $plugin } (precisa ficar residente: UseCache=1)
types-window-code-page-number = Página de código
types-window-code-page-note = CP oferece somente as páginas de código para as quais o MATSU Editor tem uma tabela de conversão. As páginas de código OEM, como 437 e 850, e as que não têm tabela, como ISO-2022-KR, não podem ser escolhidas. Assim, o resultado é o mesmo em todos os sistemas, sem usar os recursos de conversão do Windows.
types-window-ime-note = Não disponível neste sistema: aqui um aplicativo não pode ligar ou desligar o IME nem escolher o modo de entrada. (Somente o IMM32 do Windows permite que um aplicativo controle o IME.)
types-window-doc-icon-note = Não disponível neste sistema: aqui o ícone de uma janela não pode mudar conforme o documento. (Os ícones das guias são definidos em "Mostrar ícones" na página "Barra de guias".)
types-keyhelp-list-use = Usar
types-keyhelp-list-use-edit = Usar (○/×)
types-screen-outline-rule-title = Selecionar o arquivo de regras de análise da estrutura
types-window-bg-title = Selecionar a imagem de fundo
types-support-hokan-file-title = Selecionar o arquivo de palavras
types-support-ext-help-title = Selecionar o arquivo de ajuda externa
types-support-ext-html-help-title = Selecionar o arquivo de ajuda HTML externa
types-keyhelp-import-title = Importar a ajuda de palavras-chave
types-keyhelp-import-choose = Importar
types-screen-tab-view-string-name = Caracteres do símbolo de tabulação
types-screen-tsv-mode-name = Modo TSV
types-screen-outline-name = Tipo de regra padrão
types-screen-outline-rule-file-name = Arquivo de regras
types-screen-outline-rule-browse-name = Selecionar o arquivo de regras
types-screen-kinsoku-kuto-chars-name = Pontuação que pode ultrapassar o limite
types-screen-kinsoku-head-chars-name = Caracteres proibidos no início da linha
types-screen-kinsoku-tail-chars-name = Caracteres proibidos no fim da linha
types-window-bg-path-name = Arquivo da imagem de fundo
types-window-bg-browse-name = Selecionar o arquivo da imagem de fundo
types-support-hokan-file-browse-name = Selecionar o arquivo de palavras
types-support-hokan-type-name = Tipo de preenchimento automático
types-support-ext-help-name = Ajuda externa
types-support-ext-help-browse-name = Selecionar o arquivo de ajuda externa
types-support-ext-html-help-name = Ajuda HTML externa
types-support-ext-html-help-browse-name = Selecionar o arquivo de ajuda HTML externa
types-keyword-slot-name = Palavras-chave destacadas { $number }: { $set }
types-keyword-none = Nenhum
