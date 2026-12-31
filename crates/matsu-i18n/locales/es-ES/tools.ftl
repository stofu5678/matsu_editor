### The texts of the one-liners, of sending to a generative AI (the two windows before it, the log), of the options of
### a plugin, of running on a database, and of the shell tab.
###
### Sakura Editor has no Spanish. All the texts were written for MATSU Editor (docs/translation/es-ES.md).

## ワンライナー: the dialog

oneliner-title = Escribir un comando de una línea y ejecutarlo
oneliner-run = Ejecutar(E)
oneliner-register = Añadir(T)...
oneliner-place = Ubicación del resultado
oneliner-replace = Reemplazar(R)
oneliner-next-line = Línea siguiente(N)
oneliner-output = Ventana de salida(O)
oneliner-input-note = El texto seleccionado (o todo el documento, si no hay selección) se pasa a la entrada estándar.
oneliner-line-hint = Comando de una línea (ej.: sort -u)
oneliner-name-hint = Nombre
oneliner-history = Historial
oneliner-no-history = (Historial vacío)
oneliner-register-ok = Añadir
oneliner-register-back = Volver
oneliner-no-line = Escriba un comando de una línea.
oneliner-no-line-to-register = Escriba el comando de una línea que desea añadir.
oneliner-registered = Se ha añadido como comando de una línea { $number }.
oneliner-error-full = Todas las posiciones de comandos de una línea ({ $max }) están ocupadas. Libere una posición en la configuración.
oneliner-error-empty = El comando de una línea está vacío.
oneliner-error-line-break = El nombre y el comando deben ocupar una sola línea cada uno.
oneliner-error-name-too-long = El nombre es demasiado largo.
oneliner-error-line-too-long = El comando de una línea es demasiado largo.
oneliner-error-cannot-register = No se puede añadir: { $reason }

## ワンライナー: the messages of a run

oneliner-not-registered = El comando de una línea { $number } no está definido.
oneliner-ai-slot = Esta posición es de la IA generativa. Mueva su contenido a la configuración de la IA generativa.
oneliner-cannot-edit = No se ejecuta el comando de una línea porque esta ventana no se puede editar.
oneliner-canceled = Se ha detenido el comando de una línea.
oneliner-failed =
    No se ha podido ejecutar el comando de una línea.

    { $line }

    { $reason }
oneliner-error-shell =
    No se puede usar la configuración del shell.
    { $reason }
oneliner-error-encoding = La entrada contiene caracteres (como emojis) que no se pueden representar en la codificación del shell (cmd). No se ha ejecutado.
oneliner-error-input =
    No se ha podido leer la entrada.
    { $reason }
oneliner-error-shell-start =
    No se ha podido iniciar el shell { $program }.
    { $reason }
oneliner-error-output-too-large = Se ha detenido porque la salida ha superado los { $size } MiB. El documento no ha cambiado.
oneliner-error-input-unchanged =
    No se ha podido leer la entrada. El documento no ha cambiado.
    { $reason }
oneliner-error-cannot-insert =
    No se ha podido poner el resultado en el documento. El documento no ha cambiado.
    { $reason }
oneliner-stderr = Error estándar
oneliner-truncated = (se ha omitido el resto)
oneliner-powershell-hint = La selección se puede leer con $input (ejemplo: $input | ForEach-Object {"{"} $_.ToUpper() {"}"})
oneliner-document-changed = No se ha puesto el resultado porque el documento ha cambiado.
oneliner-log-busy = Se ha detenido porque se estaba ejecutando otro comando.
oneliner-log-closed = Se ha detenido porque se ha cerrado el documento.
oneliner-log-canceled = Se ha detenido con el botón «Cancelar».

## 生成 AI: the menu and the messages

ai-send-plain-menu = Enviar tal cual
ai-send-plain-notice = El texto seleccionado se envía tal cual, como prompt
ai-send-plain-notice-document = Todo el documento se envía tal cual, como prompt
ai-send-not-registered = El destino de IA generativa { $number } no está definido.
ai-send-no-destination = No hay ningún destino de IA generativa definido.
ai-send-cannot-edit = No se ha enviado nada a la IA generativa porque esta ventana no se puede editar.
ai-send-no-text = No hay texto que enviar. No se ha enviado nada a la IA generativa.
ai-send-cannot-read =
    No se ha podido leer el texto que se iba a enviar.
    { $reason }
