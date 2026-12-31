### The texts of the one-liners, of sending to a generative AI (the two windows before it, the log), of the options
### of a plugin, of running on a database, and of the shell tab.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## ワンライナー: the dialog

oneliner-title = Digitar um one-liner e executar
oneliner-run = Executar(E)
oneliner-register = Adicionar(T)...
oneliner-place = Local do resultado
oneliner-replace = Substituir(R)
oneliner-next-line = Próxima linha(N)
oneliner-output = Janela de saída(O)
oneliner-input-note = O texto selecionado (ou o documento inteiro, se não houver seleção) é enviado à entrada padrão.
oneliner-line-hint = One-liner (ex.: sort -u)
oneliner-name-hint = Nome
oneliner-history = Histórico
oneliner-no-history = (Sem histórico)
oneliner-register-ok = Adicionar
oneliner-register-back = Voltar
oneliner-no-line = Digite um one-liner.
oneliner-no-line-to-register = Digite o one-liner que deseja adicionar.
oneliner-registered = Adicionado como one-liner { $number }.
oneliner-error-full = Todos os slots de one-liner ({ $max }) estão em uso. Libere espaço nas configurações.
oneliner-error-empty = O one-liner está vazio.
oneliner-error-line-break = Escreva o nome e o one-liner, cada um em uma única linha.
oneliner-error-name-too-long = O nome é longo demais.
oneliner-error-line-too-long = O one-liner é longo demais.
oneliner-error-cannot-register = Não é possível adicionar: { $reason }

## ワンライナー: the messages of a run

oneliner-not-registered = O one-liner { $number } não está definido.
oneliner-ai-slot = Este é um slot de IA generativa. Mova o conteúdo dele para as configurações da IA generativa.
oneliner-cannot-edit = Esta janela não pode ser editada e, por isso, o one-liner não será executado.
oneliner-canceled = O one-liner foi interrompido.
oneliner-failed =
    Falha ao executar o one-liner.

    { $line }

    { $reason }
oneliner-error-shell =
    Não é possível usar as configurações do shell.
    { $reason }
oneliner-error-encoding = O texto de entrada contém caracteres (como emojis) que a codificação do shell (cmd) não consegue representar. O one-liner não foi executado.
oneliner-error-input =
    Não foi possível ler o texto de entrada.
    { $reason }
oneliner-error-shell-start =
    Não foi possível iniciar o shell { $program }.
    { $reason }
oneliner-error-output-too-large = A saída ultrapassou { $size } MiB e a execução foi interrompida. O documento não foi alterado.
oneliner-error-input-unchanged =
    Não foi possível ler o texto de entrada. O documento não foi alterado.
    { $reason }
oneliner-error-cannot-insert =
    Não foi possível inserir o resultado no documento. O documento não foi alterado.
    { $reason }
oneliner-stderr = Saída de erro padrão
oneliner-truncated = (o restante foi omitido)
oneliner-powershell-hint = A seleção pode ser lida com $input (exemplo: $input | ForEach-Object {"{"} $_.ToUpper() {"}"})
oneliner-document-changed = O documento mudou e, por isso, o resultado não foi inserido.
oneliner-log-busy = A execução deste comando foi interrompida porque outro comando já estava em execução.
oneliner-log-closed = O documento foi fechado e, por isso, a execução foi interrompida.
oneliner-log-canceled = Execução interrompida pelo botão "Cancelar".

## 生成 AI: the menu and the messages

ai-send-plain-menu = Enviar como está
ai-send-plain-notice = O texto selecionado é enviado sem alterações, como prompt
ai-send-plain-notice-document = O documento inteiro é enviado sem alterações, como prompt
ai-send-not-registered = O destino de IA generativa { $number } não está definido.
ai-send-no-destination = Nenhum destino de IA generativa está definido.
ai-send-cannot-edit = Esta janela não pode ser editada e, por isso, nada será enviado à IA generativa.
ai-send-no-text = Não há texto para enviar. Nada foi enviado à IA generativa.
ai-send-cannot-read =
    Não foi possível ler o texto a enviar.
    { $reason }
