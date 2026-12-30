### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー,
### 生成 AI.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = Makroordner
settings-macro-python-dir = Python-Ordner
settings-macro-name = Name(&N)
settings-macro-id = ID:
settings-macro-file = Datei(&F)
settings-macro-register = Festlegen(&A)
settings-macro-reload = Datei bei jeder Ausführung neu laden(&L)
settings-macro-cancel-timer = Nachfrage zum Abbruch nach
settings-macro-cancel-timer-after = s
settings-macro-auto-run = Automatisch ausführen:
settings-macro-on-opened = Nach dem Erstellen/Öffnen einer Datei(&O)
settings-macro-on-type-changed = Nach Typwechsel(&T)
settings-macro-on-save = Vor dem Speichern(&S)
settings-macro-list-number = Nr.
settings-macro-list-name = Makroname
settings-macro-list-file = Dateiname
settings-macro-list-reload = Neuladen
settings-macro-list-auto-run = Automatisch
settings-macro-choose-dir = Makroordner auswählen

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = Plugins aktivieren(&E)
settings-plugin-open-folder = Ordner öffnen(&F)
settings-plugin-search-new = Neue Plugins hinzufügen(&I)
settings-plugin-install-zip = Aus ZIP-Datei installieren(&Z)
settings-plugin-list = Plugin-Liste
settings-plugin-remove = Entfernen(&R)
settings-plugin-option = Einstellungen(&P)
settings-plugin-readme = ReadMe(&M)
settings-plugin-url = Bezugsquelle(&D)
settings-plugin-description = Beschreibung
settings-plugin-author = Autor
settings-plugin-version = Version
settings-plugin-list-number = Nr.
settings-plugin-list-name = Plugin-Name
settings-plugin-list-state = Status
settings-plugin-list-folder = Ordner
settings-plugin-state-added = Hinzugefügt
settings-plugin-state-updated = Aktualisiert
settings-plugin-state-deleted = Entfernt
settings-plugin-cannot-set-options =
    Die Einstellungen können nicht geändert werden: Das Plugin ist in diesem
    Fenster nicht geladen, oder der Ordner ist ein anderer
settings-plugin-cannot-open-readme = Die ReadMe-Datei kann nicht geöffnet werden
settings-plugin-no-readme = Die ReadMe-Datei wurde nicht gefunden{" "}
settings-plugin-cannot-create-folder = Der Plugin-Ordner kann nicht erstellt werden
settings-plugin-no-folder = Es gibt keinen Plugin-Ordner
settings-plugin-nothing-new = Es wurden keine neuen Plugins gefunden
settings-plugin-canceled = Abgebrochen
settings-plugin-remove-question = Möchten Sie { $folder } aus der Liste entfernen?
settings-plugin-same-id-question =
    Dasselbe Plugin ist bereits unter einem anderen Namen installiert. Möchten Sie es überschreiben?
    {"  "}Ja: das neue Plugin „{ $new }“ verwenden
    {"  "}Nein: das installierte Plugin „{ $old }“ verwenden
settings-plugin-not-installed =
    Das Plugin „{ $folder }“ konnte nicht installiert werden
    Grund: { $reason }
settings-plugin-zip-not-installed =
    Das Plugin „{ $file }“ konnte nicht installiert werden
    Grund: { $reason }
settings-plugin-zip-question =
    Das Plugin „{ $file }“ ist bereits installiert
    Möchten Sie es überschreiben?
settings-plugin-zip-not-unpacked =
    Das ZIP-Plugin „{ $file }“ konnte nicht entpackt werden
    { $reason }
settings-plugin-error-no-definition = Die Plugin-Definitionsdatei (plugin.def) fehlt
settings-plugin-error-no-id = Plugin.ID fehlt
settings-plugin-error-reserved-char = „{ $characters }“ ist in Plugin.ID nicht erlaubt
settings-plugin-error-id-digit = Plugin.ID darf nicht mit einer Ziffer beginnen
settings-plugin-error-table-full = Es können keine weiteren Plugins hinzugefügt werden
settings-plugin-error-same-id = Vom Benutzer abgebrochen

