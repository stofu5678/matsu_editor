### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = Localizar
search-replace-title = Substituir
search-jump-title = Ir para a linha
search-whole-word = Palavra inteira(W)
search-match-case = Diferenciar maiúsculas de minúsculas(C)
search-regex = Expressão regular(E)
search-notify-not-found = Mostrar uma mensagem se nada for encontrado(M)
search-wrap = Recomeçar do início (ou do fim)(Z)
search-auto-close-find = Fechar automaticamente a caixa de pesquisa(L)
search-auto-close-replace = Fechar automaticamente a caixa de substituição(L)
search-consecutive = "Substituir tudo" repete a substituição(I)
search-target = Alvo da substituição
search-target-match = Texto selecionado(0)
search-target-before = Inserir no início(1)
search-target-after = Acrescentar no fim(2)
search-target-line = Excluir a linha(3)
search-area = Escopo
search-area-selection = Seleção(S)
search-area-all = Arquivo inteiro(O)
search-prev = Localizar para cima(U)
search-next = Localizar para baixo(D)
search-mark = Colocar marcadores(B)
search-replace-one = Substituir(R)
search-replace-all = Substituir tudo(A)
search-before = Localizar(N)
search-after = Substituir por(P)
search-line = Número da linha(N)
search-unit-rows = Número das linhas exibidas(R)
search-unit-lines = Número das linhas inteiras(W)

## Messages of the search

search-no-pattern = Especifique o que deseja localizar.
search-no-replace-pattern = Especifique o que deseja substituir.
search-replaced-to-end = Substituição feita até o fim.
search-replaced-count =
    { $count ->
        [one] { $count } ocorrência substituída.
       *[other] { $count } ocorrências substituídas.
    }
search-regex-error-title = Erro na expressão regular
search-regex-error =
    Há um erro na sintaxe da expressão regular.
    Detalhes: { $reason }
search-wrapped-next = ▼A pesquisa recomeçou do início
search-wrapped-prev = ▲A pesquisa recomeçou do fim
search-not-found-next = ▽Nada encontrado
search-not-found-prev = △Nada encontrado
search-not-found-box-next = Nenhuma ocorrência de '{ $text }' foi encontrada para baixo (↓).
search-not-found-box-prev = Nenhuma ocorrência de '{ $text }' foi encontrada para cima (↑).
search-bookmark-not-found-next = Nenhum marcador foi encontrado para baixo (↓).
search-bookmark-not-found-prev = Nenhum marcador foi encontrado para cima (↑).
search-modified-line-not-found-next = Nenhuma linha modificada foi encontrada para baixo (↓).
search-modified-line-not-found-prev = Nenhuma linha modificada foi encontrada para cima (↑).
search-isearch-not-found = (nada encontrado)
search-migemo-no-library = Não é possível usar MIGEMO.DLL.
search-migemo-no-dictionary = Não é possível usar o MIGEMO.

## The dialogs Grep and Grep置換

grep-replace-title = Grep com substituição
grep-key = Localizar(N)
grep-before = Localizar(N)
grep-after = Substituir por(Z)
grep-file = Arquivos(I)
grep-folder = Pasta(L)
grep-exclude-file = Arquivos ignorados(J)
grep-exclude-folder = Pastas ignoradas(K)
grep-browse = Procurar(O)
grep-up = Acima(U)
grep-current-folder = Pasta atual(G)
grep-this-text = Pesquisar no texto em edição(M)
grep-this-document = (Documento atual)
grep-sub-folder = Pesquisar também nas subpastas(S)
grep-match-case = Diferenciar maiúsculas de minúsculas(C)
grep-whole-word = Palavra inteira(W)
grep-regex = Expressão regular(E)
grep-except-regex = Arquivos ignorados por expressão regular(Q)
grep-default-folder = Usar a pasta atual como pasta inicial(D)
grep-paste = Substituir pelo conteúdo da área de transferência(V)
grep-backup = Criar backup(B)
grep-output = Saída dos resultados
grep-output-line = Linha correspondente(1)
grep-output-part = Parte correspondente(2)
grep-output-no-hit = Linha não correspondente(3)
grep-format = Formato de saída
grep-format-normal = Normal(4)
grep-format-per-file = Por arquivo(5)
grep-format-result-only = Somente os resultados(6)
grep-file-only = Primeira ocorrência por arquivo(7)
grep-separate-folder = Mostrar por pasta(8)
grep-base-folder = Mostrar a pasta base(9)
grep-charset = Codificação(A)
grep-charset-auto = Detecção automática
grep-find = Localizar(F)
grep-replace = Substituir(R)
grep-browse-title = Escolha a pasta em que deseja pesquisar
grep-real-time = Mostrar em tempo real

