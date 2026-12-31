### The texts of the one-liners, of sending to a generative AI (the two windows before it, the log), of the options
### of a plugin, of running on a database, and of the shell tab.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## ワンライナー: the dialog

oneliner-title = Einzeiler eingeben und ausführen
oneliner-run = Ausführen(E)
oneliner-register = Hinzufügen...(T)
oneliner-place = Ausgabeort
oneliner-replace = Ersetzen(R)
oneliner-next-line = Nächste Zeile(N)
oneliner-output = Ausgabefenster(O)
oneliner-input-note = Der ausgewählte Text (sonst das ganze Dokument) wird an die Standardeingabe übergeben.
oneliner-line-hint = Einzeiler (z. B. sort -u)
oneliner-name-hint = Name
oneliner-history = Verlauf
oneliner-no-history = (Kein Verlauf)
oneliner-register-ok = Hinzufügen
oneliner-register-back = Zurück
oneliner-no-line = Geben Sie einen Einzeiler ein.
oneliner-no-line-to-register = Geben Sie den Einzeiler ein, der hinzugefügt werden soll.
oneliner-registered = Als Einzeiler { $number } hinzugefügt.
oneliner-error-full = Alle Plätze für Einzeiler ({ $max }) sind belegt. Machen Sie in den Einstellungen einen Platz frei.
oneliner-error-empty = Der Einzeiler ist leer.
oneliner-error-line-break = Name und Einzeiler müssen jeweils in einer Zeile stehen.
oneliner-error-name-too-long = Der Name ist zu lang.
oneliner-error-line-too-long = Der Einzeiler ist zu lang.
oneliner-error-cannot-register = Hinzufügen nicht möglich: { $reason }

## ワンライナー: the messages of a run

oneliner-not-registered = Einzeiler { $number } ist nicht belegt.
oneliner-ai-slot = Dieser Platz ist ein KI-Platz. Übertragen Sie seinen Inhalt in die Einstellungen der generativen KI.
oneliner-cannot-edit = In diesem Fenster ist keine Bearbeitung möglich. Der Einzeiler wird daher nicht ausgeführt.
oneliner-canceled = Der Einzeiler wurde abgebrochen.
oneliner-failed =
    Der Einzeiler konnte nicht ausgeführt werden.

    { $line }

    { $reason }
oneliner-error-shell =
    Die in den Einstellungen angegebene Shell kann nicht verwendet werden.
    { $reason }
oneliner-error-encoding = Die Eingabe enthält Zeichen (z. B. Emojis), die in der Codierung der Shell (cmd) nicht darstellbar sind. Der Einzeiler wurde nicht ausgeführt.
oneliner-error-input =
    Die Eingabe konnte nicht gelesen werden.
    { $reason }
oneliner-error-shell-start =
    Die Shell { $program } konnte nicht gestartet werden.
    { $reason }
oneliner-error-output-too-large = Abgebrochen, weil die Ausgabe größer als { $size } MiB wurde. Das Dokument wurde nicht geändert.
oneliner-error-input-unchanged =
    Die Eingabe konnte nicht gelesen werden. Das Dokument wurde nicht geändert.
    { $reason }
oneliner-error-cannot-insert =
    Das Ergebnis konnte nicht in das Dokument eingefügt werden. Das Dokument wurde nicht geändert.
    { $reason }
oneliner-stderr = Standardfehlerausgabe
oneliner-truncated = (Rest ausgelassen)
oneliner-powershell-hint = Die Auswahl kann mit $input gelesen werden (Beispiel: $input | ForEach-Object {"{"} $_.ToUpper() {"}"})
oneliner-document-changed = Das Dokument wurde geändert. Das Ergebnis wurde daher nicht eingefügt.
oneliner-log-busy = Abgebrochen, weil bereits ein anderer Befehl lief.
oneliner-log-closed = Abgebrochen, weil das Dokument geschlossen wurde.
oneliner-log-canceled = Mit „Abbrechen“ abgebrochen.

