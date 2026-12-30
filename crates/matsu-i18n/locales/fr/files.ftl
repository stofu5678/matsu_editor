### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## Reading a file

files-open-progress = Lecture de { $name } { $percent } % ({ $done } / { $total } Mo)
files-open-unreadable =
    '{ $path }'
    Impossible d'ouvrir ce fichier.
    Vous n'avez pas l'autorisation de le lire.
files-open-failed =
    '{ $path }'
    Impossible d'ouvrir ce fichier.
files-open-too-large = Le fichier est trop volumineux ({ $size } octets ; il est possible d'ouvrir jusqu'à { $max } octets)
files-open-not-exist =
    { $path }
    Ce fichier n'existe pas.
    Il sera créé sur le disque lorsque vous l'enregistrerez.
files-open-big-question =
    '{ $path }'
    La taille du fichier est d'au moins { $size } Mo. Voulez-vous l'ouvrir ?
files-open-big-yes = Ouvrir(Y)
files-open-big-no = Ne pas ouvrir(N)
files-open-whole-question =
    '{ $path }'
    est un fichier de { $size } Mo en { $encoding }.
files-open-whole-cost = Avec cet encodage, le fichier ne peut pas être lu par parties : il sera lu et converti en entier. L'opération prend du temps et utilise 2 à 3 fois la taille du fichier en mémoire. Voulez-vous le lire ?
files-open-whole-yes = Lire(Y)
files-open-changed-meanwhile = Le document a été modifié pendant la lecture : { $path } n'a pas été ouvert
files-reload-question =
    { $title }
    Ce fichier a été modifié.
    Si vous le rechargez, les modifications seront perdues. Continuer ?
files-reload-yes = Recharger
files-open-invalid-name = Le nom de fichier ci-dessus n'est pas valide. Les caractères suivants sont interdits dans un nom de fichier : \ / : * ? " < > |{" "}
files-open-no-counterpart = Il n'y a pas de fichier d'en-tête (source) correspondant
files-insert-read-error = Une erreur s'est produite pendant la lecture du fichier.

## Finding the line breaks of a huge file: the status bar, beside other cells

files-scan-progress = Recherche des sauts de ligne { $percent } % (lignes : environ { $lines })
files-scan-failed = Fichier toujours en lecture seule : impossible de trouver les sauts de ligne ({ $reason })
files-scan-stopped = opération arrêtée
files-scan-done = Recherche des sauts de ligne terminée (lignes : { $lines })
files-scan-jump-waits = Le curseur se déplacera après la recherche des sauts de ligne
files-scan-edit-refused = Modification impossible pendant la recherche des sauts de ligne
files-scan-save-refused = Enregistrement impossible pendant la recherche des sauts de ligne.
files-scan-edit-incomplete = Modification impossible : le fichier n'a pas pu être lu jusqu'au bout
files-scan-save-incomplete = Enregistrement impossible : le fichier n'a pas pu être lu jusqu'au bout.

## Closing a document or the editor

files-close-question =
    { $title }
    a été modifié. Voulez-vous l'enregistrer avant de le fermer ?
files-close-charset-question =
    { $title }
    Le texte n'a pas été modifié,
    mais l'encodage a été changé.
    Voulez-vous l'enregistrer avant de le fermer ?
files-close-save = Enregistrer(Y)
files-close-dont-save = Ne pas enregistrer(N)
files-close-exit-question = Voulez-vous fermer toutes les fenêtres d'édition ouvertes et quitter ?
files-close-several-question = Vous allez fermer plusieurs fenêtres d'édition à la fois. Voulez-vous les fermer ?
files-close-grep-running = Grep est en cours d'exécution.
files-close-changed-meanwhile = Le document a changé pendant l'attente des plugins : la fermeture a été abandonnée

## Saving

files-save-save-running = Enregistrement de { $name } (Échap pour arrêter)
files-save-save-progress = Enregistrement de { $name } { $percent } % ({ $done } / { $total } Mo) (Échap pour arrêter)
files-save-check-running = Vérification de { $name } (Échap pour arrêter)
files-save-check-progress = Vérification de { $name } { $percent } % ({ $done } / { $total } Mo) (Échap pour arrêter)
files-save-backup-running = Sauvegarde de { $name } (Échap pour arrêter)
files-save-backup-progress = Sauvegarde de { $name } { $percent } % ({ $done } / { $total } Mo) (Échap pour arrêter)
files-save-stopped = L'enregistrement a été arrêté
files-save-running = Indisponible pendant l'enregistrement (Échap pour arrêter)
files-save-dialog-open = Une autre boîte de dialogue « Enregistrer sous » est déjà ouverte
files-save-not-needed = Rien à enregistrer : aucune modification
files-save-done = Enregistré dans { $path }
files-save-note-substituted =
    {" "}({ $count ->
        [one] { $count } caractère remplacé
       *[other] { $count } caractères remplacés
    } par « ? »)
