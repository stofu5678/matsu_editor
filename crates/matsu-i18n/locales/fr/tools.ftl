### The texts of the one-liners, of sending to a generative AI (the two windows before it, the log), of the options
### of a plugin, of running on a database, and of the shell tab.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## ワンライナー: the dialog

oneliner-title = Saisir un uniligne et l'exécuter
oneliner-run = Exécuter(E)
oneliner-register = Ajouter(T)...
oneliner-place = Emplacement du résultat
oneliner-replace = Remplacer(R)
oneliner-next-line = Insérer à la ligne suivante(N)
oneliner-output = Fenêtre de sortie(O)
oneliner-input-note = Le texte sélectionné (à défaut, tout le document) est envoyé sur l'entrée standard.
oneliner-line-hint = Uniligne (ex. : sort -u)
oneliner-name-hint = Nom
oneliner-history = Historique
oneliner-no-history = (Historique vide)
oneliner-register-ok = Ajouter
oneliner-register-back = Retour
oneliner-no-line = Saisissez un uniligne.
oneliner-no-line-to-register = Saisissez l'uniligne à ajouter.
oneliner-registered = Ajouté comme uniligne { $number }.
oneliner-error-full = Tous les emplacements d'uniligne ({ $max }) sont utilisés. Libérez de la place dans les paramètres.
oneliner-error-empty = L'uniligne est vide.
oneliner-error-line-break = Le nom et l'uniligne doivent tenir chacun sur une seule ligne.
oneliner-error-name-too-long = Le nom est trop long.
oneliner-error-line-too-long = L'uniligne est trop long.
oneliner-error-cannot-register = Impossible de l'ajouter : { $reason }

## ワンライナー: the messages of a run

oneliner-not-registered = L'uniligne { $number } n'est pas défini.
oneliner-ai-slot = Cet emplacement est réservé à l'IA générative. Déplacez son contenu vers les paramètres de l'IA générative.
oneliner-cannot-edit = Cette fenêtre n'est pas modifiable : l'uniligne n'est pas exécuté.
oneliner-canceled = L'uniligne a été arrêté.
oneliner-failed =
    L'exécution de l'uniligne a échoué.
    { $line }
    { $reason }
oneliner-error-shell =
    Impossible d'utiliser les paramètres du shell.
    { $reason }
oneliner-error-encoding = Le texte à envoyer contient des caractères (des emojis, par exemple) que l'encodage du shell (cmd) ne peut pas représenter. L'uniligne n'a pas été exécuté.
oneliner-error-input =
    Impossible de lire le texte à envoyer.
    { $reason }
oneliner-error-shell-start =
    Impossible de démarrer le shell { $program }.
    { $reason }
oneliner-error-output-too-large = La sortie a dépassé { $size } Mio : l'exécution a été arrêtée. Le document n'a pas été modifié.
oneliner-error-input-unchanged =
    Impossible de lire le texte à envoyer. Le document n'a pas été modifié.
    { $reason }
oneliner-error-cannot-insert =
    Impossible d'insérer le résultat dans le document. Le document n'a pas été modifié.
    { $reason }
oneliner-stderr = Sortie d'erreur standard
oneliner-truncated = (la suite est omise)
oneliner-powershell-hint = $input permet de lire la sélection (exemple : $input | ForEach-Object {"{"} $_.ToUpper() {"}"})
oneliner-document-changed = Le document a changé : le résultat n'a pas été inséré.
oneliner-log-busy = Une autre commande était en cours d'exécution : l'uniligne a été arrêté.
oneliner-log-closed = Le document a été fermé : l'uniligne a été arrêté.
oneliner-log-canceled = Arrêté avec Annuler.

## 生成 AI: the menu and the messages

ai-send-plain-menu = Envoyer tel quel
ai-send-plain-notice = Le texte sélectionné est envoyé tel quel, comme invite
ai-send-plain-notice-document = Tout le document est envoyé tel quel, comme invite
ai-send-not-registered = La destination d'IA générative { $number } n'est pas définie.
ai-send-no-destination = Aucune destination d'IA générative n'est définie.
ai-send-cannot-edit = Cette fenêtre n'est pas modifiable : rien n'est envoyé à l'IA générative.
ai-send-no-text = Il n'y a pas de texte à envoyer. Rien n'a été envoyé à l'IA générative.
ai-send-cannot-read =
    Impossible de lire le texte à envoyer.
    { $reason }
ai-send-no-folder =
    Impossible de créer le dossier de travail.
    { $reason }
