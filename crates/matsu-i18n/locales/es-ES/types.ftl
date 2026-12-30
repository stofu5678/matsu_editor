### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and キーワードヘルプ, and
### the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and 正規表現キーワード are in
### types-color.ftl.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## The names of the pages

types-page-screen = Pantalla
types-page-color = Colores
types-page-window = Ventana
types-page-support = Asistencia
types-page-regex = Palabras clave regex
types-page-keyhelp = Ayuda de palabras clave

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = Nombre(&N)
types-screen-type-exts = Extensiones(&X)
types-screen-group-layout = Disposición
types-screen-wrap-method = Método de ajuste de línea(&<)
types-screen-wrap-method-none = No ajustar
types-screen-wrap-method-column = En la columna indicada
types-screen-wrap-method-window = En el borde derecho
types-screen-max-line-ketas = Ancho de línea(&R)
types-screen-column-space = Espacio entre caracteres(&C)
types-screen-column-space-after = píxeles
types-screen-line-space = Espacio entre líneas(&L)
types-screen-line-space-after = píxeles
types-screen-tab-space = Ancho de tabulación(&T)
types-screen-tab-arrow = Símbolo de tabulación(&A)
types-screen-tab-arrow-character = Caracteres
types-screen-tab-arrow-short = Flecha corta
types-screen-tab-arrow-long = Flecha larga
types-screen-ins-space = Insertar espacios(&P)
types-screen-tsv-mode-none = Normal
types-screen-tsv-mode-tsv = TSV
types-screen-tsv-mode-csv = CSV
types-screen-group-indent = Sangría
types-screen-auto-indent = Sangría automática(&U)
types-screen-auto-indent-zenspace = Incluir espacios de ancho completo(&Z)
types-screen-smart-indent = Sangría inteligente(&S)
types-screen-smart-indent-none = Ninguna
types-screen-smart-indent-c-cpp = C/C++
types-screen-indent-chars = Otros caracteres de sangría(&I)
types-screen-indent-layout = Sangría de líneas visuales(&2)
types-screen-indent-layout-none = Ninguna
types-screen-indent-layout-tx2x = tx2x
types-screen-indent-layout-line-start = Principio de la línea completa
types-screen-rtrim-prev-line = Eliminar los espacios finales al pulsar Entrar(&E)
types-screen-group-outline = Método de análisis del esquema
types-screen-outline-standard = Reglas estándar(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-cpp = C++
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = Ensamblador
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = Texto jerárquico WZ
types-screen-outline-html = HTML
types-screen-outline-xml = XML
types-screen-outline-tex = TeX
types-screen-outline-text = Texto
types-screen-outline-file = Archivo de reglas(&D)
types-screen-outline-rule-browse = (&1)...
types-screen-group-font = Fuente propia del tipo
types-screen-use-type-font = Usar(&G)
types-screen-type-font-button = Fuente(&F)...
types-screen-group-kinsoku = Reglas de corte de línea
types-screen-word-wrap = No partir las palabras ASCII(&W)
types-screen-kinsoku-ret = Dejar sobresalir los saltos de línea(&^)
types-screen-kinsoku-hide = Ocultar lo que sobresale(&-)
types-screen-kinsoku-kuto = Dejar sobresalir la puntuación(&\)
types-screen-kinsoku-head = No permitido al principio de línea(&[)
types-screen-kinsoku-tail = No permitido al final de línea(&])

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = Codificación predeterminada
types-window-default-eol = Fin de línea(&E)
types-window-default-bom = BOM(&B)
types-window-default-code = Codificación(&C)
types-window-code-page = CP(&P)
types-window-prior-cesu8 = Dar prioridad a CESU-8 en la detección automática(&U)
types-window-group-ime = IME al iniciar (entrada de japonés)
types-window-ime-switch = Estado(&M)
types-window-ime-switch-keep = No cambiar
types-window-ime-switch-on = Siempre activado
types-window-ime-switch-off = Siempre desactivado
types-window-ime-state = Modo de entrada(&D)
types-window-ime-state-default = Configuración estándar
types-window-ime-state-full = Ancho completo
types-window-ime-state-hiragana = Hiragana de ancho completo
types-window-ime-state-katakana = Katakana de ancho completo
types-window-ime-state-no-conversion = Sin conversión
types-window-group-window = Ventana
types-window-use-doc-icon = Usar el icono del documento(&O)
types-window-group-line-num = Números de línea
types-window-line-num-rows = Líneas visuales(&R)
types-window-line-num-lines = Líneas completas(&W)
types-window-line-num-width = Cifras
types-window-group-line-term = Separador de los números de línea
types-window-line-term-none = Ninguno(&N)
types-window-line-term-line = Línea vertical(&V)
types-window-line-term-other = Otro(&Y)
types-window-line-term-char = Medio ancho(&S)
types-window-group-bg = Imagen de fondo
types-window-bg-browse = ...
types-window-bg-pos = Posición
types-window-bg-pos-top-left = Arriba a la izquierda
types-window-bg-pos-top-right = Arriba a la derecha
types-window-bg-pos-bottom-left = Abajo a la izquierda
types-window-bg-pos-bottom-right = Abajo a la derecha
types-window-bg-pos-center = Centro
types-window-bg-pos-top-center = Arriba en el centro
types-window-bg-pos-bottom-center = Abajo en el centro
types-window-bg-pos-center-left = Centro a la izquierda
types-window-bg-pos-center-right = Centro a la derecha
types-window-bg-offset-x = Desfase en X
types-window-bg-offset-y = Desfase en Y
types-window-bg-repeat-x = Repetir en X
types-window-bg-repeat-y = Repetir en Y
types-window-bg-scroll-x = Desplazar en X
types-window-bg-scroll-y = Desplazar en Y
types-window-bg-transparency = Transparencia

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = Autocompletado
types-support-hokan-file = Archivo de palabras(&W)
types-support-hokan-file-browse = (&1)...
types-support-hokan-type-none = Ninguno
types-support-hokan-lo-hi-case = No distinguir mayúsculas(&I)
types-support-hokan-sources = Origen de las sugerencias:
types-support-hokan-by-file = Archivo en edición(&F)
types-support-hokan-by-keyword = Palabras clave resaltadas(&K)
types-support-group-ext-help = Configuración de la ayuda externa(&L)
types-support-ext-help-browse = (&2)...
types-support-group-ext-html-help = Configuración de la ayuda HTML externa(&P)
types-support-ext-html-help-browse = (&3)...
types-support-html-help-single = No abrir varios visores(&N)
types-support-chk-enter-at-end = Avisar al guardar si los fines de línea no son uniformes(&E)
types-support-group-indent-cpp = Configuración avanzada de la sangría C/C++
types-support-indent-cpp-string = Ignorar las cadenas(&S)
types-support-indent-cpp-comment = Ignorar los comentarios(&C)
types-support-indent-cpp-undo = Deshacer la sangría por separado(&U)
types-support-detect-indent = Detectar el estilo de sangría al leer un archivo(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = Usar la ayuda de palabras clave(&K)
types-keyhelp-list = Lista de archivos de diccionario(&L)
types-keyhelp-list-path = Archivo de diccionario
types-keyhelp-list-path-edit = Archivo de diccionario
types-keyhelp-list-about = Descripción
types-keyhelp-list-about-edit = Descripción
types-keyhelp-import = Importar(&I)...
types-keyhelp-export = Exportar(&X)...
types-keyhelp-all-search = Tras una coincidencia, buscar también en los diccionarios siguientes(&A)
types-keyhelp-key-disp = Mostrar también la palabra clave(&W)
types-keyhelp-prefix = Buscar palabras que empiecen por la selección(&P)
types-keyhelp-rmenu = Menú contextual(&R)
types-keyhelp-rmenu-none = No mostrar
types-keyhelp-rmenu-top = Mostrar al principio
types-keyhelp-rmenu-bottom = Mostrar al final
types-keyhelp-full = No se pueden añadir más.
types-keyhelp-already = Ese diccionario ya se ha añadido.
types-keyhelp-import-invalid-lines =
    No se ha podido leer una parte de los datos
    Líneas no válidas: { $count }

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = Configuración de las palabras clave resaltadas
types-keyword-slot = Palabras clave resaltadas { $number }

## Texts of MATSU Editor

types-plugin-not-usable = (plugin no disponible { $number })
types-plugin-not-resident = { $plugin } (debe ser residente: UseCache=1)
types-window-code-page-number = Página de códigos
types-window-code-page-note = En CP solo se pueden elegir las páginas de códigos para las que MATSU Editor tiene una tabla de conversión. No se pueden elegir las páginas OEM, como 437 y 850, ni las que no tienen tabla, como ISO-2022-KR. Así, sin usar la conversión de Windows, el resultado es el mismo en todos los sistemas operativos.
types-window-ime-note = No disponible en este sistema operativo, porque aquí una aplicación no puede activar o desactivar el IME ni elegir su modo de entrada. (Solo el IMM32 de Windows permite controlar el IME desde una aplicación).
types-window-doc-icon-note = No disponible en este sistema operativo, porque aquí no se puede cambiar el icono de la ventana para cada documento. (Los iconos de las pestañas dependen de «Mostrar iconos» en «Barra de pestañas»).
types-keyhelp-list-use = Usar
types-keyhelp-list-use-edit = Usar (○/×)
types-screen-outline-rule-title = Elegir el archivo de reglas del esquema
types-window-bg-title = Elegir el archivo de la imagen de fondo
types-support-hokan-file-title = Elegir el archivo de palabras
types-support-ext-help-title = Elegir el archivo de ayuda externa
types-support-ext-html-help-title = Elegir el archivo de ayuda HTML externa
types-keyhelp-import-title = Importar la ayuda de palabras clave
types-keyhelp-import-choose = Importar
types-screen-tab-view-string-name = Caracteres del símbolo de tabulación
types-screen-tsv-mode-name = Modo TSV
types-screen-outline-name = Tipo de reglas estándar
types-screen-outline-rule-file-name = Archivo de reglas
types-screen-outline-rule-browse-name = Examinar para elegir el archivo de reglas
types-screen-kinsoku-kuto-chars-name = Puntuación que puede sobresalir
types-screen-kinsoku-head-chars-name = Caracteres no permitidos al principio de línea
types-screen-kinsoku-tail-chars-name = Caracteres no permitidos al final de línea
types-window-bg-path-name = Archivo de la imagen de fondo
types-window-bg-browse-name = Examinar para elegir el archivo de la imagen de fondo
types-support-hokan-file-browse-name = Examinar para elegir el archivo de palabras
types-support-hokan-type-name = Tipo de autocompletado
types-support-ext-help-name = Configuración de la ayuda externa
types-support-ext-help-browse-name = Examinar para elegir el archivo de ayuda externa
types-support-ext-html-help-name = Configuración de la ayuda HTML externa
types-support-ext-html-help-browse-name = Examinar para elegir el archivo de ayuda HTML externa
types-keyword-slot-name = Palabras clave resaltadas { $number }: { $set }
types-keyword-none = Ningún conjunto