ai-send-no-folder =
    No se ha podido crear la carpeta de trabajo.
    { $reason }
ai-send-declined = No se ha enviado nada porque se ha elegido no enviar el texto a la IA generativa.
ai-send-not-shown = No se ha enviado nada porque no se ha podido mostrar la ventana de confirmación.
ai-send-changed = No se ha enviado nada porque el documento o la configuración han cambiado.
ai-send-document-changed = No se ha enviado nada porque el documento ha cambiado.
ai-send-no-log = No se ha enviado nada porque no se puede abrir el registro de la IA.
ai-send-recorded = Anotado en el registro de la IA («{ $command }»)
ai-send-recorded-part = Anotado solo el principio en el registro de la IA («{ $command }»)
ai-send-not-recorded = No queda constancia en el registro de la IA.
ai-send-log-declined = No se ha enviado nada. En la ventana de confirmación se ha elegido «{ $button }» o se ha cerrado la ventana.
ai-send-move-failed = No se han podido mover las posiciones de IA generativa de los comandos de una línea a los destinos de IA generativa ([AI]): { $reason }. Esas posiciones no funcionarán hasta que se puedan mover.
ai-send-moved =
    { $count ->
        [one] Se ha movido { $count } posición de IA generativa de los comandos de una línea
       *[other] Se han movido { $count } posiciones de IA generativa de los comandos de una línea
    } a los destinos de IA generativa ([AI]). Los atajos de teclado, menús personalizados, barras de herramientas y macros (F_ONELINER_n, OneLinern) que llamaban a una posición movida ya no la encuentran.
ai-send-move-full =
    No quedan posiciones libres para los destinos de IA generativa ([AI]) y { $count ->
        [one] no se ha podido mover { $count } posición
       *[other] no se han podido mover { $count } posiciones
    } de IA generativa de los comandos de una línea. Lo que no se ha movido no funcionará hasta que haya sitio.

## 生成 AI: the window before sending

ai-confirm-title = Confirmar antes de enviar a la IA
ai-confirm-send = Enviar
ai-confirm-dont-send = No enviar
ai-confirm-dont-ask = No volver a preguntar (solo para este destino)
ai-confirm-destination = Destino: { $name }
ai-confirm-command = Comando: { $command }
ai-confirm-counts = Caracteres: { $chars } / Líneas: { $lines } / { $size }
ai-confirm-counts-at-least = Caracteres: al menos { $chars } / Líneas: { $lines } / { $size }
ai-confirm-large = El texto es grande (supera los { $size }). Compruebe que de verdad desea enviarlo todo. Al principio está seleccionado «{ $button }».
ai-confirm-secrets = Advertencia: líneas que podrían contener secretos (claves de API, tokens, claves privadas, etc.): { $count }. Se muestran con una parte oculta.
ai-confirm-secret-line = Línea { $line } ({ $kinds }): { $text }
ai-confirm-secret-separator = ,{" "}
ai-confirm-secret-api-key = clave de API (sk-)
ai-confirm-secret-github = token de GitHub
ai-confirm-secret-gitlab = token de GitLab
ai-confirm-secret-aws = clave de acceso de AWS
ai-confirm-secret-private-key = clave privada
ai-confirm-secret-slack = token de Slack
ai-confirm-secret-google = clave de API de Google
ai-confirm-secret-stripe = clave de Stripe
ai-confirm-secret-jwt = JWT
ai-confirm-secret-bearer = token Bearer
ai-confirm-secret-url-password = contraseña en una URL
ai-confirm-more-secrets = Otras líneas: { $count }
ai-confirm-text = Texto que se envía (principio y final; las partes que podrían ser secretos están ocultas)
ai-confirm-empty = (vacío)
ai-confirm-omitted = (líneas omitidas: { $count })
ai-confirm-partly-checked = El texto es grande: la búsqueda de líneas que podrían contener secretos solo abarca una parte del principio. El número de caracteres indicado es inferior al real.
ai-confirm-tools-note = MATSU Editor no puede comprobar que las opciones de este comando desactiven de verdad las herramientas de la IA.
ai-confirm-secrets-note = La detección de líneas que podrían contener secretos se basa en patrones. Hay secretos que no se detectan.
ai-confirm-text-name = Texto que se envía
ai-confirm-secrets-name = Líneas que podrían contener secretos