## Messages of Grep

grep-error-no-pattern = Especifique o que deseja substituir.
grep-error-no-clipboard = Não há dados válidos na área de transferência!
grep-error-quotes = Coloque as aspas corretamente em "Arquivos", "Arquivos ignorados" e "Pastas ignoradas".
grep-error-no-folder = Especifique a pasta em que deseja pesquisar.
grep-error-folder = A pasta em que deseja pesquisar não está correta.
grep-error-wildcard = Não é possível usar curingas na parte do caminho que indica a pasta em "Arquivos"
grep-error-full-path = Não é possível usar um caminho completo em "Arquivos"
grep-error-exclude-regex =
    A expressão regular dos arquivos ignorados não está correta.
    { $pattern }
    { $reason }
grep-macro-no-key = O padrão do Grep não foi especificado.
grep-macro-no-replacement = O texto de substituição do Grep não foi especificado.
grep-macro-no-file = O tipo de arquivo não foi especificado.
grep-macro-no-folder = A pasta em que deseja pesquisar não foi especificada.

## The result of Grep, which is a text in a window of its own
##
## The headings of the first lines: with the blanks at the end, each is 20 columns wide in a monospaced font. In the
## first one, two of them are the □ that the program writes before it.

grep-result-condition = Pesquisa{"          "}
grep-result-file-search = <Pesquisa de arquivos>
grep-result-replace-to = Substituir por{"      "}
grep-result-paste = (colar da área de transferência)
grep-result-target = Alvo{"                "}
grep-result-folder = Pasta{"               "}
grep-result-exclude-file = Arquivos ignorados{"  "}
grep-result-exclude-folder = Pastas ignoradas{"    "}
grep-result-sub-folder-yes = (com as subpastas)
grep-result-sub-folder-no = (sem as subpastas)
grep-result-except-regex = (arquivos ignorados por expressão regular)
grep-result-whole-word = (palavra inteira)
grep-result-case-yes = (diferencia maiúsculas de minúsculas)
grep-result-case-no = (não diferencia maiúsculas de minúsculas)
grep-result-regex = (expressão regular: { $version })
grep-result-charset-auto = (detecção automática da codificação)
grep-result-charset = (codificação: { $name })
grep-result-lines = (linhas correspondentes)
grep-result-no-hit-lines = (linhas não correspondentes)
grep-result-first-part = (somente a primeira ocorrência de cada linha correspondente)
grep-result-parts = (somente as partes correspondentes)
grep-result-file-only = (somente a primeira ocorrência de cada arquivo)
grep-result-suspended = Operação interrompida.
grep-result-count =
    { $hits ->
        [one] { $hits } item encontrado.
       *[other] { $hits } itens encontrados.
    }
grep-result-replace-count =
    { $count ->
        [one] { $count } item substituído.
       *[other] { $count } itens substituídos.
    }
grep-result-delete-failed = Falha ao excluir o arquivo. [{ $path }]
grep-result-replace-failed = Falha ao substituir o arquivo. [{ $path }]
grep-result-write-failed = Não foi possível gravar. [{ $path }]
grep-result-read-failed = Ocorreu um erro durante a leitura do arquivo. [{ $path }]

## The dialog of the tag jump

tags-list-title-direct = Lista do salto de tag direto
tags-list-keyword-label = Palavra-chave(K)
tags-list-searching = Procurando a palavra-chave...
tags-list-ignore-case = Não diferenciar maiúsculas de minúsculas(F)
tags-list-partial = Encontrar também no meio do texto(A)
tags-list-previous = Anterior(P)
tags-list-next = Próximo(N)
tags-list-jump = Ir para(J)
tags-list-column-keyword = Palavra-chave
tags-list-column-depth = Nível
tags-list-column-line = Linha
tags-list-column-kind = Tipo
tags-list-column-file = Nome do arquivo
tags-list-column-note = Observações
tags-list-notice = (aviso)
tags-list-not-found = (nenhum destino foi encontrado)

## The dialog タグファイルの作成

