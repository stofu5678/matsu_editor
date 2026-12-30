### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示, ファイル内容比較,
### 履歴とお気に入りの管理 and ファイルツリー設定.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## アウトライン解析: the pane

outline-button-settings = Configurar(S)
outline-button-copy = Copiar(C)
outline-check-ignore-blank = Ignorar las líneas vacías(B)
outline-button-update = Actualizar
outline-button-close = Cerrar
outline-sort = Orden
outline-sort-default = Predeterminado
outline-sort-default-desc = Predeterminado (descendente)
outline-sort-alphabetical = Alfabético
outline-sort-alphabetical-desc = Alfabético (descendente)
outline-column-line = Ln
outline-column-column = Col
outline-column-text = Texto
outline-column-function = Función

## アウトライン解析: the messages

outline-next-not-found = No se ha encontrado ninguna función hacia abajo (↓).
outline-prev-not-found = No se ha encontrado ninguna función hacia arriba (↑).
outline-rule-regex-error =
    La regla de expresión regular
    { $rule }
    ha producido un error.
    { $reason }

## アウトライン解析: the titles

outline-title-c = Lista de funciones de C
outline-title-cpp = Árbol de métodos de C++
outline-title-java = Árbol de métodos de Java
outline-title-perl = Lista de funciones de Perl
outline-title-visual-basic = Esquema de Visual Basic
outline-title-text = Árbol de temas del texto
outline-title-wztxt = Texto jerárquico WZ
outline-title-python = Árbol de métodos de Python
outline-title-plsql = Lista de funciones de PL/SQL
outline-title-cobol = Esquema de COBOL
outline-title-asm = Esquema de ensamblador
outline-title-bookmark = Marcadores
outline-title-rule-file = Archivo de reglas
outline-title-erlang = Lista de funciones de Erlang

## アウトライン解析: the words in the names of the items
# The names are split at `::` and `\`, so a word has none of `:`, `\`, `<` and `>` and no blank at its ends, but for the
# U+00A0 of outline-append-declare, which stands directly after a name (tested in matsu-outline/src/words.rs).

outline-name-def-pos = (definición)
outline-name-unnamed = (sin nombre)
outline-name-undefined = nombre sin definir
outline-name-python-class = (clase)
outline-name-no-title = (Sin título)
outline-append-declare = {"\u00A0"}(declaración)
outline-append-class = (clase)
outline-append-struct = (estructura)
outline-append-enum = (enumeración)
outline-append-union = (unión)
outline-append-namespace = (espacio de nombres)
outline-append-interface = (interfaz)
outline-append-global = Global

## アウトライン解析: the remarks

outline-remark-declaration = Declaración
outline-remark-function-declaration = Declaración de función
outline-remark-procedure-declaration = Declaración de procedimiento
outline-remark-function = Función
outline-remark-procedure = Procedimiento
outline-remark-package-specification = ■Especificación del paquete
outline-remark-package-body = ■Cuerpo del paquete
outline-remark-label = Etiqueta
outline-vb-remark = { $kind } ({ $access })
outline-vb-function = función
outline-vb-function-declaration = declaración de función
outline-vb-procedure = procedimiento
outline-vb-procedure-declaration = declaración de procedimiento
outline-vb-property-get = propiedad Get
outline-vb-property-get-declaration = declaración de propiedad Get
outline-vb-property-let = propiedad Let
outline-vb-property-let-declaration = declaración de propiedad Let
outline-vb-property-set = propiedad Set
outline-vb-property-set-declaration = declaración de propiedad Set
outline-vb-constant = constante
outline-vb-constant-declaration = declaración de constante
outline-vb-enum = enumeración
outline-vb-enum-declaration = declaración de enumeración
outline-vb-type = tipo definido por el usuario
outline-vb-type-declaration = declaración de tipo definido por el usuario
outline-vb-event = evento
outline-vb-event-declaration = declaración de evento
outline-vb-private = Private
outline-vb-private-static = Private Static
outline-vb-friend = Friend
outline-vb-friend-static = Friend Static
outline-vb-public = Public
outline-vb-public-static = Public Static

## DIFF差分表示: the dialog

diff-title = Mostrar diferencias (DIFF)
diff-own-file = Archivo en edición: { $file }
diff-compare-with = Archivo con el que se compara
diff-external-file = Indicar un archivo externo
diff-other-window = Otros archivos en edición
diff-button-browse = Examinar(R)...
diff-check-case = No distinguir mayúsculas(C)
diff-check-space = Ignorar los espacios en blanco(W)
diff-check-space-change = Ignorar los cambios en los espacios en blanco(B)
diff-check-blank-lines = Ignorar las líneas en blanco(L)
diff-check-tab-space = Convertir tabulaciones en espacios(T)
diff-own-is = El archivo en edición es...
diff-radio-new = El nuevo(N)
diff-radio-old = El antiguo(D)
diff-jump = Al ir a la diferencia siguiente (o anterior)
diff-check-notify = Mostrar un mensaje si no se encuentra(M)
diff-check-wrap = Volver a empezar desde el principio (o el final)(Z)
diff-check-notify-none = Mostrar un mensaje si no hay diferencias