ai-send-no-folder =
    Não foi possível criar a pasta de trabalho.
    { $reason }
ai-send-declined = Você optou por não enviar à IA generativa. Nada foi enviado.
ai-send-not-shown = Não foi possível mostrar a janela de confirmação. Nada foi enviado.
ai-send-changed = O documento ou as configurações mudaram. Nada foi enviado.
ai-send-document-changed = O documento mudou. Nada foi enviado.
ai-send-no-log = Não é possível abrir o log da IA. Nada foi enviado.
ai-send-recorded = Registrado no log da IA ("{ $command }")
ai-send-recorded-part = Somente o início foi registrado no log da IA ("{ $command }")
ai-send-not-recorded = Não restou nenhum registro disto no log da IA.
ai-send-log-declined = Não enviado. "{ $button }" foi escolhido na janela de confirmação ou a janela foi fechada.
ai-send-move-failed = Não foi possível mover os slots de IA generativa dos one-liners para os destinos de IA generativa ([AI]): { $reason }. Eles não funcionarão até que possam ser movidos.
ai-send-moved =
    { $count ->
        [one] { $count } slot de IA generativa dos one-liners foi movido
       *[other] { $count } slots de IA generativa dos one-liners foram movidos
    } para os destinos de IA generativa ([AI]). Os atalhos de teclado, menus personalizados, barras de ferramentas e macros (F_ONELINER_n, OneLinern) que chamavam um slot movido não conseguem mais acioná-lo.
ai-send-move-full =
    Os destinos de IA generativa ([AI]) estão todos em uso: { $count ->
        [one] { $count } slot de IA generativa dos one-liners não pôde ser movido. Ele não funcionará até que haja espaço.
       *[other] { $count } slots de IA generativa dos one-liners não puderam ser movidos. Eles não funcionarão até que haja espaço.
    }

## 生成 AI: the window before sending

ai-confirm-title = Confirmação antes de enviar à IA
ai-confirm-send = Enviar
ai-confirm-dont-send = Não enviar
ai-confirm-dont-ask = Não perguntar novamente (somente para este destino)
ai-confirm-destination = Destino: { $name }
ai-confirm-command = Comando: { $command }
ai-confirm-counts = Caracteres: { $chars } / Linhas: { $lines } / { $size }
ai-confirm-counts-at-least = Caracteres: pelo menos { $chars } / Linhas: { $lines } / { $size }
ai-confirm-large = O texto é grande (mais de { $size }). Verifique se você realmente quer enviar tudo. "{ $button }" está selecionado inicialmente.
ai-confirm-secrets = Aviso: linhas que podem conter segredos (chaves de API, tokens, chaves privadas etc.): { $count }. Elas são mostradas com uma parte oculta.
ai-confirm-secret-line = Linha { $line } ({ $kinds }): { $text }
ai-confirm-secret-separator = ,{" "}
ai-confirm-secret-api-key = chave de API (sk-)
ai-confirm-secret-github = token do GitHub
ai-confirm-secret-gitlab = token do GitLab
ai-confirm-secret-aws = chave de acesso da AWS
ai-confirm-secret-private-key = chave privada
ai-confirm-secret-slack = token do Slack
ai-confirm-secret-google = chave de API do Google
ai-confirm-secret-stripe = chave do Stripe
ai-confirm-secret-jwt = JWT
ai-confirm-secret-bearer = token Bearer
ai-confirm-secret-url-password = senha em uma URL
ai-confirm-more-secrets = Outras linhas: { $count }
ai-confirm-text = Texto a enviar (início e fim; as partes que podem ser segredos estão ocultas)
ai-confirm-empty = (vazio)
ai-confirm-omitted = (linhas omitidas: { $count })
ai-confirm-partly-checked = O texto é grande e, por isso, somente o início foi verificado em busca de linhas que podem conter segredos. O número de caracteres indicado é menor que o real.
ai-confirm-tools-note = O MATSU Editor não tem como verificar se as opções deste comando realmente desativam as ferramentas da IA.
ai-confirm-secrets-note = A verificação de linhas que podem conter segredos se baseia na forma do texto. Alguns segredos não são detectados.
ai-confirm-text-name = Texto a enviar
ai-confirm-secrets-name = Linhas que podem conter segredos

