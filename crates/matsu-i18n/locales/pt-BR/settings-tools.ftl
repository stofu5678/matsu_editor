### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー,
### 生成 AI.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = Pasta das macros
settings-macro-python-dir = Pasta do Python
settings-macro-name = Nome(&N)
settings-macro-id = Id:
settings-macro-file = Arquivo(&F)
settings-macro-register = Definir(&A)
settings-macro-reload = Recarregar o arquivo a cada execução da macro(&L)
settings-macro-cancel-timer = Tempo até oferecer o cancelamento
settings-macro-cancel-timer-after = s
settings-macro-auto-run = Execução automática:
settings-macro-on-opened = Após criar/abrir(&O)
settings-macro-on-type-changed = Após mudar o tipo(&T)
settings-macro-on-save = Antes de salvar(&S)
settings-macro-list-number = Nº
settings-macro-list-name = Nome da macro
settings-macro-list-file = Nome do arquivo
settings-macro-list-reload = Recarregar
settings-macro-list-auto-run = Exec. auto
settings-macro-choose-dir = Selecionar a pasta das macros

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = Ativar os plugins(&E)
settings-plugin-open-folder = Abrir a pasta(&F)
settings-plugin-search-new = Adicionar novos plugins(&I)
settings-plugin-install-zip = Instalar de um arquivo ZIP(&Z)
settings-plugin-list = Lista de plugins
settings-plugin-remove = Remover(&R)
settings-plugin-option = Configurações(&P)
settings-plugin-readme = ReadMe(&M)
settings-plugin-url = Site de distribuição(&D)
settings-plugin-description = Descrição
settings-plugin-author = Autor
settings-plugin-version = Versão
settings-plugin-list-number = Nº
settings-plugin-list-name = Nome do plugin
settings-plugin-list-state = Estado
settings-plugin-list-folder = Pasta
settings-plugin-state-added = Adicionado
settings-plugin-state-updated = Atualizado
settings-plugin-state-deleted = Removido
settings-plugin-cannot-set-options =
    Não é possível alterar as configurações: o plugin não está carregado nesta janela
    ou a pasta dele é diferente
settings-plugin-cannot-open-readme = Não é possível abrir o arquivo ReadMe
settings-plugin-no-readme = O arquivo ReadMe não foi encontrado{" "}
settings-plugin-cannot-create-folder = Não é possível criar a pasta dos plugins
settings-plugin-no-folder = A pasta dos plugins não existe
settings-plugin-nothing-new = Nenhum plugin novo foi encontrado
settings-plugin-canceled = Cancelado
settings-plugin-remove-question = Deseja remover { $folder } da lista?
settings-plugin-same-id-question =
    O mesmo plugin já está instalado com outro nome. Deseja sobrescrevê-lo?
    {"  "}Sim → usar o novo "{ $new }"
    {"  "}Não → usar "{ $old }", já instalado
settings-plugin-not-installed =
    Não foi possível instalar o plugin "{ $folder }"
    Motivo: { $reason }
settings-plugin-zip-not-installed =
    Não foi possível instalar o plugin "{ $file }"
    Motivo: { $reason }
settings-plugin-zip-question =
    "{ $file }" já está instalado
    Deseja sobrescrevê-lo?
settings-plugin-zip-not-unpacked =
    Falha ao descompactar o plugin ZIP "{ $file }"
    { $reason }
settings-plugin-error-no-definition = Não há arquivo de definição do plugin (plugin.def)
settings-plugin-error-no-id = Não há Plugin.ID
settings-plugin-error-reserved-char = Não é possível usar "{ $characters }" em Plugin.ID
settings-plugin-error-id-digit = Plugin.ID não pode começar com um número
settings-plugin-error-table-full = Não é possível adicionar mais plugins
settings-plugin-error-same-id = Cancelado pelo usuário

## Texts of MATSU Editor: マクロ

settings-macro-dir-ref = ...
settings-macro-dir-ref-name = Procurar a pasta das macros
settings-macro-python-ref = ...
settings-macro-python-ref-name = Procurar a pasta do Python
settings-macro-list = Macros definidas

## Texts of MATSU Editor: プラグイン

