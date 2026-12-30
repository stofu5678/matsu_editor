### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー, 生成 AI.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = Carpeta de macros
settings-macro-python-dir = Carpeta de Python
settings-macro-name = Nombre(&N)
settings-macro-id = Id:
settings-macro-file = Archivo(&F)
settings-macro-register = Aplicar(&A)
settings-macro-reload = Recargar el archivo cada vez que se ejecuta la macro(&L)
settings-macro-cancel-timer = Preguntar si se cancela la macro tras
settings-macro-cancel-timer-after = s
settings-macro-auto-run = Ejecución automática:
settings-macro-on-opened = Tras crear o abrir un archivo(&O)
settings-macro-on-type-changed = Tras cambiar el tipo(&T)
settings-macro-on-save = Antes de guardar(&S)
settings-macro-list-number = N.º
settings-macro-list-name = Nombre
settings-macro-list-file = Archivo
settings-macro-list-reload = Recargar
settings-macro-list-auto-run = Ejec. auto.
settings-macro-choose-dir = Elegir la carpeta de macros

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = Activar los plugins(&E)
settings-plugin-open-folder = Abrir la carpeta(&F)
settings-plugin-search-new = Añadir plugins nuevos(&I)
settings-plugin-install-zip = Instalar desde un ZIP(&Z)
settings-plugin-list = Lista de plugins
settings-plugin-remove = Quitar(&R)
settings-plugin-option = Configurar(&P)
settings-plugin-readme = ReadMe(&M)
settings-plugin-url = Sitio de distribución(&D)
settings-plugin-description = Descripción
settings-plugin-author = Autor
settings-plugin-version = Versión
settings-plugin-list-number = N.º
settings-plugin-list-name = Nombre del plugin
settings-plugin-list-state = Estado
settings-plugin-list-folder = Carpeta
settings-plugin-state-added = Añadido
settings-plugin-state-updated = Actualizado
settings-plugin-state-deleted = Quitado
settings-plugin-cannot-set-options =
    No se puede cambiar la configuración: el plugin no está cargado
    en esta ventana o su carpeta es distinta
settings-plugin-cannot-open-readme = No se puede abrir el archivo ReadMe
settings-plugin-no-readme = No se ha encontrado el archivo ReadMe
settings-plugin-cannot-create-folder = No se puede crear la carpeta de plugins
settings-plugin-no-folder = No existe la carpeta de plugins
settings-plugin-nothing-new = No se ha encontrado ningún plugin nuevo
settings-plugin-canceled = Se ha cancelado
settings-plugin-remove-question = ¿Desea quitar «{ $folder }» de la lista?
settings-plugin-same-id-question =
    Este mismo plugin ya está instalado con otro nombre. ¿Desea sobrescribirlo?
    {"  "}Sí → usar el nuevo, «{ $new }»
    {"  "}No → usar el ya instalado, «{ $old }»
settings-plugin-not-installed =
    No se ha podido instalar el plugin «{ $folder }»
    Motivo: { $reason }
settings-plugin-zip-not-installed =
    No se ha podido instalar el plugin «{ $file }»
    Motivo: { $reason }
settings-plugin-zip-question =
    «{ $file }» ya está instalado
    ¿Desea sobrescribirlo?
settings-plugin-zip-not-unpacked =
    No se ha podido descomprimir el plugin ZIP «{ $file }»
    { $reason }
settings-plugin-error-no-definition = Falta el archivo de definición del plugin (plugin.def)
settings-plugin-error-no-id = Falta Plugin.ID
settings-plugin-error-reserved-char = No se puede usar «{ $characters }» en Plugin.ID
settings-plugin-error-id-digit = Plugin.ID no puede empezar por una cifra
settings-plugin-error-table-full = No se pueden añadir más plugins
settings-plugin-error-same-id = Cancelado por el usuario

## Texts of MATSU Editor: マクロ

settings-macro-dir-ref = ...
settings-macro-dir-ref-name = Examinar para elegir la carpeta de macros
settings-macro-python-ref = ...
settings-macro-python-ref-name = Examinar para elegir la carpeta de Python
settings-macro-list = Macros definidas

## Texts of MATSU Editor: プラグイン

