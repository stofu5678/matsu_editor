### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示,
### ファイル内容比較, 履歴とお気に入りの管理 and ファイルツリー設定.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## アウトライン解析: the pane

outline-button-settings = Einstellungen(S)
outline-button-copy = Kopieren(C)
outline-check-ignore-blank = Leere Zeilen ignorieren(B)
outline-button-update = Aktualisieren
outline-button-close = Schließen
outline-sort = Sortierung
outline-sort-default = Standard
outline-sort-default-desc = Standard (absteigend)
outline-sort-alphabetical = Alphabetisch
outline-sort-alphabetical-desc = Alphabetisch (absteigend)
outline-column-line = Z
outline-column-column = Sp
outline-column-text = Text
outline-column-function = Funktionsname

## アウトライン解析: the messages

outline-next-not-found = Abwärts (↓) wurde keine Funktion gefunden.
outline-prev-not-found = Aufwärts (↑) wurde keine Funktion gefunden.
outline-rule-regex-error =
    Die Regex-Regel
    { $rule }
    hat einen Fehler verursacht.
    { $reason }

## アウトライン解析: the titles

outline-title-c = C: Funktionsliste
outline-title-cpp = C++: Methodenbaum
outline-title-java = Java: Methodenbaum
outline-title-perl = Perl: Funktionsliste
outline-title-visual-basic = Visual Basic: Gliederung
outline-title-text = Text: Themenbaum
outline-title-wztxt = WZ-Hierarchietext
outline-title-python = Python: Methodenbaum
outline-title-plsql = PL/SQL: Funktionsliste
outline-title-cobol = COBOL: Gliederung
outline-title-asm = Assembler: Gliederung
outline-title-bookmark = Lesezeichen
outline-title-rule-file = Regeldatei
outline-title-erlang = Erlang: Funktionsliste

## アウトライン解析: the words in the names of the items

outline-name-def-pos = (Definitionsstelle)
outline-name-unnamed = (unbenannt)
outline-name-undefined = (Name nicht festgelegt)
outline-name-python-class = (Klasse)
outline-name-no-title = (Ohne Titel)
outline-append-declare = {"\u00A0"}(Deklaration)
outline-append-class = (Klasse)
outline-append-struct = (Struktur)
outline-append-enum = (Enumeration)
outline-append-union = (Union)
outline-append-namespace = (Namensraum)
outline-append-interface = (Schnittstelle)
outline-append-global = Global

## アウトライン解析: the remarks

outline-remark-declaration = Deklaration
outline-remark-function-declaration = Funktionsdeklaration
outline-remark-procedure-declaration = Prozedurdeklaration
outline-remark-function = Funktion
outline-remark-procedure = Prozedur
outline-remark-package-specification = ■Paketspezifikation
outline-remark-package-body = ■Paketrumpf
outline-remark-label = Label
outline-vb-remark = { $kind } ({ $access })
outline-vb-function = Funktion
outline-vb-function-declaration = Funktionsdeklaration
outline-vb-procedure = Prozedur
outline-vb-procedure-declaration = Prozedurdeklaration
outline-vb-property-get = Property Get
outline-vb-property-get-declaration = Property Get, Deklaration
outline-vb-property-let = Property Let
outline-vb-property-let-declaration = Property Let, Deklaration
outline-vb-property-set = Property Set
outline-vb-property-set-declaration = Property Set, Deklaration
outline-vb-constant = Konstante
outline-vb-constant-declaration = Konstantendeklaration
outline-vb-enum = Aufzählungstyp
outline-vb-enum-declaration = Aufzählungstyp, Deklaration
outline-vb-type = Benutzerdefinierter Typ
outline-vb-type-declaration = Benutzerdefinierter Typ, Deklaration
outline-vb-event = Ereignis
outline-vb-event-declaration = Ereignisdeklaration
outline-vb-private = Private
outline-vb-private-static = Private Static
outline-vb-friend = Friend
outline-vb-friend-static = Friend Static
outline-vb-public = Public
outline-vb-public-static = Public Static