settings-plugin-enable-one = Ativar(&V)
settings-plugin-disable-one = Desativar(&N)
settings-plugin-run-test = Testar(&T)
settings-plugin-list-id = ID
settings-plugin-agreed = Arquivos aceitos
settings-plugin-state-enabled = Ativado
settings-plugin-state-disabled = Desativado
settings-plugin-state-changed = Modificado (interrompido)
settings-plugin-state-stopped = Interrompido (falhas repetidas)
settings-plugin-state-not-found = Não encontrado
settings-plugin-state-added-enabled = Adicionado, ativado
settings-plugin-state-updated-enabled = Atualizado, ativado
settings-plugin-state-added-with-reason = Adicionado ({ $reason })
settings-plugin-state-updated-with-reason = Atualizado ({ $reason })
settings-plugin-unsupported-dll = Não é possível usar plugins DLL
settings-plugin-unsupported-vbscript = Não é possível usar VBScript
settings-plugin-unsupported-no-type = Nenhum tipo foi indicado
settings-plugin-unsupported-type = Não é possível usar o tipo "{ $kind }"
settings-plugin-error-id-too-long = Plugin.ID pode ter até 63 caracteres
settings-plugin-error-folder-too-long = O nome da pasta pode ter até 63 caracteres
settings-plugin-box-yes = Sim
settings-plugin-box-no = Não
settings-plugin-box-add = Adicionar
settings-plugin-box-skip = Não adicionar
settings-plugin-box-enable = Ativar
settings-plugin-choose-zip = Escolha um arquivo ZIP
settings-plugin-add-question = Deseja adicionar o plugin "{ $folder }"? (Adicionar não basta para que ele seja executado)
settings-plugin-enable-question = Deseja ativar o plugin "{ $name }"?
settings-plugin-definition-unreadable = Não é possível ler o arquivo de definição do plugin (plugin.def)
settings-plugin-folder-not-found = A pasta do plugin não foi encontrada
settings-plugin-files-unreadable =
    Não foi possível verificar os arquivos do plugin
    Motivo: { $reason }
settings-plugin-files-changed = Os arquivos do plugin mudaram enquanto você os verificava. Pressione "Ativar" novamente
settings-plugin-test-no-window = Não há janela de documento em que executar o plugin
settings-plugin-test-not-enabled = A opção "Ativar os plugins" não está marcada. Marque-a, salve com OK e tente novamente
settings-plugin-test-not-saved = Salve "Ativar os plugins" com OK e tente novamente
settings-plugin-confirm-name = Nome: { $value }
settings-plugin-confirm-author = Autor: { $value }
settings-plugin-confirm-version = Versão: { $value }
settings-plugin-confirm-url = Site de distribuição: { $value }
settings-plugin-confirm-folder = Pasta: { $value }
settings-plugin-confirm-none = (nenhuma informação)
settings-plugin-confirm-folder-not-found = (não encontrada)
settings-plugin-confirm-when = Quando é executado:
settings-plugin-confirm-languages = Linguagens (interpretadores):
settings-plugin-confirm-item = • { $text }
settings-plugin-confirm-language = { $language } ({ $interpreter })
settings-plugin-confirm-unknown-language = Tipo desconhecido pelo MATSU Editor (.{ $extension })
settings-plugin-confirm-warning = Este plugin é executado com as suas permissões, sem nenhuma restrição. Ative somente plugins de uma fonte confiável.
settings-plugin-when-command = Somente quando você o escolhe em um menu, na barra de ferramentas ou pelo teclado
settings-plugin-when-editor-start = Automaticamente ao abrir uma janela
settings-plugin-when-editor-end = Automaticamente ao fechar uma janela
settings-plugin-when-document-open = Automaticamente depois de abrir um arquivo
settings-plugin-when-document-close = Automaticamente antes de fechar um arquivo
settings-plugin-when-before-save = Automaticamente antes de salvar um arquivo
settings-plugin-when-after-save = Automaticamente depois de salvar um arquivo
settings-plugin-when-outline = Durante a análise da estrutura
settings-plugin-when-smart-indent = Automaticamente após inserir uma quebra de linha etc.
settings-plugin-when-complement = Ao procurar sugestões para o preenchimento automático
settings-plugin-when-unknown = (a definição não informa quando)

## シェル

settings-terminal-group-shell = Shell
settings-terminal-shell = Linha de comando(&C):
settings-terminal-example-windows = Exemplo: cmd.exe /K title "MATSU Editor"    pwsh.exe -NoLogo
settings-terminal-example-unix = Exemplo: /bin/zsh -l    /usr/bin/fish --login
settings-terminal-shell-note =
    Escreva o programa e os argumentos como em uma linha de comando.
    Se o campo estiver vazio, será usado o shell padrão do ambiente
    (PowerShell no Windows, shell de login no macOS e no Linux).
    No macOS e no Linux, ~ e $HOME não são expandidos.
settings-terminal-group-scrollback = Histórico de rolagem
settings-terminal-scrollback = Linhas a manter(&L):
settings-terminal-scrollback-note = De 0 a 50000 linhas. Cada guia usa cerca de 29 MB de memória para 10000 linhas.
settings-terminal-new-tabs-note =
    O shell e o número de linhas valem para as guias do shell abertas a partir de agora.
    As guias já abertas não mudam.
