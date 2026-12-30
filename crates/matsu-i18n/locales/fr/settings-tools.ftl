### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー,
### 生成 AI.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = Dossier des macros
settings-macro-python-dir = Dossier de Python
settings-macro-name = Nom(&N)
settings-macro-id = Id :
settings-macro-file = Fichier(&F)
settings-macro-register = Définir(&A)
settings-macro-reload = Recharger le fichier à chaque exécution de la macro(&L)
settings-macro-cancel-timer = Délai avant de proposer l'annulation
settings-macro-cancel-timer-after = s
settings-macro-auto-run = Exécution auto :
settings-macro-on-opened = Après création/ouverture(&O)
settings-macro-on-type-changed = Après changement de type(&T)
settings-macro-on-save = Avant l'enregistrement(&S)
settings-macro-list-number = N°
settings-macro-list-name = Nom de la macro
settings-macro-list-file = Nom du fichier
settings-macro-list-reload = Recharger
settings-macro-list-auto-run = Exéc. auto
settings-macro-choose-dir = Sélectionner le dossier des macros

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = Activer les plugins(&E)
settings-plugin-open-folder = Ouvrir le dossier(&F)
settings-plugin-search-new = Ajouter de nouveaux plugins(&I)
settings-plugin-install-zip = Installer depuis un fichier ZIP(&Z)
settings-plugin-list = Liste des plugins
settings-plugin-remove = Retirer(&R)
settings-plugin-option = Paramètres(&P)
settings-plugin-readme = ReadMe(&M)
settings-plugin-url = Site de distribution(&D)
settings-plugin-description = Description
settings-plugin-author = Auteur
settings-plugin-version = Version
settings-plugin-list-number = N°
settings-plugin-list-name = Nom du plugin
settings-plugin-list-state = État
settings-plugin-list-folder = Dossier
settings-plugin-state-added = Ajouté
settings-plugin-state-updated = Mis à jour
settings-plugin-state-deleted = Retiré
settings-plugin-cannot-set-options =
    Impossible de modifier les paramètres : le plugin n'est pas chargé dans cette fenêtre,
    ou son dossier est différent
settings-plugin-cannot-open-readme = Impossible d'ouvrir le fichier ReadMe
settings-plugin-no-readme = Fichier ReadMe introuvable{" "}
settings-plugin-cannot-create-folder = Impossible de créer le dossier des plugins
settings-plugin-no-folder = Le dossier des plugins n'existe pas
settings-plugin-nothing-new = Aucun nouveau plugin trouvé
settings-plugin-canceled = Annulé
settings-plugin-remove-question = Voulez-vous retirer { $folder } de la liste ?
settings-plugin-same-id-question =
    Le même plugin est installé sous un autre nom. Voulez-vous l'écraser ?
    Oui → utiliser le nouveau « { $new } »
    Non → utiliser « { $old } », déjà installé
settings-plugin-not-installed =
    Impossible d'installer le plugin « { $folder } »
    Raison : { $reason }
settings-plugin-zip-not-installed =
    Impossible d'installer le plugin « { $file } »
    Raison : { $reason }
settings-plugin-zip-question =
    « { $file } » est déjà installé
    Voulez-vous l'écraser ?
settings-plugin-zip-not-unpacked =
    Impossible de décompresser le plugin ZIP « { $file } »
    { $reason }
settings-plugin-error-no-definition = Le fichier de définition du plugin (plugin.def) est absent
settings-plugin-error-no-id = Plugin.ID est absent
settings-plugin-error-reserved-char = Les caractères « { $characters } » sont interdits dans Plugin.ID
settings-plugin-error-id-digit = Plugin.ID ne peut pas commencer par un chiffre
settings-plugin-error-table-full = Impossible d'ajouter d'autres plugins
settings-plugin-error-same-id = Annulé par l'utilisateur

## Texts of MATSU Editor: マクロ

settings-macro-dir-ref = ...
settings-macro-dir-ref-name = Parcourir pour choisir le dossier des macros
settings-macro-python-ref = ...
settings-macro-python-ref-name = Parcourir pour choisir le dossier de Python
settings-macro-list = Macros définies

## Texts of MATSU Editor: プラグイン