## DIFF差分表示: the dialog

diff-title = DIFF-Vergleich
diff-own-file = Bearbeitete Datei: { $file }
diff-compare-with = Vergleichsdatei
diff-external-file = Externe Datei
diff-other-window = Andere geöffnete Datei
diff-button-browse = Durchsuchen(R)...
diff-check-case = Groß-/Kleinschreibung ignorieren(C)
diff-check-space = Leerraum ignorieren(W)
diff-check-space-change = Änderungen am Leerraum ignorieren(B)
diff-check-blank-lines = Leere Zeilen ignorieren(L)
diff-check-tab-space = Tabulatoren in Leerzeichen umwandeln(T)
diff-own-is = Die bearbeitete Datei ist...
diff-radio-new = Die neue Datei(N)
diff-radio-old = Die alte Datei(D)
diff-jump = Beim Springen zum nächsten (vorherigen) Unterschied
diff-check-notify = Meldung anzeigen, wenn nichts gefunden wird(M)
diff-check-wrap = Am Anfang (Ende) weitersuchen(Z)
diff-check-notify-none = Meldung anzeigen, wenn es keine Unterschiede gibt

## DIFF差分表示: the messages

diff-failed =
    Der DIFF-Befehl ist fehlgeschlagen.

    { $reason }
diff-file-not-found =
    Der DIFF-Befehl ist fehlgeschlagen.

    Die Vergleichsdatei wurde nicht gefunden.
diff-binary-file = Die Datei, die mit DIFF verglichen werden sollte, ist eine Binärdatei.
diff-no-difference = DIFF hat keine Unterschiede gefunden.
diff-next-not-found = Abwärts (↓) wurde kein Unterschied gefunden.
diff-prev-not-found = Aufwärts (↑) wurde kein Unterschied gefunden.

## ファイル内容比較

diff-compare-title = Dateien vergleichen
diff-compare-list = Vergleichsdatei
diff-compare-check-tile = Nebeneinander anzeigen(T)
diff-compare-no-difference = Es wurden keine Unterschiede gefunden.
diff-compare-found-difference = Es wurden Unterschiede gefunden.

## 履歴とお気に入りの管理: the dialog

history-title = Verlauf und Favoriten verwalten
history-tab-files = Dateien
history-tab-folders = Ordner
history-tab-except = Ausgeschlossene Dateien/Ordner
history-tab-search = Suchtexte
history-tab-replace = Ersatztexte
history-tab-grep-file = GREP-Dateien
history-tab-grep-folder = GREP-Ordner
history-tab-command = Befehle
history-tab-cur-dir = Arbeitsverzeichnisse
history-column-favorite = Favorit
history-hidden = (ausgeblendet)
history-button-add = Hinzufügen(I)
history-delete = Löschen:
history-button-all = Alle(A)
history-button-non-favorites = Alle außer Favoriten(F)
history-button-missing = Nicht vorhandene(N)
history-button-selected = Ausgewählte(D)
history-button-close = Schließen(C)
history-menu-edit = Bearbeiten
history-menu-add = Neu hinzufügen
history-menu-add-except = Zur Ausschlussliste hinzufügen
history-menu-delete-all = Alle löschen
history-menu-delete-non-favorites = Alle außer Favoriten löschen
history-menu-delete-missing = Nicht vorhandene Einträge löschen
history-menu-delete-selected = Ausgewählte Einträge löschen
history-add-title = Hinzufügen
history-add-message = Geben Sie den Text ein, der hinzugefügt werden soll.
history-edit-title = Bearbeiten
history-edit-message = Bearbeiten Sie den Text.

## 履歴とお気に入りの管理: the messages

