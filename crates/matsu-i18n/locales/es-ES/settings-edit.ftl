### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索, キー割り当て, 強調キーワード, 支援.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = Copiar
settings-edit-add-crlf-when-copy = Al copiar, añadir saltos de línea donde se ajusta el texto(&C)
settings-edit-copy-and-disable-selection = Anular la selección después de copiar(&R)
settings-edit-enable-no-select-copy = Permitir copiar sin selección(&E)
settings-edit-enable-line-mode-paste = Permitir el pegado en modo de línea(&L)
settings-edit-convert-eol-paste = Convertir los fines de línea al pegar(&P)
settings-edit-group-drag-drop = Arrastrar y colocar
settings-edit-use-ole-drag-drop = Editar arrastrando y colocando(&D)
settings-edit-use-ole-drop-source = Permitir arrastrar desde aquí(&S)
settings-edit-group-overwrite = Modo de sobrescritura
settings-edit-not-overwrite-crlf = No sobrescribir los fines de línea(&N)
settings-edit-overwrite-fix-mode = Reducir los espacios según el ancho del carácter(&F)
settings-edit-overwrite-box-delete = Eliminar la selección rectangular al escribir en ella(&G)
settings-edit-group-clickable-url = URL seleccionables
settings-edit-select-clicked-url = Seleccionar la URL al hacer clic en ella(&U)
settings-edit-group-open-dialog-dir = Carpeta inicial de los cuadros de diálogo de archivos
settings-edit-open-dialog-dir-current = Carpeta actual(&U)
settings-edit-open-dialog-dir-recent = Carpeta usada recientemente(&M)
settings-edit-open-dialog-dir-selected = Carpeta indicada(&F)
settings-edit-open-dialog-sel-dir-browse = ...
settings-edit-open-dialog-sel-dir-title = Elegir la carpeta inicial de los cuadros de diálogo de archivos
settings-edit-vista-style-file-dialog = Cuadros de diálogo de archivos con el estilo de Vista(&I)
settings-edit-group-other = Otros
settings-edit-enable-ext-eol = Activar los fines de línea NEL, PS y LS(&O)
settings-edit-box-select-lock = Bloquear la selección al moverse en modo de selección rectangular(&B)

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = Bloqueo de archivos
settings-file-share-mode = Bloqueo(&H)
settings-file-share-mode-none = No bloquear
settings-file-share-mode-deny-write = Impedir la sobrescritura
settings-file-share-mode-deny-read-write = Impedir la lectura y la escritura
settings-file-check-file-time-stamp = Vigilar los cambios(&W)
settings-file-autoload-delay = Retardo de recarga automática(&A)
settings-file-uneditable-if-unwritable = Impedir la edición si no se puede sobrescribir(&N)
settings-file-group-save = Guardado de archivos
settings-file-enable-unmodified-overwrite = Guardar aunque no haya cambios(&S)
settings-file-auto-save = Guardar automáticamente(&U)
settings-file-auto-save-interval-before = Intervalo:(&I)
settings-file-auto-save-interval-after = min
settings-file-group-no-filter-save = Lista de archivos de «Guardar como» si el tipo es «Definidos por el usuario»
settings-file-no-filter-save-new = Mostrar todos los archivos al guardar un documento nuevo(&O)
settings-file-no-filter-save-file = Mostrar todos los archivos al guardar un documento ya existente(&F)
settings-file-group-open = Apertura de archivos
settings-file-drop-file-and-close = Al soltar un archivo, cerrar el actual y abrir el nuevo(&L)
settings-file-drop-file-and-close-note = ← Nota: solo se abre el primer archivo que se suelta
settings-file-drop-file-num-max-before = Soltar como máximo(&M)
settings-file-drop-file-num-max-after = archivos a la vez
settings-file-restore-cur-position = Restaurar la posición del cursor al abrir un archivo(&C)
settings-file-restore-bookmarks = Restaurar los marcadores al abrir un archivo(&B)
settings-file-auto-mime-decode = Descodificar los encabezados codificados en MIME al abrir un archivo(&D)
settings-file-query-if-code-change = Preguntar si la codificación es distinta de la usada la última vez(&Q)
settings-file-alert-if-file-not-exist = Avisar si el archivo que se va a abrir no existe(&E)
settings-file-alert-if-large-file = Avisar si el archivo que se va a abrir es grande(&T)
settings-file-alert-file-size-after = MB o más

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = Abreviar las rutas largas(&L)
settings-file-name-short-path-max-width = Caracteres(&N)
settings-file-name-group-list = Nombres de archivo simplificados(&I)
settings-file-name-list-from-title = Original
settings-file-name-list-to-title = Reemplazo
settings-file-name-list-from = Original(&F)
settings-file-name-list-to = Reemplazo(&R)
settings-file-name-list-full = No se pueden añadir más.

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = Creación de copias de seguridad
settings-backup-on = Crear una copia de seguridad al guardar(&K)
settings-backup-advanced = Usar la configuración detallada(&A)
settings-backup-type-bak = Cambiar la extensión a .bak (una sola copia)(&B)
settings-backup-type-numbered = Cambiar la extensión a un número correlativo (.b00 a .b98)(&G)
settings-backup-retain-ext = Conservar la extensión original(&R)
settings-backup-generations = Número de copias que se conservan (1-99)(&N)
settings-backup-type-date = Añadir al final del nombre la fecha y la hora del guardado(&E)
settings-backup-type-previous-date = Añadir al final del nombre la fecha y la hora del guardado anterior(&U)
settings-backup-year = Año(&Y)
settings-backup-month = Mes(&M)
settings-backup-day = Día(&D)
settings-backup-hour = Hora(&H)
settings-backup-min = Min.(&I)
settings-backup-sec = Seg.(&S)
settings-backup-advanced-help =
    Configuración detallada
    $x: nombre de la carpeta x niveles más arriba (0-9)
    {"*"}: extensión
    %Y/%m/%d: año, mes y día; %y: año (2 cifras)
    %H:%M:%S: hora, minutos y segundos
    %%: el signo '%'