files-save-note-hard-links = {" "}(les autres liens physiques du fichier gardent l'ancien contenu)
files-save-note = {" "}({ $note })
files-save-note-attributes = La date de création, les flux nommés et les ACL n'ont pas pu être repris
files-save-note-leftover = La copie temporaire { $path } n'a pas pu être supprimée
files-save-view-mode = En mode consultation, impossible d'enregistrer dans le même fichier.
files-save-other-window =
    '{ $path }'
    Impossible d'enregistrer ce fichier.
    Il est utilisé dans une autre fenêtre.
files-save-other-app =
    '{ $path }'
    Impossible d'enregistrer ce fichier.
    Le chemin n'existe peut-être pas, ou le fichier est peut-être utilisé par une autre application.
files-changed-outside =
    { $title }
    Ce fichier a été modifié par un éditeur externe ou un autre programme.
files-save-restored-question = Voulez-vous écraser le fichier avec le contenu non enregistré de la dernière session ?
files-save-restored-yes = Écraser(Y)
files-save-eol-question =
    Les fins de ligne sont incohérentes.
    Voulez-vous toutes les convertir en { $name }, la fin de ligne utilisée à la saisie ?
files-save-eol-unify = Convertir(Y)
files-save-eol-keep = Enregistrer tel quel(N)
files-save-unmappable-question =
    Vous allez enregistrer avec l'encodage { $encoding },
    mais la conversion fera perdre certains caractères.
    Voulez-vous continuer l'enregistrement ?
files-save-unmappable-first =
    Première occurrence : ligne { $line }, colonne { $column }, caractère [{ $char }] { $code }
    Caractères concernés : { $total }
    « Aller au caractère » y déplace le curseur sans enregistrer
files-save-unmappable-total = Caractères concernés : { $total }
files-save-unmappable-continue = Continuer(Y)
files-save-unmappable-stop = Ne pas enregistrer(N)
files-save-unmappable-go = Aller au caractère
files-save-failed =
    '{ $path }'
    Impossible d'enregistrer ce fichier.
files-save-error-read-only = L'écriture est interdite
files-save-error-no-space =
    L'espace libre sur le disque est insuffisant (nécessaire : jusqu'à { $needed } Mio ; libre : { $available } Mio)
    Le fichier d'origine n'a pas changé
files-save-error-no-temp =
    Impossible d'enregistrer, car aucun fichier temporaire ne peut être créé dans le dossier de ce fichier (ce mode d'enregistrement n'écrit jamais directement dans le fichier d'origine, comme pour un fichier très volumineux ou l'écriture d'octets)
    Le fichier d'origine n'a pas changé. Enregistrez sous un autre nom
files-save-error-put-back =
    L'écriture a échoué ({ $cause })
    Le contenu d'origine a été rétabli à partir de la copie. Le fichier d'origine n'a pas changé
files-save-error-damaged =
    L'écriture a échoué ({ $cause }), et le rétablissement du contenu d'origine aussi ({ $error })
    Le fichier est peut-être endommagé. Une copie du contenu d'origine se trouve ici :
    { $copy }
files-save-error-other =
    { $reason }
    Le fichier d'origine n'a pas changé
files-write-failed =
    L'écriture du fichier a échoué.
    { $path }
files-write-failed-why =
    L'écriture du fichier a échoué.
    { $path }
    { $reason }
files-write-no-temp =
    '{ $path }'
    Impossible d'enregistrer ce fichier.
    Aucun fichier temporaire ne peut être créé dans son dossier : l'écriture est impossible. Enregistrez sous un autre nom.
files-write-error = Une erreur s'est produite pendant l'écriture du fichier.

## The backup before a save

files-backup-question =
    Une sauvegarde va être créée avant la modification du fichier.
    Voulez-vous créer cette sauvegarde ?  [Non(N)] enregistre sans la créer : le fichier est écrasé (ou enregistré sous le nouveau nom).
