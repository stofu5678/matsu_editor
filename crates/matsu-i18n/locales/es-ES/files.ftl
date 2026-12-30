### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## Reading a file

files-open-progress = Leyendo { $name } { $percent } % ({ $done } / { $total } MB)
files-open-unreadable =
    '{ $path }'
    No se puede abrir este archivo.
    No tiene permiso de lectura.
files-open-failed =
    '{ $path }'
    No se ha podido abrir este archivo.
files-open-too-large = El archivo es demasiado grande ({ $size } bytes; se pueden abrir archivos de hasta { $max } bytes)
files-open-not-exist =
    { $path }
    Este archivo no existe.

    Se creará en el disco cuando guarde el documento.
files-open-big-question =
    '{ $path }'
    El archivo ocupa { $size } MB o más. ¿Desea abrirlo?
files-open-big-yes = Abrir(Y)
files-open-big-no = No abrir(N)
files-open-whole-question =
    '{ $path }'
    es un archivo de { $size } MB en { $encoding }.
files-open-whole-cost = Con esta codificación, el archivo no se puede leer por partes: se leerá y se convertirá entero. Esto lleva tiempo y requiere una cantidad de memoria de entre 2 y 3 veces el tamaño del archivo. ¿Desea leerlo?
files-open-whole-yes = Leer(Y)
files-open-changed-meanwhile = No se ha abierto { $path } porque el documento ha cambiado durante la lectura
files-reload-question =
    { $title }

    Este archivo se ha modificado.
    Si lo recarga, se perderán los cambios. ¿Desea continuar?
files-reload-yes = Recargar
files-open-invalid-name = El nombre de archivo anterior no es válido. Un nombre de archivo no puede contener los caracteres \ / : * ? " < > |{" "}
files-open-no-counterpart = No hay un archivo de encabezado (o de código fuente) correspondiente
files-insert-read-error = Se ha producido un error al leer el archivo.

## Finding the line breaks of a huge file: the status bar, beside other cells

files-scan-progress = Buscando los saltos de línea { $percent } % (líneas: aprox. { $lines })
files-scan-failed = No se han podido buscar los saltos de línea; el archivo sigue siendo de solo lectura ({ $reason })
files-scan-stopped = búsqueda detenida
files-scan-done = Búsqueda de los saltos de línea terminada (líneas: { $lines })
files-scan-jump-waits = El cursor se moverá cuando termine la búsqueda de los saltos de línea
files-scan-edit-refused = No se puede editar mientras se buscan los saltos de línea
files-scan-save-refused = No se puede guardar mientras se buscan los saltos de línea.
files-scan-edit-incomplete = No se puede editar porque el archivo no se ha podido leer hasta el final
files-scan-save-incomplete = No se puede guardar porque el archivo no se ha podido leer hasta el final.

## Closing a document or the editor

files-close-question =
    { $title }
    se ha modificado. ¿Desea guardarlo antes de cerrarlo?
files-close-charset-question =
    { $title }
    El texto no se ha modificado,
    pero la codificación ha cambiado.
    ¿Desea guardarlo antes de cerrarlo?
files-close-save = Guardar(Y)
files-close-dont-save = No guardar(N)
files-close-exit-question = ¿Desea cerrar todas las ventanas de edición abiertas y salir?
files-close-several-question = Está a punto de cerrar varias ventanas de edición a la vez. ¿Desea cerrarlas?
files-close-grep-running = Grep se está ejecutando.
files-close-changed-meanwhile = No se ha cerrado porque el documento ha cambiado mientras se esperaba a los plugins

## Saving

files-save-save-running = Guardando { $name } (Esc para detener)
files-save-save-progress = Guardando { $name } { $percent } % ({ $done } / { $total } MB) (Esc para detener)
files-save-check-running = Comprobando { $name } (Esc para detener)
files-save-check-progress = Comprobando { $name } { $percent } % ({ $done } / { $total } MB) (Esc para detener)
files-save-backup-running = Haciendo la copia de seguridad de { $name } (Esc para detener)
files-save-backup-progress = Haciendo la copia de seguridad de { $name } { $percent } % ({ $done } / { $total } MB) (Esc para detener)
files-save-stopped = Se ha detenido el guardado
files-save-running = No disponible mientras se guarda (Esc para detener)
files-save-dialog-open = Ya hay otro cuadro de diálogo «Guardar como» abierto
files-save-not-needed = No se ha guardado porque no hay cambios
files-save-done = Guardado en { $path }
files-save-note-substituted = {" "}({ $count ->
        [one] { $count } carácter se ha
       *[other] { $count } caracteres se han
    } sustituido por «?»)