settings-plugin-enable-one = Activer(&V)
settings-plugin-disable-one = Désactiver(&N)
settings-plugin-run-test = Tester(&T)
settings-plugin-list-id = ID
settings-plugin-agreed = Fichiers acceptés
settings-plugin-state-enabled = Activé
settings-plugin-state-disabled = Désactivé
settings-plugin-state-changed = Modifié (arrêté)
settings-plugin-state-stopped = Arrêté (échecs répétés)
settings-plugin-state-not-found = Introuvable
settings-plugin-state-added-enabled = Ajouté, activé
settings-plugin-state-updated-enabled = Mis à jour, activé
settings-plugin-state-added-with-reason = Ajouté ({ $reason })
settings-plugin-state-updated-with-reason = Mis à jour ({ $reason })
settings-plugin-unsupported-dll = Les plugins DLL ne sont pas utilisables
settings-plugin-unsupported-vbscript = VBScript n'est pas utilisable
settings-plugin-unsupported-no-type = Aucun type n'est indiqué
settings-plugin-unsupported-type = Le type « { $kind } » n'est pas utilisable
settings-plugin-error-id-too-long = Plugin.ID est limité à 63 caractères
settings-plugin-error-folder-too-long = Le nom du dossier est limité à 63 caractères
settings-plugin-box-yes = Oui
settings-plugin-box-no = Non
settings-plugin-box-add = Ajouter
settings-plugin-box-skip = Ne pas ajouter
settings-plugin-box-enable = Activer
settings-plugin-choose-zip = Choisissez un fichier ZIP
settings-plugin-add-question = Voulez-vous ajouter le plugin « { $folder } » ? (L'ajouter ne suffit pas à l'exécuter)
settings-plugin-enable-question = Voulez-vous activer le plugin « { $name } » ?
settings-plugin-definition-unreadable = Impossible de lire le fichier de définition du plugin (plugin.def)
settings-plugin-folder-not-found = Dossier du plugin introuvable
settings-plugin-files-unreadable =
    Impossible de vérifier les fichiers du plugin
    Raison : { $reason }