history-confirm-all-files =
    Der Verlauf der zuletzt verwendeten Dateien wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-all-folders =
    Der Verlauf der zuletzt verwendeten Ordner wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-all-except =
    Der Verlauf der ausgeschlossenen Dateien und Ordner wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-all-search =
    Der Verlauf der letzten Suchtexte wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-all-replace =
    Der Verlauf der letzten Ersatztexte wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-all-grep-file =
    Der Verlauf der zuletzt verwendeten GREP-Dateien wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-all-grep-folder =
    Der Verlauf der zuletzt verwendeten GREP-Ordner wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-all-command =
    Der Verlauf der zuletzt verwendeten Befehle wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-all-cur-dir =
    Der Verlauf der zuletzt verwendeten Arbeitsverzeichnisse wird gelöscht.
    Möchten Sie fortfahren?
    {""}
history-confirm-non-favorites-files =
    Der Verlauf der zuletzt verwendeten Dateien wird bis auf die Favoriten gelöscht.
    Möchten Sie fortfahren?
history-confirm-non-favorites-folders =
    Der Verlauf der zuletzt verwendeten Ordner wird bis auf die Favoriten gelöscht.
    Möchten Sie fortfahren?
history-confirm-missing-files =
    Nicht vorhandene Pfade werden aus dem Verlauf der zuletzt verwendeten Dateien gelöscht.
    Möchten Sie fortfahren?
history-confirm-missing-folders =
    Nicht vorhandene Pfade werden aus dem Verlauf der zuletzt verwendeten Ordner gelöscht.
    Möchten Sie fortfahren?
history-confirm-missing-grep-folder =
    Nicht vorhandene Pfade werden aus dem Verlauf der zuletzt verwendeten GREP-Ordner gelöscht.
    Möchten Sie fortfahren?
history-confirm-missing-cur-dir =
    Nicht vorhandene Pfade werden aus dem Verlauf der zuletzt verwendeten Arbeitsverzeichnisse gelöscht.
    Möchten Sie fortfahren?
history-refreshed = Der Verlauf ({ $lists }) wurde aktualisiert. Die noch nicht übernommenen Änderungen wurden verworfen und die Liste wurde neu angezeigt.
history-separator = {", "}
history-except-full = Die Ausschlussliste ist voll. Hinzufügen nicht möglich.
history-code-change-question =
    { $path }

    Diese Datei soll in der Codierung { $new } geöffnet werden, wurde beim letzten Mal aber in der Codierung { $old } geöffnet.
    Möchten Sie dieselbe Codierung wie beim letzten Mal verwenden?

    • [Ja(Y)] = { $old }
    • [Nein(N)] = { $new }
    {""}

## ファイルツリー設定: the dialog

filetree-title = Dateibaum-Einstellungen
filetree-from-common = Quelle: Allgemeine Einstellungen
filetree-from-common-file = Quelle: Allgemeine Einstellungen + Datei
filetree-from-type = Quelle: Dateityp-Einstellungen
filetree-from-type-file = Quelle: Dateityp-Einstellungen + Datei
filetree-from-file = Quelle: { $path }
filetree-check-load-ini = Einstellungen jedes Ordners laden(&I)
filetree-default-ini = Name der Standard-INI-Datei(&J)
filetree-button-load = Laden(&V)
filetree-group-kind = Art
filetree-radio-file = Datei(&F)
filetree-radio-folder = Ordner(&2)
filetree-path = Pfad(&T)
filetree-label = Bezeichnung(&E)
filetree-file = Datei(&K)
filetree-group-hide = Nach Attribut ausblenden
filetree-check-hidden = Versteckte Dateien(&W)
filetree-check-read-only = Schreibgeschützt(&Z)
filetree-check-system = Systemdateien(&S)
filetree-button-delete = Löschen(&4)
filetree-button-insert-above = Davor⇒(&Q)
filetree-button-insert-below = Danach⇒(&A)
filetree-button-update = Ändern(&P)
filetree-button-add-files = Dateien einfügen(&C)...
filetree-button-replace = Pfade ersetzen(&N)...
filetree-button-import = Importieren(&M)
filetree-button-export = Exportieren(&Y)
filetree-button-cancel = Abbrechen(&X)
filetree-button-help = Hilfe(&H)
filetree-menu-root = INI-Stammordner(I)
filetree-menu-documents = Eigene Dokumente(Y)
filetree-menu-music = Eigene Musik(M)
filetree-menu-videos = Eigene Videos(V)
filetree-menu-desktop = Desktop(D)
filetree-menu-data = matsu-Daten(A)
filetree-current-folder = <Aktueller Ordner>