settings-plugin-enable-one = Activar(&V)
settings-plugin-disable-one = Desactivar(&N)
settings-plugin-run-test = Probar(&T)
settings-plugin-list-id = ID
settings-plugin-agreed = Archivos aceptados
settings-plugin-state-enabled = Activado
settings-plugin-state-disabled = Desactivado
settings-plugin-state-changed = Modificado (detenido)
settings-plugin-state-stopped = Detenido (fallos seguidos)
settings-plugin-state-not-found = No encontrado
settings-plugin-state-added-enabled = Añadido, activado
settings-plugin-state-updated-enabled = Actualizado, activado
settings-plugin-state-added-with-reason = Añadido ({ $reason })
settings-plugin-state-updated-with-reason = Actualizado ({ $reason })
settings-plugin-unsupported-dll = No se admiten los plugins DLL
settings-plugin-unsupported-vbscript = No se admite VBScript
settings-plugin-unsupported-no-type = Falta el tipo
settings-plugin-unsupported-type = No se admite el tipo «{ $kind }»
settings-plugin-error-id-too-long = Plugin.ID puede tener hasta 63 caracteres
settings-plugin-error-folder-too-long = El nombre de la carpeta puede tener hasta 63 caracteres
settings-plugin-box-yes = Sí
settings-plugin-box-no = No
settings-plugin-box-add = Añadir
settings-plugin-box-skip = No añadir
settings-plugin-box-enable = Activar
settings-plugin-choose-zip = Elija un archivo ZIP
settings-plugin-add-question = ¿Desea añadir el plugin «{ $folder }»? (Añadirlo no basta para que se ejecute)
settings-plugin-enable-question = ¿Desea activar el plugin «{ $name }»?
settings-plugin-definition-unreadable = No se puede leer el archivo de definición del plugin (plugin.def)
settings-plugin-folder-not-found = No se ha encontrado la carpeta del plugin
settings-plugin-files-unreadable =
    No se han podido examinar los archivos del plugin
    Motivo: { $reason }
settings-plugin-files-changed = Los archivos del plugin han cambiado durante la confirmación. Vuelva a hacer clic en «Activar»
settings-plugin-test-no-window = No hay ninguna ventana de documento en la que ejecutar el plugin
settings-plugin-test-not-enabled = La casilla «Activar los plugins» no está marcada. Márquela, haga clic en «Aceptar» para guardar los cambios y vuelva a intentarlo
settings-plugin-test-not-saved = Haga clic en «Aceptar» para guardar la opción «Activar los plugins» y vuelva a intentarlo
settings-plugin-confirm-name = Nombre: { $value }
settings-plugin-confirm-author = Autor: { $value }
settings-plugin-confirm-version = Versión: { $value }
settings-plugin-confirm-url = Sitio de distribución: { $value }
settings-plugin-confirm-folder = Carpeta: { $value }
settings-plugin-confirm-none = (sin especificar)
settings-plugin-confirm-folder-not-found = (no encontrada)
settings-plugin-confirm-when = Cuándo se ejecuta:
settings-plugin-confirm-languages = Lenguajes que usa (intérpretes):
settings-plugin-confirm-item = • { $text }
settings-plugin-confirm-language = { $language } ({ $interpreter })
settings-plugin-confirm-unknown-language = Un tipo que MATSU Editor no conoce (.{ $extension })
settings-plugin-confirm-warning = Este plugin se ejecuta con sus permisos de usuario y sin ninguna restricción. Active solo plugins de un origen de confianza.
settings-plugin-when-command = Solo cuando usted lo elige en un menú, en la barra de herramientas o con el teclado
settings-plugin-when-editor-start = Automáticamente, al abrir una ventana
settings-plugin-when-editor-end = Automáticamente, al cerrar una ventana
settings-plugin-when-document-open = Automáticamente, después de abrir un archivo
settings-plugin-when-document-close = Automáticamente, antes de cerrar un archivo
settings-plugin-when-before-save = Automáticamente, antes de guardar un archivo
settings-plugin-when-after-save = Automáticamente, después de guardar un archivo
settings-plugin-when-outline = Al generar el esquema
settings-plugin-when-smart-indent = Automáticamente, después de escribir un salto de línea u otros caracteres
settings-plugin-when-complement = Al buscar sugerencias para el autocompletado
settings-plugin-when-unknown = (la definición no indica cuándo)

## シェル

settings-terminal-group-shell = Shell
settings-terminal-shell = Línea de comandos(&C):
settings-terminal-example-windows = Ejemplo: cmd.exe /K title "MATSU Editor"    pwsh.exe -NoLogo
settings-terminal-example-unix = Ejemplo: /bin/zsh -l    /usr/bin/fish --login
settings-terminal-shell-note =
    Escriba el programa y sus argumentos como en una línea de comandos.
    Si se deja vacío, se usa el shell predeterminado del sistema
    (PowerShell en Windows; el shell de inicio de sesión en macOS y Linux).
    En macOS y Linux, ~ y $HOME no se expanden.
settings-terminal-group-scrollback = Líneas anteriores
settings-terminal-scrollback = Líneas que se conservan(&L):
settings-terminal-scrollback-note = De 0 a 50000 líneas. Cada pestaña usa unos 29 MB de memoria por cada 10000 líneas.
settings-terminal-new-tabs-note =
    El shell y el número de líneas se aplican a las pestañas de shell que se abran a partir de ahora.
    Las pestañas ya abiertas no cambian.
