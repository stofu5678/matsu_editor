### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示,
### ファイル内容比較, 履歴とお気に入りの管理 and ファイルツリー設定.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## アウトライン解析: the pane

outline-button-settings = Paramètres(S)
outline-button-copy = Copier(C)
outline-check-ignore-blank = Ignorer les lignes vides(B)
outline-button-update = Actualiser
outline-button-close = Fermer
outline-sort = Tri
outline-sort-default = Par défaut
outline-sort-default-desc = Par défaut (décroissant)
outline-sort-alphabetical = Alphabétique
outline-sort-alphabetical-desc = Alphabétique (décroissant)
outline-column-line = Ln
outline-column-column = Col
outline-column-text = Texte
outline-column-function = Nom de la fonction

## アウトライン解析: the messages

outline-next-not-found = Aucune fonction trouvée vers le bas (↓).
outline-prev-not-found = Aucune fonction trouvée vers le haut (↑).
outline-rule-regex-error =
    La règle d'expression régulière
    { $rule }
    a provoqué une erreur.
    { $reason }

## アウトライン解析: the titles

outline-title-c = Fonctions C
outline-title-cpp = Arborescence des méthodes C++
outline-title-java = Arborescence des méthodes Java
outline-title-perl = Fonctions Perl
outline-title-visual-basic = Structure Visual Basic
outline-title-text = Arborescence des rubriques du texte
outline-title-wztxt = Texte hiérarchique WZ
outline-title-python = Arborescence des méthodes Python
outline-title-plsql = Fonctions PL/SQL
outline-title-cobol = Structure COBOL
outline-title-asm = Structure assembleur
outline-title-bookmark = Signets
outline-title-rule-file = Fichier de règles
outline-title-erlang = Fonctions Erlang

## アウトライン解析: the words in the names of the items

outline-name-def-pos = position de définition
outline-name-unnamed = sans nom
outline-name-undefined = nom indéfini
outline-name-python-class = Classe
outline-name-no-title = (Sans titre)
outline-append-declare = (déclaration)
outline-append-class = classe
outline-append-struct = structure
outline-append-enum = énumération
outline-append-union = union
outline-append-namespace = espace de noms
outline-append-interface = interface
outline-append-global = Global

## アウトライン解析: the remarks

outline-remark-declaration = Déclaration
outline-remark-function-declaration = Déclaration de fonction
outline-remark-procedure-declaration = Déclaration de procédure
outline-remark-function = Fonction
outline-remark-procedure = Procédure
outline-remark-package-specification = ■Spécification de package
outline-remark-package-body = ■Corps de package
outline-remark-label = Étiquette
outline-vb-remark = { $kind } ({ $access })
outline-vb-function = fonction
outline-vb-function-declaration = déclaration de fonction
outline-vb-procedure = procédure
outline-vb-procedure-declaration = déclaration de procédure
outline-vb-property-get = propriété Get
outline-vb-property-get-declaration = déclaration de propriété Get
outline-vb-property-let = propriété Let
outline-vb-property-let-declaration = déclaration de propriété Let
outline-vb-property-set = propriété Set
outline-vb-property-set-declaration = déclaration de propriété Set
outline-vb-constant = constante
outline-vb-constant-declaration = déclaration de constante
outline-vb-enum = type énuméré
outline-vb-enum-declaration = déclaration de type énuméré
outline-vb-type = type défini par l'utilisateur
outline-vb-type-declaration = déclaration de type défini par l'utilisateur
outline-vb-event = événement
outline-vb-event-declaration = déclaration d'événement
outline-vb-private = Private
outline-vb-private-static = Private Static
outline-vb-friend = Friend
outline-vb-friend-static = Friend Static
outline-vb-public = Public
outline-vb-public-static = Public Static

## DIFF差分表示: the dialog

diff-title = Afficher les différences (DIFF)
diff-own-file = Fichier en cours d'édition : { $file }
diff-compare-with = Fichier à comparer
diff-external-file = Indiquer un fichier externe
diff-other-window = Autre fichier en cours d'édition
diff-button-browse = Parcourir(R)...
diff-check-case = Ignorer la casse(C)
diff-check-space = Ignorer les espaces(W)
diff-check-space-change = Ignorer les changements d'espaces(B)
diff-check-blank-lines = Ignorer les lignes vides(L)
diff-check-tab-space = Convertir les tabulations en espaces(T)
diff-own-is = Le fichier édité est...
diff-radio-new = Nouveau fichier(N)
diff-radio-old = Ancien fichier(D)
diff-jump = Lors du passage à la différence suivante (précédente)
diff-check-notify = Afficher un message si rien n'est trouvé(M)
diff-check-wrap = Reprendre depuis le début (la fin)(Z)
diff-check-notify-none = Afficher un message s'il n'y a aucune différence

