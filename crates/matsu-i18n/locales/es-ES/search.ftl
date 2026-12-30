### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = Buscar
search-replace-title = Reemplazar
search-jump-title = Ir a la línea
search-whole-word = Solo palabras completas(W)
search-match-case = Distinguir mayúsculas(C)
search-regex = Expresión regular(E)
search-notify-not-found = Mostrar un mensaje si no se encuentra(M)
search-wrap = Volver a empezar desde el principio (o el final)(Z)
search-auto-close-find = Cerrar automáticamente este cuadro de diálogo(L)
search-auto-close-replace = Cerrar automáticamente este cuadro de diálogo(L)
search-consecutive = «Reemplazar todo» repite «Reemplazar»(I)
search-target = Acción de reemplazo
search-target-match = El texto encontrado(0)
search-target-before = Insertar delante(1)
search-target-after = Añadir detrás(2)
search-target-line = Eliminar la línea(3)
search-area = Ámbito
search-area-selection = Selección(S)
search-area-all = Todo el archivo(O)
search-prev = Buscar arriba(U)
search-next = Buscar abajo(D)
search-mark = Poner marcadores(B)
search-replace-one = Reemplazar(R)
search-replace-all = Reemplazar todo(A)
search-before = Buscar(N)
search-after = Reemplazar con(P)
search-line = Número de línea(N)
search-unit-rows = Número de línea visual(R)
search-unit-lines = Número de línea completa(W)

## Messages of the search

search-no-pattern = Indique el texto que desea buscar.
search-no-replace-pattern = Indique el texto que desea reemplazar.
search-replaced-to-end = Se ha reemplazado hasta el final.
search-replaced-count = { $count ->
    [one] Se ha hecho { $count } reemplazo.
   *[other] Se han hecho { $count } reemplazos.
}
search-regex-error-title = Error de expresión regular
search-regex-error =
    La sintaxis de la expresión regular no es correcta.
    Detalles: { $reason }
search-wrapped-next = ▼Se ha vuelto a buscar desde el principio
search-wrapped-prev = ▲Se ha vuelto a buscar desde el final
search-not-found-next = ▽No se ha encontrado
search-not-found-prev = △No se ha encontrado
search-not-found-box-next = No se ha encontrado '{ $text }' hacia abajo (↓).
search-not-found-box-prev = No se ha encontrado '{ $text }' hacia arriba (↑).
search-bookmark-not-found-next = No se ha encontrado ningún marcador hacia abajo (↓).
search-bookmark-not-found-prev = No se ha encontrado ningún marcador hacia arriba (↑).
search-modified-line-not-found-next = No se ha encontrado ninguna línea modificada hacia abajo (↓).
search-modified-line-not-found-prev = No se ha encontrado ninguna línea modificada hacia arriba (↑).
search-isearch-not-found = (No se ha encontrado)
search-migemo-no-library = No se puede usar MIGEMO.DLL.
search-migemo-no-dictionary = No se puede usar MIGEMO.

## The dialogs Grep and Grep置換

grep-replace-title = Reemplazar con Grep
grep-key = Buscar(N)
grep-before = Buscar(N)
grep-after = Reemplazar con(Z)
grep-file = Archivos(I)
grep-folder = Carpeta(L)
grep-exclude-file = Archivos excluidos(J)
grep-exclude-folder = Carpetas excluidas(K)
grep-browse = Examinar(O)
grep-up = Subir(U)
grep-current-folder = Carpeta actual(G)
grep-this-text = Buscar en el documento actual(M)
grep-this-document = (Documento actual)
grep-sub-folder = Buscar también en las subcarpetas(S)
grep-match-case = Distinguir mayúsculas(C)
grep-whole-word = Solo palabras completas(W)
grep-regex = Expresión regular(E)
grep-except-regex = Archivos excluidos: expresión regular(Q)
grep-default-folder = Usar la carpeta actual como carpeta inicial(D)
grep-paste = Reemplazar con el contenido del Portapapeles(V)
grep-backup = Crear copias de seguridad(B)
grep-output = Resultado
grep-output-line = Línea coincidente(1)
grep-output-part = Parte coincidente(2)
grep-output-no-hit = Línea no coincidente(3)
grep-format = Formato de salida
grep-format-normal = Normal(4)
grep-format-per-file = Por archivo(5)
grep-format-result-only = Solo el resultado(6)
grep-file-only = Solo la primera coincidencia por archivo(7)
grep-separate-folder = Mostrar por carpeta(8)
grep-base-folder = Mostrar la carpeta base(9)
grep-charset = Codificación(A)
grep-charset-auto = Detección automática
grep-find = Buscar(F)
grep-replace = Reemplazar(R)
grep-browse-title = Elija la carpeta en la que desea buscar
grep-real-time = Mostrar en tiempo real