## 生成 AI: the window with instructions

ai-ask-title = Enviar a la IA con instrucciones
ai-ask-instructions = Instrucciones (qué hacer)
ai-ask-hint = Escriba qué hacer (ej.: Traduce al inglés)
ai-ask-history = Instrucciones anteriores (haga clic en una para insertarla; con el campo vacío, también puede elegirla con ↑ y ↓)
ai-ask-destinations = Destino
ai-ask-lead = Las instrucciones y el texto seleccionado se unen y se envían tal cual por la entrada estándar
ai-ask-lead-empty = No hay instrucciones. Cuando las escriba, aquí aparecerá lo que se va a enviar (por ahora solo se muestra el texto seleccionado)
ai-ask-lead-document = Las instrucciones y todo el documento se unen y se envían tal cual por la entrada estándar
ai-ask-lead-empty-document = No hay instrucciones. Cuando las escriba, aquí aparecerá lo que se va a enviar (por ahora solo se muestra todo el documento)
ai-ask-instructions-name = Instrucciones
ai-ask-history-name = Instrucciones anteriores

## AI ログ

ai-log-caption = Registro de la IA
ai-log-tooltip = Registro de la IA: textos enviados a la IA generativa y sus respuestas (solo se guardan en la memoria y se borran al cerrar la pestaña)
ai-log-header = Registro de la IA: textos enviados a la IA generativa y sus respuestas (solo se guardan en la memoria, no se escriben en ningún archivo y se borran al cerrar la pestaña)

# No text here has a mark of Markdown (tested in ai_log/records.rs)
ai-log-empty = Aún no hay registros.
ai-log-started = Inicio: { $time }
ai-log-running = Estado: { $running }
ai-log-running-word = en ejecución
ai-log-ended = Estado: código de salida { $code }, { $time }
ai-log-ended-without-code = Estado: sin código de salida, { $time }
ai-log-seconds = { $seconds } s
ai-log-minutes = { $minutes } min { $seconds } s
ai-log-mode-a = Modo: a (se ha enviado tal cual el texto seleccionado)
ai-log-mode-a-document = Modo: a (se ha enviado tal cual todo el documento)
ai-log-mode-b = Modo: b (se ha enviado con instrucciones)
ai-log-mode-a-not-sent = Modo: a (no se ha enviado)
ai-log-mode-b-not-sent = Modo: b (no se ha enviado)
ai-log-command-line = Línea de comandos
ai-log-instructions = Instrucciones
ai-log-input = Entrada
ai-log-answer = Respuesta (salida estándar)
ai-log-stderr = Error estándar
ai-log-characters = {" "}({ $count ->
        [one] { $count } carácter
       *[other] { $count } caracteres
    })
ai-log-cut = Como el texto es largo, solo se han conservado los primeros { $size } KiB (el original tenía { $original } bytes).
ai-log-none = (vacío)

## プラグインの設定 (the dialog IDD_PLUGIN_OPTION)

plugin-option-title = Configuración del plugin { $name }
plugin-option-note = Configure las opciones del plugin
plugin-option-none = No hay opciones que configurar
plugin-option-item = Elemento
plugin-option-value = Valor
plugin-option-value-label = Valor:
plugin-option-readme = ReadMe(M)
plugin-option-select-folder = Seleccionar: { $label }

## プラグインの設定: texts of MATSU Editor

plugin-option-cannot-save =
    No se han podido guardar las opciones
    Motivo: { $reason }
plugin-option-list-name = Opciones
plugin-option-row-name = { $label }, { $value }
plugin-option-on = Activado
plugin-option-off = Desactivado
plugin-option-browse-name = Seleccionar una carpeta
plugin-option-up-name = Aumentar
plugin-option-down-name = Reducir

## データベースで実行

database-no-place = No se puede determinar la ubicación del archivo de configuración de las conexiones a bases de datos (databases.ini).
database-cannot-read =
    No se puede leer el archivo de configuración de las conexiones.

    { $path }

    { $reason }
database-no-default =
    No se ha definido la conexión predeterminada a la base de datos.
    { $path }
    En este archivo, escriba en Default= de [Database] el nombre que aparece en [Connection.nombre].
    Si solo desea elegir una conexión y ejecutar, puede usar «{ $command }» del menú Herramientas.
