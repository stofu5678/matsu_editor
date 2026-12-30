### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## Texts of Sakura Editor

macro-cannot-write = Não foi possível criar o arquivo de macro. { $path }: { $reason }
macro-nothing-to-save = Não há nenhuma macro que possa ser salva. Somente macros de teclado podem ser salvas.
macro-registered-failed = Falha ao executar a macro { $number } ({ $file }).
plugin-zip-unreadable = Não é possível acessar o arquivo ZIP ({ $reason })
macro-running = Executando uma macro...

## Texts of MATSU Editor: macros

macro-continue = Continuar
macro-box-title = Macro do MATSU Editor
macro-box-abort = Anular
macro-box-retry = Repetir
macro-box-ignore = Ignorar
macro-box-yes = Sim
macro-box-no = Não
macro-box-try-again = Tentar novamente
macro-box-continue = Continuar
macro-open-button = Abrir
macro-save-title = Salvar a macro de teclado
macro-save-button = Salvar
macro-load-title = Carregar macro de teclado
macro-load-button = Carregar
macro-run-title = Executar macro
macro-run-button = Executar
macro-type-every-macro = Todas as macros compatíveis
macro-type-key-macro = Macro de teclado
macro-output = Saída da macro
macro-output-running = Saída da macro (em execução)
macro-output-stop = Interromper
macro-output-close = Fechar
macro-output-lines = Saída
macro-output-line-rest =
    { $count ->
        [one] … (mais { $count } caractere)
       *[other] … (mais { $count } caracteres)
    }

## Texts of MATSU Editor: why a macro does not run

macro-busy = Uma macro está em execução
macro-no-temporary-folder = Não é possível criar uma pasta temporária: { $reason }
macro-bad-text = Texto da macro: { $reason }
macro-unknown-kind = O tipo de macro { $kind } não pode ser usado. Use um destes: mac, mjs, js, cjs, ts, py, rb, php, ps1, pl, lua, mruby, upy
macro-unknown-extension = { $path }: a extensão de uma macro deve ser uma destas: .mac, .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby, .upy
macro-unknown-script-extension = { $path }: a extensão de uma macro deve ser uma destas: .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby, .upy
macro-calls-itself = { $path }: a macro chama a si mesma
macro-nested-too-deep = { $path }: há macros aninhadas demais (máximo de { $max } níveis)
macro-only-on-macos = As macros em { $language } só podem ser executadas no macOS (o osascript é necessário)
macro-cannot-prepare = Falha ao preparar a macro: { $reason }
macro-cannot-read = Não foi possível ler { $path } (salve-o em UTF-8): { $reason }
macro-cannot-start = Não foi possível iniciar { $language } ({ $program }): { $reason }. Verifique se está instalado e se o local indicado está correto
macro-cannot-choose-file = Não é possível escolher um arquivo: { $reason }

## Texts of MATSU Editor: the run of a macro, in the panel and the status bar

macro-started = Iniciando a macro { $name }
macro-ended = Macro { $name }: { $result }
macro-result-timed-out = Execução interrompida: o tempo limite foi atingido ({ $seconds } s)
macro-result-stopped = Execução interrompida
macro-result-ended = Execução concluída normalmente (código de saída 0)
macro-result-failed = Execução encerrada com erro (código de saída { $code })
macro-result-crashed = Execução encerrada de forma anormal ({ $status })
macro-result-no-python = { $result }. O Python não foi encontrado. Verifique se está instalado
macro-key-stopped = A macro de teclado parou na chamada { $count } ({ $name })
macro-key-stopped-because = A macro de teclado parou na chamada { $count } ({ $name }): { $reason }

## Texts of MATSU Editor: why a plugin does not run
## 「有効にする」 is settings-plugin-enable-one, 「プラグインを有効にする」 is settings-plugin-enable, and OK is the button of the
## settings