## Texts of MATSU Editor: マクロ

settings-macro-dir-ref = ...
settings-macro-dir-ref-name = Makroordner auswählen
settings-macro-python-ref = ...
settings-macro-python-ref-name = Python-Ordner auswählen
settings-macro-list = Definierte Makros

## Texts of MATSU Editor: プラグイン

settings-plugin-enable-one = Aktivieren(&V)
settings-plugin-disable-one = Deaktivieren(&N)
settings-plugin-run-test = Testen(&T)
settings-plugin-list-id = ID
settings-plugin-agreed = Dateien, deren Verwendung Sie zugestimmt haben
settings-plugin-state-enabled = Aktiviert
settings-plugin-state-disabled = Deaktiviert
settings-plugin-state-changed = Geändert (angehalten)
settings-plugin-state-stopped = Angehalten (wiederholte Fehler)
settings-plugin-state-not-found = Nicht gefunden
settings-plugin-state-added-enabled = Hinzugefügt, aktiviert
settings-plugin-state-updated-enabled = Aktualisiert, aktiviert
settings-plugin-state-added-with-reason = Hinzugefügt ({ $reason })
settings-plugin-state-updated-with-reason = Aktualisiert ({ $reason })
settings-plugin-unsupported-dll = DLL-Plugins werden nicht unterstützt
settings-plugin-unsupported-vbscript = VBScript wird nicht unterstützt
settings-plugin-unsupported-no-type = Es ist kein Plugin-Typ angegeben
settings-plugin-unsupported-type = Der Plugin-Typ „{ $kind }“ wird nicht unterstützt
settings-plugin-error-id-too-long = Plugin.ID darf höchstens 63 Zeichen lang sein
settings-plugin-error-folder-too-long = Der Ordnername darf höchstens 63 Zeichen lang sein
settings-plugin-box-yes = Ja
settings-plugin-box-no = Nein
settings-plugin-box-add = Hinzufügen
settings-plugin-box-skip = Nicht hinzufügen
settings-plugin-box-enable = Aktivieren
settings-plugin-choose-zip = ZIP-Datei auswählen
settings-plugin-add-question = Das Plugin wird durch das Hinzufügen allein noch nicht ausgeführt. Möchten Sie das Plugin „{ $folder }“ hinzufügen?
settings-plugin-enable-question = Möchten Sie das Plugin „{ $name }“ aktivieren?
settings-plugin-definition-unreadable = Die Plugin-Definitionsdatei (plugin.def) kann nicht gelesen werden
settings-plugin-folder-not-found = Der Ordner des Plugins wurde nicht gefunden
settings-plugin-files-unreadable =
    Die Dateien des Plugins konnten nicht geprüft werden
    Grund: { $reason }
