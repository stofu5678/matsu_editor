### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## Macros

macro-cannot-write = No se ha podido crear el archivo de macro. { $path }: { $reason }
macro-nothing-to-save = No hay ninguna macro que se pueda guardar. Solo se pueden guardar las macros de teclado.
macro-registered-failed = No se ha podido ejecutar la macro { $number } ({ $file }).
plugin-zip-unreadable = No se puede acceder al archivo ZIP ({ $reason })
macro-running = Ejecutando una macro...

## Texts of MATSU Editor: macros

macro-continue = Dejar que siga
macro-box-title = Macro de MATSU Editor
macro-box-abort = Anular
macro-box-retry = Reintentar
macro-box-ignore = Omitir
macro-box-yes = Sí
macro-box-no = No
macro-box-try-again = Volver a intentar
macro-box-continue = Continuar
macro-open-button = Abrir
macro-save-title = Guardar la macro de teclado
macro-save-button = Guardar
macro-load-title = Cargar una macro de teclado
macro-load-button = Cargar
macro-run-title = Ejecutar una macro
macro-run-button = Ejecutar
macro-type-every-macro = Todas las macros compatibles
macro-type-key-macro = Macro de teclado
macro-output = Salida de la macro
macro-output-running = Salida de la macro (en ejecución)
macro-output-stop = Detener
macro-output-close = Cerrar
macro-output-lines = Salida
macro-output-line-rest = { $count ->
    [one] ... (queda { $count } carácter)
   *[other] ... (quedan { $count } caracteres)
}

## Texts of MATSU Editor: why a macro does not run

macro-busy = Se está ejecutando una macro
macro-no-temporary-folder = No se puede crear una carpeta temporal: { $reason }
macro-bad-text = Texto de la macro: { $reason }
macro-unknown-kind = No se puede usar el tipo de macro { $kind }. Use uno de estos: mac, mjs, js, cjs, ts, py, rb, php, ps1, pl, lua, mruby o upy
macro-unknown-extension = { $path }: la extensión de una macro debe ser .mac, .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby o .upy
macro-unknown-script-extension = { $path }: la extensión de una macro debe ser .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby o .upy
macro-calls-itself = { $path }: la macro se llama a sí misma
macro-nested-too-deep = { $path }: hay demasiadas llamadas anidadas entre macros (como máximo, { $max } niveles)
macro-only-on-macos = Las macros de { $language } solo se pueden ejecutar en macOS (necesitan osascript)
macro-cannot-prepare = No se ha podido preparar la macro: { $reason }
macro-cannot-read = No se ha podido leer { $path } (guárdelo en UTF-8): { $reason }
macro-cannot-start = No se ha podido iniciar { $language } ({ $program }): { $reason }. Compruebe que está instalado y que la ubicación indicada es correcta
macro-cannot-choose-file = No se puede elegir un archivo: { $reason }

## Texts of MATSU Editor: the run of a macro, in the panel and the status bar

macro-started = Inicio de la macro { $name }
macro-ended = Macro { $name }: { $result }
macro-result-timed-out = Ejecución detenida: se ha superado el límite de tiempo ({ $seconds } s)
macro-result-stopped = Ejecución detenida
macro-result-ended = Ejecución terminada correctamente (código de salida 0)
macro-result-failed = Ejecución terminada con un error (código de salida { $code })
macro-result-crashed = Ejecución terminada de forma anómala ({ $status })
macro-result-no-python = { $result }. No se ha encontrado Python. Compruebe que está instalado
macro-key-stopped = La macro de teclado se ha detenido en la llamada n.º { $count } ({ $name })
macro-key-stopped-because = La macro de teclado se ha detenido en la llamada n.º { $count } ({ $name }): { $reason }

## Texts of MATSU Editor: why a plugin does not run

