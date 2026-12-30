### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## Reading a file

files-open-progress = { $name } wird gelesen: { $percent } % ({ $done } / { $total } MB)
files-open-unreadable =
    '{ $path }'
    Die Datei kann nicht geöffnet werden.
    Sie haben keine Leseberechtigung.
files-open-failed =
    '{ $path }'
    Die Datei konnte nicht geöffnet werden.
files-open-too-large = Die Datei ist zu groß ({ $size } Byte; es können nur Dateien bis { $max } Byte geöffnet werden)
files-open-not-exist =
    { $path }
    Diese Datei existiert nicht.

    Sie wird auf dem Datenträger erstellt, wenn Sie das Dokument speichern.
files-open-big-question =
    '{ $path }'
    Die Datei ist mindestens { $size } MB groß. Möchten Sie sie öffnen?
files-open-big-yes = Öffnen(Y)
files-open-big-no = Nicht öffnen(N)
files-open-whole-question =
    '{ $path }'
    ist eine { $size } MB große Datei in der Codierung { $encoding }.
files-open-whole-cost = In dieser Codierung kann die Datei nicht abschnittsweise gelesen werden. Sie wird daher vollständig gelesen und konvertiert. Das dauert einige Zeit und erfordert das Zwei- bis Dreifache der Dateigröße an Arbeitsspeicher. Möchten Sie sie laden?
files-open-whole-yes = Laden(Y)
files-open-changed-meanwhile = Nicht geöffnet, weil das Dokument während des Lesens geändert wurde: { $path }
files-reload-question =
    { $title }

    Diese Datei wurde geändert.
    Wenn Sie sie neu laden, gehen die Änderungen verloren. Möchten Sie fortfahren?
files-reload-yes = Neu laden
files-open-invalid-name = Der obige Dateiname ist ungültig. Folgende Zeichen sind in Dateinamen nicht erlaubt: \ / : * ? " < > |{" "}
files-open-no-counterpart = Es gibt keine zugehörige Header- oder Quelldatei
files-insert-read-error = Beim Lesen der Datei ist ein Fehler aufgetreten.

## Finding the line breaks of a huge file: the status bar, beside other cells

files-scan-progress = Zeilenenden werden gesucht: { $percent } % (Zeilen: ca. { $lines })
files-scan-failed = Weiterhin schreibgeschützt: Die Zeilenenden konnten nicht ermittelt werden ({ $reason })
files-scan-stopped = abgebrochen
files-scan-done = Suche nach Zeilenenden abgeschlossen (Zeilen: { $lines })
files-scan-jump-waits = Der Cursor springt, sobald alle Zeilenenden gefunden sind
files-scan-edit-refused = Bearbeiten ist erst möglich, wenn alle Zeilenenden gefunden sind
files-scan-save-refused = Speichern ist erst möglich, wenn alle Zeilenenden gefunden sind.
files-scan-edit-incomplete = Bearbeiten nicht möglich: Die Datei konnte nicht bis zum Ende gelesen werden
files-scan-save-incomplete = Speichern nicht möglich: Die Datei konnte nicht bis zum Ende gelesen werden.

## Closing a document or the editor

files-close-question =
    { $title }
    wurde geändert. Möchten Sie vor dem Schließen speichern?
files-close-charset-question =
    { $title }
    Der Text wurde nicht geändert,
    aber die Codierung wurde geändert.
    Möchten Sie vor dem Schließen speichern?
files-close-save = Speichern(Y)
files-close-dont-save = Nicht speichern(N)
files-close-exit-question = Möchten Sie alle geöffneten Editorfenster schließen und das Programm beenden?
files-close-several-question = Sie sind dabei, mehrere Editorfenster gleichzeitig zu schließen. Möchten Sie sie schließen?
files-close-grep-running = Grep wird gerade ausgeführt.
files-close-changed-meanwhile = Nicht geschlossen: Das Dokument wurde geändert, während auf Plugins gewartet wurde

## Saving