files-save-note-hard-links = {" "}(los demás vínculos físicos del archivo conservan el contenido anterior)
files-save-note = {" "}({ $note })
files-save-note-attributes = No se han podido conservar la fecha y hora de creación, las secuencias con nombre ni la ACL
files-save-note-leftover = No se ha podido eliminar la copia temporal { $path }
files-save-view-mode = En el modo de consulta no se puede guardar en el mismo archivo.
files-save-other-window =
    '{ $path }'
    No se puede guardar el archivo.
    Se está usando en otra ventana.
files-save-other-app =
    '{ $path }'
    No se puede guardar el archivo.
    Es posible que la ruta no exista o que otra aplicación esté usando el archivo.
files-changed-outside =
    { $title }
    Un editor externo u otro programa ha modificado este archivo.
files-save-restored-question = ¿Desea sobrescribirlo con el contenido sin guardar de la última sesión?
files-save-restored-yes = Sobrescribir(Y)
files-save-eol-question =
    Los fines de línea no son uniformes.
    ¿Desea convertirlos todos a { $name }, el fin de línea actual al escribir?
files-save-eol-unify = Unificar(Y)
files-save-eol-keep = Guardar tal cual(N)
files-save-unmappable-question =
    Está a punto de guardar con la codificación { $encoding },
    pero la conversión hará que se pierdan algunos caracteres.
    ¿Desea continuar con el guardado?
files-save-unmappable-first =
    Primera posición: línea { $line }, columna { $column }, carácter [{ $char }] { $code }
    Total de caracteres: { $total }
    «Ir a la posición» lleva allí sin guardar
files-save-unmappable-total = Total de caracteres: { $total }
files-save-unmappable-continue = Continuar(Y)
files-save-unmappable-stop = No guardar(N)
files-save-unmappable-go = Ir a la posición
files-save-failed =
    '{ $path }'
    No se ha podido guardar este archivo.
files-save-error-read-only = No se permite escribir en el archivo
files-save-error-no-space =
    No hay suficiente espacio libre en el disco (se necesitan hasta { $needed } MiB; hay { $available } MiB libres)
    El archivo original no ha cambiado
files-save-error-no-temp =
    No se puede guardar porque no es posible crear un archivo temporal en la carpeta de este archivo (este tipo de guardado, como el de un archivo enorme o el de una secuencia de bytes, nunca escribe directamente en el archivo original)
    El archivo original no ha cambiado. Guárdelo con otro nombre
files-save-error-put-back =
    No se ha podido escribir ({ $cause })
    El contenido original se ha restaurado a partir de la copia. El archivo original no ha cambiado
files-save-error-damaged =
    No se ha podido escribir ({ $cause }) y tampoco restaurar el contenido original ({ $error })
    Es posible que el archivo esté dañado. Queda una copia del contenido original aquí:
    { $copy }
files-save-error-other =
    { $reason }
    El archivo original no ha cambiado
files-write-failed =
    No se ha podido escribir el archivo.

    { $path }
files-write-failed-why =
    No se ha podido escribir el archivo.
    { $path }
    { $reason }
files-write-no-temp =
    '{ $path }'
    No se puede guardar el archivo.
    No se puede escribir porque no es posible crear un archivo temporal en su carpeta. Guárdelo con otro nombre.
files-write-error = Se ha producido un error al escribir el archivo.

## The backup before a save

files-backup-question =
    Se va a crear una copia de seguridad antes de modificar el archivo.
    Si elige [No(N)], el archivo se sobrescribirá (o se guardará con el nombre nuevo) sin copia de seguridad. ¿Desea crearla?
files-backup-to-trash = La copia de seguridad creada se enviará a la Papelera de reciclaje.
files-backup-bad-path =
    Se ha producido un error al crear la ruta de la copia de seguridad.
    La ruta es demasiado larga o su formato no es válido.
    ¿Desea sobrescribir el archivo sin crear una copia de seguridad?
