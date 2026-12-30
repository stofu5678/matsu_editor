### The texts of the parts without a window of their own: the output of commands, printing, the dialogs and the windows
### of the system, and the settings of an older place.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## The message boxes and the output of a command

system-box-title = MATSU Editor ({ $bits })
system-exec-stopped = Ejecución detenida.
system-exec-exit-code = Código de salida: { $code }

## Texts of MATSU Editor: the dialogs of the system for files

system-dialog-unavailable = No se puede usar el cuadro de diálogo de archivos: { $reason }
system-dialog-failed = Ha fallado el cuadro de diálogo de archivos: { $reason }
system-portal-failed = el portal ha devuelto un error
system-portal-no-name = La conexión de D-Bus no tiene nombre
system-portal-no-answer = El portal no responde

## Texts of MATSU Editor: printing

system-print-no-dialog = No se puede mostrar el cuadro de diálogo de impresión
system-print-no-token = La respuesta del portal de impresión no contiene ningún token
system-print-failed = No se ha podido imprimir
system-print-saved-instead = No se puede usar el portal de impresión ({ $reason }). El PDF se ha guardado en { $path }
system-print-not-saved = No se puede usar el portal de impresión ({ $reason }). Tampoco se puede guardar el PDF: { $error }
system-print-bad-paper = El tamaño del papel no es válido
system-print-no-pdf = No se puede crear el PDF: { $reason }
system-print-unreadable-font = No se puede leer la fuente
system-print-no-font = No se ha encontrado la fuente de impresión { $font } (se puede indicar otra con { $variable })
system-print-dialog-error = Error { $code } del cuadro de diálogo de impresión
system-print-no-printer = No se puede abrir la impresora { $printer }
system-print-no-resolution = No se puede obtener la resolución de la impresora
system-print-cannot-make-font = No se puede crear la fuente de impresión { $font }
system-print-cannot-start = No se puede iniciar la impresión
system-print-cannot-start-page = No se puede iniciar una página
system-print-cannot-draw = No se puede dibujar el texto
system-print-cannot-end-page = No se puede terminar una página
system-print-cannot-end = No se puede terminar la impresión

## Texts of MATSU Editor: the association of file types (Linux)

system-association-not-installed = No se ha encontrado { $file }. Instale MATSU Editor con el .deb o el .rpm, o ponga este archivo en ~/.local/share/applications/ como indica el README.txt del tar.gz.
system-association-busy = Otra instancia de MATSU Editor está cambiando las mismas asociaciones. Cuando termine, vuelva a hacer clic.

## Texts of MATSU Editor: what the system cannot do with a window or an input method

system-not-win32-window = no es una ventana de Win32
system-doc-icon-unsupported = en este sistema operativo no se puede cambiar el icono de la ventana para cada documento
system-ime-unsupported = en este sistema operativo, un programa no puede activar o desactivar el IME ni elegir su modo de entrada
system-ime-no-context = no se puede obtener el contexto de entrada
system-reconvert-unsupported = en este sistema operativo, un programa no puede iniciar la reconversión (iníciela desde el método de entrada japonés)
system-reconvert-not-accepted = el método de entrada japonés en uso no admite la reconversión
system-reconvert-refused = el método de entrada japonés no ha aceptado la reconversión
system-window-placement = colocación de las ventanas (un compositor de Wayland no permite que un programa mueva sus ventanas)
system-window-topmost = mantener la ventana siempre en primer plano
system-window-restore = devolver la ventana a su tamaño original
system-window-work-area = obtener el área de trabajo
system-window-position = obtener la posición de la ventana
system-window-move = mover la ventana
system-window-change-topmost = activar o desactivar la opción de mantener la ventana siempre en primer plano
system-window-not-appkit = una ventana que no es de AppKit
system-window-main-thread = obtener la pantalla en el hilo principal
system-window-screen = obtener la pantalla

## Texts of MATSU Editor: the settings of an older place, told once at the start

system-settings-copied = La configuración que estaba en la carpeta del programa se ha copiado en la carpeta de configuración del usuario (de { $from } a { $to }; el archivo original se ha dejado como estaba)
system-settings-not-copied = No se ha podido copiar la configuración de la carpeta del programa ({ $from }) en la carpeta de configuración del usuario ({ $to }): { $reason }. MATSU Editor se inicia con la configuración inicial. Si la necesita, cópiela a mano
system-settings-migrated = Se ha conservado la configuración de { $old } (copiada de { $from } a { $to }; los archivos antiguos se han dejado como estaban)
system-settings-migrated-partly = Se ha conservado la configuración de { $old } (copiada de { $from } a { $to }; los archivos antiguos se han dejado como estaban). Archivos que no son de configuración y no se han podido copiar: { $count }
system-settings-not-migrated = No se ha podido importar la configuración de { $old }: { $reason } (los archivos de { $from } no han cambiado)