## ファイルツリー設定: the messages

filetree-delete-question =
    Der ausgewählte Eintrag wird mit allen untergeordneten Einträgen gelöscht.
    Möchten Sie fortfahren?
filetree-replace-title = Geben Sie einen Text ein.
filetree-replace-from = Geben Sie den zu ersetzenden Pfad ein
filetree-replace-to = Geben Sie den Ersatztext ein

## Texts of MATSU Editor

outline-pane-name = Gliederung
outline-remember-name = Position und Größe merken
outline-column-remark-name = Hinweis
outline-row-name = Zeile { $line }, Spalte { $column }: { $text }
outline-analyzing = Wird analysiert...
outline-huge-file = Die Gliederung ist nicht verfügbar, weil die Datei sehr groß ist
outline-plugin-unavailable = Das Plugin dieser Gliederung ist zurzeit nicht verfügbar (deaktiviert oder nicht in der Liste)
outline-no-settings-folder = Der Speicherort der Einstellungsdatei ist unbekannt
outline-unify-question =
    Die Andockposition dieses Fensters wird in die allgemeinen Einstellungen und in alle Dateityp-Einstellungen kopiert und so vereinheitlicht.
    (Auch die anderen geöffneten Fenster werden angepasst.)
    {""}
diff-still-scanning =
    { $what ->
        [own-window] Der Text dieses Fensters
        [other-window] Der Vergleichstext
       *[other-file] Die Vergleichsdatei
    } wird noch auf Zeilenwechsel untersucht, daher ist DIFF nicht möglich. Versuchen Sie es nach Abschluss der Untersuchung erneut.
diff-too-big =
    { $what ->
        [own-window] Der Text dieses Fensters
        [other-window] Der Vergleichstext
       *[other-file] Die Vergleichsdatei
    } ist zu groß ({ $size } MB, höchstens { $limit } MB), daher ist DIFF nicht möglich. Für den Vergleich müssen beide Texte vollständig in den Arbeitsspeicher geladen werden.
diff-text-changed = Das Dokument wurde während des DIFF-Vergleichs geändert. Die Unterschiede werden daher nicht angezeigt
diff-compare-own-file = Quelldatei: { $file }
diff-compare-list-name = Vergleichsdatei
diff-compare-scanning = Der Text eines Fensters wird noch auf Zeilenwechsel untersucht, daher ist kein Vergleich möglich. Versuchen Sie es nach Abschluss der Untersuchung erneut.
diff-compare-failed = Vergleich fehlgeschlagen: { $reason }
history-tabs-name = Anzuzeigender Verlauf
history-list-name = Liste
history-favorite-name = Favorit: { $text }
history-button-add-except = Zur Ausschlussliste hinzufügen(X)
filetree-default-ini-browse-name = Standard-Einstellungsdatei auswählen
filetree-path-browse-name = Pfad auswählen
filetree-path-menu-name = In den Pfad einfügen
filetree-browse-title = Wählen Sie den zu durchsuchenden Ordner aus
filetree-cannot-write =
    In die Einstellungsdatei konnte nicht geschrieben werden.

    { $path }
filetree-too-many = Es gab mehr als { $max } Einträge. Die übrigen wurden ausgelassen
