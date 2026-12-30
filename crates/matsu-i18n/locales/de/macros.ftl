### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## Texts of Sakura Editor

macro-cannot-write = Die Makrodatei konnte nicht erstellt werden. { $path }: { $reason }
macro-nothing-to-save = Es gibt kein Makro, das gespeichert werden kann. Nur Tastaturmakros können gespeichert werden.
macro-registered-failed = Makro { $number } ({ $file }) konnte nicht ausgeführt werden.
plugin-zip-unreadable = Auf die ZIP-Datei kann nicht zugegriffen werden ({ $reason })
macro-running = Makro wird ausgeführt...

## Texts of MATSU Editor: macros

macro-continue = Weiter ausführen
macro-box-title = MATSU Editor: Makro
macro-box-abort = Abbrechen
macro-box-retry = Wiederholen
macro-box-ignore = Ignorieren
macro-box-yes = Ja
macro-box-no = Nein
macro-box-try-again = Erneut versuchen
macro-box-continue = Weiter
macro-open-button = Öffnen
macro-save-title = Tastaturmakro speichern
macro-save-button = Speichern
macro-load-title = Tastaturmakro laden
macro-load-button = Laden
macro-run-title = Makro ausführen
macro-run-button = Ausführen
macro-type-every-macro = Alle unterstützten Makros
macro-type-key-macro = Tastaturmakro
macro-output = Makroausgabe
macro-output-running = Makroausgabe (läuft)
macro-output-stop = Abbrechen
macro-output-close = Schließen
macro-output-lines = Ausgabe
macro-output-line-rest =
    { $count ->
        [one] … ({ $count } weiteres Zeichen)
       *[other] … ({ $count } weitere Zeichen)
    }

## Texts of MATSU Editor: why a macro does not run

macro-busy = Ein Makro wird gerade ausgeführt
macro-no-temporary-folder = Es kann kein temporärer Ordner erstellt werden: { $reason }
macro-bad-text = Makrotext: { $reason }
macro-unknown-kind = Die Makroart { $kind } kann nicht verwendet werden. Verwenden Sie mac, mjs, js, cjs, ts, py, rb, php, ps1, pl, lua, mruby oder upy
macro-unknown-extension = { $path }: Die Dateiendung eines Makros muss .mac, .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby oder .upy sein
macro-unknown-script-extension = { $path }: Die Dateiendung eines Makros muss .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby oder .upy sein
macro-calls-itself = { $path }: Das Makro ruft sich selbst auf
macro-nested-too-deep = { $path }: Die Makros sind zu tief verschachtelt (höchstens { $max } Ebenen)
macro-only-on-macos = { $language }-Makros können nur unter macOS ausgeführt werden (osascript ist erforderlich)
macro-cannot-prepare = Das Makro konnte nicht vorbereitet werden: { $reason }
macro-cannot-read = { $path } konnte nicht gelesen werden (speichern Sie die Datei in UTF-8): { $reason }
macro-cannot-start = { $language } konnte nicht gestartet werden ({ $program }): { $reason }. Prüfen Sie, ob das Programm installiert und der angegebene Pfad korrekt ist
macro-cannot-choose-file = Es kann keine Datei ausgewählt werden: { $reason }

## Texts of MATSU Editor: the run of a macro, in the panel and the status bar

macro-started = Makro { $name } wird gestartet
macro-ended = Makro { $name }: { $result }
macro-result-timed-out = Wegen Zeitüberschreitung abgebrochen ({ $seconds } s)
macro-result-stopped = Abgebrochen
macro-result-ended = Normal beendet (Exitcode 0)
macro-result-failed = Mit Fehler beendet (Exitcode { $code })
macro-result-crashed = Unerwartet beendet ({ $status })
macro-result-no-python = { $result }. Python wurde nicht gefunden. Prüfen Sie, ob es installiert ist
macro-key-stopped = Das Tastaturmakro wurde beim { $count }. Aufruf ({ $name }) abgebrochen
macro-key-stopped-because = Das Tastaturmakro wurde beim { $count }. Aufruf ({ $name }) abgebrochen: { $reason }

## Texts of MATSU Editor: why a plugin does not run
## 「有効にする」 is settings-plugin-enable-one, 「プラグインを有効にする」 is settings-plugin-enable, and OK is the button of the
## settings

