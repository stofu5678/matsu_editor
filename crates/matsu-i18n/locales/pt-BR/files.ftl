### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## Reading a file

files-open-progress = Lendo { $name } { $percent }% ({ $done } / { $total } MB)
files-open-unreadable =
    '{ $path }'
    Não é possível abrir este arquivo.
    Você não tem permissão de leitura.
files-open-failed =
    '{ $path }'
    Não foi possível abrir o arquivo.
files-open-too-large = O arquivo é grande demais ({ $size } bytes; só é possível abrir arquivos de até { $max } bytes)
files-open-not-exist =
    { $path }
    Este arquivo não existe.

    Quando você salvar o arquivo, ele será criado no disco.
files-open-big-question =
    '{ $path }'
    O arquivo tem { $size } MB ou mais. Deseja abri-lo?
files-open-big-yes = Abrir(Y)
files-open-big-no = Não abrir(N)
files-open-whole-question =
    '{ $path }'
    é um arquivo de { $size } MB em { $encoding }.
files-open-whole-cost = Com esta codificação, o arquivo não pode ser lido por partes: ele será lido e convertido por inteiro. Isso leva tempo e usa de 2 a 3 vezes o tamanho do arquivo em memória. Deseja lê-lo?
files-open-whole-yes = Ler(Y)
files-open-changed-meanwhile = O documento foi modificado durante a leitura: { $path } não foi aberto
files-reload-question =
    { $title }

    Este arquivo foi modificado.
    Se você o recarregar, as modificações serão perdidas. Deseja continuar?
files-reload-yes = Recarregar
files-open-invalid-name = O nome de arquivo acima não é válido. Os seguintes caracteres não podem ser usados em um nome de arquivo: \ / : * ? " < > |{" "}
files-open-no-counterpart = Não há arquivo de cabeçalho (fonte) correspondente
files-insert-read-error = Ocorreu um erro durante a leitura do arquivo.

## Finding the line breaks of a huge file: the status bar, beside other cells

files-scan-progress = Procurando as quebras de linha { $percent }% (linhas: cerca de { $lines })
files-scan-failed = O arquivo continua somente leitura: não foi possível encontrar as quebras de linha ({ $reason })
files-scan-stopped = operação interrompida
files-scan-done = Procura das quebras de linha concluída (linhas: { $lines })
files-scan-jump-waits = O cursor será movido depois da procura das quebras de linha
files-scan-edit-refused = Não é possível editar durante a procura das quebras de linha
files-scan-save-refused = Não é possível salvar durante a procura das quebras de linha.
files-scan-edit-incomplete = Não é possível editar: o arquivo não pôde ser lido até o fim
files-scan-save-incomplete = Não é possível salvar: o arquivo não pôde ser lido até o fim.

## Closing a document or the editor

files-close-question =
    { $title }
    foi modificado. Deseja salvá-lo antes de fechar?
files-close-charset-question =
    { $title }
    O texto não foi modificado,
    mas a codificação foi alterada.
    Deseja salvar antes de fechar?
files-close-save = Salvar(Y)
files-close-dont-save = Não salvar(N)
files-close-exit-question = Deseja fechar todas as janelas de edição abertas e encerrar?
files-close-several-question = Várias janelas de edição serão fechadas ao mesmo tempo. Deseja fechá-las?
files-close-grep-running = O Grep está em execução.
files-close-changed-meanwhile = Não foi fechado: o documento foi modificado enquanto se aguardavam os plugins

## Saving

files-save-save-running = Salvando { $name } (Esc para interromper)
files-save-save-progress = Salvando { $name } { $percent }% ({ $done } / { $total } MB) (Esc para interromper)
files-save-check-running = Verificando { $name } (Esc para interromper)
files-save-check-progress = Verificando { $name } { $percent }% ({ $done } / { $total } MB) (Esc para interromper)
files-save-backup-running = Fazendo backup de { $name } (Esc para interromper)
files-save-backup-progress = Fazendo backup de { $name } { $percent }% ({ $done } / { $total } MB) (Esc para interromper)
files-save-stopped = O salvamento foi interrompido
files-save-running = Não disponível durante o salvamento (Esc para interromper)
files-save-dialog-open = Outra caixa de diálogo "Salvar como" já está aberta
files-save-not-needed = Não foi salvo: não há modificações
files-save-done = Salvo em { $path }
files-save-note-substituted =
    {" "}({ $count ->
        [one] { $count } caractere substituído
       *[other] { $count } caracteres substituídos
    } por "?")