## DIFF差分表示: the messages

diff-failed =
    No se ha podido ejecutar la comparación (DIFF).

    { $reason }
diff-file-not-found =
    No se ha podido ejecutar la comparación (DIFF).

    No se ha encontrado el archivo con el que se compara.
diff-binary-file = El archivo que se iba a comparar con DIFF es un archivo binario.
diff-no-difference = DIFF no ha encontrado ninguna diferencia.
diff-next-not-found = No se ha encontrado ninguna diferencia hacia abajo (↓).
diff-prev-not-found = No se ha encontrado ninguna diferencia hacia arriba (↑).

## ファイル内容比較

diff-compare-title = Comparar el contenido de archivos
diff-compare-list = Archivo con el que se compara
diff-compare-check-tile = Mostrar uno al lado del otro(T)
diff-compare-no-difference = No se ha encontrado ninguna diferencia.
diff-compare-found-difference = Se han encontrado diferencias.

## 履歴とお気に入りの管理: the dialog

history-title = Administrar el historial y los favoritos
history-tab-files = Archivos
history-tab-folders = Carpetas
history-tab-except = Archivos y carpetas excluidos
history-tab-search = Búsqueda
history-tab-replace = Reemplazo
history-tab-grep-file = Archivos de Grep
history-tab-grep-folder = Carpetas de Grep
history-tab-command = Comandos
history-tab-cur-dir = Directorios actuales
history-column-favorite = Favorito
history-hidden = (oculto)
history-button-add = Añadir(I)
history-delete = Eliminar:
history-button-all = Todo(A)
history-button-non-favorites = Todo salvo los favoritos(F)
history-button-missing = Elementos inexistentes(N)
history-button-selected = Selección(D)
history-button-close = Cerrar(C)
history-menu-edit = Editar
history-menu-add = Añadir
history-menu-add-except = Añadir a la lista de exclusión
history-menu-delete-all = Borrar todo
history-menu-delete-non-favorites = Eliminar todo salvo los favoritos
history-menu-delete-missing = Eliminar los elementos inexistentes
history-menu-delete-selected = Eliminar la selección
history-add-title = Añadir
history-add-message = Escriba el texto que desea añadir.
history-edit-title = Editar
history-edit-message = Edite el texto.

## 履歴とお気に入りの管理: the messages

history-confirm-all-files =
    Se va a borrar el historial de archivos recientes.
    ¿Desea continuar?
    {""}
history-confirm-all-folders =
    Se va a borrar el historial de carpetas recientes.
    ¿Desea continuar?
    {""}
history-confirm-all-except =
    Se va a borrar el historial de archivos y carpetas excluidos.
    ¿Desea continuar?
    {""}
history-confirm-all-search =
    Se va a borrar el historial de búsquedas recientes.
    ¿Desea continuar?
    {""}
history-confirm-all-replace =
    Se va a borrar el historial de reemplazos recientes.
    ¿Desea continuar?
    {""}
history-confirm-all-grep-file =
    Se va a borrar el historial de archivos usados recientemente en Grep.
    ¿Desea continuar?
    {""}
history-confirm-all-grep-folder =
    Se va a borrar el historial de carpetas usadas recientemente en Grep.
    ¿Desea continuar?
    {""}
history-confirm-all-command =
    Se va a borrar el historial de comandos recientes.
    ¿Desea continuar?
    {""}
history-confirm-all-cur-dir =
    Se va a borrar el historial de directorios usados como directorio actual.
    ¿Desea continuar?
    {""}
history-confirm-non-favorites-files =
    Se va a borrar el historial de archivos recientes, salvo los favoritos.
    ¿Desea continuar?
history-confirm-non-favorites-folders =
    Se va a borrar el historial de carpetas recientes, salvo los favoritos.
    ¿Desea continuar?
history-confirm-missing-files =
    Se van a eliminar del historial de archivos recientes las rutas que no existen.
    ¿Desea continuar?
history-confirm-missing-folders =
    Se van a eliminar del historial de carpetas recientes las rutas que no existen.
    ¿Desea continuar?
history-confirm-missing-grep-folder =
    Se van a eliminar del historial de carpetas usadas recientemente en Grep las rutas que no existen.
    ¿Desea continuar?
history-confirm-missing-cur-dir =
    Se van a eliminar del historial de directorios usados como directorio actual las rutas que no existen.
    ¿Desea continuar?
history-refreshed = El historial ({ $lists }) se ha actualizado: se han descartado los cambios en curso y se ha vuelto a mostrar la lista.
history-separator = {", "}
history-except-full = No se ha podido añadir porque la lista de exclusión está llena.
history-code-change-question =
    { $path }

    Está a punto de abrir este archivo con la codificación { $new }, pero la última vez se abrió con otra codificación, { $old }.
    ¿Desea usar la misma codificación que la última vez?

    • [Sí(Y)] = { $old }
    • [No(N)] = { $new }
    {""}