settings-terminal-group-keyboard = Teclado
settings-terminal-option-as-meta = Usar Opción como Meta(&M)
settings-terminal-option-as-meta-note =
    Si se activa, Opción + una tecla envía ESC seguido de esa tecla.
    Si se desactiva, se introduce el carácter que se obtiene con Opción.
settings-terminal-problem-quote = Hay una comilla sin cerrar. Si lo deja así, se usará el shell predeterminado.
settings-terminal-problem-no-program = Falta el programa. Si lo deja así, se usará el shell predeterminado.

## ワンライナー

settings-oneliner-name = Nombre(&N)
settings-oneliner-id = Id:
settings-oneliner-command = Comando(&C)
settings-oneliner-register = Aplicar(&A)
settings-oneliner-output = Ubicación del resultado(&O)
settings-oneliner-output-replace = Reemplazar
settings-oneliner-output-next-line = Línea siguiente
settings-oneliner-output-window = Ventana de salida
settings-oneliner-note =
    El texto seleccionado (o todo el documento, si no hay selección) se pasa a la entrada estándar, y la salida se pone en la ubicación del resultado.
    Escriba el comando en una sola línea. El shell es el de la página «Shell».
    Una posición sin comando se considera no definida.
    Para enviar texto a una IA generativa, use la página «IA generativa».
    Las posiciones con el estado «Posición de IA generativa» no se ejecutan. No se han podido mover a la página «IA generativa» y aquí no se pueden cambiar (si deja sitio en esa página, se moverán en el próximo inicio).
settings-oneliner-list = Comandos de una línea definidos
settings-oneliner-list-number = N.º
settings-oneliner-list-name = Nombre
settings-oneliner-list-command = Comando
settings-oneliner-list-output = Ubicación
settings-oneliner-list-state = Estado
settings-oneliner-state-ai = Posición de IA generativa
settings-oneliner-problem-name-break = El nombre no puede contener saltos de línea.
settings-oneliner-problem-command-break = El comando no puede contener saltos de línea. Escríbalo en una sola línea.
settings-oneliner-problem-name-too-long = El nombre es demasiado largo. Puede tener hasta { $max } caracteres (los emojis y similares cuentan como 2).
settings-oneliner-problem-command-too-long = El comando es demasiado largo. Puede tener hasta { $max } caracteres (los emojis y similares cuentan como 2).
settings-oneliner-problem-no-command = No se puede definir sin un comando. Escriba un comando o borre el nombre.
settings-oneliner-problem-ai-slot = Esta posición sigue siendo de la IA generativa y no se puede cambiar. Si deja sitio en la página «IA generativa», se moverá en el próximo inicio.

## 生成 AI

settings-ai-modes-note =
    El modo «a» envía tal cual el texto seleccionado (o todo el documento, si no hay selección). El modo «b» lo envía con las instrucciones que usted escriba.
    Escriba un comando que pueda leer el prompt desde la entrada estándar.
settings-ai-name = Nombre(&N)
settings-ai-id = Id:
settings-ai-command = Comando(&C)
settings-ai-register = Aplicar(&A)
settings-ai-output = Ubicación del resultado(&O)
settings-ai-output-replace = Reemplazar
settings-ai-output-next-line = Línea siguiente
settings-ai-output-log-only = Solo en la pestaña de registro
settings-ai-ask = Confirmar antes de enviar(&K)
settings-ai-template = Plantilla(&T)
settings-ai-template-none = (elija una)
settings-ai-template-claude-code = Claude Code
settings-ai-template-codex-cli = Codex CLI
settings-ai-put-template = Insertar la plantilla(&I)
settings-ai-template-note =
    La plantilla pone un ejemplo en «Comando» y cambia la ubicación del resultado a «Línea siguiente». No contiene instrucciones.
    El texto seleccionado se pasa tal cual, como prompt, a la entrada estándar.
    El contenido de la plantilla puede cambiar según la versión de la herramienta de IA.
settings-ai-log-note =
    Lo que se envía y las respuestas quedan en una pestaña de registro de solo lectura. El texto puede enviarse a un servicio externo.
    MATSU Editor no puede saber si el comando desactiva las herramientas de la IA.
    Escriba el comando en una sola línea. El shell es el de la página «Shell». Una posición sin comando se considera no definida.
settings-ai-list = Destinos de IA generativa
settings-ai-list-number = N.º
settings-ai-list-name = Nombre
settings-ai-list-command = Comando
settings-ai-list-output = Ubicación
settings-ai-list-ask = Confirmar antes
settings-ai-ask-yes = Sí
settings-ai-ask-no = No