## 生成 AI: the window with instructions

ai-ask-title = Enviar à IA com instruções
ai-ask-instructions = Instruções (o que fazer)
ai-ask-hint = Escreva o que fazer (ex.: Traduza para o inglês)
ai-ask-history = Instruções anteriores (clique para inserir; no campo vazio, também é possível escolher com ↑ e ↓)
ai-ask-destinations = Destino
ai-ask-lead = As instruções e o texto selecionado são reunidos e enviados como estão pela entrada padrão
ai-ask-lead-empty = O campo de instruções está vazio. Digite as instruções para ver aqui o que será enviado (por enquanto, só o texto selecionado é mostrado)
ai-ask-lead-document = As instruções e o documento inteiro são reunidos e enviados como estão pela entrada padrão
ai-ask-lead-empty-document = O campo de instruções está vazio. Digite as instruções para ver aqui o que será enviado (por enquanto, só o documento inteiro é mostrado)
ai-ask-instructions-name = Instruções
ai-ask-history-name = Instruções anteriores

## AI ログ

ai-log-caption = Log da IA
ai-log-tooltip = Log da IA: textos enviados à IA generativa e respostas (mantidos somente na memória e apagados ao fechar a guia)
ai-log-header = Log da IA: textos enviados à IA generativa e respostas (mantidos somente na memória, sem gravação em arquivo; apagados ao fechar a guia)
ai-log-empty = Ainda não há registros.
ai-log-started = Início: { $time }
ai-log-running = Estado: { $running }
ai-log-running-word = em execução
ai-log-ended = Estado: código de saída { $code }, { $time }
ai-log-ended-without-code = Estado: sem código de saída, { $time }
ai-log-seconds = { $seconds } s
ai-log-minutes = { $minutes } min { $seconds } s
ai-log-mode-a = Modo: a (texto selecionado enviado como está)
ai-log-mode-a-document = Modo: a (documento inteiro enviado como está)
ai-log-mode-b = Modo: b (enviado com instruções)
ai-log-mode-a-not-sent = Modo: a (não enviado)
ai-log-mode-b-not-sent = Modo: b (não enviado)
ai-log-command-line = Linha de comando
ai-log-instructions = Instruções
ai-log-input = Entrada
ai-log-answer = Resposta (saída padrão)
ai-log-stderr = Saída de erro padrão
ai-log-characters =
    {" "}({ $count ->
        [one] { $count } caractere
       *[other] { $count } caracteres
    })
ai-log-cut = O texto é longo e, por isso, somente os primeiros { $size } KiB foram mantidos (tamanho original: { $original } bytes).
ai-log-none = (vazio)

## プラグインの設定 (the dialog IDD_PLUGIN_OPTION)

plugin-option-title = Configurações do plugin { $name }
plugin-option-note = Defina as opções do plugin
plugin-option-none = Não há opções que possam ser definidas
plugin-option-item = Item
plugin-option-value = Valor
plugin-option-value-label = Valor:
plugin-option-readme = ReadMe(M)
plugin-option-select-folder = Selecionar: { $label }

## プラグインの設定: texts of MATSU Editor

plugin-option-cannot-save =
    Não foi possível salvar as opções
    Motivo: { $reason }
plugin-option-list-name = Opções
plugin-option-row-name = { $label }, { $value }
plugin-option-on = Ativado
plugin-option-off = Desativado
plugin-option-browse-name = Selecionar pasta
plugin-option-up-name = Aumentar
plugin-option-down-name = Diminuir

## データベースで実行

database-no-place = Não é possível determinar o local do arquivo de configurações das conexões de banco de dados (databases.ini).
database-cannot-read =
    Não é possível ler o arquivo de configurações das conexões.

    { $path }

    { $reason }
database-no-default =
    A conexão de banco de dados a ser usada não está definida.

    { $path }
    Neste arquivo, em Default= da seção [Database], escreva o nome da conexão (a parte "nome" de [Connection.nome]).

    Se quiser apenas escolher uma conexão e executar, use "{ $command }" no menu Ferramentas.
