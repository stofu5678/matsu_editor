### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索,
### キー割り当て, 強調キーワード, 支援.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = Copiar
settings-edit-add-crlf-when-copy = Copiar com quebra de linha em cada quebra automática(&C)
settings-edit-copy-and-disable-selection = Desfazer a seleção depois de copiar(&R)
settings-edit-enable-no-select-copy = Permitir copiar sem seleção(&E)
settings-edit-enable-line-mode-paste = Permitir colar em modo de linha(&L)
settings-edit-convert-eol-paste = Converter os fins de linha ao colar(&P)
settings-edit-group-drag-drop = Arrastar e soltar
settings-edit-use-ole-drag-drop = Editar arrastando e soltando(&D)
settings-edit-use-ole-drop-source = Permitir arrastar texto desta janela(&S)
settings-edit-group-overwrite = Modo de sobrescrever
settings-edit-not-overwrite-crlf = Não sobrescrever os fins de linha(&N)
settings-edit-overwrite-fix-mode = Completar com espaços conforme a largura dos caracteres(&F)
settings-edit-overwrite-box-delete = Excluir a seleção ao digitar em modo retangular(&G)
settings-edit-group-clickable-url = URLs clicáveis
settings-edit-select-clicked-url = Selecionar a URL com um clique(&U)
settings-edit-group-open-dialog-dir = Pasta inicial das caixas de diálogo de arquivo
settings-edit-open-dialog-dir-current = Pasta atual(&U)
settings-edit-open-dialog-dir-recent = Pasta recente(&M)
settings-edit-open-dialog-dir-selected = Pasta especificada(&F)
settings-edit-open-dialog-sel-dir-browse = ...
settings-edit-open-dialog-sel-dir-title = Selecionar a pasta inicial das caixas de diálogo de arquivo
settings-edit-vista-style-file-dialog = Caixas de diálogo de arquivo no estilo do Vista(&I)
settings-edit-group-other = Outros
settings-edit-enable-ext-eol = Ativar os fins de linha NEL, PS e LS(&O)
settings-edit-box-select-lock = Travar a seleção ao mover o cursor na seleção retangular(&B)

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = Bloqueio de arquivos
settings-file-share-mode = Bloqueio(&H)
settings-file-share-mode-none = Nenhum
settings-file-share-mode-deny-write = Impedir gravação
settings-file-share-mode-deny-read-write = Impedir leitura e gravação
settings-file-check-file-time-stamp = Monitorar atualizações(&W)
settings-file-autoload-delay = Espera antes de recarregar automaticamente(&A)
settings-file-uneditable-if-unwritable = Impedir a edição se a gravação não for permitida(&N)
settings-file-group-save = Salvamento de arquivos
settings-file-enable-unmodified-overwrite = Salvar mesmo sem modificações(&S)
settings-file-auto-save = Salvar automaticamente(&U)
settings-file-auto-save-interval-before = A cada(&I)
settings-file-auto-save-interval-after = min
settings-file-group-no-filter-save = Lista de arquivos de "Salvar como" com o tipo [Definido pelo usuário]
settings-file-no-filter-save-new = Mostrar todos os arquivos ao salvar um documento novo(&O)
settings-file-no-filter-save-file = Mostrar todos os arquivos ao salvar um arquivo existente(&F)
settings-file-group-open = Abertura de arquivos
settings-file-drop-file-and-close = Soltar um arquivo equivale a "Fechar e abrir"(&L)
settings-file-drop-file-and-close-note = ← Obs.: só o primeiro arquivo solto é aberto
settings-file-drop-file-num-max-before = Soltar no máximo(&M)
settings-file-drop-file-num-max-after = arquivos por vez
settings-file-restore-cur-position = Restaurar a posição do cursor ao abrir um arquivo(&C)
settings-file-restore-bookmarks = Restaurar os marcadores ao abrir um arquivo(&B)
settings-file-auto-mime-decode = Decodificar cabeçalhos codificados em MIME ao abrir um arquivo(&D)
settings-file-query-if-code-change = Perguntar se a codificação for diferente da usada na última vez(&Q)
settings-file-alert-if-file-not-exist = Avisar se o arquivo a abrir não existir(&E)
settings-file-alert-if-large-file = Avisar se o arquivo a abrir for grande(&T)
settings-file-alert-file-size-after = MB ou mais

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = Abreviar caminhos longos(&L)
settings-file-name-short-path-max-width = Caracteres(&N)
settings-file-name-group-list = Exibição simplificada dos nomes de arquivos(&I)
settings-file-name-list-from-title = Antes da substituição
settings-file-name-list-to-title = Depois da substituição
settings-file-name-list-from = Substituir(&F)
settings-file-name-list-to = Por(&R)
settings-file-name-list-full = Não é possível adicionar mais itens.

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = Criação de backups
settings-backup-on = Criar backup ao salvar(&K)
settings-backup-advanced = Configurações detalhadas(&A)
settings-backup-type-bak = Extensão trocada por .bak (somente 1 versão)(&B)
settings-backup-type-numbered = Extensão trocada por um número sequencial (.b00 a .b98)(&G)
settings-backup-retain-ext = Manter a extensão original(&R)
settings-backup-generations = Número de versões mantidas (1-99)(&N)
settings-backup-type-date = Data e hora do salvamento acrescentadas ao fim do nome do arquivo(&E)
settings-backup-type-previous-date = Data e hora do salvamento anterior acrescentadas ao fim do nome do arquivo(&U)
settings-backup-year = Ano(&Y)
settings-backup-month = Mês(&M)
settings-backup-day = Dia(&D)
settings-backup-hour = H(&H)
settings-backup-min = Min(&I)
settings-backup-sec = S(&S)
settings-backup-advanced-help =
    Configurações detalhadas
    $x : nome da pasta x níveis acima (0-9)
    {"*"} : extensão

    %Y/%m/%d : ano, mês, dia; %y: ano com 2 dígitos
    %H:%M:%S: horas, minutos, segundos
    %% : símbolo '%'