files-backup-failed = No se ha podido crear la copia de seguridad. ¿Desea continuar y sobrescribir el archivo original?
files-backup-delete-failed = No se ha podido eliminar
files-backup-move-failed = No se ha podido mover

## The dialogs for files

files-dialog-open = Abrir un archivo
files-dialog-folder = Seleccionar una carpeta
files-dialog-save = Guardar como
files-dialog-recent-files = Archivos recientes(&F):
files-dialog-recent-folders = Carpetas recientes(&D):
files-dialog-type-user = Definidos por el usuario
files-dialog-type-text = Archivos de texto
files-dialog-type-all = Todos los archivos
files-dialog-untitled = Sin título
files-dialog-encoding-key = Codificación(&C):
files-dialog-encoding = Codificación
files-dialog-eol-key = Fin de línea(&E):
files-dialog-eol = Fin de línea
files-dialog-eol-none = Sin convertir
files-dialog-bom = Añadir un BOM
files-dialog-charset-title = Elegir la codificación

## A file that another program changed

files-watch-reload-modified = Si lo recarga, se perderán los cambios. ¿Desea continuar?
files-watch-reload = ¿Desea recargarlo?
files-watch-button-reload = Recargar(R)
files-watch-button-close = Cerrar este mensaje(C)
files-watch-button-auto-load = En adelante, recargar si no hay cambios sin guardar(L)
files-watch-button-notify = En adelante, mostrar solo un mensaje(M)
files-watch-button-stop = En adelante, no vigilar los cambios(N)
files-watch-updated = ★Archivo actualizado { $time }

## Locking a file

files-lock-failed-read-write =
    { $path }
    No se ha podido bloquear este archivo para impedir que otros lo lean o lo escriban.
    Ahora mismo, el bloqueo de este archivo no está activo.
files-lock-failed-write =
    { $path }
    No se ha podido bloquear este archivo para impedir que otros lo sobrescriban.
    Ahora mismo, el bloqueo de este archivo no está activo.
files-lock-line-write = Tiene bloqueado este archivo: otros procesos no pueden sobrescribirlo.
files-lock-line-read-write = Tiene bloqueado este archivo: otros procesos no pueden leerlo ni escribirlo.
files-lock-line-none = No tiene bloqueado este archivo.

## The file property (STR_DLGFLPROP_...)

files-property-name = Nombre del archivo  { $path }
files-property-encoding = Codificación  { $encoding }
files-property-encoding-bom = Codificación  { $encoding } con BOM
files-property-eol = Fin de línea  { $name }
files-property-lines = Número de líneas  { $count }
files-property-rows = Número de líneas visuales  { $count }
files-property-view-mode = Abierto en modo de consulta.
files-property-modified = Se ha modificado.
files-property-not-modified = No se ha modificado.
files-property-file-info = --Información del archivo-----------------
files-property-attributes = Atributos del archivo{"  "}
files-property-attributes-read-only = Atributos del archivo  /Solo lectura
files-property-created = Creado  { $time }
files-property-updated = Modificado  { $time }
files-property-accessed = Último acceso  { $time }
files-property-size = Tamaño del archivo  { $size } { $size ->
        [one] byte
       *[other] bytes
    }
files-property-time = { $day }/{ $month }/{ $year } { $time }

## Keeping the documents that are not saved

files-unsaved-off = Se ha desactivado la función que conserva los documentos sin guardar.
files-unsaved-clear-question = ¿Desea eliminar el contenido conservado hasta ahora (las copias que permiten restaurar los documentos en el próximo inicio)?
files-unsaved-clear-delete = Eliminar
files-unsaved-clear-keep = Conservar
files-unsaved-copy-failed = Hay copias de documentos sin guardar que no se pueden escribir o eliminar.
files-unsaved-locked = No se conservan los documentos sin guardar: otra instancia de MATSU Editor usa la carpeta.
files-unsaved-no-folder = No se puede usar la carpeta donde se conservan los documentos sin guardar.
files-unsaved-clear-failed = No se han podido eliminar las copias: otra instancia de MATSU Editor usa la carpeta o esta no se puede usar.
files-unsaved-too-big = El contenido sin guardar no se conserva porque es demasiado grande.
files-unsaved-restored = { $count ->
    [one] Se ha restaurado { $count } documento sin guardar de la última sesión.
   *[other] Se han restaurado { $count } documentos sin guardar de la última sesión.
}
files-unsaved-restored-changed = { $count ->
    [one] El archivo del disco de { $count } documento ha cambiado.
   *[other] Los archivos del disco de { $count } documentos han cambiado.
}
files-unsaved-restored-rejected = { $count ->
    [one] No se ha podido leer { $count } documento y se ha movido a la carpeta «rejected».
   *[other] No se han podido leer { $count } documentos y se han movido a la carpeta «rejected».
}
files-unsaved-restored-separator = {" "}