files-save-save-running = { $name } wird gespeichert (Esc bricht ab)
files-save-save-progress = { $name } wird gespeichert: { $percent } % ({ $done } / { $total } MB) (Esc bricht ab)
files-save-check-running = { $name } wird geprüft (Esc bricht ab)
files-save-check-progress = { $name } wird geprüft: { $percent } % ({ $done } / { $total } MB) (Esc bricht ab)
files-save-backup-running = { $name } wird gesichert (Esc bricht ab)
files-save-backup-progress = { $name } wird gesichert: { $percent } % ({ $done } / { $total } MB) (Esc bricht ab)
files-save-stopped = Speichern abgebrochen
files-save-running = Während des Speicherns nicht verfügbar (Esc bricht ab)
files-save-dialog-open = In einem anderen Dialog „Speichern unter“ werden gerade die Einstellungen ausgewählt
files-save-not-needed = Nicht gespeichert: Es gibt keine Änderungen
files-save-done = Gespeichert: { $path }
files-save-note-substituted =
    {" "}({ $count ->
        [one] { $count } Zeichen wurde
       *[other] { $count } Zeichen wurden
    } durch ein Fragezeichen ersetzt)
files-save-note-hard-links = {" "}(über die anderen Hardlinks der Datei bleibt der alte Inhalt erhalten)
files-save-note = {" "}({ $note })
files-save-note-attributes = Erstellungszeit, benannte Datenströme und ACL konnten nicht übernommen werden
files-save-note-leftover = Die temporäre Kopie { $path } konnte nicht gelöscht werden
files-save-view-mode = Im Ansichtsmodus kann nicht in dieselbe Datei gespeichert werden.
files-save-other-window =
    '{ $path }'
    Die Datei kann nicht gespeichert werden.
    Sie wird in einem anderen Fenster verwendet.
files-save-other-app =
    '{ $path }'
    Die Datei kann nicht gespeichert werden.
    Möglicherweise existiert der Pfad nicht oder die Datei wird von einer anderen Anwendung verwendet.
files-changed-outside =
    { $title }
    Diese Datei wurde von einem externen Editor oder einem anderen Programm geändert.
files-save-restored-question = Möchten Sie die Datei mit dem nicht gespeicherten Inhalt der letzten Sitzung überschreiben?
files-save-restored-yes = Überschreiben(Y)
files-save-eol-question =
    Die Zeilenenden sind uneinheitlich.
    Möchten Sie alle Zeilenenden in { $name } (das aktuelle Zeilenende bei Eingabe) umwandeln?
files-save-eol-unify = Vereinheitlichen(Y)
files-save-eol-keep = Unverändert speichern(N)
files-save-unmappable-question =
    Sie speichern in der Codierung { $encoding }.
    Bei der Konvertierung gehen einige Zeichen verloren.
    Möchten Sie mit dem Speichern fortfahren?
files-save-unmappable-first =
    Erste Stelle: Zeile { $line }, Spalte { $column }, Zeichen [{ $char }] { $code }
    Zeichen insgesamt: { $total }
    Mit „Zur Stelle springen“ gelangen Sie dorthin, ohne zu speichern
files-save-unmappable-total = Zeichen insgesamt: { $total }
files-save-unmappable-continue = Fortfahren(Y)
files-save-unmappable-stop = Abbrechen(N)
files-save-unmappable-go = Zur Stelle springen
files-save-failed =
    '{ $path }'
    Die Datei konnte nicht gespeichert werden.
files-save-error-read-only = Schreiben ist nicht erlaubt
files-save-error-no-space =
    Auf dem Datenträger ist nicht genug Speicherplatz frei (bis zu { $needed } MiB nötig, { $available } MiB frei)
    Die Originaldatei wurde nicht verändert
files-save-error-no-temp =
    Speichern nicht möglich, weil im Ordner dieser Datei keine temporäre Datei erstellt werden kann (bei dieser Art des Speicherns, etwa bei sehr großen Dateien oder beim Schreiben von Bytefolgen, wird nie direkt in die Originaldatei geschrieben)
    Die Originaldatei wurde nicht verändert. Speichern Sie unter einem anderen Namen