files-save-note-hard-links = {" "}(os outros hard links do arquivo continuam com o conteúdo antigo)
files-save-note = {" "}({ $note })
files-save-note-attributes = A data e a hora de criação, os fluxos nomeados e as ACLs não puderam ser mantidos
files-save-note-leftover = Não foi possível excluir a cópia temporária { $path }
files-save-view-mode = No modo de visualização, não é possível salvar no mesmo arquivo.
files-save-other-window =
    '{ $path }'
    Não é possível salvar o arquivo.
    Ele está em uso em outra janela.
files-save-other-app =
    '{ $path }'
    Não é possível salvar o arquivo.
    Talvez o caminho não exista ou o arquivo esteja em uso por outro aplicativo.
files-changed-outside =
    { $title }
    Este arquivo foi modificado por um editor externo ou outro programa.
files-save-restored-question = Deseja sobrescrever o arquivo com o conteúdo não salvo da sessão anterior?
files-save-restored-yes = Sobrescrever(Y)
files-save-eol-question =
    Os fins de linha estão misturados.
    Deseja converter todos em { $name }, o fim de linha usado ao digitar?
files-save-eol-unify = Converter(Y)
files-save-eol-keep = Salvar como está(N)
files-save-unmappable-question =
    O arquivo será salvo na codificação { $encoding },
    mas alguns caracteres serão perdidos na conversão.
    Deseja continuar o salvamento?
files-save-unmappable-first =
    Primeira ocorrência: linha { $line }, coluna { $column }, caractere [{ $char }] { $code }
    Total de caracteres: { $total }
    "Ir para o caractere" move o cursor até lá sem salvar
files-save-unmappable-total = Total de caracteres: { $total }
files-save-unmappable-continue = Continuar(Y)
files-save-unmappable-stop = Não salvar(N)
files-save-unmappable-go = Ir para o caractere
files-save-failed =
    '{ $path }'
    Não foi possível salvar o arquivo.
files-save-error-read-only = A gravação não é permitida
files-save-error-no-space =
    Não há espaço livre suficiente no disco (até { $needed } MiB necessários, { $available } MiB livres)
    O arquivo original não foi alterado
files-save-error-no-temp =
    Não é possível salvar, pois não é possível criar um arquivo temporário na pasta deste arquivo (este modo de salvar nunca grava diretamente no arquivo original, como no caso de arquivos muito grandes ou da gravação de bytes)
    O arquivo original não foi alterado. Salve com outro nome
files-save-error-put-back =
    Falha na gravação ({ $cause })
    O conteúdo original foi restaurado a partir da cópia. O arquivo original não foi alterado
files-save-error-damaged =
    Falha na gravação ({ $cause }) e também na restauração do conteúdo original ({ $error })
    O arquivo pode estar danificado. Uma cópia do conteúdo original continua em:
    { $copy }
files-save-error-other =
    { $reason }
    O arquivo original não foi alterado
files-write-failed =
    Falha ao gravar o arquivo.

    { $path }
files-write-failed-why =
    Falha ao gravar o arquivo.
    { $path }
    { $reason }
files-write-no-temp =
    '{ $path }'
    Não é possível salvar o arquivo.
    Não é possível criar um arquivo temporário na pasta deste arquivo e, por isso, a gravação não pode ser feita. Salve com outro nome.
files-write-error = Ocorreu um erro durante a gravação do arquivo.

## The backup before a save

files-backup-question =
    Um arquivo de backup será criado antes da modificação.
    Deseja criar este backup?  [Não(N)] salva sem criá-lo: o arquivo é sobrescrito (ou salvo com o novo nome).
files-backup-to-trash = O arquivo de backup criado será colocado na Lixeira.
files-backup-bad-path =
    Ocorreu um erro ao criar o caminho do backup.
    O caminho é longo demais ou tem um formato inválido.
    Deseja sobrescrever o arquivo sem criar um backup?
