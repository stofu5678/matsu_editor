### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and
### キーワードヘルプ, and the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and
### 正規表現キーワード are in types-color.ftl.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no German. All the texts were written for MATSU Editor (docs/translation/de.md).

## The names of the pages

types-page-screen = Anzeige
types-page-color = Farben
types-page-window = Fenster
types-page-support = Unterstützung
types-page-regex = Regex-Schlüsselwörter
types-page-keyhelp = Schlüsselwort-Hilfe

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = Name der Einstellungen(&N)
types-screen-type-exts = Dateiendungen(&X)
types-screen-group-layout = Layout
types-screen-wrap-method = Art des Umbruchs(&<)
types-screen-wrap-method-none = Nicht umbrechen
types-screen-wrap-method-column = An fester Spalte umbrechen
types-screen-wrap-method-window = Am rechten Fensterrand umbrechen
types-screen-max-line-ketas = Umbruchbreite(&R)
types-screen-column-space = Zeichenabstand(&C)
types-screen-column-space-after = Pixel
types-screen-line-space = Zeilenabstand(&L)
types-screen-line-space-after = Pixel
types-screen-tab-space = Tabulatorbreite(&T)
types-screen-tab-arrow = Tabulatorsymbol(&A)
types-screen-tab-arrow-character = Zeichen
types-screen-tab-arrow-short = Kurzer Pfeil
types-screen-tab-arrow-long = Langer Pfeil
types-screen-ins-space = Leerzeichen einfügen(&P)
types-screen-tsv-mode-none = Normal
types-screen-tsv-mode-tsv = TSV
types-screen-tsv-mode-csv = CSV
types-screen-group-indent = Einzug
types-screen-auto-indent = Automatischer Einzug(&U)
types-screen-auto-indent-zenspace = Auch vollbreite Leerzeichen(&Z)
types-screen-smart-indent = Intelligenter Einzug(&S)
types-screen-smart-indent-none = Keiner
types-screen-smart-indent-c-cpp = C/C++
types-screen-indent-chars = Weitere Einzugszeichen(&I)
types-screen-indent-layout = Einzug umbrochener Zeilen(&2)
types-screen-indent-layout-none = Keiner
types-screen-indent-layout-tx2x = tx2x
types-screen-indent-layout-line-start = Anfang der logischen Zeile
types-screen-rtrim-prev-line = Leerraum am Zeilenende bei Zeilenwechsel löschen(&E)
types-screen-group-outline = Art der Gliederung
types-screen-outline-standard = Standardregeln(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-cpp = C++
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = Assembler
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = WZ-Hierarchietext
types-screen-outline-html = HTML
types-screen-outline-xml = XML
types-screen-outline-tex = TeX
types-screen-outline-text = Text
types-screen-outline-file = Regeldatei(&D)
types-screen-outline-rule-browse = (&1)...
types-screen-group-font = Schriftart für diesen Typ
types-screen-use-type-font = Verwenden(&G)
types-screen-type-font-button = Schriftart(&F)...
types-screen-group-kinsoku = Umbruchregeln
types-screen-word-wrap = Englische Wörter nicht trennen(&W)
types-screen-kinsoku-ret = Zeilenwechsel überhängen lassen(&^)
types-screen-kinsoku-hide = Überhängende Zeichen ausblenden(&-)
types-screen-kinsoku-kuto = Satzzeichen überhängen lassen(&\)
types-screen-kinsoku-head = Nicht am Zeilenanfang(&[)
types-screen-kinsoku-tail = Nicht am Zeilenende(&])

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = Standardcodierung
types-window-default-eol = Zeilenende(&E)
types-window-default-bom = BOM(&B)
types-window-default-code = Codierung(&C)
types-window-code-page = CP(&P)
types-window-prior-cesu8 = CESU-8 bei automatischer Erkennung bevorzugen(&U)
types-window-group-ime = IME beim Start (japanische Eingabe)
types-window-ime-switch = Ein/Aus(&M)
types-window-ime-switch-keep = Unverändert
types-window-ime-switch-on = Immer ein
types-window-ime-switch-off = Immer aus
types-window-ime-state = Eingabemodus(&D)
types-window-ime-state-default = Standard
types-window-ime-state-full = Vollbreit
types-window-ime-state-hiragana = Vollbreite Hiragana
types-window-ime-state-katakana = Vollbreite Katakana
types-window-ime-state-no-conversion = Keine Konvertierung
types-window-group-window = Fenster
types-window-use-doc-icon = Dokumentsymbol verwenden(&O)
types-window-group-line-num = Anzeige der Zeilennummern
types-window-line-num-rows = Anzeigezeilen(&R)
types-window-line-num-lines = Ganze Zeilen(&W)
types-window-line-num-width = Stellen
types-window-group-line-term = Trennzeichen der Zeilennummern
types-window-line-term-none = Keines(&N)
types-window-line-term-line = Senkrechte Linie(&V)
types-window-line-term-other = Anderes(&Y)
types-window-line-term-char = Halbbreit(&S)
types-window-group-bg = Hintergrundbild
types-window-bg-browse = ...
types-window-bg-pos = Position
types-window-bg-pos-top-left = Oben links
types-window-bg-pos-top-right = Oben rechts
types-window-bg-pos-bottom-left = Unten links
types-window-bg-pos-bottom-right = Unten rechts
types-window-bg-pos-center = Mitte
types-window-bg-pos-top-center = Oben Mitte
types-window-bg-pos-bottom-center = Unten Mitte
types-window-bg-pos-center-left = Mitte links
types-window-bg-pos-center-right = Mitte rechts
types-window-bg-offset-x = Offset X
types-window-bg-offset-y = Offset Y
types-window-bg-repeat-x = Horizontal wiederholen
types-window-bg-repeat-y = Vertikal wiederholen
types-window-bg-scroll-x = Horizontal scrollen
types-window-bg-scroll-y = Vertikal scrollen
types-window-bg-transparency = Transparenz

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = Vervollständigung
types-support-hokan-file = Wortliste(&W)
types-support-hokan-file-browse = (&1)...
types-support-hokan-type-none = Keine
types-support-hokan-lo-hi-case = Groß-/Kleinschreibung ignorieren(&I)
types-support-hokan-sources = Quellen der Vorschläge:
types-support-hokan-by-file = Bearbeitete Datei(&F)
types-support-hokan-by-keyword = Schlüsselwörter(&K)
types-support-group-ext-help = Einstellungen der externen Hilfe(&L)
types-support-ext-help-browse = (&2)...
types-support-group-ext-html-help = Einstellungen der externen HTML-Hilfe(&P)
types-support-ext-html-help-browse = (&3)...
types-support-html-help-single = Nicht mehrere Hilfefenster öffnen(&N)
types-support-chk-enter-at-end = Beim Speichern vor uneinheitlichen Zeilenenden warnen(&E)
types-support-group-indent-cpp = Erweiterte Einzugseinstellungen für C/C++
types-support-indent-cpp-string = Zeichenfolgen ignorieren(&S)
types-support-indent-cpp-comment = Kommentare ignorieren(&C)
types-support-indent-cpp-undo = Einzug getrennt von der Eingabe rückgängig machen(&U)
types-support-detect-indent = Einzugsstil beim Laden der Datei erkennen(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = Schlüsselwort-Hilfe verwenden(&K)
types-keyhelp-list = Liste der Wörterbuchdateien(&L)
types-keyhelp-list-path = Wörterbuchdatei
types-keyhelp-list-path-edit = Wörterbuchdatei
types-keyhelp-list-about = Beschreibung
types-keyhelp-list-about-edit = Beschreibung
types-keyhelp-import = Importieren(&I)...
types-keyhelp-export = Exportieren(&X)...
types-keyhelp-all-search = Nach Treffer auch weitere Wörterbücher durchsuchen(&A)
types-keyhelp-key-disp = Auch das Schlüsselwort anzeigen(&W)
types-keyhelp-prefix = Auswahl als Wortanfang suchen(&P)
types-keyhelp-rmenu = Kontextmenü(&R)
types-keyhelp-rmenu-none = Nicht anzeigen
types-keyhelp-rmenu-top = Am Anfang anzeigen
types-keyhelp-rmenu-bottom = Am Ende anzeigen
types-keyhelp-full = Es können keine weiteren Wörterbücher hinzugefügt werden.
types-keyhelp-already = Dieses Wörterbuch ist bereits in der Liste.
types-keyhelp-import-invalid-lines =
    Einige Daten konnten nicht gelesen werden
    Ungültige Zeilen: { $count }

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = Schlüsselwörter einstellen
types-keyword-slot = Schlüsselwörter { $number }

## Texts of MATSU Editor

types-plugin-not-usable = (nicht verfügbares Plugin { $number })
types-plugin-not-resident = { $plugin } (muss resident sein: UseCache=1)
types-window-code-page-number = Codepage
types-window-code-page-note = Unter CP stehen nur Codepages zur Auswahl, für die MATSU Editor eine Tabelle hat. OEM-Codepages wie 437 und 850 und solche ohne Tabelle, etwa ISO-2022-KR, können nicht ausgewählt werden. So liefert MATSU Editor auf jedem Betriebssystem dasselbe Ergebnis, ohne die Konvertierungsfunktionen von Windows zu verwenden.
types-window-ime-note = Auf diesem Betriebssystem nicht verfügbar, weil eine Anwendung den IME hier nicht ein- oder ausschalten und den Eingabemodus nicht festlegen kann. (Nur mit IMM32 von Windows kann eine Anwendung den IME steuern.)
types-window-doc-icon-note = Auf diesem Betriebssystem nicht verfügbar, weil das Fenstersymbol hier nicht für jedes Dokument geändert werden kann. (Die Symbole der Tabs stellen Sie mit „Symbole anzeigen“ auf der Seite „Tab-Leiste“ ein.)
types-keyhelp-list-use = Aktiv
types-keyhelp-list-use-edit = Aktiv(○/×)
types-screen-outline-rule-title = Regeldatei für die Gliederung auswählen
types-window-bg-title = Hintergrundbilddatei auswählen
types-support-hokan-file-title = Wortliste auswählen
types-support-ext-help-title = Externe Hilfedatei auswählen
types-support-ext-html-help-title = Externe HTML-Hilfedatei auswählen
types-keyhelp-import-title = Schlüsselwort-Hilfe importieren
types-keyhelp-import-choose = Importieren
types-screen-tab-view-string-name = Zeichen für die Anzeige von Tabulatoren
types-screen-tsv-mode-name = TSV-Modus
types-screen-outline-name = Standardregel
types-screen-outline-rule-file-name = Regeldatei
types-screen-outline-rule-browse-name = Regeldatei auswählen
types-screen-kinsoku-kuto-chars-name = Satzzeichen, die überhängen
types-screen-kinsoku-head-chars-name = Zeichen, die nicht am Zeilenanfang stehen dürfen
types-screen-kinsoku-tail-chars-name = Zeichen, die nicht am Zeilenende stehen dürfen
types-window-bg-path-name = Hintergrundbilddatei
types-window-bg-browse-name = Hintergrundbilddatei auswählen
types-support-hokan-file-browse-name = Wortliste auswählen
types-support-hokan-type-name = Art der Vervollständigung
types-support-ext-help-name = Einstellungen der externen Hilfe
types-support-ext-help-browse-name = Externe Hilfedatei auswählen
types-support-ext-html-help-name = Einstellungen der externen HTML-Hilfe
types-support-ext-html-help-browse-name = Externe HTML-Hilfedatei auswählen
types-keyword-slot-name = Schlüsselwörter { $number }: { $set }
types-keyword-none = Keine
