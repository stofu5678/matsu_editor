### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索,
### キー割り当て, 強調キーワード, 支援.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = Kopieren
settings-edit-add-crlf-when-copy = Beim Kopieren an Umbruchstellen Zeilenwechsel einfügen(&C)
settings-edit-copy-and-disable-selection = Auswahl nach dem Kopieren aufheben(&R)
settings-edit-enable-no-select-copy = Kopieren auch ohne Auswahl erlauben(&E)
settings-edit-enable-line-mode-paste = Zeilenweises Einfügen erlauben(&L)
settings-edit-convert-eol-paste = Zeilenenden beim Einfügen konvertieren(&P)
settings-edit-group-drag-drop = Drag && Drop
settings-edit-use-ole-drag-drop = Bearbeiten per Drag && Drop(&D)
settings-edit-use-ole-drop-source = Ziehen von Text aus dem Fenster erlauben(&S)
settings-edit-group-overwrite = Überschreibmodus
settings-edit-not-overwrite-crlf = Zeilenenden nicht überschreiben(&N)
settings-edit-overwrite-fix-mode = Unterschiedliche Zeichenbreiten mit Leerzeichen ausgleichen(&F)
settings-edit-overwrite-box-delete = Bei Rechteckeingabe die Auswahl löschen(&G)
settings-edit-group-clickable-url = Anklickbare URLs
settings-edit-select-clicked-url = URL per Klick auswählen(&U)
settings-edit-group-open-dialog-dir = Startordner der Dateidialoge
settings-edit-open-dialog-dir-current = Aktueller Ordner(&U)
settings-edit-open-dialog-dir-recent = Zuletzt verwendeter Ordner(&M)
settings-edit-open-dialog-dir-selected = Bestimmter Ordner(&F)
settings-edit-open-dialog-sel-dir-browse = ...
settings-edit-open-dialog-sel-dir-title = Startordner der Dateidialoge auswählen
settings-edit-vista-style-file-dialog = Dateidialoge im Vista-Stil(&I)
settings-edit-group-other = Sonstiges
settings-edit-enable-ext-eol = Zeilenenden NEL, PS und LS aktivieren(&O)
settings-edit-box-select-lock = Auswahl bei Bewegungen der Rechteckauswahl sperren(&B)

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = Dateisperre
settings-file-share-mode = Dateisperre(&H)
settings-file-share-mode-none = Keine
settings-file-share-mode-deny-write = Überschreiben verbieten
settings-file-share-mode-deny-read-write = Lesen und Schreiben verbieten
settings-file-check-file-time-stamp = Änderungen überwachen(&W)
settings-file-autoload-delay = Verzögerung beim automatischen Neuladen(&A)
settings-file-uneditable-if-unwritable = Bearbeiten nicht beschreibbarer Dateien verbieten(&N)
settings-file-group-save = Datei speichern
settings-file-enable-unmodified-overwrite = Auch ohne Änderungen speichern(&S)
settings-file-auto-save = Automatisch speichern(&U)
settings-file-auto-save-interval-before = Alle(&I)
settings-file-auto-save-interval-after = Minuten
settings-file-group-no-filter-save = Dateiliste in „Speichern unter“ beim Dateityp [Benutzerdefiniert]
settings-file-no-filter-save-new = Bei neuen Dokumenten alle Dateien anzeigen(&O)
settings-file-no-filter-save-file = Bei vorhandenen Dateien alle Dateien anzeigen(&F)
settings-file-group-open = Datei öffnen
settings-file-drop-file-and-close = Beim Ablegen einer Datei „Schließen und öffnen“(&L)
settings-file-drop-file-and-close-note = ← Hinweis: Nur die erste abgelegte Datei wird geöffnet
settings-file-drop-file-num-max-before = Höchstens(&M)
settings-file-drop-file-num-max-after = Dateien auf einmal ablegen
settings-file-restore-cur-position = Beim Öffnen die Cursorposition wiederherstellen(&C)
settings-file-restore-bookmarks = Beim Öffnen die Lesezeichen wiederherstellen(&B)
settings-file-auto-mime-decode = Beim Öffnen MIME-codierte Header decodieren(&D)
settings-file-query-if-code-change = Nachfragen, wenn die Codierung von der zuletzt verwendeten abweicht(&Q)
settings-file-alert-if-file-not-exist = Warnen, wenn die zu öffnende Datei nicht existiert(&E)
settings-file-alert-if-large-file = Beim Öffnen von Dateien warnen ab(&T)
settings-file-alert-file-size-after = MB

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = Lange Pfade abkürzen(&L)
settings-file-name-short-path-max-width = Zeichen(&N)
settings-file-name-group-list = Vereinfachte Anzeige der Dateinamen(&I)
settings-file-name-list-from-title = Suchen nach
settings-file-name-list-to-title = Ersetzen durch
settings-file-name-list-from = Suchen nach(&F)
settings-file-name-list-to = Ersetzen durch(&R)
settings-file-name-list-full = Es können keine weiteren Einträge hinzugefügt werden.

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = Sicherung erstellen
settings-backup-on = Beim Speichern eine Sicherung erstellen(&K)
settings-backup-advanced = Detaillierte Einstellungen(&A)
settings-backup-type-bak = Endung in .bak ändern (1 Generation)(&B)
settings-backup-type-numbered = Endung fortlaufend nummerieren (.b00 bis .b98)(&G)
settings-backup-retain-ext = Ursprüngliche Endung behalten(&R)
settings-backup-generations = Anzahl der Generationen (1-99)(&N)
settings-backup-type-date = Datum und Uhrzeit des Speicherns an den Dateinamen anhängen(&E)
settings-backup-type-previous-date = Datum und Uhrzeit des vorherigen Speicherns an den Dateinamen anhängen(&U)
settings-backup-year = Jahr(&Y)
settings-backup-month = Monat(&M)
settings-backup-day = Tag(&D)
settings-backup-hour = Std.(&H)
settings-backup-min = Min.(&I)
settings-backup-sec = Sek.(&S)
settings-backup-advanced-help =
    Detaillierte Einstellungen
    $x: Name des x-ten übergeordneten Ordners (0-9)
    {"*"}: Dateiendung

    %Y/%m/%d: Jahr, Monat, Tag; %y: Jahr zweistellig
    %H:%M:%S: Stunden, Minuten, Sekunden
    %%: Prozentzeichen
