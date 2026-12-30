### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示,
### ファイル内容比較, 履歴とお気に入りの管理 and ファイルツリー設定.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## アウトライン解析: the pane

outline-button-settings = Configurações(S)
outline-button-copy = Copiar(C)
outline-check-ignore-blank = Ignorar linhas vazias(B)
outline-button-update = Atualizar
outline-button-close = Fechar
outline-sort = Ordem
outline-sort-default = Padrão
outline-sort-default-desc = Padrão (decrescente)
outline-sort-alphabetical = Alfabética
outline-sort-alphabetical-desc = Alfabética (decrescente)
outline-column-line = Ln
outline-column-column = Col
outline-column-text = Texto
outline-column-function = Nome da função

## アウトライン解析: the messages

outline-next-not-found = Nenhuma função foi encontrada abaixo (↓).
outline-prev-not-found = Nenhuma função foi encontrada acima (↑).
outline-rule-regex-error =
    A regra de expressão regular
    { $rule }
    causou um erro.
    { $reason }

## アウトライン解析: the titles

outline-title-c = Funções C
outline-title-cpp = Árvore de métodos C++
outline-title-java = Árvore de métodos Java
outline-title-perl = Funções Perl
outline-title-visual-basic = Estrutura Visual Basic
outline-title-text = Árvore de tópicos do texto
outline-title-wztxt = Texto hierárquico WZ
outline-title-python = Árvore de métodos Python
outline-title-plsql = Funções PL/SQL
outline-title-cobol = Estrutura COBOL
outline-title-asm = Estrutura Assembler
outline-title-bookmark = Marcadores
outline-title-rule-file = Arquivo de regras
outline-title-erlang = Funções Erlang

## アウトライン解析: the words in the names of the items

outline-name-def-pos = (definição)
outline-name-unnamed = (sem nome)
outline-name-undefined = nome indefinido
outline-name-python-class = (classe)
outline-name-no-title = (Sem título)
outline-append-declare = {"\u00A0"}(declaração)
outline-append-class = (classe)
outline-append-struct = (estrutura)
outline-append-enum = (enumeração)
outline-append-union = (união)
outline-append-namespace = (namespace)
outline-append-interface = (interface)
outline-append-global = Global

## アウトライン解析: the remarks

outline-remark-declaration = Declaração
outline-remark-function-declaration = Declaração de função
outline-remark-procedure-declaration = Declaração de procedimento
outline-remark-function = Função
outline-remark-procedure = Procedimento
outline-remark-package-specification = ■Especificação do pacote
outline-remark-package-body = ■Corpo do pacote
outline-remark-label = Rótulo
outline-vb-remark = { $kind } ({ $access })
outline-vb-function = função
outline-vb-function-declaration = declaração de função
outline-vb-procedure = procedimento
outline-vb-procedure-declaration = declaração de procedimento
outline-vb-property-get = propriedade Get
outline-vb-property-get-declaration = declaração de propriedade Get
outline-vb-property-let = propriedade Let
outline-vb-property-let-declaration = declaração de propriedade Let
outline-vb-property-set = propriedade Set
outline-vb-property-set-declaration = declaração de propriedade Set
outline-vb-constant = constante
outline-vb-constant-declaration = declaração de constante
outline-vb-enum = tipo enumerado
outline-vb-enum-declaration = declaração de tipo enumerado
outline-vb-type = tipo definido pelo usuário
outline-vb-type-declaration = declaração de tipo definido pelo usuário
outline-vb-event = evento
outline-vb-event-declaration = declaração de evento
outline-vb-private = Private
outline-vb-private-static = Private Static
outline-vb-friend = Friend
outline-vb-friend-static = Friend Static
outline-vb-public = Public
outline-vb-public-static = Public Static

## DIFF差分表示: the dialog

diff-title = Mostrar diferenças (DIFF)
diff-own-file = Arquivo em edição: { $file }
diff-compare-with = Arquivo a comparar
diff-external-file = Especificar um arquivo externo
diff-other-window = Outro arquivo em edição
diff-button-browse = Procurar(R)...
diff-check-case = Não diferenciar maiúsculas de minúsculas(C)
diff-check-space = Ignorar espaços(W)
diff-check-space-change = Ignorar mudanças na quantidade de espaços(B)
diff-check-blank-lines = Ignorar linhas vazias(L)
diff-check-tab-space = Converter tabulações em espaços(T)
diff-own-is = O arquivo em edição é...
diff-radio-new = O arquivo novo(N)
diff-radio-old = O arquivo antigo(D)
diff-jump = Ao ir para a próxima diferença (ou a anterior)
diff-check-notify = Mostrar uma mensagem se nada for encontrado(M)
diff-check-wrap = Recomeçar do início (ou do fim)(Z)
diff-check-notify-none = Mostrar uma mensagem se não houver diferenças

