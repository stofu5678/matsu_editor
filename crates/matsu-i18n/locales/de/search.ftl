### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = Suchen
search-replace-title = Ersetzen
search-jump-title = Gehe zu Zeile
search-whole-word = Nur ganze Wörter suchen(W)
search-match-case = Groß-/Kleinschreibung beachten(C)
search-regex = Regulärer Ausdruck(E)
search-notify-not-found = Meldung anzeigen, wenn nichts gefunden wird(M)
search-wrap = Am Anfang (Ende) weitersuchen(Z)
search-auto-close-find = Suchdialog automatisch schließen(L)
search-auto-close-replace = Ersetzen-Dialog automatisch schließen(L)
search-consecutive = „Alle ersetzen“ wiederholt „Ersetzen“(I)
search-target = Ersetzungsart
search-target-match = Treffer ersetzen(0)
search-target-before = Davor einfügen(1)
search-target-after = Dahinter einfügen(2)
search-target-line = Zeile löschen(3)
search-area = Bereich
search-area-selection = Auswahl(S)
search-area-all = Ganze Datei(O)
search-prev = Aufwärts suchen(U)
search-next = Abwärts suchen(D)
search-mark = Lesezeichen an Trefferzeilen(B)
search-replace-one = Ersetzen(R)
search-replace-all = Alle ersetzen(A)
search-before = Suchen nach(N)
search-after = Ersetzen durch(P)
search-line = Zeilennummer(N)
search-unit-rows = Nummer der Anzeigezeile(R)
search-unit-lines = Nummer der ganzen Zeile(W)

## Messages of the search

search-no-pattern = Geben Sie einen Suchbegriff ein.
search-no-replace-pattern = Geben Sie den zu ersetzenden Text ein.
search-replaced-to-end = Bis zum Ende ersetzt.
search-replaced-count =
    { $count ->
        [one] { $count } Stelle wurde ersetzt.
       *[other] { $count } Stellen wurden ersetzt.
    }
search-regex-error-title = Fehler im regulären Ausdruck
search-regex-error =
    Die Syntax des regulären Ausdrucks ist fehlerhaft.
    Details: { $reason }
search-wrapped-next = ▼Suche am Anfang fortgesetzt
search-wrapped-prev = ▲Suche am Ende fortgesetzt
search-not-found-next = ▽Nicht gefunden
search-not-found-prev = △Nicht gefunden
search-not-found-box-next = Abwärts (↓) wurde der Text '{ $text }' nicht gefunden.
search-not-found-box-prev = Aufwärts (↑) wurde der Text '{ $text }' nicht gefunden.
search-bookmark-not-found-next = Abwärts (↓) wurde kein Lesezeichen gefunden.
search-bookmark-not-found-prev = Aufwärts (↑) wurde kein Lesezeichen gefunden.
search-modified-line-not-found-next = Abwärts (↓) wurde keine geänderte Zeile gefunden.
search-modified-line-not-found-prev = Aufwärts (↑) wurde keine geänderte Zeile gefunden.
search-isearch-not-found = (Nicht gefunden)
search-migemo-no-library = MIGEMO.DLL kann nicht verwendet werden.
search-migemo-no-dictionary = Migemo ist nicht verfügbar.

## The dialogs Grep and Grep置換

grep-replace-title = Grep-Ersetzen
grep-key = Suchen nach(N)
grep-before = Suchen nach(N)
grep-after = Ersetzen durch(Z)
grep-file = Dateien(I)
grep-folder = Ordner(L)
grep-exclude-file = Dateien ausschließen(J)
grep-exclude-folder = Ordner ausschließen(K)
grep-browse = Durchsuchen(O)
grep-up = Nach oben(U)
grep-current-folder = Aktueller Ordner(G)
grep-this-text = Aktuellen Text durchsuchen(M)
grep-this-document = (Aktuelles Dokument)
grep-sub-folder = Auch Unterordner durchsuchen(S)
grep-match-case = Groß-/Kleinschreibung beachten(C)
grep-whole-word = Nur ganze Wörter suchen(W)
grep-regex = Regulärer Ausdruck(E)
grep-except-regex = Dateien per Regex ausschließen(Q)
grep-default-folder = Aktuellen Ordner vorgeben(D)
grep-paste = Durch Inhalt der Zwischenablage ersetzen(V)
grep-backup = Sicherung erstellen(B)
grep-output = Ausgabe
grep-output-line = Trefferzeilen(1)
grep-output-part = Trefferstellen(2)
grep-output-no-hit = Zeilen ohne Treffer(3)
grep-format = Ausgabeformat
grep-format-normal = Normal(4)
grep-format-per-file = Je Datei(5)
grep-format-result-only = Nur Ergebnis(6)
grep-file-only = Nur erster Treffer je Datei(7)
grep-separate-folder = Nach Ordnern anzeigen(8)
grep-base-folder = Basisordner anzeigen(9)
grep-charset = Codierung(A)
grep-charset-auto = Automatisch
grep-find = Suchen(F)
grep-replace = Ersetzen(R)
grep-browse-title = Wählen Sie den zu durchsuchenden Ordner aus
grep-real-time = Echtzeitanzeige