## 生成 AI: the menu and the messages

ai-send-plain-menu = Unverändert senden
ai-send-plain-notice = Der ausgewählte Text wird unverändert als Prompt gesendet
ai-send-plain-notice-document = Das ganze Dokument wird unverändert als Prompt gesendet
ai-send-not-registered = Sendeziel { $number } für generative KI ist nicht belegt.
ai-send-no-destination = Es ist kein Sendeziel für generative KI definiert.
ai-send-cannot-edit = In diesem Fenster ist keine Bearbeitung möglich. Daher wird nichts an die generative KI gesendet.
ai-send-no-text = Es gibt keinen Text zum Senden. An die generative KI wurde nichts gesendet.
ai-send-cannot-read =
    Der zu sendende Text konnte nicht gelesen werden.
    { $reason }
ai-send-no-folder =
    Der Arbeitsordner konnte nicht erstellt werden.
    { $reason }
ai-send-declined = Sie haben sich gegen das Senden an die generative KI entschieden. Es wurde nichts gesendet.
ai-send-not-shown = Es wurde nichts gesendet, weil das Bestätigungsfenster nicht angezeigt werden konnte.
ai-send-changed = Es wurde nichts gesendet, weil sich das Dokument oder die Einstellungen geändert haben.
ai-send-document-changed = Es wurde nichts gesendet, weil sich das Dokument geändert hat.
ai-send-no-log = Es wurde nichts gesendet, weil das KI-Protokoll nicht geöffnet werden kann.
ai-send-recorded = Im KI-Protokoll aufgezeichnet („{ $command }“)
ai-send-recorded-part = Nur der Anfang wurde im KI-Protokoll aufgezeichnet („{ $command }“)
ai-send-not-recorded = Im KI-Protokoll gibt es keinen Eintrag dazu.
ai-send-log-declined = Nicht gesendet. Im Bestätigungsfenster wurde „{ $button }“ gewählt, oder das Fenster wurde geschlossen.
ai-send-move-failed = Die KI-Plätze der Einzeiler konnten nicht zu den Sendezielen für generative KI ([AI]) verschoben werden: { $reason }. Diese KI-Plätze können erst wieder verwendet werden, wenn sie verschoben werden können.
ai-send-moved =
    { $count ->
        [one] { $count } KI-Platz der Einzeiler wurde
       *[other] { $count } KI-Plätze der Einzeiler wurden
    } zu den Sendezielen für generative KI ([AI]) verschoben. Tastenbelegungen, eigene Menüs, Symbolleisten und Makros (F_ONELINER_n, OneLinern), über die ein verschobener KI-Platz aufgerufen wurde, funktionieren für diesen Platz nicht mehr.
ai-send-move-full =
    Alle Sendeziele für generative KI ([AI]) sind belegt. { $count ->
        [one] { $count } KI-Platz der Einzeiler konnte
       *[other] { $count } KI-Plätze der Einzeiler konnten
    } nicht verschoben werden. Nicht verschobene KI-Plätze können erst wieder verwendet werden, wenn ein Sendeziel frei wird.

## 生成 AI: the window before sending