## Messages of Grep

grep-error-no-pattern = Indique el texto que desea reemplazar.
grep-error-no-clipboard = ¡No hay datos válidos en el Portapapeles!
grep-error-quotes = Entrecomille correctamente los valores de «Archivos», «Archivos excluidos» y «Carpetas excluidas».
grep-error-no-folder = Indique la carpeta en la que desea buscar.
grep-error-folder = La carpeta en la que desea buscar no es correcta.
grep-error-wildcard = En «Archivos», la parte de la ruta que corresponde a la carpeta no puede contener comodines
grep-error-full-path = No se pueden usar rutas completas en «Archivos»
grep-error-exclude-regex =
    La expresión regular de «Archivos excluidos» no es correcta.
    { $pattern }
    { $reason }
grep-macro-no-key = No se ha indicado el patrón de búsqueda de Grep.
grep-macro-no-replacement = No se ha indicado el texto de reemplazo de Grep.
grep-macro-no-file = No se ha indicado el tipo de archivo.
grep-macro-no-folder = No se ha indicado la carpeta en la que buscar.

## The result of Grep, which is a text in a window of its own
##
## The headings of the first lines: with the blanks at the end, each is 20 columns wide in a monospaced font. In the
## first one, two of them are the □ that the program writes before it.

grep-result-condition = Búsqueda{"          "}
grep-result-file-search = «Búsqueda de archivos»
grep-result-replace-to = Reemplazar con{"      "}
grep-result-paste = (pegar desde el Portapapeles)
grep-result-target = Archivos{"            "}
grep-result-folder = Carpeta{"             "}
grep-result-exclude-file = Archivos excluidos{"  "}
grep-result-exclude-folder = Carpetas excluidas{"  "}
grep-result-sub-folder-yes = (buscar también en las subcarpetas)
grep-result-sub-folder-no = (sin buscar en las subcarpetas)
grep-result-except-regex = (archivos excluidos: expresión regular)
grep-result-whole-word = (solo palabras completas)
grep-result-case-yes = (distinguir mayúsculas)
grep-result-case-no = (sin distinguir mayúsculas)
grep-result-regex = (expresión regular: { $version })
grep-result-charset-auto = (codificación: detección automática)
grep-result-charset = (codificación: { $name })
grep-result-lines = (mostrar las líneas coincidentes)
grep-result-no-hit-lines = (mostrar las líneas no coincidentes)
grep-result-first-part = (mostrar solo la primera coincidencia de cada línea)
grep-result-parts = (mostrar solo las partes coincidentes)
grep-result-file-only = (buscar solo la primera coincidencia de cada archivo)
grep-result-suspended = Se ha detenido la búsqueda.
grep-result-count = { $hits ->
    [one] Se ha encontrado { $hits } coincidencia.
   *[other] Se han encontrado { $hits } coincidencias.
}
grep-result-replace-count = { $count ->
    [one] Se ha hecho { $count } reemplazo.
   *[other] Se han hecho { $count } reemplazos.
}
grep-result-delete-failed = No se ha podido eliminar el archivo. [{ $path }]
grep-result-replace-failed = No se ha podido reemplazar el archivo. [{ $path }]
grep-result-write-failed = No se ha podido escribir. [{ $path }]
grep-result-read-failed = Se ha producido un error al leer el archivo. [{ $path }]

## The dialog of the tag jump

tags-list-title-direct = Candidatos del salto directo a tag
tags-list-keyword-label = Palabra clave(K)
tags-list-searching = Buscando la palabra clave...
tags-list-ignore-case = No distinguir mayúsculas(F)
tags-list-partial = Permitir coincidencias parciales(A)
tags-list-previous = Anterior(P)
tags-list-next = Siguiente(N)
tags-list-jump = Ir(J)
tags-list-column-keyword = Palabra clave
tags-list-column-depth = Nivel
tags-list-column-line = N.º de línea
tags-list-column-kind = Tipo
tags-list-column-file = Nombre del archivo
tags-list-column-note = Notas
tags-list-notice = (aviso)
tags-list-not-found = (No se ha encontrado ningún candidato)

## The dialog タグファイルの作成