settings-backup-advanced-type-now = Datum und Uhrzeit des Speicherns verwenden
settings-backup-advanced-type-previous = Datum und Uhrzeit der letzten Dateiänderung verwenden
settings-backup-folder-on = In einem bestimmten Ordner erstellen(&P)
settings-backup-folder-removable = Nur bei Wechselmedien(&L)
settings-backup-folder = Ordnername(&F)
settings-backup-folder-browse = &...
settings-backup-dust-box = Sicherungsdatei in den Papierkorb verschieben(&X)
settings-backup-dialog = Vor dem Erstellen fragen(&V)

## 書式 (the dialog IDD_PROP_FORMAT)

settings-format-group-date = Datumsformat
settings-format-date-standard = Standard(&S)
settings-format-date-custom = Benutzerdefiniert(&C)
settings-format-date = &D:
settings-format-group-time = Uhrzeitformat
settings-format-time-standard = Standard(&N)
settings-format-time-custom = Benutzerdefiniert(&U)
settings-format-time = &T:
settings-format-group-heading-marks = Überschriftszeichen(&R)
settings-format-group-quote-string = Zitatzeichen(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = Suchen/Ersetzen/Grep
settings-search-caret-text-for-search = Text am Cursor als Suchtext vorgeben(&C)
settings-search-inherit-key-other-view = Bei der Suche nach dem nächsten/vorherigen Treffer geänderte Suchbedingungen anderer Ansichten übernehmen(&I)
settings-search-regexp-lib = Bibliothek für reguläre Ausdrücke(&L)
settings-search-group-grep = Grep
settings-search-grep-exit-confirm = Im Grep-Modus fragen, ob gespeichert werden soll(&V)
settings-search-grep-real-time = In Echtzeit anzeigen(&R)
settings-search-group-grep-tag-jump = Tag-Sprung aus Grep-Ergebnissen
settings-search-gtjw-return = Tag-Sprung mit der Eingabetaste(&E)
settings-search-gtjw-ldblclk = Tag-Sprung per Doppelklick(&W)
settings-search-group-tag-jump = Tag-Sprung
settings-search-tag-jump-mode = Suche in Tag-Dateien(&T):
settings-search-tag-jump-mode-keyword = Suche in Tag-Dateien nach Schlüsselwort(&K):
settings-search-tag-jump-mode-first = Nächste Datei nicht durchsuchen
settings-search-tag-jump-mode-hit = Bei Treffer nächste Datei nicht durchsuchen
settings-search-tag-jump-mode-exact = Bei exaktem Treffer nächste Datei nicht durchsuchen
settings-search-tag-jump-mode-all = Nächste Datei durchsuchen

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = Kategorie(&K)
settings-keys-functions = Funktion(&F)
settings-keys-assigned = Der Funktion zugewiesene Tasten(&G)
settings-keys-shift = Umschalt(&S)
settings-keys-ctrl = Strg(&C)
settings-keys-alt = Alt(&L)
settings-keys-assign = Zuweisen(&B)
settings-keys-release = Aufheben(&R)
settings-keys-import = Importieren(&I)...
settings-keys-export = Exportieren(&X)...
settings-keys-keys = Taste(&Y)
settings-keys-key-function = Der Taste zugewiesene Funktion
settings-keys-unassigned = Nicht zugewiesen
settings-keys-wrong-format =
    Die Datei mit der Tastenbelegung hat ein falsches Format.

    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

settings-keyword-set = Gruppenname
settings-keyword-add-set = Gruppe hinzufügen(&M)
settings-keyword-rename-set = Umbenennen(&H)
settings-keyword-delete-set = Gruppe löschen(&R)...
settings-keyword-group-words = Schlüsselwörter(&K)
settings-keyword-info = (max. { $max } Zeichen, Einträge: { $count }, frei: { $free })
settings-keyword-edit-word = Bearbeiten(&E)
settings-keyword-case = Groß-/Kleinschreibung beachten(&C)
settings-keyword-clean = Aufräumen(&O)
settings-keyword-import = Importieren(&I)...
settings-keyword-export = Exportieren(&X)...
settings-keyword-sets-full =
    Es können höchstens { $count } Gruppen angelegt werden.
    {""}
settings-keyword-words-full =
    Die maximale Anzahl an Schlüsselwörtern ist erreicht.
    {""}
settings-keyword-clean-question = Möchten Sie die Schlüsselwörter löschen, die mit den aktuellen Einstellungen nicht hervorgehoben werden können?
settings-keyword-import-full = Einige Schlüsselwörter konnten nicht hinzugefügt werden, weil die maximale Anzahl an Schlüsselwörtern erreicht ist.
settings-keyword-delete-set-question =
    Die Gruppe „{ $name }“ wird gelöscht.
    Sie ist den folgenden Dateitypen zugewiesen und dort danach nicht mehr wirksam.

    { $types }

    Möchten Sie fortfahren?

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = Vervollständigung
settings-support-hokan-keys = Vorschlag übernehmen mit
settings-support-hokan-return = Eingabe(&E)
settings-support-hokan-tab = Tab(&T)
settings-support-hokan-right = →(&R)
settings-support-group-ext-help = Einstellungen der externen Hilfe(&L)
settings-support-ext-help-ref = (&1)...
settings-support-group-ext-html-help = Einstellungen der externen HTML-Hilfe(&P)
settings-support-ext-html-help-ref = (&2)...
settings-support-html-help-single = Nicht mehrere Hilfefenster öffnen(&N)
settings-support-group-key-help = Schlüsselwort-Hilfe
settings-support-font-button = Schriftart(&F)...
settings-support-group-migemo = Migemo-Einstellungen
settings-support-migemo-dll = DLL(&M)
settings-support-migemo-dll-ref = (&3)...
settings-support-migemo-dict = Wörterbuch(&I)
settings-support-migemo-dict-ref = (&4)...
settings-support-migemo-dict-title = Ordner des Wörterbuchs auswählen

## Texts of MATSU Editor

settings-file-keep-unsaved = Nicht gespeicherte Dokumente aufbewahren und beim nächsten Start wiederherstellen(&K)
settings-file-keep-unsaved-no-ask = Beim Beenden nicht fragen, ob gespeichert werden soll(&Z)
settings-file-huge-file-size-mb-after = MB und mehr: Datei beim Öffnen abschnittsweise lesen(&H)
settings-backup-folder-title = Ordner für die Sicherungen auswählen
settings-keys-import-title = Tastenbelegung importieren
settings-keys-import-button = Importieren
settings-keys-export-title = Tastenbelegung exportieren
settings-keys-export-button = Speichern
settings-keys-unusable-mouse = MATSU Editor sucht diese Aktion nicht in der Tastenbelegung.
settings-keys-unusable-pc98 = Diese Taste gibt es auf der PC-98-Tastatur. In MATSU Editor kann sie nicht gedrückt werden.
settings-keyword-name = Gruppenname(&N)
settings-keyword-word = Schlüsselwort eingeben(&W)
settings-keyword-import-title = Schlüsselwörter importieren
settings-keyword-export-title = Schlüsselwörter exportieren
settings-keyword-export-button = Speichern
settings-keyword-changed-elsewhere =
    Die Schlüsselwortgruppen wurden nicht gespeichert, weil sie nach dem Öffnen dieses Dialogs an anderer Stelle geändert wurden.
    Öffnen Sie den Dialog erneut.
settings-support-ext-help-title = Externe Hilfedatei auswählen
settings-support-ext-html-help-title = Externe HTML-Hilfedatei auswählen
settings-support-migemo-dll-title = Migemo-Bibliothek auswählen
settings-edit-open-dialog-sel-dir-name = Bestimmter Ordner
settings-edit-open-dialog-sel-dir-browse-name = Bestimmten Ordner auswählen
settings-file-alert-file-size-name = Dateigröße, ab der gewarnt wird (MB)
settings-file-huge-file-size-mb-name = Dateigröße, ab der abschnittsweise gelesen wird (MB)
settings-file-name-list-name = Vereinfachte Anzeige der Dateinamen
settings-backup-file-name = Format der detaillierten Einstellungen
settings-backup-folder-browse-name = Sicherungsordner auswählen
settings-format-heading-marks-name = Überschriftszeichen
settings-format-quote-string-name = Zitatzeichen
settings-support-ext-help-name = Einstellungen der externen Hilfe
settings-support-ext-help-ref-name = Externe Hilfedatei auswählen
settings-support-ext-html-help-name = Einstellungen der externen HTML-Hilfe
settings-support-ext-html-help-ref-name = Externe HTML-Hilfedatei auswählen
settings-support-migemo-dll-ref-name = DLL auswählen
settings-support-migemo-dict-ref-name = Wörterbuchordner auswählen