files-backup-failed = Falha ao criar o backup. Deseja continuar e sobrescrever o arquivo original?
files-backup-delete-failed = Falha ao excluir
files-backup-move-failed = Falha ao mover

## The dialogs for files

files-dialog-open = Abrir arquivo
files-dialog-folder = Selecionar pasta
files-dialog-save = Salvar como
files-dialog-recent-files = Arquivos recentes(&F):
files-dialog-recent-folders = Pastas recentes(&D):
files-dialog-type-user = Definido pelo usuário
files-dialog-type-text = Arquivos de texto
files-dialog-type-all = Todos os arquivos
files-dialog-untitled = Sem título
files-dialog-encoding-key = Codificação(&C):
files-dialog-encoding = Codificação
files-dialog-eol-key = Fim de linha(&E):
files-dialog-eol = Fim de linha
files-dialog-eol-none = Sem conversão
files-dialog-bom = Adicionar BOM
files-dialog-charset-title = Escolher a codificação

## A file that another program changed

files-watch-reload-modified = Se você o recarregar, as modificações serão perdidas. Deseja continuar?
files-watch-reload = Deseja recarregá-lo?
files-watch-button-reload = Recarregar(R)
files-watch-button-close = Fechar(C)
files-watch-button-auto-load = A partir de agora, recarregar se não houver modificações não salvas(L)
files-watch-button-notify = A partir de agora, mostrar somente uma mensagem(M)
files-watch-button-stop = Não monitorar mais as atualizações(N)
files-watch-updated = ★Arquivo atualizado às { $time }

## Locking a file

files-lock-failed-read-write =
    { $path }
    Não foi possível bloquear o arquivo com "Impedir leitura e gravação".
    O bloqueio deste arquivo não está em vigor no momento.
files-lock-failed-write =
    { $path }
    Não foi possível bloquear o arquivo com "Impedir gravação".
    O bloqueio deste arquivo não está em vigor no momento.
files-lock-line-write = Você bloqueou este arquivo: outros processos não podem sobrescrevê-lo.
files-lock-line-read-write = Você bloqueou este arquivo: outros processos não podem lê-lo nem gravá-lo.
files-lock-line-none = Você não bloqueou este arquivo.

## The file property (STR_DLGFLPROP_...)

files-property-name = Nome do arquivo  { $path }
files-property-encoding = Codificação  { $encoding }
files-property-encoding-bom = Codificação  { $encoding } com BOM
files-property-eol = Fim de linha  { $name }
files-property-lines = Linhas  { $count }
files-property-rows = Linhas exibidas  { $count }
files-property-view-mode = Aberto no modo de visualização.
files-property-modified = Foi modificado.
files-property-not-modified = Não foi modificado.
files-property-file-info = --Informações do arquivo-----------------
files-property-attributes = Atributos do arquivo{"  "}
files-property-attributes-read-only = Atributos do arquivo  /Somente leitura
files-property-created = Criado em  { $time }
files-property-updated = Modificado em  { $time }
files-property-accessed = Acessado em  { $time }
files-property-size =
    Tamanho do arquivo  { $size ->
        [one] { $size } byte
       *[other] { $size } bytes
    }
files-property-time = { $day }/{ $month }/{ $year } { $time }

## Keeping the documents that are not saved

files-unsaved-off = O recurso que mantém os documentos não salvos foi desativado.
files-unsaved-clear-question = Deseja excluir o que foi mantido até agora (as cópias que permitem restaurar os documentos na próxima inicialização)?
files-unsaved-clear-delete = Excluir
files-unsaved-clear-keep = Manter
files-unsaved-copy-failed = Algumas cópias de documentos não salvos não podem ser gravadas ou excluídas.
files-unsaved-locked = Os documentos não salvos não são mantidos: outra instância do MATSU Editor está usando a pasta.
files-unsaved-no-folder = Não é possível usar a pasta onde ficam os documentos não salvos.
files-unsaved-clear-failed = Não foi possível excluir as cópias mantidas: outra instância do MATSU Editor está usando a pasta ou ela não pode ser usada.
files-unsaved-too-big = O conteúdo não salvo não é mantido, pois é grande demais.
files-unsaved-restored =
    { $count ->
        [one] { $count } documento não salvo da sessão anterior foi restaurado.
       *[other] { $count } documentos não salvos da sessão anterior foram restaurados.
    }