settings-plugin-files-changed = Les fichiers du plugin ont changé pendant votre vérification. Appuyez de nouveau sur « Activer »
settings-plugin-test-no-window = Il n'y a pas de fenêtre de document où exécuter le plugin
settings-plugin-test-not-enabled = La case « Activer les plugins » n'est pas cochée. Cochez-la, cliquez sur OK pour enregistrer, puis réessayez
settings-plugin-test-not-saved = Cliquez sur OK pour enregistrer « Activer les plugins », puis réessayez
settings-plugin-confirm-name = Nom : { $value }
settings-plugin-confirm-author = Auteur : { $value }
settings-plugin-confirm-version = Version : { $value }
settings-plugin-confirm-url = Site de distribution : { $value }
settings-plugin-confirm-folder = Dossier : { $value }
settings-plugin-confirm-none = (aucune information)
settings-plugin-confirm-folder-not-found = (introuvable)
settings-plugin-confirm-when = S'exécute :
settings-plugin-confirm-languages = Langages (interpréteurs) :
settings-plugin-confirm-item = • { $text }
settings-plugin-confirm-language = { $language } ({ $interpreter })
settings-plugin-confirm-unknown-language = Type inconnu de MATSU Editor (.{ $extension })
settings-plugin-confirm-warning = Ce plugin s'exécute avec vos droits, sans aucune restriction. N'activez que des plugins qui viennent d'une source de confiance.
settings-plugin-when-command = Uniquement lorsque vous le choisissez dans un menu, dans la barre d'outils ou au clavier
settings-plugin-when-editor-start = Automatiquement à l'ouverture d'une fenêtre
settings-plugin-when-editor-end = Automatiquement à la fermeture d'une fenêtre
settings-plugin-when-document-open = Automatiquement après l'ouverture d'un fichier
settings-plugin-when-document-close = Automatiquement avant la fermeture d'un fichier
settings-plugin-when-before-save = Automatiquement avant l'enregistrement d'un fichier
settings-plugin-when-after-save = Automatiquement après l'enregistrement d'un fichier
settings-plugin-when-outline = Lors de l'analyse de la structure
settings-plugin-when-smart-indent = Automatiquement après la saisie d'un saut de ligne, etc.
settings-plugin-when-complement = Lors de la recherche de suggestions de complétion
settings-plugin-when-unknown = (la définition n'indique pas quand)

## シェル

settings-terminal-group-shell = Shell
settings-terminal-shell = Ligne de commande(&C) :
settings-terminal-example-windows = Exemple : cmd.exe /K title "MATSU Editor"    pwsh.exe -NoLogo
settings-terminal-example-unix = Exemple : /bin/zsh -l    /usr/bin/fish --login
settings-terminal-shell-note =
    Indiquez le programme et ses arguments comme sur une ligne de commande.
    Si ce champ est vide, le shell par défaut de l'environnement est utilisé
    (PowerShell sous Windows, le shell de connexion sous macOS et Linux).
    Sous macOS et Linux, ~ et $HOME ne sont pas développés.
settings-terminal-group-scrollback = Historique de défilement
settings-terminal-scrollback = Lignes à conserver(&L) :
settings-terminal-scrollback-note = De 0 à 50000 lignes. Chaque onglet utilise environ 29 Mo de mémoire pour 10000 lignes.
settings-terminal-new-tabs-note =
    Le shell et le nombre de lignes s'appliquent aux onglets de shell ouverts à partir de maintenant.
    Les onglets déjà ouverts ne changent pas.
settings-terminal-group-keyboard = Clavier
settings-terminal-option-as-meta = Utiliser Option comme Meta(&M)
settings-terminal-option-as-meta-note =
    Activé : Option + une touche envoie ESC suivi de cette touche.
    Désactivé : le caractère obtenu avec Option est saisi.
settings-terminal-problem-quote = Un guillemet n'est pas fermé. En l'état, le shell par défaut sera utilisé.
settings-terminal-problem-no-program = Il n'y a pas de programme. En l'état, le shell par défaut sera utilisé.

## ワンライナー

settings-oneliner-name = Nom(&N)
settings-oneliner-id = Id :
settings-oneliner-command = Commande(&C)
settings-oneliner-register = Définir(&A)
settings-oneliner-output = Emplacement du résultat(&O)
settings-oneliner-output-replace = Remplacer
settings-oneliner-output-next-line = Insérer à la ligne suivante
settings-oneliner-output-window = Fenêtre de sortie
settings-oneliner-note =
    Le texte sélectionné (tout le document si rien n'est sélectionné) est envoyé sur l'entrée standard, et la sortie est placée à l'emplacement du résultat.
    Écrivez la commande sur une seule ligne. Le shell est celui de la page « Shell ».
    Un numéro sans commande n'est pas défini.
    Pour envoyer du texte à une IA générative, utilisez la page « IA générative ».
    Un emplacement dont l'état est « Emplacement d'IA générative » n'est pas exécuté. Il n'a pas pu être déplacé vers la page « IA générative » et ne peut pas être modifié ici (libérez de la place dans cette page : il y sera déplacé au prochain démarrage).
settings-oneliner-list = Unilignes définis
settings-oneliner-list-number = N°
settings-oneliner-list-name = Nom
settings-oneliner-list-command = Commande
settings-oneliner-list-output = Emplacement du résultat
settings-oneliner-list-state = État
settings-oneliner-state-ai = Emplacement d'IA générative
settings-oneliner-problem-name-break = Un nom ne peut pas contenir de saut de ligne.
settings-oneliner-problem-command-break = Une commande ne peut pas contenir de saut de ligne. Écrivez-la sur une seule ligne.
settings-oneliner-problem-name-too-long = Le nom est trop long. Il est limité à { $max } caractères (un emoji, par exemple, compte pour 2).
settings-oneliner-problem-command-too-long = La commande est trop longue. Elle est limitée à { $max } caractères (un emoji, par exemple, compte pour 2).
settings-oneliner-problem-no-command = Impossible de définir un uniligne sans commande. Écrivez une commande ou effacez le nom.
settings-oneliner-problem-ai-slot = C'est encore un emplacement d'IA générative : il ne peut pas être modifié. Libérez de la place dans la page « IA générative » : il y sera déplacé au prochain démarrage.

## 生成 AI

settings-ai-modes-note =
    Le mode « a » envoie tel quel le texte sélectionné (tout le document si rien n'est sélectionné). Le mode « b » l'envoie avec les instructions que vous saisissez.
    Écrivez une commande capable de lire l'invite sur l'entrée standard.
settings-ai-name = Nom(&N)
settings-ai-id = Id :
settings-ai-command = Commande(&C)
settings-ai-register = Définir(&A)
settings-ai-output = Emplacement du résultat(&O)
settings-ai-output-replace = Remplacer
settings-ai-output-next-line = Insérer à la ligne suivante
settings-ai-output-log-only = Onglet du journal seulement
settings-ai-ask = Demander confirmation avant l'envoi(&K)
settings-ai-template = Modèle(&T)
settings-ai-template-none = (choisissez)
settings-ai-template-claude-code = Claude Code
settings-ai-template-codex-cli = Codex CLI
settings-ai-put-template = Insérer le modèle(&I)
settings-ai-template-note =
    Le modèle insère un exemple dans « Commande » et règle l'emplacement du résultat sur « Insérer à la ligne suivante ». Il ne contient pas d'instructions.
    Le texte sélectionné est transmis tel quel comme invite sur l'entrée standard.
    Le contenu du modèle peut changer selon la version de l'outil d'IA.
settings-ai-log-note =
    Le contenu envoyé et les réponses restent dans un onglet de journal en lecture seule. Le texte peut être transmis à un service externe.
    MATSU Editor ne peut pas savoir si la commande désactive les outils de l'IA.
    Écrivez la commande sur une seule ligne. Le shell est celui de la page « Shell ». Un numéro sans commande n'est pas défini.
settings-ai-list = Destinations d'IA générative
settings-ai-list-number = N°
settings-ai-list-name = Nom
settings-ai-list-command = Commande
settings-ai-list-output = Emplacement du résultat
settings-ai-list-ask = Confirmation
settings-ai-ask-yes = Oui
settings-ai-ask-no = Non