ai-confirm-title = Bestätigung vor dem Senden an die KI
ai-confirm-send = Senden
ai-confirm-dont-send = Nicht senden
ai-confirm-dont-ask = Nicht mehr nachfragen (nur für dieses Sendeziel)
ai-confirm-destination = Ziel: { $name }
ai-confirm-command = Befehl: { $command }
ai-confirm-counts = Zeichen: { $chars } / Zeilen: { $lines } / { $size }
ai-confirm-counts-at-least = Zeichen: mindestens { $chars } / Zeilen: { $lines } / { $size }
ai-confirm-large = Der Text ist groß (über { $size }). Prüfen Sie, ob Sie wirklich alles senden möchten. Zu Beginn ist „{ $button }“ ausgewählt.
ai-confirm-secrets = Warnung: Zeilen, die vertrauliche Daten enthalten könnten (API-Schlüssel, Token, private Schlüssel usw.): { $count }. Sie werden teilweise verdeckt angezeigt.
ai-confirm-secret-line = Zeile { $line } ({ $kinds }): { $text }
ai-confirm-secret-separator = ,{" "}
ai-confirm-secret-api-key = API-Schlüssel (sk-)
ai-confirm-secret-github = GitHub-Token
ai-confirm-secret-gitlab = GitLab-Token
ai-confirm-secret-aws = AWS-Zugriffsschlüssel
ai-confirm-secret-private-key = Privater Schlüssel
ai-confirm-secret-slack = Slack-Token
ai-confirm-secret-google = Google-API-Schlüssel
ai-confirm-secret-stripe = Stripe-Schlüssel
ai-confirm-secret-jwt = JWT
ai-confirm-secret-bearer = Bearer-Token
ai-confirm-secret-url-password = Passwort in einer URL
ai-confirm-more-secrets = Weitere Zeilen: { $count }
ai-confirm-text = Zu sendender Text (Anfang und Ende; möglicherweise vertrauliche Teile sind verdeckt)
ai-confirm-empty = (leer)
ai-confirm-omitted = (ausgelassene Zeilen: { $count })
ai-confirm-partly-checked = Der Text ist groß. Daher wurde nur der Anfang auf Zeilen geprüft, die vertrauliche Daten enthalten könnten. Die angegebene Zeichenzahl ist niedriger als die tatsächliche.
ai-confirm-tools-note = MATSU Editor kann nicht prüfen, ob die Optionen dieses Befehls die Tools der KI wirklich deaktivieren.
ai-confirm-secrets-note = Zeilen, die vertrauliche Daten enthalten könnten, werden anhand von Mustern gesucht. Manche vertraulichen Daten werden dabei nicht erkannt.
ai-confirm-text-name = Zu sendender Text
ai-confirm-secrets-name = Zeilen, die vertrauliche Daten enthalten könnten

## 生成 AI: the window with instructions

ai-ask-title = Mit Anweisungen an die KI senden
ai-ask-instructions = Anweisungen (was zu tun ist)
ai-ask-hint = Beschreiben Sie, was zu tun ist (z. B. Ins Englische übersetzen)
ai-ask-history = Bisherige Anweisungen (per Klick einfügen; im leeren Feld auch mit ↑ ↓ wählbar)
ai-ask-destinations = Ziel
ai-ask-lead = Die Anweisungen und der ausgewählte Text werden zusammengefügt und unverändert über die Standardeingabe gesendet
ai-ask-lead-empty = Es gibt noch keine Anweisungen. Sobald Sie welche eingeben, erscheint hier der zu sendende Inhalt (zurzeit nur der ausgewählte Text)
ai-ask-lead-document = Die Anweisungen und das ganze Dokument werden zusammengefügt und unverändert über die Standardeingabe gesendet
ai-ask-lead-empty-document = Es gibt noch keine Anweisungen. Sobald Sie welche eingeben, erscheint hier der zu sendende Inhalt (zurzeit nur das ganze Dokument)
ai-ask-instructions-name = Anweisungen
ai-ask-history-name = Bisherige Anweisungen

## AI ログ