plugin-waiting = Aguardando um plugin
plugin-command-unusable = Este comando de plugin não pode ser usado agora (o plugin não está ativado ou não foi carregado)
plugin-not-registered = Este plugin não está mais na lista
plugin-not-saved = Este plugin ainda não foi salvo. Salve com OK e tente novamente
plugin-no-definition = Não é possível ler plugin.def
plugin-not-enabled = Não está ativado. Pressione "Ativar", salve com OK e tente novamente
plugin-files-changed = Interrompido porque os arquivos mudaram. Pressione "Ativar" novamente
plugin-no-command = Este plugin não tem comandos
plugin-jack-gone = Este plugin não usa mais este ponto de extensão
plugin-jack-needs-resident = Somente um plugin residente (UseCache=1 em [Wsh] ou Resident=1 em [Matsu] no plugin.def) pode usar este ponto de extensão
plugin-unknown-handler = { $handler } não pode ser executado. O manipulador de um plugin deve ter uma destas extensões: .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript (somente no macOS), .lua, .mruby, .upy
plugin-stopped = Interrompido após falhas repetidas. Pressione "Ativar" novamente para restabelecê-lo
plugin-stopped-short = Interrompido após falhas repetidas
plugin-call-running = A chamada anterior ainda não terminou
plugin-handler-outside = { $handler } está fora da pasta do plugin. Somente os arquivos dessa pasta podem ser executados
plugin-file-not-agreed = { $path } é diferente do arquivo que você autorizou. Pressione "Ativar" novamente
plugin-files-too-large = Não é possível repassar os arquivos do plugin: eles ultrapassam { $size } MiB
plugin-files-too-many = Não é possível repassar os arquivos do plugin: há arquivos demais

## Texts of MATSU Editor: the call of a plugin, in the panel, the status bar and the outline
## $name: the name of the plugin; $jack: the event, or Command; $handler: the file of the handler

plugin-busy = Plugin { $name }: não pode ser executado enquanto outro plugin ou uma macro está em execução
plugin-started = Plugin { $name }: iniciando { $jack } ({ $handler })
plugin-call = Plugin { $name }: { $jack } ({ $handler })
plugin-result-ended = Concluído normalmente
plugin-result-failed = Encerrado com erro
plugin-result-died = O processo do plugin terminou ({ $reason })
plugin-message = Plugin { $name }: { $message }
plugin-jack-message = Plugin { $name }: { $jack }: { $message }
plugin-failed-because = Plugin { $name }: { $result }: { $reason }
plugin-ended-early = Plugin { $name }: interrompido antes de terminar
plugin-now-stopped = Este plugin foi interrompido após falhas repetidas. Pressione "Ativar" novamente para restabelecê-lo

## Texts of MATSU Editor: why a ZIP file of a plugin is not installed
## They stand after a line of settings-plugin-zip-not-installed or settings-plugin-zip-not-unpacked.
## $name: a path in the ZIP file

plugin-zip-not-zip = Não é possível lê-lo como arquivo ZIP
plugin-zip-zip64 = Arquivos ZIP64 não são compatíveis
plugin-zip-split = Arquivos ZIP divididos em várias partes não são compatíveis
plugin-zip-encrypted = Arquivos ZIP criptografados não são compatíveis
plugin-zip-method = O método de compactação deste arquivo ZIP não é compatível
plugin-zip-too-large = O arquivo ZIP é grande demais (máximo: { $size } MiB)
plugin-zip-too-many-files = O arquivo ZIP contém arquivos demais (máximo: { $count })
plugin-zip-contents-too-large = O conteúdo do arquivo ZIP é grande demais (máximo: { $size } MiB por arquivo, { $total } MiB no total)
plugin-zip-not-one-folder = O primeiro nível do arquivo ZIP deve conter uma única pasta, a do plugin
plugin-zip-bad-folder-name = O nome da pasta de um plugin pode ter até { $max } caracteres e não pode começar com ponto
plugin-zip-unsafe-path = Há um caminho que não pode ser usado: { $name }
plugin-zip-special-file = Links e arquivos de dispositivo não podem ser incluídos: { $name }
plugin-zip-duplicate = O mesmo caminho aparece duas vezes: { $name }
plugin-zip-corrupt = O conteúdo do arquivo ZIP está danificado: { $name }
plugin-zip-cannot-write = Falha ao descompactar ({ $reason })
plugin-zip-id-characters = Plugin.ID contém um caractere que não pode ser usado