files-unsaved-restored-changed =
    { $count ->
        [one] O arquivo de { $count } documento foi modificado no disco.
       *[other] Os arquivos de { $count } documentos foram modificados no disco.
    }
files-unsaved-restored-rejected =
    { $count ->
        [one] { $count } documento não pôde ser lido e foi movido para a pasta "rejected".
       *[other] { $count } documentos não puderam ser lidos e foram movidos para a pasta "rejected".
    }
files-unsaved-restored-separator = {" "}

## The status bar and the message boxes of a window

files-function-not-ready = Ainda não disponível: { $name }
files-no-file = Não disponível: o documento não tem arquivo
files-shell-unavailable = Não disponível neste ambiente: { $what }
files-shell-failed = Não foi possível abrir: { $reason }
files-shell-tab-failed = Não é possível iniciar o shell: { $reason }
files-settings-problems = matsu.ini: { $first } (outros problemas: { $count })
files-tag-jump-failed = Não é possível fazer o salto de tag
files-tag-jump-back-failed = Não é possível voltar do salto de tag
files-reconvert-failed = Não é possível reconverter: { $reason }
files-pane-macro-running = Não é possível desfazer esta divisão enquanto uma macro está em execução nela
files-no-profile-place = Não há um local para a lista de perfis
files-codes-character = Caractere:

## The preview of a document in a tab

preview-caption = Visualização: { $title }
preview-header = Visualização de { $format }: { $name }
preview-header-too-large = {" "}(Sem visualização, pois o arquivo é grande. Somente arquivos de { $max } MiB ou menos são exibidos)
preview-header-cut = {" "}(Somente os primeiros { $size } KiB são exibidos, pois o arquivo é grande)
preview-too-large = Sem visualização, pois o arquivo é grande (somente arquivos de { $max } MiB ou menos são exibidos).

## Editing: the message boxes and the status bar

edit-copy-too-big = A seleção é grande demais ({ $size } MB, limite: { $max } MB) e não pode ser copiada. Reduza o intervalo e tente novamente.
edit-cut-too-big = A seleção é grande demais ({ $size } MB, limite: { $max } MB) e não pode ser recortada. Nenhum texto foi excluído. Reduza o intervalo e tente novamente.
edit-copy-html-long-line = A seleção tem uma linha longa demais ({ $size } MB, limite: { $max } MB) e o HTML colorido não pode ser copiado. Reduza o intervalo e tente novamente.
edit-sort-too-big = O intervalo é grande demais ({ $size } MB, limite: { $max } MB) e não pode ser classificado. Nenhum texto foi alterado. Reduza o intervalo e tente novamente.
edit-merge-too-big = O intervalo é grande demais ({ $size } MB, limite: { $max } MB) para excluir as linhas repetidas. Nenhum texto foi alterado. Reduza o intervalo e tente novamente.
edit-trim-too-big = O intervalo é grande demais ({ $size } MB, limite: { $max } MB) para excluir os espaços do início ou do fim das linhas. Nenhum texto foi alterado. Reduza o intervalo e tente novamente.
edit-convert-too-big = O intervalo é grande demais ({ $size } MB, limite: { $max } MB) e não pode ser convertido. Nenhum texto foi alterado. Reduza o intervalo e tente novamente.
edit-merged =
    { $count ->
        [one] { $count } linha repetida foi excluída.
       *[other] { $count } linhas repetidas foram excluídas.
    }
edit-nothing-to-merge = Nenhuma linha igual à anterior foi encontrada.
edit-unindent-selection-only = ★Diminuir o recuo: somente com uma seleção

## The right-click menu of the help for keywords

keyhelp-copy = Copiar a descrição da palavra-chave para a área de transferência
keyhelp-open = Abrir o dicionário de palavras-chave

## The header and the footer of a page, the title of a window

print-not-saved = (Não salvo)
print-preview-only = (Disponível somente na visualização de impressão)
print-no-printable-area = Erro na configuração da página: não há área de impressão
print-layout-stopped = O layout foi interrompido

## Read aloud by a screen reader, not drawn

a11y-editor = Editor de texto
a11y-print-preview = Visualização de impressão
a11y-separator = {", "}
a11y-checked = marcado
a11y-unavailable = indisponível