settings-backup-advanced-type-now = Usar a data e a hora do salvamento
settings-backup-advanced-type-previous = Usar a data e a hora da modificação anterior do arquivo
settings-backup-folder-on = Criar na pasta especificada(&P)
settings-backup-folder-removable = Só para arquivos em mídias removíveis(&L)
settings-backup-folder = Nome da pasta(&F)
settings-backup-folder-browse = &...
settings-backup-dust-box = Colocar os backups na Lixeira(&X)
settings-backup-dialog = Confirmar antes de criar(&V)

## 書式 (the dialog IDD_PROP_FORMAT)

settings-format-group-date = Formato da data
settings-format-date-standard = Padrão(&S)
settings-format-date-custom = Personalizado(&C)
settings-format-date = &D:
settings-format-group-time = Formato da hora
settings-format-time-standard = Padrão(&N)
settings-format-time-custom = Personalizado(&U)
settings-format-time = &T:
settings-format-group-heading-marks = Marcas de título(&R)
settings-format-group-quote-string = Marca de citação(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = Pesquisa / substituição / Grep
settings-search-caret-text-for-search = Usar o texto sob o cursor como texto de pesquisa padrão(&C)
settings-search-inherit-key-other-view = Localizar próxima/anterior: usar as condições alteradas em outras visualizações(&I)
settings-search-regexp-lib = Biblioteca de expressões regulares(&L)
settings-search-group-grep = Grep
settings-search-grep-exit-confirm = Perguntar se deseja salvar no modo Grep(&V)
settings-search-grep-real-time = Mostrar em tempo real(&R)
settings-search-group-grep-tag-jump = Salto de tag a partir dos resultados do Grep
settings-search-gtjw-return = Salto de tag com Enter(&E)
settings-search-gtjw-ldblclk = Salto de tag com clique duplo(&W)
settings-search-group-tag-jump = Salto de tag
settings-search-tag-jump-mode = Pesquisa nos arquivos de tags(&T):
settings-search-tag-jump-mode-keyword = Pesquisa por palavra-chave nos arquivos de tags(&K):
settings-search-tag-jump-mode-first = Não pesquisar no próximo arquivo
settings-search-tag-jump-mode-hit = Se houver resultado, não pesquisar no próximo arquivo
settings-search-tag-jump-mode-exact = Se houver correspondência exata, não pesquisar no próximo arquivo
settings-search-tag-jump-mode-all = Pesquisar no próximo arquivo

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = Categoria(&K)
settings-keys-functions = Função(&F)
settings-keys-assigned = Teclas atribuídas à função(&G)
settings-keys-shift = Shift(&S)
settings-keys-ctrl = Ctrl(&C)
settings-keys-alt = Alt(&L)
settings-keys-assign = Atribuir(&B)
settings-keys-release = Remover(&R)
settings-keys-import = Importar(&I)...
settings-keys-export = Exportar(&X)...
settings-keys-keys = Tecla(&Y)
settings-keys-key-function = Função atribuída à tecla
settings-keys-unassigned = Não atribuída
settings-keys-wrong-format =
    O formato do arquivo de atalhos de teclado está incorreto.

    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

settings-keyword-set = Nome do conjunto
settings-keyword-add-set = Adicionar conjunto(&M)
settings-keyword-rename-set = Renomear(&H)
settings-keyword-delete-set = Excluir conjunto(&R)...
settings-keyword-group-words = Palavras-chave destacadas(&K)
settings-keyword-info = (máx. { $max } caracteres por palavra, palavras-chave: { $count }, livres: { $free })
settings-keyword-edit-word = Editar(&E)
settings-keyword-case = Diferenciar maiúsculas de minúsculas(&C)
settings-keyword-clean = Organizar(&O)
settings-keyword-import = Importar(&I)...
settings-keyword-export = Exportar(&X)...
settings-keyword-sets-full =
    É possível adicionar no máximo { $count } conjuntos.
    {""}
settings-keyword-words-full =
    O número máximo de palavras-chave foi atingido.
    {""}
settings-keyword-clean-question = Deseja excluir as palavras-chave que não podem ser destacadas com as configurações atuais?
settings-keyword-import-full = Não foi possível adicionar algumas palavras-chave, pois o número máximo foi atingido.
settings-keyword-delete-set-question =
    O conjunto "{ $name }" será excluído.
    Depois de excluído, ele deixará de ter efeito.
    Este conjunto está atribuído aos seguintes tipos de arquivo:

    { $types }

    Deseja continuar?

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = Preenchimento automático
settings-support-hokan-keys = Tecla que confirma a sugestão
settings-support-hokan-return = Enter(&E)
settings-support-hokan-tab = Tab(&T)
settings-support-hokan-right = →(&R)
settings-support-group-ext-help = Ajuda externa(&L)
settings-support-ext-help-ref = (&1)...
settings-support-group-ext-html-help = Ajuda HTML externa(&P)
settings-support-ext-html-help-ref = (&2)...
settings-support-html-help-single = Não abrir vários visualizadores(&N)
settings-support-group-key-help = Ajuda de palavras-chave
settings-support-font-button = Fonte(&F)...
settings-support-group-migemo = Configurações do Migemo
settings-support-migemo-dll = DLL(&M)
settings-support-migemo-dll-ref = (&3)...
settings-support-migemo-dict = Dicionário(&I)
settings-support-migemo-dict-ref = (&4)...
settings-support-migemo-dict-title = Escolha a pasta do dicionário

## Texts of MATSU Editor

settings-file-keep-unsaved = Manter os documentos não salvos e restaurá-los na próxima inicialização(&K)
settings-file-keep-unsaved-no-ask = Não perguntar se deseja salvar ao encerrar(&Z)
settings-file-huge-file-size-mb-after = MB ou mais: abrir o arquivo lendo-o por partes(&H)
settings-backup-folder-title = Selecionar a pasta dos backups
settings-keys-import-title = Importar atalhos de teclado
settings-keys-import-button = Importar
settings-keys-export-title = Exportar atalhos de teclado
settings-keys-export-button = Salvar
settings-keys-unusable-mouse = O MATSU Editor não procura esta ação nos atalhos de teclado.
settings-keys-unusable-pc98 = Esta tecla existe no teclado do PC-98 e não pode ser pressionada no MATSU Editor.
settings-keyword-name = Nome do conjunto(&N)
settings-keyword-word = Palavra-chave(&W)
settings-keyword-import-title = Importar palavras-chave
settings-keyword-export-title = Exportar palavras-chave
settings-keyword-export-button = Salvar
settings-keyword-changed-elsewhere =
    Os conjuntos de palavras-chave não foram salvos, pois foram alterados em outro lugar depois que esta caixa de diálogo foi aberta.
    Abra a caixa de diálogo novamente.
settings-support-ext-help-title = Selecionar o arquivo de ajuda externa
settings-support-ext-html-help-title = Selecionar o arquivo de ajuda HTML externa
settings-support-migemo-dll-title = Selecionar a biblioteca Migemo
settings-edit-open-dialog-sel-dir-name = Pasta especificada
settings-edit-open-dialog-sel-dir-browse-name = Selecionar a pasta especificada
settings-file-alert-file-size-name = Tamanho dos arquivos que geram aviso (MB)
settings-file-huge-file-size-mb-name = Tamanho dos arquivos lidos por partes (MB)
settings-file-name-list-name = Exibição simplificada dos nomes de arquivos
settings-backup-file-name = Formato do nome do backup (configurações detalhadas)
settings-backup-folder-browse-name = Selecionar a pasta dos backups
settings-format-heading-marks-name = Marcas de título
settings-format-quote-string-name = Marca de citação
settings-support-ext-help-name = Ajuda externa
settings-support-ext-help-ref-name = Selecionar o arquivo de ajuda externa
settings-support-ext-html-help-name = Ajuda HTML externa
settings-support-ext-html-help-ref-name = Selecionar o arquivo de ajuda HTML externa
settings-support-migemo-dll-ref-name = Selecionar a DLL
settings-support-migemo-dict-ref-name = Selecionar o dicionário
