### The texts of the parts without a window of their own: the output of commands, printing, the dialogs and the
### windows of the system, and the settings of an older place. The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Portuguese. All the texts were written for MATSU Editor (docs/translation/pt-BR.md).

## Texts of Sakura Editor

system-box-title = MATSU Editor ({ $bits })
system-exec-stopped = Interrompido.
system-exec-exit-code = Código de saída: { $code }

## Texts of MATSU Editor: the dialogs of the system for files

system-dialog-unavailable = Não é possível usar a caixa de diálogo de arquivos: { $reason }
system-dialog-failed = Falha na caixa de diálogo de arquivos: { $reason }
system-portal-failed = o portal retornou uma falha
system-portal-no-name = A conexão D-Bus não tem nome
system-portal-no-answer = O portal não responde

## Texts of MATSU Editor: printing

system-print-no-dialog = Não é possível mostrar a caixa de diálogo de impressão
system-print-no-token = A resposta do portal de impressão não contém um token
system-print-failed = Não foi possível imprimir
system-print-saved-instead = Não é possível usar o portal de impressão ({ $reason }). O PDF foi salvo em { $path }
system-print-not-saved = Não é possível usar o portal de impressão ({ $reason }). O PDF também não pode ser salvo: { $error }
system-print-bad-paper = O tamanho do papel não é válido
system-print-no-pdf = Não é possível criar o PDF: { $reason }
system-print-unreadable-font = Não é possível ler a fonte
system-print-no-font = A fonte de impressão { $font } não foi encontrada (é possível indicar uma com { $variable })
system-print-dialog-error = Erro { $code } da caixa de diálogo de impressão
system-print-no-printer = Não é possível abrir a impressora { $printer }
system-print-no-resolution = Não é possível obter a resolução da impressora
system-print-cannot-make-font = Não é possível criar a fonte de impressão { $font }
system-print-cannot-start = Não é possível iniciar a impressão
system-print-cannot-start-page = Não é possível iniciar uma página
system-print-cannot-draw = Não é possível desenhar o texto
system-print-cannot-end-page = Não é possível finalizar uma página
system-print-cannot-end = Não é possível finalizar a impressão

## Texts of MATSU Editor: the association of file types (Linux)

system-association-not-installed = { $file } não foi encontrado. Instale o MATSU Editor pelo .deb ou .rpm, ou coloque este arquivo em ~/.local/share/applications/ como indica o README.txt do tar.gz.
system-association-busy = Outra instância do MATSU Editor está alterando as mesmas associações. Aguarde o término e clique novamente.

## Texts of MATSU Editor: what the system cannot do with a window or an input method

system-not-win32-window = não é uma janela Win32
system-doc-icon-unsupported = neste sistema, o ícone da janela não pode mudar conforme o documento
system-ime-unsupported = neste sistema, um programa não pode ligar ou desligar o IME nem escolher o modo de entrada dele
system-ime-no-context = não é possível obter o contexto de entrada
system-reconvert-unsupported = neste sistema, um programa não pode iniciar uma reconversão (inicie-a pelo método de entrada em japonês)
system-reconvert-not-accepted = o método de entrada em japonês em uso não aceita a reconversão
system-reconvert-refused = o método de entrada em japonês não aceitou a reconversão
system-window-placement = Disposição das janelas (um compositor Wayland não permite que um programa mova as próprias janelas)
system-window-topmost = Sempre visível
system-window-restore = Restauração do tamanho da janela
system-window-work-area = Obtenção da área de trabalho
system-window-position = Obtenção da posição da janela
system-window-move = Movimentação da janela
system-window-change-topmost = Alternância de "Sempre visível"
system-window-not-appkit = Janela que não é do AppKit
system-window-main-thread = Obtenção da tela na thread principal
system-window-screen = Obtenção da tela

## Texts of MATSU Editor: the settings of an older place, told once at the start
## $from and $to: a file or a folder

system-settings-copied = As configurações da pasta do programa foram copiadas para a pasta de configurações do usuário (de { $from } para { $to }; o arquivo original foi mantido como estava)
system-settings-not-copied = Não foi possível migrar as configurações da pasta do programa ({ $from }) para a pasta de configurações do usuário ({ $to }): { $reason }. O MATSU Editor será iniciado com as configurações iniciais. Se necessário, copie-as manualmente
system-settings-migrated = As configurações de "{ $old }" foram migradas (copiadas de { $from } para { $to }; os arquivos antigos foram mantidos como estavam)
system-settings-migrated-partly = As configurações de "{ $old }" foram migradas (copiadas de { $from } para { $to }; os arquivos antigos foram mantidos como estavam). Arquivos que não são de configurações e não puderam ser copiados: { $count }
system-settings-not-migrated = Não foi possível migrar as configurações de "{ $old }": { $reason } (os arquivos de { $from } não foram alterados)
