### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = Rechercher
search-replace-title = Remplacer
search-jump-title = Aller à la ligne
search-whole-word = Mot entier(W)
search-match-case = Respecter la casse(C)
search-regex = Expression régulière(E)
search-notify-not-found = Afficher un message si rien n'est trouvé(M)
search-wrap = Reprendre depuis le début (la fin)(Z)
search-auto-close-find = Fermer automatiquement cette boîte de dialogue(L)
search-auto-close-replace = Fermer automatiquement cette boîte de dialogue(L)
search-consecutive = « Tout remplacer » répète « Remplacer »(I)
search-target = Mode de remplacement
search-target-match = Texte sélectionné(0)
search-target-before = Insérer avant(1)
search-target-after = Ajouter après(2)
search-target-line = Supprimer la ligne(3)
search-area = Étendue
search-area-selection = Sélection(S)
search-area-all = Tout le fichier(O)
search-prev = Vers le haut(U)
search-next = Vers le bas(D)
search-mark = Placer des signets(B)
search-replace-one = Remplacer(R)
search-replace-all = Tout remplacer(A)
search-before = Rechercher(N)
search-after = Remplacer par(P)
search-line = Numéro de ligne(N)
search-unit-rows = Lignes affichées(R)
search-unit-lines = Lignes entières(W)

## Messages of the search

search-no-pattern = Indiquez le texte à rechercher.
search-no-replace-pattern = Indiquez le texte à remplacer.
search-replaced-to-end = Remplacement effectué jusqu'à la fin.
search-replaced-count =
    { $count ->
        [one] { $count } occurrence remplacée.
       *[other] { $count } occurrences remplacées.
    }
search-regex-error-title = Erreur d'expression régulière
search-regex-error =
    La syntaxe de l'expression régulière est incorrecte.
    Détails : { $reason }
search-wrapped-next = ▼Recherche reprise depuis le début
search-wrapped-prev = ▲Recherche reprise depuis la fin
search-not-found-next = ▽Introuvable
search-not-found-prev = △Introuvable
search-not-found-box-next = Aucune occurrence de '{ $text }' trouvée vers le bas (↓).
search-not-found-box-prev = Aucune occurrence de '{ $text }' trouvée vers le haut (↑).
search-bookmark-not-found-next = Aucun signet trouvé vers le bas (↓).
search-bookmark-not-found-prev = Aucun signet trouvé vers le haut (↑).
search-modified-line-not-found-next = Aucune ligne modifiée trouvée vers le bas (↓).
search-modified-line-not-found-prev = Aucune ligne modifiée trouvée vers le haut (↑).
search-isearch-not-found = (Introuvable)
search-migemo-no-library = MIGEMO.DLL est inutilisable.
search-migemo-no-dictionary = MIGEMO est inutilisable.

## The dialogs Grep and Grep置換

grep-replace-title = Remplacement Grep
grep-key = Rechercher(N)
grep-before = Rechercher(N)
grep-after = Remplacer par(Z)
grep-file = Fichiers(I)
grep-folder = Dossier(L)
grep-exclude-file = Fichiers exclus(J)
grep-exclude-folder = Dossiers exclus(K)
grep-browse = Parcourir(O)
grep-up = Parent(U)
grep-current-folder = Dossier actuel(G)
grep-this-text = Texte en cours d'édition(M)
grep-this-document = (Document actuel)
grep-sub-folder = Inclure les sous-dossiers(S)
grep-match-case = Respecter la casse(C)
grep-whole-word = Mot entier(W)
grep-regex = Expression régulière(E)
grep-except-regex = Exclure les fichiers par expression régulière(Q)
grep-default-folder = Dossier actuel par défaut(D)
grep-paste = Remplacer par le contenu du Presse-papiers(V)
grep-backup = Créer une sauvegarde(B)
grep-output = Résultat
grep-output-line = Ligne correspondante(1)
grep-output-part = Partie correspondante(2)
grep-output-no-hit = Ligne non correspondante(3)
grep-format = Format
grep-format-normal = Normal(4)
grep-format-per-file = Par fichier(5)
grep-format-result-only = Résultat seul(6)
grep-file-only = Première occurrence par fichier(7)
grep-separate-folder = Afficher par dossier(8)
grep-base-folder = Afficher le dossier de base(9)
grep-charset = Encodage(A)
grep-charset-auto = Détection auto
grep-find = Rechercher(F)
grep-replace = Remplacer(R)
grep-browse-title = Choisissez le dossier dans lequel rechercher
grep-real-time = Affichage en temps réel