## DIFF差分表示: the messages

diff-failed =
    Falha ao executar o comando DIFF.

    { $reason }
diff-file-not-found =
    Falha ao executar o comando DIFF.

    O arquivo a comparar não foi encontrado.
diff-binary-file = O arquivo a comparar com o DIFF é um arquivo binário.
diff-no-difference = O DIFF não encontrou nenhuma diferença.
diff-next-not-found = Nenhuma diferença foi encontrada abaixo (↓).
diff-prev-not-found = Nenhuma diferença foi encontrada acima (↑).

## ファイル内容比較

diff-compare-title = Comparar arquivos
diff-compare-list = Arquivo a comparar
diff-compare-check-tile = Mostrar lado a lado(T)
diff-compare-no-difference = Nenhuma diferença foi encontrada.
diff-compare-found-difference = Foram encontradas diferenças.

## 履歴とお気に入りの管理: the dialog

history-title = Gerenciar históricos e favoritos
history-tab-files = Arquivos
history-tab-folders = Pastas
history-tab-except = Arquivos e pastas ignorados
history-tab-search = Pesquisa
history-tab-replace = Substituição
history-tab-grep-file = Arquivos do Grep
history-tab-grep-folder = Pastas do Grep
history-tab-command = Comandos
history-tab-cur-dir = Diretórios atuais
history-column-favorite = Favorito
history-hidden = (oculto)
history-button-add = Adicionar(I)
history-delete = Excluir:
history-button-all = Tudo(A)
history-button-non-favorites = Tudo, exceto os favoritos(F)
history-button-missing = Itens inexistentes(N)
history-button-selected = Itens selecionados(D)
history-button-close = Fechar(C)
history-menu-edit = Editar
history-menu-add = Adicionar
history-menu-add-except = Adicionar à lista de ignorados
history-menu-delete-all = Limpar tudo
history-menu-delete-non-favorites = Limpar tudo, exceto os favoritos
history-menu-delete-missing = Excluir os itens inexistentes
history-menu-delete-selected = Excluir os itens selecionados
history-add-title = Adicionar
history-add-message = Digite o texto que deseja adicionar.
history-edit-title = Editar
history-edit-message = Edite o texto.

## 履歴とお気に入りの管理: the messages

history-confirm-all-files =
    O histórico de arquivos recentes será limpo.
    Deseja continuar?
    {""}
history-confirm-all-folders =
    O histórico de pastas recentes será limpo.
    Deseja continuar?
    {""}
history-confirm-all-except =
    O histórico recente de arquivos e pastas ignorados será limpo.
    Deseja continuar?
    {""}
history-confirm-all-search =
    O histórico de pesquisas recentes será limpo.
    Deseja continuar?
    {""}
history-confirm-all-replace =
    O histórico de substituições recentes será limpo.
    Deseja continuar?
    {""}
history-confirm-all-grep-file =
    O histórico de arquivos recentes do Grep será limpo.
    Deseja continuar?
    {""}
history-confirm-all-grep-folder =
    O histórico de pastas recentes do Grep será limpo.
    Deseja continuar?
    {""}
history-confirm-all-command =
    O histórico de comandos recentes será limpo.
    Deseja continuar?
    {""}
history-confirm-all-cur-dir =
    O histórico dos diretórios atuais usados recentemente será limpo.
    Deseja continuar?
    {""}
history-confirm-non-favorites-files =
    O histórico de arquivos recentes será limpo, exceto os favoritos.
    Deseja continuar?
history-confirm-non-favorites-folders =
    O histórico de pastas recentes será limpo, exceto os favoritos.
    Deseja continuar?
history-confirm-missing-files =
    Os caminhos inexistentes serão excluídos do histórico de arquivos recentes.
    Deseja continuar?
history-confirm-missing-folders =
    Os caminhos inexistentes serão excluídos do histórico de pastas recentes.
    Deseja continuar?
history-confirm-missing-grep-folder =
    Os caminhos inexistentes serão excluídos do histórico de pastas recentes do Grep.
    Deseja continuar?
history-confirm-missing-cur-dir =
    Os caminhos inexistentes serão excluídos do histórico dos diretórios atuais usados recentemente.
    Deseja continuar?
history-refreshed = O histórico ({ $lists }) foi atualizado: a edição em andamento foi descartada e a lista foi exibida novamente.
history-separator = {", "}
history-except-full = Não foi possível adicionar: a lista de ignorados está cheia.
history-code-change-question =
    { $path }

    Este arquivo será aberto na codificação { $new }, mas na última vez foi aberto em outra codificação, { $old }.
    Deseja usar a mesma codificação da última vez?

    • [Sim(Y)] = { $old }
    • [Não(N)] = { $new }
    {""}