tags-make-title = Criar arquivo de tags
tags-make-folder = Pasta do arquivo de tags
tags-make-up = Acima(B)
tags-make-recursive = Incluir as subpastas
tags-make-command-line = Opções da linha de comando
tags-make-create = Criar(O)
tags-make-running = Criando o arquivo de tags.
tags-make-finished = A criação do arquivo de tags foi concluída.
tags-make-failed =
    Falha ao executar o comando de criação de tags.

    { $detail }

## Texts of MATSU Editor in the same dialogs

search-close = Fechar(X)
search-text-hint = Texto a localizar
search-replacement-hint = Texto de substituição
search-line-hint = Número
search-find-name = Texto a localizar
search-find-history = Histórico dos textos a localizar
search-before-name = Texto a substituir
search-before-history = Histórico dos textos a substituir
search-after-name = Texto de substituição
search-after-history = Histórico dos textos de substituição
search-line-name = Número da linha
search-failed = Não foi possível pesquisar: { $reason }
search-replace-failed = Não foi possível substituir: { $reason }
search-no-start-position = Ainda não há uma posição inicial da pesquisa
search-migemo-dictionary-path = O caminho do dicionário do MIGEMO contém um caractere que não pode ser escrito na codificação do sistema.
grep-key-hint = Texto a localizar (vazio: só nomes de arquivos)
grep-folder-hint = Pasta em que pesquisar
grep-exclude-file-hint = Arquivos a ignorar
grep-exclude-folder-hint = Pastas a ignorar
grep-replacement-hint = Texto de substituição
grep-key-name = Texto a localizar
grep-key-history = Histórico dos textos a localizar
grep-file-name = Arquivos
grep-file-history = Histórico de arquivos
grep-folder-name = Pasta
grep-folder-history = Histórico de pastas
grep-exclude-file-name = Arquivos ignorados
grep-exclude-file-history = Histórico de arquivos ignorados
grep-exclude-folder-name = Pastas ignoradas
grep-exclude-folder-history = Histórico de pastas ignoradas
grep-after-name = Texto de substituição
grep-after-history = Histórico dos textos de substituição
grep-progress = Grep em execução, encontrados: { $hits }  { $file }
grep-stop = Interromper
grep-no-result-window = Não foi possível abrir a janela de resultados do Grep: { $reason }
grep-result-not-written = Não foi possível gravar os resultados do Grep
grep-text-changed = O texto em edição mudou durante a pesquisa e nada foi substituído. Execute novamente.
grep-error-scanning = O arquivo muito grande em edição ainda está sendo lido: o Grep com substituição ainda não pode ser usado nele.
grep-result-changed = O arquivo mudou durante a substituição e nada foi substituído nele. [{ $path }]
grep-result-no-temp = Não é possível criar um arquivo temporário na pasta e nada foi substituído. [{ $path }]
grep-result-links = Os arquivos ligados por hard links com outros nomes continuam com o conteúdo antigo. [{ $path }]
grep-result-attributes = A data e a hora de criação, os fluxos nomeados e as ACLs não puderam ser mantidos. [{ $path }]
grep-result-leftover = Não foi possível excluir a cópia temporária { $left }. [{ $path }]
grep-result-line-too-long = A linha { $line } é longa demais ({ $size } MB, limite: { $limit } MB) e não foi pesquisada. [{ $path }]
grep-result-line-too-long-kept = A linha { $line } é longa demais ({ $size } MB, limite: { $limit } MB): não foi pesquisada nem substituída e continua como estava. [{ $path }]
grep-result-no-ranges = este arquivo não pode ser lido por partes
tags-list-title-keyword = Salto de tag por palavra-chave
tags-list-keyword-hint = Palavra-chave
tags-list-name = Tags
tags-list-row = { $keyword }, linha { $line }, { $kind }, { $file }
tags-list-row-with-note = { $keyword }, linha { $line }, { $kind }, { $file }, { $note }
tags-list-keyword-name = Palavra-chave
tags-list-keyword-history = Histórico de palavras-chave
tags-make-browse = Procurar a pasta do arquivo de tags
tags-make-stop = Interromper(X)
tags-make-no-ctags =
    Falha ao executar o comando de criação de tags.

    { $command } não foi encontrado.

    Instale o ctags (como o Universal Ctags) em uma pasta do PATH ou na mesma pasta do MATSU Editor. O MATSU Editor não inclui o ctags.