## Messages of Grep

grep-error-no-pattern = Indiquez le texte à remplacer.
grep-error-no-clipboard = Le Presse-papiers ne contient aucune donnée valide !
grep-error-quotes = Entourez correctement de guillemets les fichiers, les fichiers exclus et les dossiers exclus.
grep-error-no-folder = Indiquez le dossier dans lequel rechercher.
grep-error-folder = Le dossier dans lequel rechercher est incorrect.
grep-error-wildcard = Les caractères génériques sont interdits dans la partie dossier de « Fichiers »
grep-error-full-path = Un chemin complet est interdit dans « Fichiers »
grep-error-exclude-regex =
    L'expression régulière des fichiers exclus est incorrecte.
    { $pattern }
    { $reason }
grep-macro-no-key = Le motif Grep n'est pas indiqué.
grep-macro-no-replacement = Le texte de remplacement Grep n'est pas indiqué.
grep-macro-no-file = Le type de fichier n'est pas indiqué.
grep-macro-no-folder = Le dossier dans lequel rechercher n'est pas indiqué.

## The result of Grep, which is a text in a window of its own

## The headings of the first lines: with the blanks at the end, each is 21 columns wide in a monospaced font. The

## program writes a □, which is two columns wide, before the first one.

grep-result-condition = Recherche{"        "}
grep-result-file-search = « Recherche de fichiers »
grep-result-replace-to = Remplacer par{"    "}
grep-result-paste = (coller depuis le Presse-papiers)
grep-result-target = Cible{"            "}
grep-result-folder = Dossier{"          "}
grep-result-exclude-file = Fichiers exclus{"  "}
grep-result-exclude-folder = Dossiers exclus{"  "}
grep-result-sub-folder-yes = (avec les sous-dossiers)
grep-result-sub-folder-no = (sans les sous-dossiers)
grep-result-except-regex = (fichiers exclus par expression régulière)
grep-result-whole-word = (mot entier)
grep-result-case-yes = (casse respectée)
grep-result-case-no = (casse ignorée)
grep-result-regex = (expression régulière : { $version })
grep-result-charset-auto = (détection automatique de l'encodage)
grep-result-charset = (encodage : { $name })
grep-result-lines = (lignes correspondantes)
grep-result-no-hit-lines = (lignes non correspondantes)
grep-result-first-part = (première occurrence seulement dans chaque ligne correspondante)
grep-result-parts = (parties correspondantes seulement)
grep-result-file-only = (première occurrence par fichier)
grep-result-suspended = Opération arrêtée.
grep-result-count =
    { $hits ->
        [one] { $hits } élément trouvé.
       *[other] { $hits } éléments trouvés.
    }
grep-result-replace-count =
    { $count ->
        [one] { $count } élément remplacé.
       *[other] { $count } éléments remplacés.
    }
grep-result-delete-failed = La suppression du fichier a échoué. [{ $path }]
grep-result-replace-failed = Le remplacement du fichier a échoué. [{ $path }]
grep-result-write-failed = Impossible d'écrire dans le fichier. [{ $path }]
grep-result-read-failed = Une erreur s'est produite pendant la lecture du fichier. [{ $path }]

## The dialog of the tag jump

tags-list-title-direct = Liste des sauts de tag directs
tags-list-keyword-label = Mot-clé(K)
tags-list-searching = Recherche du mot-clé...
tags-list-ignore-case = Ignorer la casse(F)
tags-list-partial = N'importe où dans la chaîne(A)
tags-list-previous = Précédent(P)
tags-list-next = Suivant(N)
tags-list-jump = Aller(J)
tags-list-column-keyword = Mot-clé
tags-list-column-depth = Niv.
tags-list-column-line = Ligne
tags-list-column-kind = Type
tags-list-column-file = Nom du fichier
tags-list-column-note = Remarques
tags-list-notice = (message)
tags-list-not-found = (Aucun candidat trouvé)

## The dialog タグファイルの作成

tags-make-title = Créer un fichier de tags
tags-make-folder = Dossier où créer les tags
tags-make-up = Parent(B)
tags-make-recursive = Inclure les sous-dossiers
tags-make-command-line = Options de ligne de commande
tags-make-create = Créer(O)
tags-make-running = Création du fichier de tags en cours.
tags-make-finished = La création du fichier de tags est terminée.
tags-make-failed =
    L'exécution de la commande de création de tags a échoué.
    { $detail }

## Texts of MATSU Editor in the same dialogs

search-close = Fermer(X)
search-text-hint = Texte à rechercher
search-replacement-hint = Texte de remplacement
search-line-hint = Numéro de ligne
search-find-name = Texte à rechercher
search-find-history = Historique du texte à rechercher
search-before-name = Rechercher
search-before-history = Historique de « Rechercher »
search-after-name = Remplacer par
search-after-history = Historique de « Remplacer par »
search-line-name = Numéro de ligne
search-failed = Recherche impossible : { $reason }
search-replace-failed = Remplacement impossible : { $reason }
search-no-start-position = Il n'y a pas encore de position de départ de la recherche
search-migemo-dictionary-path = Le chemin du dictionnaire MIGEMO contient un caractère que l'encodage du système ne peut pas représenter.
grep-key-hint = Texte à rechercher (vide : noms de fichiers seulement)
grep-folder-hint = Dossiers dans lesquels rechercher
grep-exclude-file-hint = Fichiers à exclure
grep-exclude-folder-hint = Dossiers à exclure
grep-replacement-hint = Texte de remplacement
grep-key-name = Rechercher
grep-key-history = Historique de « Rechercher »
grep-file-name = Fichiers
grep-file-history = Historique de « Fichiers »
grep-folder-name = Dossier
grep-folder-history = Historique de « Dossier »
grep-exclude-file-name = Fichiers exclus
grep-exclude-file-history = Historique de « Fichiers exclus »
grep-exclude-folder-name = Dossiers exclus
grep-exclude-folder-history = Historique de « Dossiers exclus »
grep-after-name = Remplacer par
grep-after-history = Historique de « Remplacer par »
grep-progress = Grep en cours, résultats : { $hits }  { $file }
grep-stop = Arrêter
grep-no-result-window = Impossible d'ouvrir une fenêtre pour le résultat de Grep : { $reason }
grep-result-not-written = Impossible d'écrire le résultat de Grep
grep-text-changed = Le texte en cours d'édition a changé pendant la recherche : rien n'a été remplacé. Recommencez.
grep-error-scanning = Le remplacement Grep n'est pas encore possible : le fichier très volumineux en cours d'édition est en cours de lecture.
grep-result-changed = Le fichier a changé pendant le remplacement : il n'a pas été remplacé. [{ $path }]
grep-result-no-temp = Aucun fichier temporaire ne peut être créé dans le dossier : le fichier n'a pas été remplacé. [{ $path }]
grep-result-links = Les autres liens physiques du fichier gardent l'ancien contenu. [{ $path }]
grep-result-attributes = La date de création, les flux nommés et les ACL n'ont pas pu être repris. [{ $path }]
grep-result-leftover = La copie temporaire { $left } n'a pas pu être supprimée. [{ $path }]
grep-result-line-too-long = La ligne { $line } est trop longue ({ $size } Mo, limite : { $limit } Mo) : la recherche n'y a pas été faite. [{ $path }]
grep-result-line-too-long-kept = La ligne { $line } est trop longue ({ $size } Mo, limite : { $limit } Mo) : ni recherche ni remplacement, elle reste telle quelle. [{ $path }]
grep-result-no-ranges = ce fichier ne peut pas être lu par plages
tags-list-title-keyword = Saut de tag par mot-clé
tags-list-keyword-hint = Mot-clé
tags-list-name = Tags
tags-list-row = { $keyword }, ligne { $line }, { $kind }, { $file }
tags-list-row-with-note = { $keyword }, ligne { $line }, { $kind }, { $file }, { $note }
tags-list-keyword-name = Mot-clé
tags-list-keyword-history = Historique des mots-clés
tags-make-browse = Parcourir pour choisir le dossier où créer les tags
tags-make-stop = Arrêter(X)
tags-make-no-ctags =
    L'exécution de la commande de création de tags a échoué.
    { $command } est introuvable.
    Installez ctags (Universal Ctags, par exemple) dans un dossier du PATH ou dans celui de MATSU Editor. MATSU Editor n'est pas livré avec ctags.