files-save-error-put-back =
    Schreiben fehlgeschlagen ({ $cause })
    Der ursprüngliche Inhalt wurde aus der Kopie wiederhergestellt. Die Originaldatei ist unverändert
files-save-error-damaged =
    Schreiben fehlgeschlagen ({ $cause }), und auch das Wiederherstellen ist fehlgeschlagen ({ $error })
    Die Datei ist möglicherweise beschädigt. Eine Kopie des ursprünglichen Inhalts liegt noch hier:
    { $copy }
files-save-error-other =
    { $reason }
    Die Originaldatei wurde nicht verändert
files-write-failed =
    Die Datei konnte nicht geschrieben werden.

    { $path }
files-write-failed-why =
    Die Datei konnte nicht geschrieben werden.
    { $path }
    { $reason }
files-write-no-temp =
    '{ $path }'
    Die Datei kann nicht gespeichert werden.
    Im Ordner dieser Datei kann keine temporäre Datei erstellt werden, daher ist kein Schreiben möglich. Speichern Sie unter einem anderen Namen.
files-write-error = Beim Schreiben der Datei ist ein Fehler aufgetreten.

## The backup before a save

files-backup-question =
    Bevor die Datei geändert wird, wird eine Sicherungsdatei erstellt.
    Möchten Sie diese Sicherung erstellen?  [Nein(N)] speichert ohne Sicherung: Die Datei wird überschrieben (oder unter dem neuen Namen gespeichert).
files-backup-to-trash = Die erstellte Sicherungsdatei wird in den Papierkorb verschoben.
files-backup-bad-path =
    Beim Erstellen des Pfads für die Sicherung ist ein Fehler aufgetreten.
    Der Pfad ist zu lang oder hat ein ungültiges Format.
    Möchten Sie die Datei überschreiben, ohne eine Sicherung zu erstellen?
files-backup-failed = Die Sicherung konnte nicht erstellt werden. Möchten Sie fortfahren und die Originaldatei überschreiben?
files-backup-delete-failed = Löschen fehlgeschlagen
files-backup-move-failed = Verschieben fehlgeschlagen

## The dialogs for files

files-dialog-open = Datei öffnen
files-dialog-folder = Ordner auswählen
files-dialog-save = Speichern unter
files-dialog-recent-files = Zuletzt verwendete Dateien(&F):
files-dialog-recent-folders = Zuletzt verwendete Ordner(&D):
files-dialog-type-user = Benutzerdefiniert
files-dialog-type-text = Textdateien
files-dialog-type-all = Alle Dateien
files-dialog-untitled = Unbenannt
files-dialog-encoding-key = Codierung(&C):
files-dialog-encoding = Codierung
files-dialog-eol-key = Zeilenende(&E):
files-dialog-eol = Zeilenende
files-dialog-eol-none = Unverändert
files-dialog-bom = BOM hinzufügen
files-dialog-charset-title = Codierung auswählen

## A file that another program changed

files-watch-reload-modified = Wenn Sie die Datei neu laden, gehen die Änderungen verloren. Möchten Sie fortfahren?
files-watch-reload = Möchten Sie die Datei neu laden?
files-watch-button-reload = Neu laden(R)
files-watch-button-close = Meldung schließen(C)
files-watch-button-auto-load = Künftig automatisch neu laden, sofern keine ungespeicherten Änderungen vorliegen(L)
files-watch-button-notify = Künftig nur eine Meldung anzeigen(M)
files-watch-button-stop = Künftig nicht mehr überwachen(N)
files-watch-updated = ★Datei aktualisiert: { $time }

## Locking a file

files-lock-failed-read-write =
    { $path }
    konnte nicht mit „Lesen und Schreiben verbieten“ gesperrt werden.
    Die Dateisperre ist für diese Datei zurzeit nicht wirksam.