settings-terminal-group-keyboard = Teclado
settings-terminal-option-as-meta = Usar Option como Meta(&M)
settings-terminal-option-as-meta-note =
    Ativado: Option + uma tecla envia ESC seguido dessa tecla.
    Desativado: é digitado o caractere obtido com Option.
settings-terminal-problem-quote = Há aspas que não foram fechadas. Do jeito que está, será usado o shell padrão.
settings-terminal-problem-no-program = Não há programa. Do jeito que está, será usado o shell padrão.

## ワンライナー

settings-oneliner-name = Nome(&N)
settings-oneliner-id = Id:
settings-oneliner-command = Comando(&C)
settings-oneliner-register = Definir(&A)
settings-oneliner-output = Local do resultado(&O)
settings-oneliner-output-replace = Substituir
settings-oneliner-output-next-line = Inserir na próxima linha
settings-oneliner-output-window = Janela de saída
settings-oneliner-note =
    O texto selecionado (o documento inteiro, se nada estiver selecionado) é enviado à entrada padrão, e a saída é colocada no local do resultado.
    Escreva o comando em uma única linha. O shell é o da página "Shell".
    Um número sem comando é considerado não definido.
    Para enviar texto a uma IA generativa, use a página "IA generativa".
    Um slot com o estado "Slot de IA generativa" não é executado. Ele não pôde ser movido para a página "IA generativa" e não pode ser alterado aqui (libere espaço naquela página e ele será movido na próxima inicialização).
settings-oneliner-list = One-liners definidos
settings-oneliner-list-number = Nº
settings-oneliner-list-name = Nome
settings-oneliner-list-command = Comando
settings-oneliner-list-output = Local do resultado
settings-oneliner-list-state = Estado
settings-oneliner-state-ai = Slot de IA generativa
settings-oneliner-problem-name-break = O nome não pode conter quebra de linha.
settings-oneliner-problem-command-break = O comando não pode conter quebra de linha. Escreva-o em uma única linha.
settings-oneliner-problem-name-too-long = O nome é longo demais. Ele pode ter até { $max } caracteres (um emoji, por exemplo, conta como 2).
settings-oneliner-problem-command-too-long = O comando é longo demais. Ele pode ter até { $max } caracteres (um emoji, por exemplo, conta como 2).
settings-oneliner-problem-no-command = Não é possível definir o one-liner sem um comando. Escreva um comando ou limpe o nome.
settings-oneliner-problem-ai-slot = Este ainda é um slot de IA generativa e não pode ser alterado. Libere espaço na página "IA generativa" e ele será movido para lá na próxima inicialização.

## 生成 AI

settings-ai-modes-note =
    O modo "a" envia o texto selecionado (o documento inteiro, se nada estiver selecionado) como está. O modo "b" o envia com as instruções que você digitar.
    Escreva um comando que consiga ler o prompt da entrada padrão.
settings-ai-name = Nome(&N)
settings-ai-id = Id:
settings-ai-command = Comando(&C)
settings-ai-register = Definir(&A)
settings-ai-output = Local do resultado(&O)
settings-ai-output-replace = Substituir
settings-ai-output-next-line = Inserir na próxima linha
settings-ai-output-log-only = Somente na guia do log
settings-ai-ask = Confirmar antes de enviar(&K)
settings-ai-template = Modelo(&T)
settings-ai-template-none = (escolha)
settings-ai-template-claude-code = Claude Code
settings-ai-template-codex-cli = Codex CLI
settings-ai-put-template = Inserir modelo(&I)
settings-ai-template-note =
    O modelo insere um exemplo em "Comando" e muda o local do resultado para "Inserir na próxima linha". Ele não contém instruções.
    O texto selecionado é passado como está, como prompt, para a entrada padrão.
    O conteúdo do modelo pode mudar conforme a versão da ferramenta de IA.
settings-ai-log-note =
    O conteúdo enviado e as respostas ficam em uma guia de log somente leitura. O texto pode ser enviado a um serviço externo.
    O MATSU Editor não tem como saber se o comando desativa as ferramentas da IA.
    Escreva o comando em uma única linha. O shell é o da página "Shell". Um número sem comando é considerado não definido.
settings-ai-list = Destinos de IA generativa
settings-ai-list-number = Nº
settings-ai-list-name = Nome
settings-ai-list-command = Comando
settings-ai-list-output = Local do resultado
settings-ai-list-ask = Confirmação
settings-ai-ask-yes = Sim
settings-ai-ask-no = Não