database-cannot-use =
    No se puede usar la conexión.

    { $path }

    { $reason }
database-problem-name = No se puede usar el nombre de conexión { $name }.
database-problem-kind = Kind={ $value } de la conexión { $name } es un tipo desconocido.
database-problem-encoding = No se reconoce el nombre de la codificación { $value } de la conexión { $name }.
database-problem-no-command = Falta Command= en la conexión { $name }.
database-problem-no-default = La conexión indicada en Default={ $name } no está en el archivo.
database-example-question =
    No existe el archivo de configuración de las conexiones a bases de datos.

    { $path }

    ¿Desea crear un archivo con ejemplos?
database-example-create = Crear
database-example-dont-create = No crear
database-example-made =
    Se ha creado.

    { $path }

    Elija la conexión que va a usar y escriba su nombre en Default= de [Database]. Los ejemplos de psql, mysql y sqlite3 se han comprobado con los programas cliente reales; los de sqlplus, sqlcmd y bq, no. En todos ellos, cambie los nombres de host, de base de datos, etc. por los suyos. No escriba contraseñas.
database-example-failed =
    No se puede crear el archivo.

    { $path }

    { $reason }
database-choose-title = Elegir una conexión y ejecutar en la base de datos
database-choose-message = Elija la conexión que desea usar para la ejecución.
database-choose-password = (parece que contiene una contraseña: { $word }; no se puede ejecutar)
database-choose-problems = Hay conexiones que no se pueden usar. { $problems }
database-choose-row-name = { $name }, { $kind }, { $command }
database-choose-none =
    No hay conexiones disponibles.
    { $path }
    Escriba una sección [Connection.nombre] en este archivo.
database-password = Parece que el comando de la conexión { $name } contiene una contraseña ({ $word }).

    No escriba la contraseña en el comando; use el mecanismo propio del programa cliente (~/.pgpass, mysql_config_editor, Oracle Wallet, gcloud auth, la autenticación integrada de Windows, etc.). No se ejecuta.
database-save-question =
    { $title }
    se ha modificado. ¿Desea guardarlo antes de ejecutarlo en la base de datos?
database-save-yes = Sí
database-save-no = No
database-not-saved = Para ejecutar el SQL en la base de datos, antes hay que guardarlo en un archivo.
database-file-name-unreadable = No se puede ejecutar porque el nombre del archivo no se puede leer como texto.
database-cannot-run =
    No se puede ejecutar con la conexión { $name }.
    { $reason }
database-error-no-file = No hay ningún archivo que ejecutar.
database-error-file-name = El nombre del archivo contiene un carácter que no se puede pasar al comando de forma segura ({ $character }). Cambie el nombre antes de ejecutarlo. Si el comando de la conexión es un único comando que empieza por un programa cliente como psql o mysql, también se pueden usar nombres con espacios y otros caracteres.
database-error-character-space = espacio
database-error-character-wide-space = espacio de ancho completo
database-error-escape = En el comando de la conexión hay un \ o un ^ justo antes de $F. Modifíquelo, porque el nombre del archivo no se puede pasar de forma segura.
database-error-too-long = El comando es demasiado largo (máximo: { $max } caracteres). Acorte la ruta del archivo o el comando de la conexión.

## シェルのタブ

terminal-title = Shell: { $title }
terminal-caption-ended = { $title } (terminado)
terminal-no-name = Shell
terminal-ended = El shell ha terminado
terminal-ended-with-code = El shell ha terminado (código de salida { $code })
terminal-close-one = Hay un shell en ejecución. Si lo cierra, terminarán el shell y los programas que se ejecutan en él. ¿Desea cerrarlo?
terminal-close-many = Hay { $count } shells en ejecución. Si los cierra, terminarán los shells y los programas que se ejecutan en ellos. ¿Desea cerrarlos?
terminal-paste-question = Se va a pegar un texto de { $lines } líneas. En un shell, las líneas pegadas pueden ejecutarse como comandos, uno en cada salto de línea. ¿Desea pegarlas?
terminal-link-question =
    ¿Desea abrir este vínculo en el navegador?
    { $address }
terminal-link-refused =
    Este vínculo no se puede abrir. Solo se abren los vínculos http y https (tampoco se abren las direcciones con nombre de usuario).
    { $address }