files-lock-failed-write =
    { $path }
    konnte nicht mit „Überschreiben verbieten“ gesperrt werden.
    Die Dateisperre ist für diese Datei zurzeit nicht wirksam.
files-lock-line-write = Sie haben diese Datei so gesperrt, dass andere Prozesse sie nicht überschreiben können.
files-lock-line-read-write = Sie haben diese Datei so gesperrt, dass andere Prozesse sie weder lesen noch schreiben können.
files-lock-line-none = Sie haben diese Datei nicht gesperrt.

## The file property (STR_DLGFLPROP_...)

files-property-name = Dateiname  { $path }
files-property-encoding = Codierung  { $encoding }
files-property-encoding-bom = Codierung  { $encoding } mit BOM
files-property-eol = Zeilenende  { $name }
files-property-lines = Zeilen  { $count }
files-property-rows = Anzeigezeilen  { $count }
files-property-view-mode = Im Ansichtsmodus geöffnet.
files-property-modified = Geändert.
files-property-not-modified = Nicht geändert.
files-property-file-info = --Dateiinformationen-----------------
files-property-attributes = Dateiattribute{"  "}
files-property-attributes-read-only = Dateiattribute  /Schreibgeschützt
files-property-created = Erstellt  { $time }
files-property-updated = Geändert  { $time }
files-property-accessed = Letzter Zugriff  { $time }
files-property-size = Dateigröße  { $size } Byte
files-property-time = { $day }.{ $month }.{ $year } { $time }

## Keeping the documents that are not saved

files-unsaved-off = Die Funktion zum Aufbewahren nicht gespeicherter Dokumente wurde ausgeschaltet.
files-unsaved-clear-question = Möchten Sie den bisher aufbewahrten Inhalt löschen (die Kopien zum Wiederherstellen beim nächsten Start)?
files-unsaved-clear-delete = Löschen
files-unsaved-clear-keep = Aufbewahren
files-unsaved-copy-failed = Einige Kopien nicht gespeicherter Dokumente können nicht geschrieben oder gelöscht werden.
files-unsaved-locked = Nicht gespeicherte Dokumente werden nicht aufbewahrt: Eine andere Instanz von MATSU Editor verwendet den Ordner.
files-unsaved-no-folder = Der Ordner für nicht gespeicherte Dokumente kann nicht verwendet werden.
files-unsaved-clear-failed = Die aufbewahrten Kopien konnten nicht gelöscht werden: Eine andere Instanz von MATSU Editor verwendet den Ordner, oder er ist nicht verfügbar.
files-unsaved-too-big = Der nicht gespeicherte Inhalt wird nicht aufbewahrt, weil er zu groß ist.
files-unsaved-restored =
    { $count ->
        [one] { $count } nicht gespeichertes Dokument der letzten Sitzung wurde wiederhergestellt.
       *[other] { $count } nicht gespeicherte Dokumente der letzten Sitzung wurden wiederhergestellt.
    }
files-unsaved-restored-changed =
    { $count ->
        [one] Bei { $count } davon hat sich die Datei auf dem Datenträger geändert.
       *[other] Bei { $count } davon haben sich die Dateien auf dem Datenträger geändert.
    }
files-unsaved-restored-rejected =
    { $count ->
        [one] { $count } konnte nicht gelesen werden und wurde in den Ordner „rejected“ verschoben.
       *[other] { $count } konnten nicht gelesen werden und wurden in den Ordner „rejected“ verschoben.
    }
files-unsaved-restored-separator = {" "}

## The status bar and the message boxes of a window

files-function-not-ready = Noch nicht verfügbar: { $name }
files-no-file = Nicht verfügbar: Das Dokument hat keine Datei
files-shell-unavailable = In dieser Umgebung nicht verfügbar: { $what }
files-shell-failed = Öffnen fehlgeschlagen: { $reason }
files-shell-tab-failed = Die Shell kann nicht gestartet werden: { $reason }
files-settings-problems =
    { $count ->
        [one] matsu.ini: { $first } (und { $count } weiteres Problem)
       *[other] matsu.ini: { $first } (und { $count } weitere Probleme)
    }
