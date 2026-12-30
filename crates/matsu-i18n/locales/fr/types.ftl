### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and
### キーワードヘルプ, and the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and
### 正規表現キーワード are in types-color.ftl.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## The names of the pages

types-page-screen = Écran
types-page-color = Couleurs
types-page-window = Fenêtre
types-page-support = Assistance
types-page-regex = Mots-clés regex
types-page-keyhelp = Aide sur les mots-clés

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = Nom des paramètres(&N)
types-screen-type-exts = Extensions(&X)
types-screen-group-layout = Disposition
types-screen-wrap-method = Retour à la ligne(&<)
types-screen-wrap-method-none = Aucun
types-screen-wrap-method-column = À la colonne définie
types-screen-wrap-method-window = Au bord droit de la fenêtre
types-screen-max-line-ketas = Largeur des lignes(&R)
types-screen-column-space = Espace entre caractères(&C)
types-screen-column-space-after = pixels
types-screen-line-space = Espace entre lignes(&L)
types-screen-line-space-after = pixels
types-screen-tab-space = Largeur des tabulations(&T)
types-screen-tab-arrow = Symbole de tabulation(&A)
types-screen-tab-arrow-character = Caractère
types-screen-tab-arrow-short = Flèche courte
types-screen-tab-arrow-long = Flèche longue
types-screen-ins-space = Insérer des espaces(&P)
types-screen-tsv-mode-none = Normal
types-screen-tsv-mode-tsv = TSV
types-screen-tsv-mode-csv = CSV
types-screen-group-indent = Retrait
types-screen-auto-indent = Retrait automatique(&U)
types-screen-auto-indent-zenspace = Inclure les espaces pleine chasse(&Z)
types-screen-smart-indent = Retrait intelligent(&S)
types-screen-smart-indent-none = Aucun
types-screen-smart-indent-c-cpp = C/C++
types-screen-indent-chars = Autres caractères de retrait(&I)
types-screen-indent-layout = Retrait après retour à la ligne(&2)
types-screen-indent-layout-none = Aucun
types-screen-indent-layout-tx2x = tx2x
types-screen-indent-layout-line-start = Début de ligne logique
types-screen-rtrim-prev-line = Supprimer les espaces en fin de ligne avec Entrée(&E)
types-screen-group-outline = Analyse de la structure
types-screen-outline-standard = Règle standard(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-cpp = C++
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = Assembleur
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = Texte hiérarchique WZ
types-screen-outline-html = HTML
types-screen-outline-xml = XML
types-screen-outline-tex = TeX
types-screen-outline-text = Texte
types-screen-outline-file = Fichier de règles(&D)
types-screen-outline-rule-browse = (&1)...
types-screen-group-font = Police propre au type
types-screen-use-type-font = Utiliser(&G)
types-screen-type-font-button = Police(&F)...
types-screen-group-kinsoku = Règles de coupure
types-screen-word-wrap = Ne pas couper les mots ASCII(&W)
types-screen-kinsoku-ret = Laisser dépasser les sauts de ligne(&^)
types-screen-kinsoku-hide = Masquer ce qui dépasse(&-)
types-screen-kinsoku-kuto = Laisser dépasser la ponctuation(&\)
types-screen-kinsoku-head = Interdit en début de ligne(&[)
types-screen-kinsoku-tail = Interdit en fin de ligne(&])

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = Encodage par défaut
types-window-default-eol = Fin de ligne(&E)
types-window-default-bom = BOM(&B)
types-window-default-code = Encodage(&C)
types-window-code-page = CP(&P)
types-window-prior-cesu8 = Préférer CESU-8 lors de la détection automatique(&U)
types-window-group-ime = IME au démarrage (saisie du japonais)
types-window-ime-switch = État activé/désactivé(&M)
types-window-ime-switch-keep = Ne pas changer
types-window-ime-switch-on = Toujours activé
types-window-ime-switch-off = Toujours désactivé
types-window-ime-state = Mode de saisie(&D)
types-window-ime-state-default = Par défaut
types-window-ime-state-full = Pleine chasse
types-window-ime-state-hiragana = Hiragana pleine chasse
types-window-ime-state-katakana = Katakana pleine chasse
types-window-ime-state-no-conversion = Sans conversion
types-window-group-window = Fenêtre
types-window-use-doc-icon = Utiliser l'icône du document(&O)
types-window-group-line-num = Numéros de ligne
types-window-line-num-rows = Lignes affichées(&R)
types-window-line-num-lines = Lignes entières(&W)
types-window-line-num-width = Chiffres
types-window-group-line-term = Séparateur des numéros de ligne
types-window-line-term-none = Aucun(&N)
types-window-line-term-line = Trait vertical(&V)
types-window-line-term-other = Autre(&Y)
types-window-line-term-char = Demi-chasse(&S)
types-window-group-bg = Image de fond
types-window-bg-browse = ...
types-window-bg-pos = Position
types-window-bg-pos-top-left = En haut à gauche
types-window-bg-pos-top-right = En haut à droite
types-window-bg-pos-bottom-left = En bas à gauche
types-window-bg-pos-bottom-right = En bas à droite
types-window-bg-pos-center = Au centre
types-window-bg-pos-top-center = En haut au centre
types-window-bg-pos-bottom-center = En bas au centre
types-window-bg-pos-center-left = Au centre à gauche
types-window-bg-pos-center-right = Au centre à droite
types-window-bg-offset-x = Décalage X
types-window-bg-offset-y = Décalage Y
types-window-bg-repeat-x = Répétition X
types-window-bg-repeat-y = Répétition Y
types-window-bg-scroll-x = Défilement X
types-window-bg-scroll-y = Défilement Y
types-window-bg-transparency = Transparence

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = Complétion
types-support-hokan-file = Fichier de mots(&W)
types-support-hokan-file-browse = (&1)...
types-support-hokan-type-none = Aucune
types-support-hokan-lo-hi-case = Ignorer la casse(&I)
types-support-hokan-sources = Sources des suggestions :
types-support-hokan-by-file = Fichier en cours d'édition(&F)
types-support-hokan-by-keyword = Mots-clés colorés(&K)
types-support-group-ext-help = Aide externe(&L)
types-support-ext-help-browse = (&2)...
types-support-group-ext-html-help = Aide HTML externe(&P)
types-support-ext-html-help-browse = (&3)...
types-support-html-help-single = Ne pas ouvrir plusieurs visionneuses(&N)
types-support-chk-enter-at-end = Avertir à l'enregistrement si les fins de ligne sont incohérentes(&E)
types-support-group-indent-cpp = Paramètres avancés de retrait C/C++
types-support-indent-cpp-string = Ignorer les chaînes(&S)
types-support-indent-cpp-comment = Ignorer les commentaires(&C)
types-support-indent-cpp-undo = Annuler le retrait séparément de la saisie(&U)
types-support-detect-indent = Détecter le style de retrait à la lecture d'un fichier(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = Utiliser l'aide sur les mots-clés(&K)
types-keyhelp-list = Liste des fichiers de dictionnaire(&L)
types-keyhelp-list-path = Fichier de dictionnaire
types-keyhelp-list-path-edit = Fichier de dictionnaire
types-keyhelp-list-about = Description
types-keyhelp-list-about-edit = Description
types-keyhelp-import = Importer(&I)...
types-keyhelp-export = Exporter(&X)...
types-keyhelp-all-search = Rechercher aussi dans les dictionnaires suivants(&A)
types-keyhelp-key-disp = Afficher aussi le mot-clé(&W)
types-keyhelp-prefix = Rechercher la sélection en début de mot(&P)
types-keyhelp-rmenu = Menu contextuel(&R)
types-keyhelp-rmenu-none = Ne pas afficher
types-keyhelp-rmenu-top = Afficher en haut
types-keyhelp-rmenu-bottom = Afficher en bas
types-keyhelp-full = Impossible d'en ajouter d'autres.
types-keyhelp-already = Ce dictionnaire a déjà été ajouté.
types-keyhelp-import-invalid-lines =
    Une partie des données n'a pas pu être lue
    Lignes incorrectes : { $count }

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = Paramètres des mots-clés colorés
types-keyword-slot = Mots-clés colorés { $number }

## Texts of MATSU Editor

types-plugin-not-usable = (plugin inutilisable { $number })
types-plugin-not-resident = { $plugin } (doit rester résident : UseCache=1)
types-window-code-page-number = Page de codes
types-window-code-page-note = CP propose seulement les pages de codes pour lesquelles MATSU Editor a une table de conversion. Les pages de codes OEM comme 437 ou 850, et celles sans table comme ISO-2022-KR, ne peuvent pas être choisies. Le résultat est ainsi le même sur tous les systèmes, sans utiliser les fonctions de conversion de Windows.
types-window-ime-note = Indisponible sur ce système : une application ne peut pas y activer ou désactiver l'IME ni choisir son mode de saisie. (Seul IMM32 de Windows permet à une application de piloter l'IME.)
types-window-doc-icon-note = Indisponible sur ce système : l'icône d'une fenêtre ne peut pas y changer selon le document. (Les icônes des onglets dépendent de « Afficher les icônes » dans la page « Barre d'onglets ».)
types-keyhelp-list-use = Utiliser
types-keyhelp-list-use-edit = Utiliser (○/×)
types-screen-outline-rule-title = Sélectionner le fichier de règles d'analyse de la structure
types-window-bg-title = Sélectionner l'image de fond
types-support-hokan-file-title = Sélectionner le fichier de mots
types-support-ext-help-title = Sélectionner le fichier d'aide externe
types-support-ext-html-help-title = Sélectionner le fichier d'aide HTML externe
types-keyhelp-import-title = Importer l'aide sur les mots-clés
types-keyhelp-import-choose = Importer
types-screen-tab-view-string-name = Caractères du symbole de tabulation
types-screen-tsv-mode-name = Mode TSV
types-screen-outline-name = Type de règle standard
types-screen-outline-rule-file-name = Fichier de règles
types-screen-outline-rule-browse-name = Parcourir pour choisir le fichier de règles
types-screen-kinsoku-kuto-chars-name = Ponctuation qui peut dépasser
types-screen-kinsoku-head-chars-name = Caractères interdits en début de ligne
types-screen-kinsoku-tail-chars-name = Caractères interdits en fin de ligne
types-window-bg-path-name = Fichier de l'image de fond
types-window-bg-browse-name = Parcourir pour choisir le fichier de l'image de fond
types-support-hokan-file-browse-name = Parcourir pour choisir le fichier de mots
types-support-hokan-type-name = Type de complétion
types-support-ext-help-name = Aide externe
types-support-ext-help-browse-name = Parcourir pour choisir le fichier d'aide externe
types-support-ext-html-help-name = Aide HTML externe
types-support-ext-html-help-browse-name = Parcourir pour choisir le fichier d'aide HTML externe
types-keyword-slot-name = Mots-clés colorés { $number } : { $set }
types-keyword-none = Aucun