## The status bar and the message boxes of a window

files-function-not-ready = Función aún no disponible: { $name }
files-no-file = No disponible: el documento no tiene archivo
files-shell-unavailable = No disponible en este entorno: { $what }
files-shell-failed = No se ha podido abrir: { $reason }
files-shell-tab-failed = No se puede iniciar el shell: { $reason }
files-settings-problems = matsu.ini: { $first } (y { $count } más)
files-tag-jump-failed = No se puede saltar al tag
files-tag-jump-back-failed = No se puede volver a la posición anterior al salto a tag
files-reconvert-failed = No se puede reconvertir: { $reason }
files-pane-macro-running = No se puede quitar esta división mientras se ejecuta una macro en ella
files-no-profile-place = No hay ningún lugar donde guardar la lista de perfiles
files-codes-character = Carácter:

## The preview of a document in a tab

preview-caption = Vista previa: { $title }
preview-header = Vista previa de { $format }: { $name }
preview-header-too-large = {" "}(Sin vista previa por su tamaño. Solo se muestran los archivos de { $max } MiB o menos)
preview-header-cut = {" "}(Solo se muestran los primeros { $size } KiB por su tamaño)
preview-too-large = No hay vista previa porque el archivo es grande (solo se muestran los archivos de { $max } MiB o menos).

## Editing: the message boxes and the status bar

edit-copy-too-big = La selección es demasiado grande para copiarla ({ $size } MB; el límite es { $max } MB). Reduzca la selección y vuelva a intentarlo.
edit-cut-too-big = La selección es demasiado grande para cortarla ({ $size } MB; el límite es { $max } MB). No se ha eliminado ningún texto. Reduzca la selección y vuelva a intentarlo.
edit-copy-html-long-line = La selección contiene una línea demasiado larga ({ $size } MB; el límite es { $max } MB), por lo que no se puede copiar como HTML con colores. Reduzca la selección y vuelva a intentarlo.
edit-sort-too-big = El intervalo es demasiado grande para ordenarlo ({ $size } MB; el límite es { $max } MB). No se ha modificado ningún texto. Reduzca el intervalo y vuelva a intentarlo.
edit-merge-too-big = El intervalo es demasiado grande para eliminar las líneas repetidas ({ $size } MB; el límite es { $max } MB). No se ha modificado ningún texto. Reduzca el intervalo y vuelva a intentarlo.
edit-trim-too-big = El intervalo es demasiado grande para eliminar los espacios iniciales o finales ({ $size } MB; el límite es { $max } MB). No se ha modificado ningún texto. Reduzca el intervalo y vuelva a intentarlo.
edit-convert-too-big = El intervalo es demasiado grande para convertirlo ({ $size } MB; el límite es { $max } MB). No se ha modificado ningún texto. Reduzca el intervalo y vuelva a intentarlo.
edit-merged = { $count ->
    [one] Se ha eliminado { $count } línea repetida.
   *[other] Se han eliminado { $count } líneas repetidas.
}
edit-nothing-to-merge = No se han encontrado líneas repetidas seguidas.
edit-unindent-selection-only = ★Solo se puede reducir la sangría si hay texto seleccionado

## The right-click menu of the help for keywords

keyhelp-copy = Copiar la descripción de la palabra clave en el Portapapeles
keyhelp-open = Abrir el diccionario de palabras clave

## The header and the footer of a page, the title of a window

print-not-saved = (No se ha guardado)
print-preview-only = (Solo se puede usar en la vista previa de impresión)
print-no-printable-area = Error en Configurar página: no hay área imprimible
print-layout-stopped = Se ha detenido la maquetación

## Read aloud by a screen reader, not drawn

a11y-editor = Editor de texto
a11y-print-preview = Vista previa de impresión
a11y-separator = {", "}
a11y-checked = marcado
a11y-unavailable = no disponible