files-tag-jump-failed = Tag-Sprung nicht möglich
files-tag-jump-back-failed = Rückkehr vom Tag-Sprung nicht möglich
files-reconvert-failed = Erneute Konvertierung nicht möglich: { $reason }
files-pane-macro-running = Die Teilung kann nicht aufgehoben werden, solange in diesem Bereich ein Makro läuft
files-no-profile-place = Es gibt keinen Speicherort für die Liste der Profile
files-codes-character = Zeichen:

## The preview of a document in a tab

preview-caption = Vorschau: { $title }
preview-header = { $format }-Vorschau: { $name }
preview-header-too-large = {" "}(Keine Vorschau, weil die Datei zu groß ist. Es werden nur Dateien bis { $max } MiB angezeigt)
preview-header-cut = {" "}(Wegen der Größe werden nur die ersten { $size } KiB angezeigt)
preview-too-large = Keine Vorschau, weil die Datei zu groß ist (es werden nur Dateien bis { $max } MiB angezeigt).

## Editing: the message boxes and the status bar

edit-copy-too-big = Die Auswahl ist zu groß zum Kopieren ({ $size } MB, höchstens { $max } MB). Verkleinern Sie den Bereich und versuchen Sie es erneut.
edit-cut-too-big = Die Auswahl ist zu groß zum Ausschneiden ({ $size } MB, höchstens { $max } MB). Es wurde kein Text gelöscht. Verkleinern Sie den Bereich und versuchen Sie es erneut.
edit-copy-html-long-line = Die Auswahl enthält eine zu lange Zeile ({ $size } MB, höchstens { $max } MB) und kann daher nicht als farbiges HTML kopiert werden. Verkleinern Sie den Bereich und versuchen Sie es erneut.
edit-sort-too-big = Der Bereich ist zu groß zum Sortieren ({ $size } MB, höchstens { $max } MB). Der Text wurde nicht geändert. Verkleinern Sie den Bereich und versuchen Sie es erneut.
edit-merge-too-big = Der Bereich ist zu groß zum Löschen doppelter Zeilen ({ $size } MB, höchstens { $max } MB). Der Text wurde nicht geändert. Verkleinern Sie den Bereich und versuchen Sie es erneut.
edit-trim-too-big = Der Bereich ist zu groß zum Löschen des Leerraums am Anfang oder Ende der Zeilen ({ $size } MB, höchstens { $max } MB). Der Text wurde nicht geändert. Verkleinern Sie den Bereich und versuchen Sie es erneut.
edit-convert-too-big = Der Bereich ist zu groß zum Konvertieren ({ $size } MB, höchstens { $max } MB). Der Text wurde nicht geändert. Verkleinern Sie den Bereich und versuchen Sie es erneut.
edit-merged =
    { $count ->
        [one] { $count } doppelte Zeile wurde gelöscht.
       *[other] { $count } doppelte Zeilen wurden gelöscht.
    }
edit-nothing-to-merge = Es wurden keine aufeinanderfolgenden doppelten Zeilen gefunden.
edit-unindent-selection-only = ★Ausrücken ist nur mit einer Auswahl möglich

## The right-click menu of the help for keywords

keyhelp-copy = Beschreibung des Schlüsselworts in die Zwischenablage kopieren
keyhelp-open = Schlüsselwort-Wörterbuch öffnen

## The header and the footer of a page, the title of a window

print-not-saved = (Nicht gespeichert)
print-preview-only = (Nur in der Druckvorschau verfügbar)
print-no-printable-area = Fehler bei „Seite einrichten“: Es gibt keinen druckbaren Bereich
print-layout-stopped = Die Seitenaufteilung wurde abgebrochen

## Read aloud by a screen reader, not drawn

a11y-editor = Texteditor
a11y-print-preview = Druckvorschau
a11y-separator = {", "}
a11y-checked = aktiviert
a11y-unavailable = nicht verfügbar