settings-plugin-files-changed = Die Dateien des Plugins haben sich geändert, während Sie sie geprüft haben. Klicken Sie erneut auf „Aktivieren“
settings-plugin-test-no-window = Es gibt kein Dokumentfenster, in dem das Plugin ausgeführt werden kann
settings-plugin-test-not-enabled = „Plugins aktivieren“ ist nicht angekreuzt. Kreuzen Sie es an, speichern Sie mit „OK“ und versuchen Sie es dann erneut
settings-plugin-test-not-saved = Speichern Sie „Plugins aktivieren“ mit „OK“ und versuchen Sie es dann erneut
settings-plugin-confirm-name = Name: { $value }
settings-plugin-confirm-author = Autor: { $value }
settings-plugin-confirm-version = Version: { $value }
settings-plugin-confirm-url = Bezugsquelle: { $value }
settings-plugin-confirm-folder = Ordner: { $value }
settings-plugin-confirm-none = (keine Angabe)
settings-plugin-confirm-folder-not-found = (nicht gefunden)
settings-plugin-confirm-when = Wird ausgeführt:
settings-plugin-confirm-languages = Verwendete Sprachen (Interpreter):
settings-plugin-confirm-item = • { $text }
settings-plugin-confirm-language = { $language } ({ $interpreter })
settings-plugin-confirm-unknown-language = Dateityp, den MATSU Editor nicht kennt (.{ $extension })
settings-plugin-confirm-warning = Dieses Plugin wird mit Ihren Rechten und ohne Einschränkungen ausgeführt. Aktivieren Sie nur Plugins aus einer Quelle, der Sie vertrauen.
settings-plugin-when-command = Bei Auswahl über Menü, Symbolleiste oder Taste (nur wenn Sie es selbst auswählen)
settings-plugin-when-editor-start = Automatisch beim Öffnen eines Fensters
settings-plugin-when-editor-end = Automatisch beim Schließen eines Fensters
settings-plugin-when-document-open = Automatisch nach dem Öffnen einer Datei
settings-plugin-when-document-close = Automatisch vor dem Schließen einer Datei
settings-plugin-when-before-save = Automatisch vor dem Speichern einer Datei
settings-plugin-when-after-save = Automatisch nach dem Speichern einer Datei
settings-plugin-when-outline = Beim Erstellen der Gliederung
settings-plugin-when-smart-indent = Automatisch nach der Eingabe eines Zeilenwechsels oder eines ähnlichen Zeichens
settings-plugin-when-complement = Bei der Suche nach Vorschlägen für die Vervollständigung
settings-plugin-when-unknown = (Die Definition sagt nicht, wann es ausgeführt wird)

## シェル

settings-terminal-group-shell = Shell
settings-terminal-shell = Befehlszeile(&C):
settings-terminal-example-windows = Beispiel: cmd.exe /K title "MATSU Editor"    pwsh.exe -NoLogo
settings-terminal-example-unix = Beispiel: /bin/zsh -l    /usr/bin/fish --login
settings-terminal-shell-note =
    Geben Sie das Programm und seine Argumente wie in einer Befehlszeile an.
    Ist das Feld leer, wird die Standard-Shell dieser Umgebung verwendet
    (PowerShell unter Windows, die Login-Shell unter macOS und Linux).
    Unter macOS und Linux werden ~ und $HOME nicht ersetzt.
settings-terminal-group-scrollback = Scrollback
settings-terminal-scrollback = Aufbewahrte Zeilen(&L):
settings-terminal-scrollback-note = 0 bis 50000 Zeilen. Jeder Tab benötigt etwa 29 MB Arbeitsspeicher je 10000 Zeilen.
settings-terminal-new-tabs-note =
    Shell und Zeilenzahl gelten für neu geöffnete Shell-Tabs.
    Bereits geöffnete Tabs bleiben unverändert.
settings-terminal-group-keyboard = Tastatur
settings-terminal-option-as-meta = Option als Meta verwenden(&M)
settings-terminal-option-as-meta-note =
    Ein: Option + Taste sendet ESC und danach die gedrückte Taste.
    Aus: Das Zeichen der Tastenkombination wird eingegeben.
settings-terminal-problem-quote = Das schließende Anführungszeichen fehlt. Bleibt die Eingabe unverändert, wird die Standard-Shell verwendet.
settings-terminal-problem-no-program = Es ist kein Programm angegeben. Bleibt die Eingabe unverändert, wird die Standard-Shell verwendet.

## ワンライナー

settings-oneliner-name = Name(&N)
settings-oneliner-id = ID:
settings-oneliner-command = Befehl(&C)
settings-oneliner-register = Festlegen(&A)
settings-oneliner-output = Ausgabeort(&O)
settings-oneliner-output-replace = Ersetzen
settings-oneliner-output-next-line = Nächste Zeile
settings-oneliner-output-window = Ausgabefenster
settings-oneliner-note =
    Der ausgewählte Text (ohne Auswahl das ganze Dokument) wird an die Standardeingabe übergeben, die Ausgabe kommt an den Ausgabeort.
    Schreiben Sie den Befehl in eine Zeile. Verwendet wird die auf der Seite „Shell“ eingestellte Shell.
    Ein Platz ohne Befehl gilt als nicht belegt.
    Zum Senden an eine generative KI verwenden Sie die Seite „Generative KI“.
    Ein Platz mit dem Status „KI-Platz“ wird nicht ausgeführt. Er konnte nicht auf die Seite „Generative KI“ verschoben werden und kann hier nicht geändert werden (wenn Sie auf der Seite „Generative KI“ einen Platz frei machen, wird er beim nächsten Start verschoben).