## Messages of Grep

grep-error-no-pattern = Geben Sie den zu ersetzenden Text ein.
grep-error-no-clipboard = Die Zwischenablage enthält keine gültigen Daten!
grep-error-quotes = Setzen Sie die Angaben in „Dateien“, „Dateien ausschließen“ und „Ordner ausschließen“ korrekt in Anführungszeichen.
grep-error-no-folder = Geben Sie den zu durchsuchenden Ordner an.
grep-error-folder = Der zu durchsuchende Ordner ist ungültig.
grep-error-wildcard = Im Ordnerteil von „Dateien“ sind keine Platzhalter erlaubt
grep-error-full-path = In „Dateien“ sind keine vollständigen Pfade erlaubt
grep-error-exclude-regex =
    Der reguläre Ausdruck in „Dateien ausschließen“ ist ungültig.
    { $pattern }
    { $reason }
grep-macro-no-key = Es wurde kein Grep-Suchmuster angegeben.
grep-macro-no-replacement = Es wurde kein Ersatztext für Grep angegeben.
grep-macro-no-file = Es wurde kein Dateityp angegeben.
grep-macro-no-folder = Es wurde kein zu durchsuchender Ordner angegeben.

## The result of Grep, which is a text in a window of its own
##
## The headings of the first lines: with the blanks at the end, each is 17 columns wide in a monospaced font. In the
## first one, two of them are the □ that the program writes before it.

grep-result-condition = Suchbedingung{"       "}
grep-result-file-search = „Dateisuche“
grep-result-replace-to = Ersetzen durch{"        "}
grep-result-paste = (Aus der Zwischenablage einfügen)
grep-result-target = Dateien{"               "}
grep-result-folder = Ordner{"                "}
grep-result-exclude-file = Dateien ausschließen{"  "}
grep-result-exclude-folder = Ordner ausschließen{"   "}
grep-result-sub-folder-yes = (Auch Unterordner durchsuchen)
grep-result-sub-folder-no = (Unterordner nicht durchsuchen)
grep-result-except-regex = (Dateiausschluss per regulärem Ausdruck)
grep-result-whole-word = (Nur ganze Wörter suchen)
grep-result-case-yes = (Groß-/Kleinschreibung beachten)
grep-result-case-no = (Groß-/Kleinschreibung ignorieren)
grep-result-regex = (Regulärer Ausdruck: { $version })
grep-result-charset-auto = (Codierung automatisch erkennen)
grep-result-charset = (Codierung: { $name })
grep-result-lines = (Trefferzeilen ausgeben)
grep-result-no-hit-lines = (Zeilen ohne Treffer ausgeben)
grep-result-first-part = (Nur die erste Trefferstelle je Zeile ausgeben)
grep-result-parts = (Nur Trefferstellen ausgeben)
grep-result-file-only = (Nur erster Treffer je Datei)
grep-result-suspended = Abgebrochen.
grep-result-count =
    { $hits ->
        [one] { $hits } Treffer wurde gefunden.
       *[other] { $hits } Treffer wurden gefunden.
    }
grep-result-replace-count =
    { $count ->
        [one] { $count } Stelle wurde ersetzt.
       *[other] { $count } Stellen wurden ersetzt.
    }
grep-result-delete-failed = Die Datei konnte nicht gelöscht werden. [{ $path }]
grep-result-replace-failed = Die Datei konnte nicht ausgetauscht werden. [{ $path }]
grep-result-write-failed = Die Datei konnte nicht geschrieben werden. [{ $path }]
grep-result-read-failed = Beim Lesen der Datei ist ein Fehler aufgetreten. [{ $path }]

## The dialog of the tag jump

tags-list-title-direct = Direkter Tag-Sprung: Liste
tags-list-keyword-label = Schlüsselwort(K)
tags-list-searching = Schlüsselwort wird gesucht...
tags-list-ignore-case = Groß-/Kleinschreibung ignorieren(F)
tags-list-partial = Teiltreffer zulassen(A)
tags-list-previous = Zurück(P)
tags-list-next = Weiter(N)
tags-list-jump = Springen(J)
tags-list-column-keyword = Schlüsselwort
tags-list-column-depth = Ebene
tags-list-column-line = Zeile
tags-list-column-kind = Art
tags-list-column-file = Dateiname
tags-list-column-note = Hinweis
tags-list-notice = (Hinweis)
tags-list-not-found = (Keine Sprungziele gefunden)

## The dialog タグファイルの作成