database-cannot-use =
    Não é possível usar a conexão.

    { $path }

    { $reason }
database-problem-name = O nome de conexão { $name } não pode ser usado.
database-problem-kind = Kind={ $value } da conexão { $name } é um tipo desconhecido.
database-problem-encoding = O nome de codificação { $value } da conexão { $name } é desconhecido.
database-problem-no-command = A conexão { $name } não tem Command=.
database-problem-no-default = A conexão indicada em Default={ $name } não está no arquivo.
database-example-question =
    O arquivo de configurações das conexões de banco de dados não existe.

    { $path }

    Deseja criar um arquivo com exemplos?
database-example-create = Criar
database-example-dont-create = Não criar
database-example-made =
    O arquivo foi criado.

    { $path }

    Escolha a conexão a ser usada e escreva o nome dela em Default= de [Database]. Os exemplos de psql, mysql e sqlite3 foram testados com os programas clientes reais; os de sqlplus, sqlcmd e bq, não. Em todos eles, troque os nomes de host, de banco de dados etc. pelos seus. Não escreva senhas.
database-example-failed =
    Não é possível criar o arquivo.

    { $path }

    { $reason }
database-choose-title = Escolher a conexão e executar no banco de dados
database-choose-message = Escolha a conexão a ser usada na execução.
database-choose-password = (o comando parece conter uma senha: { $word }. Não é possível executá-lo)
database-choose-problems = Algumas conexões não podem ser usadas. { $problems }
database-choose-row-name = { $name }, { $kind }, { $command }
database-choose-none =
    Não há conexões para escolher.

    { $path }
    Escreva uma seção [Connection.nome] neste arquivo.
database-password =
    O comando da conexão { $name } parece conter uma senha ({ $word }).

    Não escreva a senha no comando: use o mecanismo do próprio programa cliente (~/.pgpass, mysql_config_editor, Oracle Wallet, gcloud auth, autenticação integrada do Windows etc.). O comando não será executado.
database-save-question =
    { $title }
    foi modificado. Deseja salvá-lo antes de executar no banco de dados?
database-save-yes = Sim
database-save-no = Não
database-not-saved = Não é possível executar o SQL no banco de dados sem salvá-lo em um arquivo.
database-file-name-unreadable = Não é possível executar o arquivo, pois o nome dele não pode ser lido como texto.
database-cannot-run =
    Não é possível executar usando a conexão { $name }.

    { $reason }
database-error-no-file = Não há arquivo para executar.
database-error-file-name = O nome do arquivo contém um caractere ({ $character }) que não pode ser passado ao comando com segurança. Mude o nome antes de executar. Se o comando da conexão for um único comando que começa com um programa cliente, como psql ou mysql, também é possível usar nomes com espaços etc.
database-error-character-space = espaço
database-error-character-wide-space = espaço de largura total
database-error-escape = No comando da conexão, há \ ou ^ imediatamente antes de $F. O nome do arquivo não pode ser passado com segurança: reescreva o comando.
database-error-too-long = O comando é longo demais (máximo de { $max } caracteres). Use um caminho mais curto para o arquivo ou encurte o comando da conexão.

## シェルのタブ

terminal-title = Shell: { $title }
terminal-caption-ended = { $title } (encerrado)
terminal-no-name = Shell
terminal-ended = O shell foi encerrado
terminal-ended-with-code = O shell foi encerrado (código de saída { $code })
terminal-close-one = Há um shell em execução. Se você o fechar, o shell e os programas em execução nele serão encerrados. Deseja fechá-lo?
terminal-close-many = Há { $count } shells em execução. Se você os fechar, os shells e os programas em execução neles serão encerrados. Deseja fechá-los?
terminal-paste-question = { $lines } linhas de texto serão coladas. Em um shell, as linhas coladas podem ser executadas como comandos, um a cada quebra de linha. Deseja colá-las?
terminal-link-question =
    Deseja abrir este link no navegador?
    { $address }
terminal-link-refused =
    Este link não pode ser aberto. Somente links http e https podem ser abertos (e endereços com nome de usuário também não são abertos).
    { $address }