ai-send-declined = Vous avez choisi de ne pas envoyer le texte à l'IA générative. Rien n'a été envoyé.
ai-send-not-shown = La fenêtre de confirmation n'a pas pu être affichée : rien n'a été envoyé.
ai-send-changed = Le document ou les paramètres ont changé : rien n'a été envoyé.
ai-send-document-changed = Le document a changé : rien n'a été envoyé.
ai-send-no-log = Impossible d'ouvrir le journal de l'IA : rien n'a été envoyé.
ai-send-recorded = Enregistré dans le journal de l'IA (« { $command } »)
ai-send-recorded-part = Seul le début est enregistré dans le journal de l'IA (« { $command } »)
ai-send-not-recorded = Il n'en reste aucune trace dans le journal de l'IA.
ai-send-log-declined = Non envoyé. « { $button } » a été choisi dans la fenêtre de confirmation, ou la fenêtre a été fermée.
ai-send-move-failed = Les emplacements d'IA générative des unilignes n'ont pas pu être déplacés vers les destinations d'IA générative ([AI]) : { $reason }. Ils ne fonctionneront pas tant qu'ils n'auront pas été déplacés.
ai-send-moved =
    { $count ->
        [one] { $count } emplacement d'IA générative des unilignes a été déplacé
       *[other] { $count } emplacements d'IA générative des unilignes ont été déplacés
    } vers les destinations d'IA générative ([AI]). Les raccourcis clavier, menus personnalisés, barres d'outils et macros (F_ONELINER_n, OneLinern) qui appelaient un emplacement déplacé ne l'atteignent plus.
ai-send-move-full =
    Les destinations d'IA générative ([AI]) sont toutes occupées : { $count ->
        [one] { $count } emplacement d'IA générative des unilignes n'a pas pu être déplacé. Tant qu'il n'y a pas de place, il ne fonctionne pas.
       *[other] { $count } emplacements d'IA générative des unilignes n'ont pas pu être déplacés. Tant qu'il n'y a pas de place, ils ne fonctionnent pas.
    }

## 生成 AI: the window before sending