plugin-waiting = Esperando a un plugin
plugin-command-unusable = Este comando de plugin no se puede usar ahora (el plugin no está activado o no se ha cargado)
plugin-not-registered = Este plugin ya no está en la lista
plugin-not-saved = Este plugin aún no se ha guardado. Haga clic en «Aceptar» para guardarlo y vuelva a intentarlo
plugin-no-definition = No se puede leer plugin.def
plugin-not-enabled = No está activado. Haga clic en «Activar», guarde los cambios con el botón «Aceptar» y vuelva a intentarlo
plugin-files-changed = Está detenido porque sus archivos han cambiado. Vuelva a hacer clic en «Activar»
plugin-no-command = Este plugin no tiene comandos
plugin-jack-gone = Este plugin ya no usa este punto de extensión
plugin-jack-needs-resident = Solo los plugins residentes (UseCache=1 en [Wsh] o Resident=1 en [Matsu] de plugin.def) pueden usar este punto de extensión
plugin-unknown-handler = No se puede ejecutar { $handler }. El archivo del controlador de un plugin debe tener una de estas extensiones: .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript (solo en macOS), .lua, .mruby o .upy
plugin-stopped = Está detenido porque ha fallado varias veces seguidas. Vuelva a hacer clic en «Activar» para reanudarlo
plugin-stopped-short = Está detenido porque ha fallado varias veces seguidas
plugin-call-running = La llamada anterior aún no ha terminado
plugin-handler-outside = { $handler } está fuera de la carpeta del plugin. Solo se pueden ejecutar los archivos que están dentro
plugin-file-not-agreed = { $path } no es el mismo archivo que cuando dio su consentimiento. Vuelva a hacer clic en «Activar»
plugin-files-too-large = No se pueden entregar los archivos del plugin: superan los { $size } MiB
plugin-files-too-many = No se pueden entregar los archivos del plugin: hay demasiados

## Texts of MATSU Editor: the call of a plugin, in the panel, the status bar and the outline

plugin-busy = Plugin { $name }: no se puede ejecutar mientras se ejecuta otro plugin o una macro
plugin-started = Inicio de { $jack } ({ $handler }) del plugin { $name }
plugin-call = { $jack } ({ $handler }) del plugin { $name }
plugin-result-ended = Ejecución terminada correctamente
plugin-result-failed = Ejecución terminada con un error
plugin-result-died = El proceso del plugin ha terminado ({ $reason })
plugin-message = Plugin { $name }: { $message }
plugin-jack-message = Plugin { $name }: { $jack }: { $message }
plugin-failed-because = Plugin { $name }: { $result }: { $reason }
plugin-ended-early = Plugin { $name }: detenido antes de terminar
plugin-now-stopped = Este plugin se ha detenido porque ha fallado varias veces seguidas. Vuelva a hacer clic en «Activar» para reanudarlo

## Texts of MATSU Editor: why a ZIP file of a plugin is not installed

plugin-zip-not-zip = No se puede leer como archivo ZIP
plugin-zip-zip64 = No se admiten los archivos ZIP64
plugin-zip-split = No se admiten los archivos ZIP divididos en varias partes
plugin-zip-encrypted = No se admiten los archivos ZIP cifrados
plugin-zip-method = No se admite el método de compresión de este archivo ZIP
plugin-zip-too-large = El archivo ZIP es demasiado grande (máximo: { $size } MiB)
plugin-zip-too-many-files = Hay demasiados archivos en el archivo ZIP (máximo: { $count })
plugin-zip-contents-too-large = El contenido del archivo ZIP es demasiado grande (máximo: { $size } MiB por archivo y { $total } MiB en total)
plugin-zip-not-one-folder = En el nivel superior del archivo ZIP solo debe haber una carpeta, la del plugin
plugin-zip-bad-folder-name = El nombre de la carpeta de un plugin puede tener hasta { $max } caracteres y no puede empezar por un punto
plugin-zip-unsafe-path = Hay una ruta que no se puede usar: { $name }
plugin-zip-special-file = No se pueden incluir vínculos ni archivos de dispositivo: { $name }
plugin-zip-duplicate = La misma ruta aparece dos veces: { $name }
plugin-zip-corrupt = El contenido del archivo ZIP está dañado: { $name }
plugin-zip-cannot-write = No se ha podido descomprimir ({ $reason })
plugin-zip-id-characters = Plugin.ID contiene caracteres no permitidos