files-backup-to-trash = La sauvegarde créée sera placée dans la corbeille.
files-backup-bad-path =
    Une erreur s'est produite lors de la création du chemin de la sauvegarde.
    Le chemin est trop long ou son format n'est pas valide.
    Voulez-vous écraser le fichier sans créer de sauvegarde ?
files-backup-failed = La création de la sauvegarde a échoué. Voulez-vous continuer et écraser le fichier d'origine ?
files-backup-delete-failed = Échec de la suppression
files-backup-move-failed = Échec du déplacement

## The dialogs for files

files-dialog-open = Ouvrir un fichier
files-dialog-folder = Sélectionner un dossier
files-dialog-save = Enregistrer sous
files-dialog-recent-files = Fichiers récents(&F) :
files-dialog-recent-folders = Dossiers récents(&D) :
files-dialog-type-user = Défini par l'utilisateur
files-dialog-type-text = Fichiers texte
files-dialog-type-all = Tous les fichiers
files-dialog-untitled = Sans titre
files-dialog-encoding-key = Encodage(&C) :
files-dialog-encoding = Encodage
files-dialog-eol-key = Fin de ligne(&E) :
files-dialog-eol = Fin de ligne
files-dialog-eol-none = Sans conversion
files-dialog-bom = Ajouter un BOM
files-dialog-charset-title = Choisir l'encodage

## A file that another program changed

files-watch-reload-modified = Si vous le rechargez, les modifications seront perdues. Continuer ?
files-watch-reload = Voulez-vous le recharger ?
files-watch-button-reload = Recharger(R)
files-watch-button-close = Fermer(C)
files-watch-button-auto-load = Désormais, recharger si non modifié(L)
files-watch-button-notify = Désormais, afficher seulement un message(M)
files-watch-button-stop = Ne plus surveiller les changements(N)
files-watch-updated = ★Fichier mis à jour à { $time }

## Locking a file

files-lock-failed-read-write =
    { $path }
    n'a pas pu être verrouillé avec « Interdire la lecture et l'écriture ».
    Le verrouillage de ce fichier n'est pas actif actuellement.
files-lock-failed-write =
    { $path }
    n'a pas pu être verrouillé avec « Interdire l'écriture ».
    Le verrouillage de ce fichier n'est pas actif actuellement.
files-lock-line-write = Vous verrouillez ce fichier : les autres processus ne peuvent pas l'écraser.
files-lock-line-read-write = Vous verrouillez ce fichier : les autres processus ne peuvent ni le lire ni l'écrire.
files-lock-line-none = Vous ne verrouillez pas ce fichier.

## The file property (STR_DLGFLPROP_...)

files-property-name = Nom du fichier  { $path }
files-property-encoding = Encodage  { $encoding }
files-property-encoding-bom = Encodage  { $encoding } avec BOM
files-property-eol = Fin de ligne  { $name }
files-property-lines = Nombre de lignes  { $count }
files-property-rows = Nombre de lignes affichées  { $count }
files-property-view-mode = Ouvert en mode consultation.
files-property-modified = Modifié.
files-property-not-modified = Non modifié.
files-property-file-info = --Informations sur le fichier-----------------
files-property-attributes = Attributs du fichier{"  "}
files-property-attributes-read-only = Attributs du fichier  /Lecture seule
files-property-created = Date de création  { $time }
files-property-updated = Date de modification  { $time }
files-property-accessed = Date d'accès  { $time }
files-property-size = Taille du fichier (octets)  { $size }
files-property-time = { $day }/{ $month }/{ $year } { $time }

## Keeping the documents that are not saved

files-unsaved-off = La conservation des documents non enregistrés a été désactivée.
files-unsaved-clear-question = Voulez-vous supprimer le contenu conservé jusqu'ici (les copies qui permettent de rétablir les documents au prochain démarrage) ?
files-unsaved-clear-delete = Supprimer
files-unsaved-clear-keep = Conserver
files-unsaved-copy-failed = Certaines copies de documents non enregistrés ne peuvent pas être écrites ou supprimées.
files-unsaved-locked = Les documents non enregistrés ne sont pas conservés : une autre instance de MATSU Editor utilise le dossier.
files-unsaved-no-folder = Le dossier de conservation des documents non enregistrés est inutilisable.
files-unsaved-clear-failed = Impossible de supprimer les copies conservées : une autre instance de MATSU Editor utilise le dossier, ou celui-ci est inutilisable.
files-unsaved-too-big = Contenu non enregistré trop volumineux : il n'est pas conservé.
files-unsaved-restored =
    { $count ->
        [one] { $count } document non enregistré de la dernière session a été rétabli.
       *[other] { $count } documents non enregistrés de la dernière session ont été rétablis.
    }