settings-backup-advanced-type-now = Usar la fecha y la hora del guardado
settings-backup-advanced-type-previous = Usar la fecha y la hora de la última modificación del archivo
settings-backup-folder-on = Crear en la carpeta indicada(&P)
settings-backup-folder-removable = Solo para medios extraíbles(&L)
settings-backup-folder = Carpeta(&F)
settings-backup-folder-browse = &...
settings-backup-dust-box = Enviar la copia de seguridad a la Papelera de reciclaje(&X)
settings-backup-dialog = Confirmar antes de crearla(&V)

## 書式 (the dialog IDD_PROP_FORMAT)

settings-format-group-date = Formato de fecha
settings-format-date-standard = Estándar(&S)
settings-format-date-custom = Personalizado(&C)
settings-format-date = &D:
settings-format-group-time = Formato de hora
settings-format-time-standard = Estándar(&N)
settings-format-time-custom = Personalizado(&U)
settings-format-time = &T:
settings-format-group-heading-marks = Marcas de encabezado(&R)
settings-format-group-quote-string = Prefijo de cita(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = Buscar / Reemplazar / Grep
settings-search-caret-text-for-search = Usar el texto bajo el cursor como texto de búsqueda predeterminado(&C)
settings-search-inherit-key-other-view = Buscar siguiente/anterior: adoptar los criterios de búsqueda cambiados en otras vistas(&I)
settings-search-regexp-lib = Biblioteca de expresiones regulares(&L)
settings-search-group-grep = Grep
settings-search-grep-exit-confirm = Preguntar si se desea guardar en el modo Grep(&V)
settings-search-grep-real-time = Mostrar en tiempo real(&R)
settings-search-group-grep-tag-jump = Salto a tag desde los resultados de Grep
settings-search-gtjw-return = Saltar con la tecla Entrar(&E)
settings-search-gtjw-ldblclk = Saltar con doble clic(&W)
settings-search-group-tag-jump = Salto a tag
settings-search-tag-jump-mode = Búsqueda en los archivos de tags(&T):
settings-search-tag-jump-mode-keyword = Búsqueda en los archivos de tags por palabra clave(&K):
settings-search-tag-jump-mode-first = No buscar en el archivo siguiente
settings-search-tag-jump-mode-hit = Si hay coincidencia, no buscar en el archivo siguiente
settings-search-tag-jump-mode-exact = Si hay coincidencia exacta, no buscar en el archivo siguiente
settings-search-tag-jump-mode-all = Buscar en el archivo siguiente

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = Categoría(&K)
settings-keys-functions = Función(&F)
settings-keys-assigned = Teclas asignadas a la función(&G)
settings-keys-shift = Mayús(&S)
settings-keys-ctrl = Ctrl(&C)
settings-keys-alt = Alt(&L)
settings-keys-assign = Asignar(&B)
settings-keys-release = Quitar(&R)
settings-keys-import = Importar(&I)...
settings-keys-export = Exportar(&X)...
settings-keys-keys = Tecla(&Y)
settings-keys-key-function = Función asignada a la tecla
settings-keys-unassigned = Sin asignar
settings-keys-wrong-format =
    El formato del archivo de atajos de teclado no es correcto.

    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

settings-keyword-set = Nombre del conjunto
settings-keyword-add-set = Añadir conjunto(&M)
settings-keyword-rename-set = Cambiar nombre(&H)
settings-keyword-delete-set = Eliminar conjunto(&R)...
settings-keyword-group-words = Palabras clave resaltadas(&K)
settings-keyword-info = (máx. { $max } caracteres; palabras clave: { $count }; espacios libres: { $free })
settings-keyword-edit-word = Editar(&E)
settings-keyword-case = Distinguir mayúsculas(&C)
settings-keyword-clean = Depurar(&O)
settings-keyword-import = Importar(&I)...
settings-keyword-export = Exportar(&X)...
settings-keyword-sets-full =
    Solo se pueden añadir hasta { $count } conjuntos.
    {""}
settings-keyword-words-full =
    Se ha alcanzado el número máximo de palabras clave.
    {""}
settings-keyword-clean-question = ¿Desea eliminar las palabras clave que no se pueden resaltar con la configuración actual?
settings-keyword-import-full = No se han podido añadir algunas palabras clave porque se ha alcanzado el número máximo.
settings-keyword-delete-set-question =
    Se va a eliminar el conjunto «{ $name }».
    Dejará de tener efecto en los tipos de archivo a los que está asignado (se indican abajo).
    ¿Desea continuar?
    { $types }

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = Autocompletado
settings-support-hokan-keys = Tecla para aceptar la sugerencia
settings-support-hokan-return = Entrar(&E)
settings-support-hokan-tab = Tab(&T)
settings-support-hokan-right = →(&R)
settings-support-group-ext-help = Configuración de la ayuda externa(&L)
settings-support-ext-help-ref = (&1)...
settings-support-group-ext-html-help = Configuración de la ayuda HTML externa(&P)
settings-support-ext-html-help-ref = (&2)...
settings-support-html-help-single = No abrir varios visores(&N)
settings-support-group-key-help = Ayuda de palabras clave
settings-support-font-button = Fuente(&F)...
settings-support-group-migemo = Configuración de Migemo
settings-support-migemo-dll = DLL(&M)
settings-support-migemo-dll-ref = (&3)...
settings-support-migemo-dict = Diccionario(&I)
settings-support-migemo-dict-ref = (&4)...
settings-support-migemo-dict-title = Elija la carpeta del diccionario

## Texts of MATSU Editor

settings-file-keep-unsaved = Conservar los documentos sin guardar y restaurarlos en el próximo inicio(&K)
settings-file-keep-unsaved-no-ask = No preguntar si se desea guardar al salir(&Z)
settings-file-huge-file-size-mb-after = MB o más: abrir el archivo leyéndolo por partes(&H)
settings-backup-folder-title = Elegir la carpeta de las copias de seguridad
settings-keys-import-title = Importar los atajos de teclado
settings-keys-import-button = Importar
settings-keys-export-title = Exportar los atajos de teclado
settings-keys-export-button = Guardar
settings-keys-unusable-mouse = MATSU Editor no busca esta acción en los atajos de teclado.
settings-keys-unusable-pc98 = Esta tecla es del teclado del PC-98 y no se puede pulsar en MATSU Editor.
settings-keyword-name = Nombre del conjunto(&N)
settings-keyword-word = Palabra clave(&W)
settings-keyword-import-title = Importar palabras clave
settings-keyword-export-title = Exportar palabras clave
settings-keyword-export-button = Guardar
settings-keyword-changed-elsewhere =
    Los conjuntos de palabras clave no se han guardado porque se han modificado en otro lugar después de abrir este cuadro de diálogo.
    Vuelva a abrirlo.
settings-support-ext-help-title = Elegir el archivo de ayuda externa
settings-support-ext-html-help-title = Elegir el archivo de ayuda HTML externa
settings-support-migemo-dll-title = Elegir la biblioteca de Migemo
settings-edit-open-dialog-sel-dir-name = Carpeta indicada
settings-edit-open-dialog-sel-dir-browse-name = Examinar para elegir la carpeta
settings-file-alert-file-size-name = Tamaño de archivo a partir del cual se avisa (MB)
settings-file-huge-file-size-mb-name = Tamaño de archivo a partir del cual se lee por partes (MB)
settings-file-name-list-name = Nombres de archivo simplificados
settings-backup-file-name = Formato de la configuración detallada
settings-backup-folder-browse-name = Examinar para elegir la carpeta de las copias de seguridad
settings-format-heading-marks-name = Marcas de encabezado
settings-format-quote-string-name = Prefijo de cita
settings-support-ext-help-name = Configuración de la ayuda externa
settings-support-ext-help-ref-name = Examinar para elegir el archivo de ayuda externa
settings-support-ext-html-help-name = Configuración de la ayuda HTML externa
settings-support-ext-html-help-ref-name = Examinar para elegir el archivo de ayuda HTML externa
settings-support-migemo-dll-ref-name = Examinar para elegir la DLL
settings-support-migemo-dict-ref-name = Examinar para elegir el diccionario