tags-make-title = Crear un archivo de tags
tags-make-folder = Carpeta donde se crean los tags
tags-make-up = Subir(B)
tags-make-recursive = Incluir las subcarpetas
tags-make-command-line = Opciones de línea de comandos
tags-make-create = Crear(O)
tags-make-running = Creando el archivo de tags.
tags-make-finished = Se ha creado el archivo de tags.
tags-make-failed =
    No se ha podido ejecutar el comando que crea los tags.

    { $detail }

## Texts of MATSU Editor in the same dialogs

search-close = Cerrar(X)
search-text-hint = Texto que se busca
search-replacement-hint = Texto de reemplazo
search-line-hint = Línea
search-find-name = Texto que se busca
search-find-history = Historial de textos buscados
search-before-name = Buscar
search-before-history = Historial de textos buscados
search-after-name = Reemplazar con
search-after-history = Historial de textos de reemplazo
search-line-name = Número de línea
search-failed = No se ha podido buscar: { $reason }
search-replace-failed = No se ha podido reemplazar: { $reason }
search-no-start-position = Aún no hay una posición inicial de búsqueda
search-migemo-dictionary-path = La ruta del diccionario de MIGEMO contiene caracteres que no se pueden representar en la codificación del sistema.
grep-key-hint = Texto que se busca (vacío: solo nombres de archivo)
grep-folder-hint = Carpeta en la que se busca
grep-exclude-file-hint = Archivos que se excluyen
grep-exclude-folder-hint = Carpetas que se excluyen
grep-replacement-hint = Texto de reemplazo
grep-key-name = Buscar
grep-key-history = Historial de búsquedas
grep-file-name = Archivos
grep-file-history = Historial de archivos
grep-folder-name = Carpeta
grep-folder-history = Historial de carpetas
grep-exclude-file-name = Archivos excluidos
grep-exclude-file-history = Historial de archivos excluidos
grep-exclude-folder-name = Carpetas excluidas
grep-exclude-folder-history = Historial de carpetas excluidas
grep-after-name = Reemplazar con
grep-after-history = Historial de textos de reemplazo
grep-progress = Grep en curso, coincidencias: { $hits }  { $file }
grep-stop = Detener
grep-no-result-window = No se ha podido abrir la ventana de resultados de Grep: { $reason }
grep-result-not-written = No se han podido escribir los resultados de Grep
grep-text-changed = No se ha reemplazado nada porque el documento ha cambiado durante la búsqueda. Vuelva a ejecutar el reemplazo.
grep-error-scanning = Aún no se puede reemplazar con Grep en el documento actual: el archivo es enorme y todavía se está leyendo.
grep-result-changed = No se ha reemplazado porque el archivo ha cambiado durante el reemplazo. [{ $path }]
grep-result-no-temp = No se ha reemplazado porque no es posible crear un archivo temporal en la carpeta. [{ $path }]
grep-result-links = Los demás vínculos físicos del archivo conservan el contenido anterior. [{ $path }]
grep-result-attributes = No se han podido conservar la fecha y hora de creación, las secuencias con nombre ni la ACL. [{ $path }]
grep-result-leftover = No se ha podido eliminar la copia temporal { $left }. [{ $path }]
grep-result-line-too-long = No se ha buscado en la línea { $line } porque es demasiado larga ({ $size } MB; el límite es { $limit } MB). [{ $path }]
grep-result-line-too-long-kept = La línea { $line } es demasiado larga ({ $size } MB; el límite es { $limit } MB): no se ha buscado ni reemplazado nada en ella y se ha dejado como estaba. [{ $path }]
grep-result-no-ranges = este archivo no se puede leer por partes
tags-list-title-keyword = Salto a tag por palabra clave
tags-list-keyword-hint = Palabra clave
tags-list-name = Tags
tags-list-row = { $keyword }, línea { $line }, { $kind }, { $file }
tags-list-row-with-note = { $keyword }, línea { $line }, { $kind }, { $file }, { $note }
tags-list-keyword-name = Palabra clave
tags-list-keyword-history = Historial de palabras clave
tags-make-browse = Examinar para elegir la carpeta donde se crean los tags
tags-make-stop = Detener(X)
tags-make-no-ctags =
    No se ha podido ejecutar el comando que crea los tags.

    No se ha encontrado { $command }.

    Instale ctags (por ejemplo, Universal Ctags) y póngalo en una carpeta de PATH o en la misma carpeta que MATSU Editor. MATSU Editor no incluye ctags.