ai-confirm-title = Confirmation avant l'envoi à l'IA
ai-confirm-send = Envoyer
ai-confirm-dont-send = Ne pas envoyer
ai-confirm-dont-ask = Ne plus demander (pour cette destination seulement)
ai-confirm-destination = Destination : { $name }
ai-confirm-command = Commande : { $command }
ai-confirm-counts = Caractères : { $chars } / Lignes : { $lines } / { $size }
ai-confirm-counts-at-least = Caractères : au moins { $chars } / Lignes : { $lines } / { $size }
ai-confirm-large = Le texte est volumineux (plus de { $size }). Vérifiez que vous voulez vraiment tout envoyer. « { $button } » est sélectionné au départ.
ai-confirm-secrets = Avertissement : lignes susceptibles de contenir des secrets (clés API, jetons, clés privées, etc.) : { $count }. Elles sont affichées en partie masquées.
ai-confirm-secret-line = Ligne { $line } ({ $kinds }) : { $text }
ai-confirm-secret-separator = ,{" "}
ai-confirm-secret-api-key = clé API (sk-)
ai-confirm-secret-github = jeton GitHub
ai-confirm-secret-gitlab = jeton GitLab
ai-confirm-secret-aws = clé d'accès AWS
ai-confirm-secret-private-key = clé privée
ai-confirm-secret-slack = jeton Slack
ai-confirm-secret-google = clé API Google
ai-confirm-secret-stripe = clé Stripe
ai-confirm-secret-jwt = JWT
ai-confirm-secret-bearer = jeton Bearer
ai-confirm-secret-url-password = mot de passe dans une URL
ai-confirm-more-secrets = Autres lignes : { $count }
ai-confirm-text = Texte à envoyer (début et fin ; les parties susceptibles d'être des secrets sont masquées)
ai-confirm-empty = (vide)
ai-confirm-omitted = (lignes omises : { $count })
ai-confirm-partly-checked = Le texte est volumineux : la recherche de secrets n'a porté que sur le début. Le nombre de caractères indiqué est inférieur au nombre réel.
ai-confirm-tools-note = MATSU Editor ne peut pas vérifier que les options de cette commande désactivent réellement les outils de l'IA.
ai-confirm-secrets-note = La recherche de secrets se fonde sur la forme du texte. Certains secrets ne sont pas détectés.
ai-confirm-text-name = Texte à envoyer
ai-confirm-secrets-name = Lignes susceptibles de contenir des secrets

## 生成 AI: the window with instructions

ai-ask-title = Envoyer à l'IA avec des instructions
ai-ask-instructions = Instructions (que faire)
ai-ask-hint = Écrivez ce qu'il faut faire (ex. : Traduis en anglais)
ai-ask-history = Instructions précédentes (cliquez pour insérer ; dans le champ vide, ↑ et ↓ permettent aussi de choisir)
ai-ask-destinations = Destination
ai-ask-lead = Les instructions et le texte sélectionné sont réunis, puis envoyés tels quels sur l'entrée standard
ai-ask-lead-empty = Les instructions sont vides. Saisissez-les pour voir ici ce qui sera envoyé (pour l'instant, seul le texte sélectionné est affiché)
ai-ask-lead-document = Les instructions et tout le document sont réunis, puis envoyés tels quels sur l'entrée standard
ai-ask-lead-empty-document = Les instructions sont vides. Saisissez-les pour voir ici ce qui sera envoyé (pour l'instant, seul le document entier est affiché)
ai-ask-instructions-name = Instructions
ai-ask-history-name = Instructions précédentes

## AI ログ

ai-log-caption = Journal de l'IA
ai-log-tooltip = Journal de l'IA : textes envoyés à l'IA générative et réponses (gardés seulement en mémoire, effacés à la fermeture de l'onglet)
ai-log-header = Journal de l'IA : textes envoyés à l'IA générative et réponses (gardés seulement en mémoire, jamais écrits dans un fichier ; effacés à la fermeture de l'onglet)
ai-log-empty = Il n'y a encore aucun enregistrement.
ai-log-started = Début : { $time }
ai-log-running = État : { $running }
ai-log-running-word = en cours d'exécution
ai-log-ended = État : code de sortie { $code }, { $time }
ai-log-ended-without-code = État : pas de code de sortie, { $time }
ai-log-seconds = { $seconds } s
ai-log-minutes = { $minutes } min { $seconds } s
ai-log-mode-a = Mode : a (texte sélectionné envoyé tel quel)
ai-log-mode-a-document = Mode : a (tout le document envoyé tel quel)
ai-log-mode-b = Mode : b (envoyé avec des instructions)
ai-log-mode-a-not-sent = Mode : a (non envoyé)
ai-log-mode-b-not-sent = Mode : b (non envoyé)
ai-log-command-line = Ligne de commande
ai-log-instructions = Instructions
ai-log-input = Entrée
ai-log-answer = Réponse (sortie standard)
ai-log-stderr = Sortie d'erreur standard
ai-log-characters =
    {" "}({ $count ->
        [one] { $count } caractère
       *[other] { $count } caractères
    })
ai-log-cut = Le texte est long : seuls les { $size } premiers Kio sont conservés (taille d'origine : { $original } octets).
ai-log-none = (vide)

## プラグインの設定 (the dialog IDD_PLUGIN_OPTION)

plugin-option-title = Paramètres du plugin { $name }
plugin-option-note = Définissez les options du plugin
plugin-option-none = Aucune option à définir
plugin-option-item = Élément
plugin-option-value = Valeur
plugin-option-value-label = Valeur :
plugin-option-readme = ReadMe(M)
plugin-option-select-folder = Sélection : { $label }

## プラグインの設定: texts of MATSU Editor

plugin-option-cannot-save =
    Impossible d'enregistrer les options
    Raison : { $reason }
plugin-option-list-name = Options
plugin-option-row-name = { $label }, { $value }
plugin-option-on = Activé
plugin-option-off = Désactivé
plugin-option-browse-name = Sélectionner un dossier
plugin-option-up-name = Augmenter
plugin-option-down-name = Diminuer

## データベースで実行

database-no-place = Impossible de déterminer l'emplacement du fichier de paramètres des connexions aux bases de données (databases.ini).
database-cannot-read =
    Impossible de lire le fichier de paramètres des connexions.
    { $path }
    { $reason }
database-no-default =
    La connexion à la base de données à utiliser n'est pas définie.
    { $path }
    Dans ce fichier, écrivez dans Default= de la section [Database] la partie « nom » d'une section [Connection.nom].
    Pour simplement choisir une connexion et lancer l'exécution, utilisez « { $command } » du menu Outils.
database-cannot-use =
    La connexion est inutilisable.
    { $path }
    { $reason }
database-problem-name = Le nom de connexion { $name } n'est pas utilisable.
database-problem-kind = Kind={ $value } de la connexion { $name } est un type inconnu.
database-problem-encoding = Le nom d'encodage { $value } de la connexion { $name } est inconnu.
database-problem-no-command = La connexion { $name } n'a pas de Command=.
database-problem-no-default = La connexion indiquée par Default={ $name } ne figure pas dans le fichier.
database-example-question =
    Le fichier de paramètres des connexions aux bases de données n'existe pas.
    { $path }
    Voulez-vous créer un fichier avec des exemples ?
database-example-create = Créer
database-example-dont-create = Ne pas créer
database-example-made =
    Le fichier a été créé.
    { $path }
    Choisissez la connexion à utiliser et écrivez son nom dans Default= de [Database]. Les exemples pour psql, mysql et sqlite3 ont été vérifiés avec les logiciels clients eux-mêmes, mais pas ceux pour sqlplus, sqlcmd et bq. Dans tous les exemples, remplacez les noms d'hôte, de base de données, etc. par les vôtres. N'écrivez pas de mot de passe.
database-example-failed =
    Impossible de créer le fichier.
    { $path }
    { $reason }
database-choose-title = Choisir une connexion et exécuter sur la base de données
database-choose-message = Choisissez la connexion à utiliser.
database-choose-password = (la commande semble contenir un mot de passe : { $word }. Exécution impossible)
database-choose-problems = Certaines connexions sont inutilisables. { $problems }
database-choose-row-name = { $name }, { $kind }, { $command }
database-choose-none =
    Il n'y a aucune connexion à choisir.
    { $path }
    Écrivez une section [Connection.nom] dans ce fichier.
database-password =
    La commande de la connexion { $name } semble contenir un mot de passe ({ $word }).
    N'écrivez pas le mot de passe dans la commande : utilisez plutôt le mécanisme d'authentification du client (~/.pgpass, mysql_config_editor, Oracle Wallet, gcloud auth, authentification intégrée de Windows, etc.). La commande n'est pas exécutée.
database-save-question =
    { $title }
    a été modifié. Voulez-vous l'enregistrer avant de l'exécuter sur la base de données ?
database-save-yes = Oui
database-save-no = Non
database-not-saved = Le SQL ne peut pas être exécuté sur la base de données sans être enregistré dans un fichier.
database-file-name-unreadable = Le nom du fichier n'est pas lisible comme du texte : exécution impossible.
database-cannot-run =
    Impossible d'exécuter la commande avec la connexion { $name }.
    { $reason }
database-error-no-file = Il n'y a pas de fichier à exécuter.
database-error-file-name = Le nom du fichier contient un caractère ({ $character }) qui ne peut pas être transmis à la commande en toute sécurité. Renommez le fichier avant de l'exécuter. Si la commande de la connexion est une commande unique qui commence par un client comme psql ou mysql, les noms avec des espaces, etc. sont aussi utilisables.
database-error-character-space = espace
database-error-character-wide-space = espace pleine chasse
database-error-escape = Dans la commande de la connexion, $F est directement précédé de \ ou ^. Le nom du fichier ne peut pas être transmis en toute sécurité : réécrivez la commande.
database-error-too-long = La commande est trop longue ({ $max } caractères au maximum). Raccourcissez le chemin du fichier ou la commande de la connexion.

## シェルのタブ

terminal-title = Shell : { $title }
terminal-caption-ended = { $title } (terminé)
terminal-no-name = Shell
terminal-ended = Le shell s'est terminé
terminal-ended-with-code = Le shell s'est terminé (code de sortie { $code })
terminal-close-one = Un shell est en cours d'exécution. Si vous le fermez, le shell et les programmes qui s'y exécutent se termineront. Voulez-vous le fermer ?
terminal-close-many = { $count } shells sont en cours d'exécution. Si vous les fermez, les shells et les programmes qui s'y exécutent se termineront. Voulez-vous les fermer ?
terminal-paste-question = { $lines } lignes de texte vont être collées. Dans un shell, les lignes collées peuvent être exécutées comme des commandes, une à chaque saut de ligne. Voulez-vous les coller ?
terminal-link-question =
    Voulez-vous ouvrir ce lien dans le navigateur ?
    { $address }
terminal-link-refused =
    Ce lien ne peut pas être ouvert. Seuls les liens http et https le peuvent (les adresses avec un nom d'utilisateur ne sont pas ouvertes non plus).
    { $address }
