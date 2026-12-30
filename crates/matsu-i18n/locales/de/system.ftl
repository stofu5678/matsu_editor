### The texts of the parts without a window of their own: the output of commands, printing, the dialogs and the
### windows of the system, and the settings of an older place. The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## Texts of Sakura Editor

system-box-title = MATSU Editor ({ $bits })
system-exec-stopped = Abgebrochen.
system-exec-exit-code = Exitcode: { $code }

## Texts of MATSU Editor: the dialogs of the system for files

system-dialog-unavailable = Der Dateidialog kann nicht verwendet werden: { $reason }
system-dialog-failed = Der Dateidialog ist fehlgeschlagen: { $reason }
system-portal-failed = Das Portal hat einen Fehler gemeldet
system-portal-no-name = Die D-Bus-Verbindung hat keinen Namen
system-portal-no-answer = Das Portal antwortet nicht

## Texts of MATSU Editor: printing

system-print-no-dialog = Der Druckdialog kann nicht angezeigt werden
system-print-no-token = Die Antwort des Druckportals enthält kein Token
system-print-failed = Drucken fehlgeschlagen
system-print-saved-instead = Das Druckportal kann nicht verwendet werden ({ $reason }). Die PDF-Datei wurde hier gespeichert: { $path }
system-print-not-saved = Das Druckportal kann nicht verwendet werden ({ $reason }). Auch die PDF-Datei kann nicht gespeichert werden: { $error }
system-print-bad-paper = Das Papierformat ist ungültig
system-print-no-pdf = Die PDF-Datei kann nicht erstellt werden: { $reason }
system-print-unreadable-font = Die Schriftart kann nicht gelesen werden
system-print-no-font = Die Druckschriftart { $font } wurde nicht gefunden (mit { $variable } können Sie eine angeben)
system-print-dialog-error = Fehler { $code } im Druckdialog
system-print-no-printer = Der Drucker { $printer } kann nicht geöffnet werden
system-print-no-resolution = Die Auflösung des Druckers kann nicht ermittelt werden
system-print-cannot-make-font = Die Druckschriftart { $font } kann nicht erstellt werden
system-print-cannot-start = Der Druck kann nicht gestartet werden
system-print-cannot-start-page = Der Druck der Seite kann nicht gestartet werden
system-print-cannot-draw = Der Text kann nicht gezeichnet werden
system-print-cannot-end-page = Die Seite kann nicht abgeschlossen werden
system-print-cannot-end = Der Druck kann nicht abgeschlossen werden

## Texts of MATSU Editor: the association of file types (Linux)

system-association-not-installed = { $file } wurde nicht gefunden. Installieren Sie MATSU Editor aus der .deb- oder .rpm-Datei, oder legen Sie diese Datei wie in der Datei README.txt im tar.gz-Archiv beschrieben in ~/.local/share/applications/ ab.
system-association-busy = Eine andere Instanz von MATSU Editor ändert gerade dieselben Zuordnungen. Warten Sie, bis sie fertig ist, und klicken Sie dann erneut auf „Per Doppelklick öffnen“.

## Texts of MATSU Editor: what the system cannot do with a window or an input method

system-not-win32-window = kein Win32-Fenster
system-doc-icon-unsupported = Auf diesem Betriebssystem kann das Fenstersymbol nicht für jedes Dokument geändert werden
system-ime-unsupported = Auf diesem Betriebssystem kann ein Programm den IME nicht ein- oder ausschalten und den Eingabemodus nicht festlegen
system-ime-no-context = Der Eingabekontext kann nicht abgerufen werden
system-reconvert-unsupported = Auf diesem Betriebssystem kann ein Programm keine erneute Konvertierung starten (starten Sie diese über die japanische Eingabemethode)
system-reconvert-not-accepted = Die verwendete japanische Eingabemethode unterstützt keine erneute Konvertierung
system-reconvert-refused = Die japanische Eingabemethode hat die erneute Konvertierung abgelehnt
system-window-placement = Anordnen von Fenstern (ein Wayland-Compositor erlaubt Programmen nicht, Fenster zu verschieben)
system-window-topmost = Immer im Vordergrund
system-window-restore = Wiederherstellen der Fenstergröße
system-window-work-area = Abrufen des Arbeitsbereichs
system-window-position = Abrufen der Fensterposition
system-window-move = Verschieben des Fensters
system-window-change-topmost = Umschalten von „Immer im Vordergrund“
system-window-not-appkit = kein AppKit-Fenster
system-window-main-thread = Abrufen des Bildschirms im Hauptthread
system-window-screen = Abrufen des Bildschirms

## Texts of MATSU Editor: the settings of an older place, told once at the start
## $from and $to: a file or a folder

system-settings-copied = Die Einstellungen aus dem Programmordner wurden in den Benutzerordner kopiert (von { $from } nach { $to }; die Originaldatei bleibt unverändert erhalten)
system-settings-not-copied = Die Einstellungen aus dem Programmordner ({ $from }) konnten nicht in den Benutzerordner ({ $to }) übernommen werden: { $reason }. MATSU Editor startet mit den Standardeinstellungen. Kopieren Sie die Datei bei Bedarf von Hand
system-settings-migrated = Die Einstellungen von { $old } wurden übernommen (von { $from } nach { $to } kopiert; die alten Dateien bleiben unverändert erhalten)
system-settings-migrated-partly = Die Einstellungen von { $old } wurden übernommen (von { $from } nach { $to } kopiert; die alten Dateien bleiben unverändert erhalten). Andere Dateien, die nicht kopiert werden konnten: { $count }
system-settings-not-migrated = Die Einstellungen von { $old } konnten nicht übernommen werden: { $reason } (die Dateien in { $from } wurden nicht verändert)