ai-log-caption = KI-Protokoll
ai-log-tooltip = KI-Protokoll: an die generative KI gesendete Texte und die Antworten (nur im Arbeitsspeicher; beim Schließen des Tabs gehen sie verloren)
ai-log-header = KI-Protokoll: an die generative KI gesendete Texte und die Antworten (nur im Arbeitsspeicher, nicht in einer Datei; beim Schließen des Tabs gehen sie verloren)
ai-log-empty = Es gibt noch keine Einträge.
ai-log-started = Beginn: { $time }
ai-log-running = Status: { $running }
ai-log-running-word = wird ausgeführt
ai-log-ended = Status: Exitcode { $code }, { $time }
ai-log-ended-without-code = Status: kein Exitcode, { $time }
ai-log-seconds = { $seconds } s
ai-log-minutes = { $minutes } min { $seconds } s
ai-log-mode-a = Modus: a (ausgewählten Text unverändert gesendet)
ai-log-mode-a-document = Modus: a (ganzes Dokument unverändert gesendet)
ai-log-mode-b = Modus: b (mit Anweisungen gesendet)
ai-log-mode-a-not-sent = Modus: a (nicht gesendet)
ai-log-mode-b-not-sent = Modus: b (nicht gesendet)
ai-log-command-line = Befehlszeile
ai-log-instructions = Anweisungen
ai-log-input = Eingabe
ai-log-answer = Antwort (Standardausgabe)
ai-log-stderr = Standardfehlerausgabe
ai-log-characters = {" "}({ $count } Zeichen)
ai-log-cut = Der Text ist lang. Daher wurden nur die ersten { $size } KiB behalten (ursprünglich { $original } Byte).
ai-log-none = (keine)

## プラグインの設定 (the dialog IDD_PLUGIN_OPTION)

plugin-option-title = Einstellungen des Plugins { $name }
plugin-option-note = Legen Sie die Optionen des Plugins fest
plugin-option-none = Es gibt keine einstellbaren Optionen
plugin-option-item = Eintrag
plugin-option-value = Wert
plugin-option-value-label = Wert:
plugin-option-readme = ReadMe(M)
plugin-option-select-folder = Auswählen: { $label }

## プラグインの設定: texts of MATSU Editor

plugin-option-cannot-save =
    Die Optionen konnten nicht gespeichert werden
    Grund: { $reason }
plugin-option-list-name = Optionen
plugin-option-row-name = { $label }, { $value }
plugin-option-on = Ein
plugin-option-off = Aus
plugin-option-browse-name = Ordner auswählen
plugin-option-up-name = Erhöhen
plugin-option-down-name = Verringern

## データベースで実行

database-no-place = Der Speicherort der Einstellungsdatei für Datenbankverbindungen (databases.ini) kann nicht ermittelt werden.
database-cannot-read =
    Die Einstellungsdatei für Verbindungen kann nicht gelesen werden.

    { $path }

    { $reason }
database-no-default =
    Es ist keine Datenbankverbindung als Standard festgelegt.

    { $path }
    Tragen Sie in dieser Datei unter [Database] bei Default= den Namen aus [Connection.Name] ein.

    Wenn Sie nur eine Verbindung wählen und SQL darüber ausführen möchten, verwenden Sie „{ $command }“ im Menü „Extras“.
database-cannot-use =
    Die Verbindung kann nicht verwendet werden.

    { $path }

    { $reason }
database-problem-name = Der Verbindungsname { $name } kann nicht verwendet werden.
database-problem-kind = Der Verbindungstyp Kind={ $value } der Verbindung { $name } ist unbekannt.
database-problem-encoding = Die Codierung { $value } der Verbindung { $name } ist nicht bekannt.
database-problem-no-command = Bei der Verbindung { $name } fehlt Command=.
database-problem-no-default = Die in Default={ $name } angegebene Verbindung steht nicht in der Datei.
database-example-question =
    Es gibt noch keine Einstellungsdatei für Datenbankverbindungen.

    { $path }

    Möchten Sie eine Datei mit Beispielen erstellen?
database-example-create = Erstellen
database-example-dont-create = Nicht erstellen
database-example-made =
    Die Datei wurde erstellt.

    { $path }

    Wählen Sie die gewünschte Verbindung und tragen Sie ihren Namen unter [Database] bei Default= ein. Die Beispiele für psql, mysql und sqlite3 wurden mit den echten Clientprogrammen geprüft, die für sqlplus, sqlcmd und bq nicht. Ersetzen Sie in allen Beispielen Hostnamen, Datenbanknamen usw. durch Ihre eigenen. Schreiben Sie kein Passwort hinein.