settings-oneliner-list = Definierte Einzeiler
settings-oneliner-list-number = Nr.
settings-oneliner-list-name = Name
settings-oneliner-list-command = Befehl
settings-oneliner-list-output = Ausgabeort
settings-oneliner-list-state = Status
settings-oneliner-state-ai = KI-Platz
settings-oneliner-problem-name-break = Der Name darf keinen Zeilenwechsel enthalten.
settings-oneliner-problem-command-break = Der Befehl darf keinen Zeilenwechsel enthalten. Schreiben Sie ihn in eine Zeile.
settings-oneliner-problem-name-too-long = Der Name ist zu lang. Erlaubt sind höchstens { $max } Zeichen (Emojis und Ähnliches zählen als 2 Zeichen).
settings-oneliner-problem-command-too-long = Der Befehl ist zu lang. Erlaubt sind höchstens { $max } Zeichen (Emojis und Ähnliches zählen als 2 Zeichen).
settings-oneliner-problem-no-command = Ohne Befehl kann der Eintrag nicht hinzugefügt werden. Geben Sie einen Befehl ein oder löschen Sie den Namen.
settings-oneliner-problem-ai-slot = Dies ist noch ein KI-Platz und kann nicht geändert werden. Wenn Sie auf der Seite „Generative KI“ einen Platz frei machen, wird er beim nächsten Start dorthin verschoben.

## 生成 AI

settings-ai-modes-note =
    Modus „a“ sendet den ausgewählten Text (ohne Auswahl das ganze Dokument) unverändert. Modus „b“ sendet ihn mit den eingegebenen Anweisungen.
    Geben Sie einen Befehl an, der den Prompt von der Standardeingabe lesen kann.
settings-ai-name = Name(&N)
settings-ai-id = ID:
settings-ai-command = Befehl(&C)
settings-ai-register = Festlegen(&A)
settings-ai-output = Ausgabeort(&O)
settings-ai-output-replace = Ersetzen
settings-ai-output-next-line = Nächste Zeile
settings-ai-output-log-only = Nur Protokoll-Tab
settings-ai-ask = Vor dem Senden nachfragen(&K)
settings-ai-template = Vorlage(&T)
settings-ai-template-none = (Auswählen)
settings-ai-template-claude-code = Claude Code
settings-ai-template-codex-cli = Codex CLI
settings-ai-put-template = Vorlage einfügen(&I)
settings-ai-template-note =
    Eine Vorlage trägt ein Beispiel als Befehl ein und stellt den Ausgabeort auf „Nächste Zeile“. Sie enthält keine Anweisungen.
    Der ausgewählte Text wird unverändert als Prompt an die Standardeingabe übergeben.
    Der Inhalt der Vorlagen kann sich je nach Version des KI-Tools ändern.
settings-ai-log-note =
    Der gesendete Inhalt und die Antwort bleiben in einem schreibgeschützten Protokoll-Tab. Der Text kann an einen externen Dienst gelangen.
    MATSU Editor kann nicht feststellen, ob der Befehl die Tools der KI deaktiviert.
    Schreiben Sie den Befehl in eine Zeile. Verwendet wird die auf der Seite „Shell“ eingestellte Shell. Ein Platz ohne Befehl gilt als nicht belegt.
settings-ai-list = Sendeziele für generative KI
settings-ai-list-number = Nr.
settings-ai-list-name = Name
settings-ai-list-command = Befehl
settings-ai-list-output = Ausgabeort
settings-ai-list-ask = Nachfrage
settings-ai-ask-yes = Ja
settings-ai-ask-no = Nein