## ファイルツリー設定: the dialog

filetree-title = Configuración del árbol de archivos
filetree-from-common = Origen: configuración común
filetree-from-common-file = Origen: configuración común + archivo
filetree-from-type = Origen: configuración del tipo
filetree-from-type-file = Origen: configuración del tipo + archivo
filetree-from-file = Origen: { $path }
filetree-check-load-ini = Cargar la configuración de cada carpeta(&I)
filetree-default-ini = Archivo INI predeterminado(&J)
filetree-button-load = Cargar(&V)
filetree-group-kind = Tipo
filetree-radio-file = Archivo(&F)
filetree-radio-folder = Carpeta(&2)
filetree-path = Ruta(&T)
filetree-label = Etiqueta(&E)
filetree-file = Archivos(&K)
filetree-group-hide = Ocultar según los atributos
filetree-check-hidden = Archivos ocultos(&W)
filetree-check-read-only = Solo lectura(&Z)
filetree-check-system = Archivos de sistema(&S)
filetree-button-delete = Eliminar(&4)
filetree-button-insert-above = Insertar encima(&Q)
filetree-button-insert-below = Insertar debajo(&A)
filetree-button-update = Actualizar(&P)
filetree-button-add-files = Insertar archivos(&C)...
filetree-button-replace = Reemplazar las rutas(&N)...
filetree-button-import = Importar(&M)
filetree-button-export = Exportar(&Y)
filetree-button-cancel = Cancelar(&X)
filetree-button-help = Ayuda(&H)
filetree-menu-root = Raíz de INI(I)
filetree-menu-documents = Mis documentos(Y)
filetree-menu-music = Mi música(M)
filetree-menu-videos = Mis vídeos(V)
filetree-menu-desktop = Escritorio(D)
filetree-menu-data = Datos de matsu(A)
filetree-current-folder = <Carpeta actual>

## ファイルツリー設定: the messages

filetree-delete-question =
    Se van a eliminar el elemento seleccionado y todos los que contiene.
    ¿Desea continuar?
filetree-replace-title = Indique un texto.
filetree-replace-from = Indique la ruta que desea reemplazar
filetree-replace-to = Indique el texto de reemplazo

## Texts of MATSU Editor

outline-pane-name = Esquema
outline-remember-name = Recordar la posición y el tamaño
outline-column-remark-name = Notas
outline-row-name = Línea { $line }, columna { $column }: { $text }
outline-analyzing = Analizando...
outline-huge-file = El esquema no se puede usar porque el archivo es enorme
outline-plugin-unavailable = El plugin de este esquema no se puede usar ahora (está desactivado o no está en la lista)
outline-no-settings-folder = No se conoce la ubicación del archivo de configuración
outline-unify-question =
    La posición de acoplamiento de esta ventana se va a copiar en la configuración común y en la de todos los tipos, para que sea la misma en todas.
    (También se aplicará a las demás ventanas abiertas).
    {""}
diff-still-scanning =
    { $what ->
        [own-window] El texto de esta ventana aún se está leyendo
        [other-window] El texto con el que se compara aún se está leyendo
       *[other-file] El archivo con el que se compara aún se está leyendo
    }, por lo que no se puede usar DIFF. Vuelva a intentarlo cuando termine la lectura.
diff-too-big =
    { $what ->
        [own-window] El texto de esta ventana es
        [other-window] El texto con el que se compara es
       *[other-file] El archivo con el que se compara es
    } demasiado grande ({ $size } MB; el límite es { $limit } MB), por lo que no se puede usar DIFF. Para calcular las diferencias hay que cargar en la memoria los dos textos enteros.
diff-text-changed = No se han mostrado las diferencias porque el documento ha cambiado durante DIFF
diff-compare-own-file = Archivo de origen: { $file }
diff-compare-list-name = Archivo con el que se compara
diff-compare-scanning = No se puede comparar porque hay una ventana cuyo texto aún se está leyendo. Vuelva a intentarlo cuando termine la lectura.
diff-compare-failed = No se ha podido comparar: { $reason }
history-tabs-name = Historial que se muestra
history-list-name = Lista
history-favorite-name = Favorito: { $text }
history-button-add-except = Añadir a la lista de exclusión(X)
filetree-default-ini-browse-name = Examinar para elegir el archivo de configuración predeterminado
filetree-path-browse-name = Examinar para elegir la ruta
filetree-path-menu-name = Insertar en la ruta
filetree-browse-title = Elija la carpeta en la que desea buscar
filetree-cannot-write =
    No se ha podido escribir en el archivo de configuración.

    { $path }
filetree-too-many = Se ha superado el número máximo ({ $max }) y se ha omitido el resto