database-example-failed =
    Die Datei kann nicht erstellt werden.

    { $path }

    { $reason }
database-choose-title = Verbindung wählen und in der Datenbank ausführen
database-choose-message = Wählen Sie die Verbindung für die Ausführung.
database-choose-password = (der Befehl scheint ein Passwort zu enthalten: { $word }. Er kann nicht ausgeführt werden)
database-choose-problems = Einige Verbindungen können nicht verwendet werden. { $problems }
database-choose-row-name = { $name }, { $kind }, { $command }
database-choose-none =
    Es gibt keine Verbindung zur Auswahl.

    { $path }
    Tragen Sie in dieser Datei [Connection.Name] ein.
database-password =
    Der Befehl der Verbindung { $name } scheint ein Passwort zu enthalten ({ $word }).

    Schreiben Sie das Passwort nicht in den Befehl, sondern verwenden Sie das Anmeldeverfahren des Clientprogramms (~/.pgpass, mysql_config_editor, Oracle Wallet, gcloud auth, integrierte Windows-Authentifizierung usw.). Der Befehl wird nicht ausgeführt.
database-save-question =
    { $title }
    wurde geändert. Möchten Sie vor dem Ausführen in der Datenbank speichern?
database-save-yes = Ja
database-save-no = Nein
database-not-saved = SQL kann in der Datenbank nur ausgeführt werden, wenn es in einer Datei gespeichert ist.
database-file-name-unreadable = Der Dateiname ist nicht als Text lesbar. Die Ausführung ist daher nicht möglich.
database-cannot-run =
    Ausführung über die Verbindung { $name } nicht möglich.

    { $reason }
database-error-no-file = Es gibt keine Datei zum Ausführen.
database-error-file-name = Der Dateiname enthält ein Zeichen ({ $character }), das nicht sicher an den Befehl übergeben werden kann. Ändern Sie den Namen und versuchen Sie es dann erneut. Besteht der Befehl der Verbindung aus einem einzigen Befehl, der mit einem Clientprogramm wie psql oder mysql beginnt, sind auch Namen mit Leerzeichen und Ähnlichem möglich.
database-error-character-space = Leerzeichen
database-error-character-wide-space = vollbreites Leerzeichen
database-error-escape = Im Befehl der Verbindung steht \ oder ^ direkt vor $F. Der Dateiname kann so nicht sicher übergeben werden. Schreiben Sie den Befehl um.
database-error-too-long = Der Befehl ist zu lang (höchstens { $max } Zeichen). Verkürzen Sie den Dateipfad oder den Befehl der Verbindung.

## シェルのタブ

terminal-title = Shell: { $title }
terminal-caption-ended = { $title } (beendet)
terminal-no-name = Shell
terminal-ended = Die Shell wurde beendet
terminal-ended-with-code = Die Shell wurde beendet (Exitcode { $code })
terminal-close-one = Eine Shell wird ausgeführt. Wenn Sie sie schließen, werden die Shell und die darin laufenden Programme beendet. Möchten Sie sie schließen?
terminal-close-many = { $count } Shells werden ausgeführt. Wenn Sie sie schließen, werden die Shells und die darin laufenden Programme beendet. Möchten Sie sie schließen?
terminal-paste-question = { $lines } Zeilen Text werden eingefügt. In einer Shell können die eingefügten Zeilen bei jedem Zeilenwechsel als Befehl ausgeführt werden. Möchten Sie sie einfügen?
terminal-link-question =
    Möchten Sie diesen Link im Browser öffnen?
    { $address }
terminal-link-refused =
    Dieser Link kann nicht geöffnet werden. Geöffnet werden nur Links mit http und https, jedoch keine Adressen mit Benutzernamen.
    { $address }