files-unsaved-restored-changed =
    { $count ->
        [one] Pour { $count } document, le fichier sur le disque a changé.
       *[other] Pour { $count } documents, le fichier sur le disque a changé.
    }
files-unsaved-restored-rejected =
    { $count ->
        [one] { $count } document illisible a été déplacé dans le dossier « rejected ».
       *[other] { $count } documents illisibles ont été déplacés dans le dossier « rejected ».
    }
files-unsaved-restored-separator = {" "}

## The status bar and the message boxes of a window

files-function-not-ready = { $name } : pas encore disponible
files-no-file = Indisponible : le document n'a pas de fichier
files-shell-unavailable = { $what } : indisponible dans cet environnement
files-shell-failed = Impossible d'ouvrir : { $reason }
files-shell-tab-failed = Impossible de démarrer le shell : { $reason }
files-settings-problems = matsu.ini : { $first } (et { $count } de plus)
files-tag-jump-failed = Saut de tag impossible
files-tag-jump-back-failed = Impossible de revenir avant le saut de tag
files-reconvert-failed = Reconversion impossible : { $reason }
files-pane-macro-running = Impossible d'annuler ce fractionnement : une macro s'exécute dans cette partie
files-no-profile-place = Il n'y a pas d'emplacement pour la liste des profils
files-codes-character = Caractère :

## The preview of a document in a tab

preview-caption = Aperçu : { $title }
preview-header = Aperçu { $format } : { $name }
preview-header-too-large = {" "}(Pas d'aperçu : fichier trop volumineux. Seuls les fichiers de { $max } Mio ou moins sont affichés)
preview-header-cut = {" "}(Fichier volumineux : seuls les { $size } premiers Kio sont affichés)
preview-too-large = Pas d'aperçu : fichier trop volumineux (seuls les fichiers de { $max } Mio ou moins sont affichés).

## Editing: the message boxes and the status bar

edit-copy-too-big = La sélection est trop grande ({ $size } Mo, limite : { $max } Mo) pour être copiée. Réduisez la plage et réessayez.
edit-cut-too-big = La sélection est trop grande ({ $size } Mo, limite : { $max } Mo) pour être coupée. Aucun texte n'a été supprimé. Réduisez la plage et réessayez.
edit-copy-html-long-line = La sélection contient une ligne trop longue ({ $size } Mo, limite : { $max } Mo) : impossible de copier le HTML coloré. Réduisez la plage et réessayez.
edit-sort-too-big = La plage est trop grande ({ $size } Mo, limite : { $max } Mo) pour être triée. Aucun texte n'a été modifié. Réduisez la plage et réessayez.
edit-merge-too-big = La plage est trop grande ({ $size } Mo, limite : { $max } Mo) pour en supprimer les lignes répétées. Aucun texte n'a été modifié. Réduisez la plage et réessayez.
edit-trim-too-big = La plage est trop grande ({ $size } Mo, limite : { $max } Mo) pour en supprimer les espaces de début ou de fin. Aucun texte n'a été modifié. Réduisez la plage et réessayez.
edit-convert-too-big = La plage est trop grande ({ $size } Mo, limite : { $max } Mo) pour être convertie. Aucun texte n'a été modifié. Réduisez la plage et réessayez.
edit-merged =
    { $count ->
        [one] { $count } ligne répétée a été supprimée.
       *[other] { $count } lignes répétées ont été supprimées.
    }
edit-nothing-to-merge = Aucune ligne identique à la précédente n'a été trouvée.
edit-unindent-selection-only = ★Retrait négatif : seulement avec une sélection

## The right-click menu of the help for keywords

keyhelp-copy = Copier la description du mot-clé dans le Presse-papiers
keyhelp-open = Ouvrir le dictionnaire de mots-clés

## The header and the footer of a page, the title of a window

print-not-saved = (Non enregistré)
print-preview-only = (Utilisable seulement dans l'aperçu avant impression)
print-no-printable-area = Erreur de mise en page : il n'y a pas de zone imprimable
print-layout-stopped = La pagination a été arrêtée

## Read aloud by a screen reader, not drawn

a11y-editor = Éditeur de texte
a11y-print-preview = Aperçu avant impression
a11y-separator = {", "}
a11y-checked = coché
a11y-unavailable = non disponible