plugin-waiting = Auf ein Plugin wird gewartet
plugin-command-unusable = Dieser Plugin-Befehl ist zurzeit nicht verfügbar (das Plugin ist nicht aktiviert oder nicht geladen)
plugin-not-registered = Dieses Plugin ist nicht mehr in der Liste
plugin-not-saved = Dieses Plugin ist noch nicht gespeichert. Speichern Sie es mit „OK“ und versuchen Sie es dann erneut
plugin-no-definition = plugin.def kann nicht gelesen werden
plugin-not-enabled = Nicht aktiviert. Klicken Sie auf „Aktivieren“, speichern Sie mit „OK“ und versuchen Sie es dann erneut
plugin-files-changed = Angehalten, weil sich Dateien geändert haben. Klicken Sie erneut auf „Aktivieren“
plugin-no-command = Dieses Plugin hat keinen Befehl
plugin-jack-gone = Dieses Plugin verwendet diesen Einhängepunkt nicht mehr
plugin-jack-needs-resident = Diesen Einhängepunkt können nur residente Plugins verwenden (UseCache=1 in [Wsh] oder Resident=1 in [Matsu] der Datei plugin.def)
plugin-unknown-handler = { $handler } kann nicht ausgeführt werden. Der Handler eines Plugins muss eine Datei mit der Endung .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript (nur macOS), .lua, .mruby oder .upy sein
plugin-stopped = Wegen wiederholter Fehler angehalten. Klicken Sie erneut auf „Aktivieren“, um es wieder zu verwenden
plugin-stopped-short = Wegen wiederholter Fehler angehalten
plugin-call-running = Der vorherige Aufruf ist noch nicht beendet
plugin-handler-outside = { $handler } liegt außerhalb des Plugin-Ordners. Nur Dateien in diesem Ordner können ausgeführt werden
plugin-file-not-agreed = { $path } entspricht nicht mehr dem Stand, dem Sie zugestimmt haben. Klicken Sie erneut auf „Aktivieren“
plugin-files-too-large = Die Dateien des Plugins können nicht übergeben werden: Sie sind größer als { $size } MiB
plugin-files-too-many = Die Dateien des Plugins können nicht übergeben werden: Es sind zu viele

## Texts of MATSU Editor: the call of a plugin, in the panel, the status bar and the outline
## $name: the name of the plugin; $jack: the event, or Command; $handler: the file of the handler

plugin-busy = Plugin { $name }: Ausführung nicht möglich, solange ein anderes Plugin oder ein Makro läuft
plugin-started = Plugin { $name }: { $jack } ({ $handler }) wird gestartet
plugin-call = Plugin { $name }: { $jack } ({ $handler })
plugin-result-ended = Normal beendet
plugin-result-failed = Mit Fehler beendet
plugin-result-died = Der Prozess des Plugins wurde beendet ({ $reason })
plugin-message = Plugin { $name }: { $message }
plugin-jack-message = Plugin { $name }: { $jack }: { $message }
plugin-failed-because = Plugin { $name }: { $result }: { $reason }
plugin-ended-early = Plugin { $name }: vor dem Ende abgebrochen
plugin-now-stopped = Dieses Plugin wurde wegen wiederholter Fehler angehalten. Klicken Sie erneut auf „Aktivieren“, um es wieder zu verwenden

## Texts of MATSU Editor: why a ZIP file of a plugin is not installed
## They stand after a line of settings-plugin-zip-not-installed or settings-plugin-zip-not-unpacked.
## $name: a path in the ZIP file

plugin-zip-not-zip = Kann nicht als ZIP-Datei gelesen werden
plugin-zip-zip64 = ZIP64-Dateien werden nicht unterstützt
plugin-zip-split = Mehrteilige ZIP-Dateien werden nicht unterstützt
plugin-zip-encrypted = Verschlüsselte ZIP-Dateien werden nicht unterstützt
plugin-zip-method = Die Komprimierungsmethode dieser ZIP-Datei wird nicht unterstützt
plugin-zip-too-large = Die ZIP-Datei ist zu groß (höchstens { $size } MiB)
plugin-zip-too-many-files = Die ZIP-Datei enthält zu viele Dateien (höchstens { $count })
plugin-zip-contents-too-large = Der Inhalt der ZIP-Datei ist zu groß (höchstens { $size } MiB je Datei und { $total } MiB insgesamt)
plugin-zip-not-one-folder = Auf der obersten Ebene der ZIP-Datei darf nur ein einziger Ordner liegen, der Ordner des Plugins
plugin-zip-bad-folder-name = Der Ordnername eines Plugins darf höchstens { $max } Zeichen lang sein und nicht mit einem Punkt beginnen
plugin-zip-unsafe-path = Die Datei enthält einen unzulässigen Pfad: { $name }
plugin-zip-special-file = Verknüpfungen und Gerätedateien sind nicht erlaubt: { $name }
plugin-zip-duplicate = Derselbe Pfad kommt zweimal vor: { $name }
plugin-zip-corrupt = Der Inhalt der ZIP-Datei ist beschädigt: { $name }
plugin-zip-cannot-write = Entpacken fehlgeschlagen ({ $reason })
plugin-zip-id-characters = Plugin.ID enthält unzulässige Zeichen