## ファイルツリー設定: the dialog

filetree-title = Configurações da árvore de arquivos
filetree-from-common = Configurações: comuns
filetree-from-common-file = Configurações: comuns + arquivo
filetree-from-type = Configurações: tipo de arquivo
filetree-from-type-file = Configurações: tipo de arquivo + arquivo
filetree-from-file = Configurações: { $path }
filetree-check-load-ini = Carregar as configurações de cada pasta(&I)
filetree-default-ini = Arquivo de configurações padrão(&J)
filetree-button-load = Carregar(&V)
filetree-group-kind = Tipo
filetree-radio-file = Arquivo(&F)
filetree-radio-folder = Pasta(&2)
filetree-path = Caminho(&T)
filetree-label = Rótulo(&E)
filetree-file = Arquivo(&K)
filetree-group-hide = Ocultar conforme os atributos
filetree-check-hidden = Arquivo oculto(&W)
filetree-check-read-only = Somente leitura(&Z)
filetree-check-system = Arquivo do sistema(&S)
filetree-button-delete = Excluir(&4)
filetree-button-insert-above = Inserir acima(&Q)
filetree-button-insert-below = Inserir abaixo(&A)
filetree-button-update = Atualizar(&P)
filetree-button-add-files = Inserir arquivos(&C)...
filetree-button-replace = Substituir caminhos(&N)...
filetree-button-import = Importar(&M)
filetree-button-export = Exportar(&Y)
filetree-button-cancel = Cancelar(&X)
filetree-button-help = Ajuda(&H)
filetree-menu-root = Raiz do INI(I)
filetree-menu-documents = Meus documentos(Y)
filetree-menu-music = Minhas músicas(M)
filetree-menu-videos = Meus vídeos(V)
filetree-menu-desktop = Área de trabalho(D)
filetree-menu-data = Dados do matsu(A)
filetree-current-folder = <Pasta atual>

## ファイルツリー設定: the messages

filetree-delete-question =
    O item selecionado e todos os seus subitens serão excluídos.
    Deseja continuar?
filetree-replace-title = Digite um texto.
filetree-replace-from = Digite o caminho a substituir
filetree-replace-to = Digite o texto de substituição

## Texts of MATSU Editor

outline-pane-name = Estrutura
outline-remember-name = Memorizar a posição e o tamanho
outline-column-remark-name = Observações
outline-row-name = Linha { $line }, coluna { $column }: { $text }
outline-analyzing = Analisando...
outline-huge-file = Não é possível analisar a estrutura, pois o arquivo é muito grande
outline-plugin-unavailable = O plugin desta estrutura não pode ser usado agora (está desativado ou não foi adicionado)
outline-no-settings-folder = O local do arquivo de configurações é desconhecido
outline-unify-question =
    A posição de encaixe desta janela será copiada para as configurações comuns e para as de todos os tipos de arquivo.
    (As outras janelas abertas também passarão a usar a mesma disposição.)
    {""}
diff-still-scanning =
    As quebras de linha { $what ->
        [own-window] do texto desta janela
        [other-window] do texto a comparar
       *[other-file] do arquivo a comparar
    } ainda estão sendo identificadas e, por isso, não é possível executar o DIFF. Tente novamente quando a análise terminar.
diff-too-big =
    { $what ->
        [own-window] O texto desta janela
        [other-window] O texto a comparar
       *[other-file] O arquivo a comparar
    } é grande demais ({ $size } MB, limite: { $limit } MB): não é possível executar o DIFF. Para encontrar as diferenças, os dois textos precisam ser carregados por inteiro na memória.
diff-text-changed = O documento mudou durante o DIFF e, por isso, as diferenças não foram mostradas
diff-compare-own-file = Arquivo de origem: { $file }
diff-compare-list-name = Arquivo a comparar
diff-compare-scanning = As quebras de linha do texto de uma das janelas ainda estão sendo identificadas e, por isso, não é possível comparar. Tente novamente quando a análise terminar.
diff-compare-failed = Não foi possível comparar: { $reason }
history-tabs-name = Histórico a mostrar
history-list-name = Lista
history-favorite-name = Favorito: { $text }
history-button-add-except = Adicionar à lista de ignorados(X)
filetree-default-ini-browse-name = Selecionar o arquivo de configurações padrão
filetree-path-browse-name = Selecionar o caminho
filetree-path-menu-name = Inserir no caminho
filetree-browse-title = Escolha a pasta em que deseja pesquisar
filetree-cannot-write =
    Não foi possível gravar no arquivo de configurações.

    { $path }
filetree-too-many = Há mais de { $max } itens: o restante foi descartado