## DIFF差分表示: the messages

diff-failed =
    L'exécution de la commande DIFF a échoué.
    { $reason }
diff-file-not-found =
    L'exécution de la commande DIFF a échoué.
    Le fichier à comparer est introuvable.
diff-binary-file = Le fichier à comparer avec DIFF est un fichier binaire.
diff-no-difference = DIFF n'a trouvé aucune différence.
diff-next-not-found = Aucune différence trouvée vers le bas (↓).
diff-prev-not-found = Aucune différence trouvée vers le haut (↑).

## ファイル内容比較

diff-compare-title = Comparer des fichiers
diff-compare-list = Fichier à comparer
diff-compare-check-tile = Afficher côte à côte(T)
diff-compare-no-difference = Aucune différence n'a été trouvée.
diff-compare-found-difference = Des différences ont été trouvées.

## 履歴とお気に入りの管理: the dialog

history-title = Gestion de l'historique et des favoris
history-tab-files = Fichiers
history-tab-folders = Dossiers
history-tab-except = Fichiers et dossiers exclus
history-tab-search = Recherche
history-tab-replace = Remplacement
history-tab-grep-file = Fichiers Grep
history-tab-grep-folder = Dossiers Grep
history-tab-command = Commandes
history-tab-cur-dir = Rép. courants
history-column-favorite = Favori
history-hidden = (masqué)
history-button-add = Ajouter(I)
history-delete = Supprimer :
history-button-all = Tout(A)
history-button-non-favorites = Tout sauf les favoris(F)
history-button-missing = Éléments inexistants(N)
history-button-selected = Sélection(D)
history-button-close = Fermer(C)
history-menu-edit = Modifier
history-menu-add = Ajouter
history-menu-add-except = Ajouter à la liste d'exclusion
history-menu-delete-all = Tout supprimer
history-menu-delete-non-favorites = Tout supprimer sauf les favoris
history-menu-delete-missing = Supprimer les éléments inexistants
history-menu-delete-selected = Supprimer la sélection
history-add-title = Ajouter
history-add-message = Saisissez le texte à ajouter.
history-edit-title = Modifier
history-edit-message = Modifiez le texte.

## 履歴とお気に入りの管理: the messages

history-confirm-all-files =
    L'historique des fichiers récents va être supprimé.
    Continuer ?
    {""}
history-confirm-all-folders =
    L'historique des dossiers récents va être supprimé.
    Continuer ?
    {""}
history-confirm-all-except =
    L'historique des exclusions récentes de fichiers et de dossiers va être supprimé.
    Continuer ?
    {""}
history-confirm-all-search =
    L'historique des recherches récentes va être supprimé.
    Continuer ?
    {""}
history-confirm-all-replace =
    L'historique des remplacements récents va être supprimé.
    Continuer ?
    {""}
history-confirm-all-grep-file =
    L'historique des fichiers Grep récents va être supprimé.
    Continuer ?
    {""}
history-confirm-all-grep-folder =
    L'historique des dossiers Grep récents va être supprimé.
    Continuer ?
    {""}
history-confirm-all-command =
    L'historique des commandes récentes va être supprimé.
    Continuer ?
    {""}
history-confirm-all-cur-dir =
    L'historique des répertoires courants récents va être supprimé.
    Continuer ?
    {""}
history-confirm-non-favorites-files =
    L'historique des fichiers récents va être supprimé, sauf les favoris.
    Continuer ?
history-confirm-non-favorites-folders =
    L'historique des dossiers récents va être supprimé, sauf les favoris.
    Continuer ?
history-confirm-missing-files =
    Les chemins inexistants vont être supprimés de l'historique des fichiers récents.
    Continuer ?
history-confirm-missing-folders =
    Les chemins inexistants vont être supprimés de l'historique des dossiers récents.
    Continuer ?
history-confirm-missing-grep-folder =
    Les chemins inexistants vont être supprimés de l'historique des dossiers Grep récents.
    Continuer ?
history-confirm-missing-cur-dir =
    Les chemins inexistants vont être supprimés de l'historique des répertoires courants récents.
    Continuer ?
history-refreshed = L'historique ({ $lists }) a été mis à jour : les modifications en cours ont été abandonnées et la liste a été réaffichée.
history-separator = {", "}
history-except-full = La liste d'exclusion est pleine : l'ajout n'a pas pu être fait.
history-code-change-question =
    { $path }
    Ce fichier va être ouvert avec l'encodage { $new }, mais il a été ouvert la dernière fois avec un autre encodage, { $old }.
    Voulez-vous utiliser le même encodage que la dernière fois ?
    • [Oui(Y)] = { $old }
    • [Non(N)] = { $new }
    {""}

## ファイルツリー設定: the dialog