tags-make-title = Tag-Datei erstellen
tags-make-folder = Ordner für die Tag-Datei
tags-make-up = Nach oben(B)
tags-make-recursive = Auch Unterordner einbeziehen
tags-make-command-line = Befehlszeilenoptionen
tags-make-create = Erstellen(O)
tags-make-running = Die Tag-Datei wird erstellt.
tags-make-finished = Die Tag-Datei wurde erstellt.
tags-make-failed =
    Der Befehl zum Erstellen der Tags ist fehlgeschlagen.

    { $detail }

## Texts of MATSU Editor in the same dialogs

search-close = Schließen(X)
search-text-hint = Suchtext
search-replacement-hint = Ersatztext
search-line-hint = Zeile
search-find-name = Suchtext
search-find-history = Verlauf der Suchtexte
search-before-name = Suchen nach
search-before-history = Verlauf von „Suchen nach“
search-after-name = Ersetzen durch
search-after-history = Verlauf von „Ersetzen durch“
search-line-name = Zeilennummer
search-failed = Suche fehlgeschlagen: { $reason }
search-replace-failed = Ersetzen fehlgeschlagen: { $reason }
search-no-start-position = Es gibt noch keinen Startpunkt der Suche
search-migemo-dictionary-path = Der Pfad des Migemo-Wörterbuchs enthält Zeichen, die in der Codierung des Systems nicht darstellbar sind.
grep-key-hint = Suchtext (leer: nur Dateinamen suchen)
grep-folder-hint = Zu durchsuchende Ordner
grep-exclude-file-hint = Auszuschließende Dateien
grep-exclude-folder-hint = Auszuschließende Ordner
grep-replacement-hint = Ersatztext
grep-key-name = Suchen nach
grep-key-history = Verlauf von „Suchen nach“
grep-file-name = Dateien
grep-file-history = Verlauf von „Dateien“
grep-folder-name = Ordner
grep-folder-history = Verlauf von „Ordner“
grep-exclude-file-name = Dateien ausschließen
grep-exclude-file-history = Verlauf von „Dateien ausschließen“
grep-exclude-folder-name = Ordner ausschließen
grep-exclude-folder-history = Verlauf von „Ordner ausschließen“
grep-after-name = Ersetzen durch
grep-after-history = Verlauf von „Ersetzen durch“
grep-progress = Grep läuft  { $hits } Treffer  { $file }
grep-stop = Abbrechen
grep-no-result-window = Das Fenster für das Grep-Ergebnis konnte nicht geöffnet werden: { $reason }
grep-result-not-written = Das Grep-Ergebnis konnte nicht geschrieben werden
grep-text-changed = Der bearbeitete Text wurde während der Suche geändert. Es wurde nichts ersetzt. Führen Sie den Vorgang erneut aus.
grep-error-scanning = Das Ersetzen mit Grep ist im aktuellen Text erst möglich, wenn die sehr große Datei vollständig geladen ist.
grep-result-changed = Nicht ersetzt, weil die Datei während des Ersetzens geändert wurde. [{ $path }]
grep-result-no-temp = Nicht ersetzt, weil im Ordner keine temporäre Datei erstellt werden kann. [{ $path }]
grep-result-links = Über die anderen Hardlinks der Datei bleibt der alte Inhalt erhalten. [{ $path }]
grep-result-attributes = Erstellungszeit, benannte Datenströme und ACL konnten nicht übernommen werden. [{ $path }]
grep-result-leftover = Die temporäre Kopie { $left } konnte nicht gelöscht werden. [{ $path }]
grep-result-line-too-long = Zeile { $line } ist zu lang ({ $size } MB, höchstens { $limit } MB) und wurde nicht durchsucht. [{ $path }]
grep-result-line-too-long-kept = Zeile { $line } ist zu lang ({ $size } MB, höchstens { $limit } MB). Sie wurde weder durchsucht noch ersetzt und bleibt unverändert. [{ $path }]
grep-result-no-ranges = diese Datei kann nicht abschnittsweise gelesen werden
tags-list-title-keyword = Tag-Sprung nach Schlüsselwort
tags-list-keyword-hint = Schlüsselwort
tags-list-name = Tags
tags-list-row = { $keyword }, Zeile { $line }, { $kind }, { $file }
tags-list-row-with-note = { $keyword }, Zeile { $line }, { $kind }, { $file }, { $note }
tags-list-keyword-name = Schlüsselwort
tags-list-keyword-history = Verlauf der Schlüsselwörter
tags-make-browse = Ordner für die Tag-Datei auswählen
tags-make-stop = Abbrechen(X)
tags-make-no-ctags =
    Der Befehl zum Erstellen der Tags ist fehlgeschlagen.

    { $command } wurde nicht gefunden.

    Installieren Sie ctags (z. B. Universal Ctags) in einem Ordner, der in PATH steht, oder im selben Ordner wie MATSU Editor. ctags ist in MATSU Editor nicht enthalten.
