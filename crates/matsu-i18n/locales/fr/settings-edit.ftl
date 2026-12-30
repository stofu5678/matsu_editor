### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索,
### キー割り当て, 強調キーワード, 支援.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = Copie
settings-edit-add-crlf-when-copy = Copier avec un saut de ligne à chaque retour à la ligne(&C)
settings-edit-copy-and-disable-selection = Annuler la sélection après la copie(&R)
settings-edit-enable-no-select-copy = Permettre de copier sans sélection(&E)
settings-edit-enable-line-mode-paste = Permettre le collage en mode ligne(&L)
settings-edit-convert-eol-paste = Convertir les fins de ligne au collage(&P)
settings-edit-group-drag-drop = Glisser-déposer
settings-edit-use-ole-drag-drop = Édition par glisser-déposer(&D)
settings-edit-use-ole-drop-source = Permettre de faire glisser du texte depuis cette fenêtre(&S)
settings-edit-group-overwrite = Mode refrappe
settings-edit-not-overwrite-crlf = Ne pas écraser les fins de ligne(&N)
settings-edit-overwrite-fix-mode = Compléter par des espaces selon la largeur des caractères(&F)
settings-edit-overwrite-box-delete = La saisie rectangulaire supprime la sélection(&G)
settings-edit-group-clickable-url = URL cliquables
settings-edit-select-clicked-url = Un clic sélectionne l'URL(&U)
settings-edit-group-open-dialog-dir = Dossier initial des boîtes de dialogue de fichiers
settings-edit-open-dialog-dir-current = Dossier actuel(&U)
settings-edit-open-dialog-dir-recent = Dossier récent(&M)
settings-edit-open-dialog-dir-selected = Dossier indiqué(&F)
settings-edit-open-dialog-sel-dir-browse = ...
settings-edit-open-dialog-sel-dir-title = Sélectionner le dossier initial des boîtes de dialogue de fichiers
settings-edit-vista-style-file-dialog = Boîtes de dialogue de fichiers de style Vista(&I)
settings-edit-group-other = Autres
settings-edit-enable-ext-eol = Activer les fins de ligne NEL, PS et LS(&O)
settings-edit-box-select-lock = Verrouiller la sélection lors des déplacements en sélection rectangulaire(&B)

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = Verrouillage des fichiers
settings-file-share-mode = Verrouillage(&H)
settings-file-share-mode-none = Aucun
settings-file-share-mode-deny-write = Interdire l'écriture
settings-file-share-mode-deny-read-write = Interdire la lecture et l'écriture
settings-file-check-file-time-stamp = Surveiller les changements(&W)
settings-file-autoload-delay = Délai de rechargement auto(&A)
settings-file-uneditable-if-unwritable = Interdire la modification si l'écriture est interdite(&N)
settings-file-group-save = Enregistrement des fichiers
settings-file-enable-unmodified-overwrite = Enregistrer même sans modification(&S)
settings-file-auto-save = Enregistrer automatiquement(&U)
settings-file-auto-save-interval-before = Toutes les(&I)
settings-file-auto-save-interval-after = min
settings-file-group-no-filter-save = Liste de fichiers de « Enregistrer sous » avec le type [Défini par l'utilisateur]
settings-file-no-filter-save-new = Afficher tous les fichiers pour un nouveau document(&O)
settings-file-no-filter-save-file = Afficher tous les fichiers pour un fichier existant(&F)
settings-file-group-open = Ouverture des fichiers
settings-file-drop-file-and-close = Déposer un fichier équivaut à « Fermer et ouvrir »(&L)
settings-file-drop-file-and-close-note = ← Note : un seul fichier déposé est pris en compte
settings-file-drop-file-num-max-before = Déposer au plus(&M)
settings-file-drop-file-num-max-after = fichiers à la fois
settings-file-restore-cur-position = Rétablir la position du curseur à l'ouverture(&C)
settings-file-restore-bookmarks = Rétablir les signets à l'ouverture(&B)
settings-file-auto-mime-decode = Décoder les en-têtes encodés en MIME à l'ouverture(&D)
settings-file-query-if-code-change = Demander confirmation si l'encodage diffère de celui de la dernière fois(&Q)
settings-file-alert-if-file-not-exist = Avertir si le fichier à ouvrir n'existe pas(&E)
settings-file-alert-if-large-file = Avertir si le fichier à ouvrir est volumineux(&T)
settings-file-alert-file-size-after = Mo ou plus

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = Abréger les chemins longs(&L)
settings-file-name-short-path-max-width = Caractères(&N)
settings-file-name-group-list = Affichage simplifié des noms de fichiers(&I)
settings-file-name-list-from-title = Avant remplacement
settings-file-name-list-to-title = Après remplacement
settings-file-name-list-from = Remplacer(&F)
settings-file-name-list-to = Par(&R)
settings-file-name-list-full = Impossible d'en ajouter d'autres.

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = Création des sauvegardes
settings-backup-on = Créer une sauvegarde à l'enregistrement(&K)
settings-backup-advanced = Paramètres détaillés(&A)
settings-backup-type-bak = Extension remplacée par .bak (1 seule version)(&B)
settings-backup-type-numbered = Extension remplacée par un numéro (.b00 à .b98)(&G)
settings-backup-retain-ext = Conserver l'extension d'origine(&R)
settings-backup-generations = Nombre de versions conservées (1-99)(&N)
settings-backup-type-date = Date et heure de l'enregistrement ajoutées au nom du fichier(&E)
settings-backup-type-previous-date = Date et heure de l'enregistrement précédent ajoutées au nom du fichier(&U)
settings-backup-year = An(&Y)
settings-backup-month = Mois(&M)
settings-backup-day = Jour(&D)
settings-backup-hour = H(&H)
settings-backup-min = Min(&I)
settings-backup-sec = S(&S)
settings-backup-advanced-help =
    Paramètres détaillés
    $x : nom du dossier x niveaux au-dessus (0-9)
    {"*"} : extension
    %Y/%m/%d : année, mois, jour ; %y : année sur 2 chiffres
    %H:%M:%S : heures, minutes, secondes
    %% : symbole '%'
settings-backup-advanced-type-now = Utiliser la date et l'heure de l'enregistrement
settings-backup-advanced-type-previous = Utiliser la date et l'heure de la modification précédente du fichier
settings-backup-folder-on = Créer dans le dossier indiqué(&P)
settings-backup-folder-removable = Supports amovibles seulement(&L)
settings-backup-folder = Nom du dossier(&F)
settings-backup-folder-browse = &...
settings-backup-dust-box = Mettre les sauvegardes dans la corbeille(&X)
settings-backup-dialog = Confirmer avant la création(&V)

## 書式 (the dialog IDD_PROP_FORMAT)

settings-format-group-date = Format de la date
settings-format-date-standard = Standard(&S)
settings-format-date-custom = Personnalisé(&C)
settings-format-date = &D :
settings-format-group-time = Format de l'heure
settings-format-time-standard = Standard(&N)
settings-format-time-custom = Personnalisé(&U)
settings-format-time = &T :
settings-format-group-heading-marks = Marques de titre(&R)
settings-format-group-quote-string = Signe de citation(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = Recherche / remplacement / Grep
settings-search-caret-text-for-search = Utiliser le texte sous le curseur comme texte de recherche par défaut(&C)
settings-search-inherit-key-other-view = Suivant/précédent : reprendre les critères modifiés dans les autres vues(&I)
settings-search-regexp-lib = Bibliothèque d'expressions régulières(&L)
settings-search-group-grep = Grep
settings-search-grep-exit-confirm = Demander s'il faut enregistrer en mode Grep(&V)
settings-search-grep-real-time = Afficher en temps réel(&R)
settings-search-group-grep-tag-jump = Saut de tag depuis le résultat de Grep
settings-search-gtjw-return = Saut de tag avec Entrée(&E)
settings-search-gtjw-ldblclk = Saut de tag par double-clic(&W)
settings-search-group-tag-jump = Saut de tag
settings-search-tag-jump-mode = Recherche dans les fichiers de tags(&T) :
settings-search-tag-jump-mode-keyword = Recherche par mot-clé dans les fichiers de tags(&K) :
settings-search-tag-jump-mode-first = Ne pas chercher dans le fichier suivant
settings-search-tag-jump-mode-hit = En cas de résultat, ne pas chercher dans le fichier suivant
settings-search-tag-jump-mode-exact = En cas de correspondance exacte, ne pas chercher dans le fichier suivant
settings-search-tag-jump-mode-all = Chercher dans le fichier suivant

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = Catégorie(&K)
settings-keys-functions = Fonction(&F)
settings-keys-assigned = Touches attribuées à la fonction(&G)
settings-keys-shift = Maj(&S)
settings-keys-ctrl = Ctrl(&C)
settings-keys-alt = Alt(&L)
settings-keys-assign = Attribuer(&B)
settings-keys-release = Libérer(&R)
settings-keys-import = Importer(&I)...
settings-keys-export = Exporter(&X)...
settings-keys-keys = Touche(&Y)
settings-keys-key-function = Fonction attribuée à la touche
settings-keys-unassigned = Non attribuée
settings-keys-wrong-format =
    Le format du fichier de raccourcis clavier est incorrect.
    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

settings-keyword-set = Jeu actuel
settings-keyword-add-set = Ajouter un jeu(&M)
settings-keyword-rename-set = Renommer(&H)
settings-keyword-delete-set = Supprimer le jeu(&R)...
settings-keyword-group-words = Mots-clés colorés(&K)
settings-keyword-info = (max. { $max } caractères, mots-clés : { $count }, places libres : { $free })
settings-keyword-edit-word = Modifier(&E)
settings-keyword-case = Respecter la casse(&C)
settings-keyword-clean = Nettoyer(&O)
settings-keyword-import = Importer(&I)...
settings-keyword-export = Exporter(&X)...
settings-keyword-sets-full =
    Le nombre de jeux est limité à { $count }.
    {""}
settings-keyword-words-full =
    Le nombre maximal de mots-clés est atteint.
    {""}
settings-keyword-clean-question = Voulez-vous supprimer les mots-clés qui ne peuvent pas être colorés avec les paramètres actuels ?
settings-keyword-import-full = Certains mots-clés n'ont pas pu être ajoutés, car le nombre maximal est atteint.
settings-keyword-delete-set-question =
    Le jeu « { $name } » va être supprimé.
    Continuer ?
    Ce jeu est attribué aux types de fichiers ci-dessous.
    Une fois supprimé, il n'aura plus d'effet.
    { $types }

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = Complétion
settings-support-hokan-keys = Touche de validation de la suggestion
settings-support-hokan-return = Entrée(&E)
settings-support-hokan-tab = Tab(&T)
settings-support-hokan-right = →(&R)
settings-support-group-ext-help = Aide externe(&L)
settings-support-ext-help-ref = (&1)...
settings-support-group-ext-html-help = Aide HTML externe(&P)
settings-support-ext-html-help-ref = (&2)...
settings-support-html-help-single = Ne pas ouvrir plusieurs visionneuses(&N)
settings-support-group-key-help = Aide sur les mots-clés
settings-support-font-button = Police(&F)...
settings-support-group-migemo = Paramètres de Migemo
settings-support-migemo-dll = DLL(&M)
settings-support-migemo-dll-ref = (&3)...
settings-support-migemo-dict = Dictionnaire(&I)
settings-support-migemo-dict-ref = (&4)...
settings-support-migemo-dict-title = Choisissez le dossier du dictionnaire

## Texts of MATSU Editor

settings-file-keep-unsaved = Conserver les documents non enregistrés et les rétablir au prochain démarrage(&K)
settings-file-keep-unsaved-no-ask = Ne pas demander d'enregistrer en quittant(&Z)
settings-file-huge-file-size-mb-after = Mo ou plus : ouvrir le fichier en le lisant par plages(&H)
settings-backup-folder-title = Sélectionner le dossier des sauvegardes
settings-keys-import-title = Importer les raccourcis clavier
settings-keys-import-button = Importer
settings-keys-export-title = Exporter les raccourcis clavier
settings-keys-export-button = Enregistrer
settings-keys-unusable-mouse = MATSU Editor ne recherche pas cette action dans les raccourcis clavier.
settings-keys-unusable-pc98 = Cette touche existe sur le clavier du PC-98 ; elle n'est pas utilisable dans MATSU Editor.
settings-keyword-name = Nom du jeu(&N)
settings-keyword-word = Mot-clé(&W)
settings-keyword-import-title = Importer des mots-clés
settings-keyword-export-title = Exporter des mots-clés
settings-keyword-export-button = Enregistrer
settings-keyword-changed-elsewhere =
    Les jeux de mots-clés n'ont pas été enregistrés, car ils ont été modifiés ailleurs après l'ouverture de cette boîte de dialogue.
    Rouvrez la boîte de dialogue.
settings-support-ext-help-title = Sélectionner le fichier d'aide externe
settings-support-ext-html-help-title = Sélectionner le fichier d'aide HTML externe
settings-support-migemo-dll-title = Sélectionner la bibliothèque Migemo
settings-edit-open-dialog-sel-dir-name = Dossier indiqué
settings-edit-open-dialog-sel-dir-browse-name = Parcourir pour choisir le dossier indiqué
settings-file-alert-file-size-name = Taille des fichiers à signaler (Mo)
settings-file-huge-file-size-mb-name = Taille des fichiers à lire par plages (Mo)
settings-file-name-list-name = Affichage simplifié des noms de fichiers
settings-backup-file-name = Format du nom de la sauvegarde (paramètres détaillés)
settings-backup-folder-browse-name = Parcourir pour choisir le dossier des sauvegardes
settings-format-heading-marks-name = Marques de titre
settings-format-quote-string-name = Signe de citation
settings-support-ext-help-name = Aide externe
settings-support-ext-help-ref-name = Parcourir pour choisir le fichier d'aide externe
settings-support-ext-html-help-name = Aide HTML externe
settings-support-ext-html-help-ref-name = Parcourir pour choisir le fichier d'aide HTML externe
settings-support-migemo-dll-ref-name = Parcourir pour choisir la DLL
settings-support-migemo-dict-ref-name = Parcourir pour choisir le dictionnaire