filetree-title = Paramètres de l'arborescence des fichiers
filetree-from-common = Paramètres : communs
filetree-from-common-file = Paramètres : communs + fichier
filetree-from-type = Paramètres : type de fichier
filetree-from-type-file = Paramètres : type de fichier + fichier
filetree-from-file = Paramètres : { $path }
filetree-check-load-ini = Charger les paramètres de chaque dossier(&I)
filetree-default-ini = Nom du fichier de paramètres par défaut(&J)
filetree-button-load = Charger(&V)
filetree-group-kind = Type
filetree-radio-file = Fichier(&F)
filetree-radio-folder = Dossier(&2)
filetree-path = Chemin(&T)
filetree-label = Libellé(&E)
filetree-file = Fichier(&K)
filetree-group-hide = Masquer selon les attributs
filetree-check-hidden = Fichier caché(&W)
filetree-check-read-only = Lecture seule(&Z)
filetree-check-system = Fichier système(&S)
filetree-button-delete = Supprimer(&4)
filetree-button-insert-above = Insérer avant(&Q)
filetree-button-insert-below = Insérer après(&A)
filetree-button-update = Mettre à jour(&P)
filetree-button-add-files = Insérer des fichiers(&C)...
filetree-button-replace = Remplacer tous les chemins(&N)...
filetree-button-import = Importer(&M)
filetree-button-export = Exporter(&Y)
filetree-button-cancel = Annuler(&X)
filetree-button-help = Aide(&H)
filetree-menu-root = Racine INI(I)
filetree-menu-documents = Mes documents(Y)
filetree-menu-music = Ma musique(M)
filetree-menu-videos = Mes vidéos(V)
filetree-menu-desktop = Bureau(D)
filetree-menu-data = Données matsu(A)
filetree-current-folder = <Dossier actuel>

## ファイルツリー設定: the messages

filetree-delete-question =
    L'élément sélectionné et tous ses sous-éléments vont être supprimés.
    Continuer ?
filetree-replace-title = Saisissez un texte.
filetree-replace-from = Saisissez le chemin à remplacer
filetree-replace-to = Saisissez le texte de remplacement

## Texts of MATSU Editor

outline-pane-name = Structure
outline-remember-name = Mémoriser la position et la taille
outline-column-remark-name = Remarques
outline-row-name = Ligne { $line }, colonne { $column } : { $text }
outline-analyzing = Analyse en cours...
outline-huge-file = La structure n'est pas disponible, car le fichier est trop volumineux
outline-plugin-unavailable = Le plugin de cette structure n'est pas utilisable pour le moment (désactivé ou non ajouté)
outline-no-settings-folder = L'emplacement du fichier de paramètres est inconnu
outline-unify-question =
    La position d'ancrage de cette fenêtre va être copiée dans les paramètres communs et dans ceux de tous les types de fichiers.
    (L'état des autres fenêtres ouvertes sera aussi unifié.)
    {""}
diff-still-scanning =
    { $what ->
        [own-window] La recherche des sauts de ligne dans le texte de cette fenêtre
        [other-window] La recherche des sauts de ligne dans le texte à comparer
       *[other-file] La recherche des sauts de ligne dans le fichier à comparer
    } n'est pas terminée : DIFF ne peut pas s'exécuter. Réessayez une fois qu'elle est terminée.
diff-too-big =
    { $what ->
        [own-window] Le texte de cette fenêtre
        [other-window] Le texte à comparer
       *[other-file] Le fichier à comparer
    } est trop volumineux ({ $size } Mo, limite : { $limit } Mo) : DIFF ne peut pas s'exécuter. Les deux textes doivent être lus entièrement en mémoire pour trouver les différences.
diff-text-changed = Le document a changé pendant DIFF : les différences ne sont pas affichées
diff-compare-own-file = Fichier source : { $file }
diff-compare-list-name = Fichier à comparer
diff-compare-scanning = La recherche des sauts de ligne n'est pas terminée dans une des fenêtres : la comparaison est impossible. Réessayez une fois qu'elle est terminée.
diff-compare-failed = Comparaison impossible : { $reason }
history-tabs-name = Historique à afficher
history-list-name = Liste
history-favorite-name = Favori : { $text }
history-button-add-except = Ajouter à la liste d'exclusion(X)
filetree-default-ini-browse-name = Parcourir pour choisir le fichier de paramètres par défaut
filetree-path-browse-name = Parcourir pour choisir le chemin
filetree-path-menu-name = Insérer dans le chemin
filetree-browse-title = Choisissez le dossier dans lequel rechercher
filetree-cannot-write =
    Impossible d'écrire dans le fichier de paramètres.
    { $path }
filetree-too-many = Plus de { $max } éléments : le reste a été ignoré
