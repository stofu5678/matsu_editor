### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## Texts of Sakura Editor

macro-cannot-write = Impossible de créer le fichier de macro. { $path } : { $reason }
macro-nothing-to-save = Il n'y a aucune macro à enregistrer. Seules les macros clavier peuvent l'être.
macro-registered-failed = L'exécution de la macro { $number } ({ $file }) a échoué.
plugin-zip-unreadable = Impossible d'accéder au fichier ZIP ({ $reason })
macro-running = Macro en cours d'exécution...

## Texts of MATSU Editor: macros

macro-continue = Continuer
macro-box-title = Macro MATSU Editor
macro-box-abort = Abandonner
macro-box-retry = Réessayer
macro-box-ignore = Ignorer
macro-box-yes = Oui
macro-box-no = Non
macro-box-try-again = Recommencer
macro-box-continue = Continuer
macro-open-button = Ouvrir
macro-save-title = Enregistrer la macro clavier dans un fichier
macro-save-button = Enregistrer
macro-load-title = Charger une macro clavier
macro-load-button = Charger
macro-run-title = Exécuter une macro
macro-run-button = Exécuter
macro-type-every-macro = Toutes les macros prises en charge
macro-type-key-macro = Macro clavier
macro-output = Sortie de la macro
macro-output-running = Sortie de la macro (en cours)
macro-output-stop = Arrêter
macro-output-close = Fermer
macro-output-lines = Sortie
macro-output-line-rest =
    { $count ->
        [one] … ({ $count } caractère de plus)
       *[other] … ({ $count } caractères de plus)
    }

## Texts of MATSU Editor: why a macro does not run

macro-busy = Une macro est en cours d'exécution
macro-no-temporary-folder = Impossible de créer un dossier temporaire : { $reason }
macro-bad-text = Texte de la macro : { $reason }
macro-unknown-kind = Le type de macro { $kind } n'est pas utilisable. Utilisez l'un des types suivants : mac, mjs, js, cjs, ts, py, rb, php, ps1, pl, lua, mruby, upy
macro-unknown-extension = { $path } : l'extension d'une macro doit être l'une des suivantes : .mac, .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby, .upy
macro-unknown-script-extension = { $path } : l'extension d'une macro doit être l'une des suivantes : .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby, .upy
macro-calls-itself = { $path } : la macro s'appelle elle-même
macro-nested-too-deep = { $path } : trop de macros imbriquées ({ $max } niveaux au maximum)
macro-only-on-macos = Les macros { $language } ne s'exécutent que sous macOS (osascript est nécessaire)
macro-cannot-prepare = La préparation de la macro a échoué : { $reason }
macro-cannot-read = Impossible de lire { $path } (enregistrez-le en UTF-8) : { $reason }
macro-cannot-start = Impossible de démarrer { $language } ({ $program }) : { $reason }. Vérifiez qu'il est installé et que son emplacement est correct
macro-cannot-choose-file = Impossible de choisir un fichier : { $reason }

## Texts of MATSU Editor: the run of a macro, in the panel and the status bar

macro-started = La macro { $name } démarre
macro-ended = Macro { $name } : { $result }
macro-result-timed-out = Exécution arrêtée : délai dépassé ({ $seconds } s)
macro-result-stopped = Exécution arrêtée
macro-result-ended = Exécution terminée normalement (code de sortie 0)
macro-result-failed = Exécution terminée avec une erreur (code de sortie { $code })
macro-result-crashed = Exécution terminée anormalement ({ $status })
macro-result-no-python = { $result }. Python est introuvable. Vérifiez qu'il est installé
macro-key-stopped = La macro clavier s'est arrêtée à l'appel { $count } ({ $name })
macro-key-stopped-because = La macro clavier s'est arrêtée à l'appel { $count } ({ $name }) : { $reason }

## Texts of MATSU Editor: why a plugin does not run
## 「有効にする」 is settings-plugin-enable-one, 「プラグインを有効にする」 is settings-plugin-enable, and OK is the button of the
## settings

plugin-waiting = Attente d'un plugin
plugin-command-unusable = Cette commande de plugin n'est pas utilisable pour le moment (plugin non activé ou non chargé)
plugin-not-registered = Ce plugin a été retiré
plugin-not-saved = Ce plugin n'est pas encore enregistré. Enregistrez avec OK, puis réessayez
plugin-no-definition = Impossible de lire plugin.def
plugin-not-enabled = Non activé. Appuyez sur « Activer », enregistrez avec OK, puis réessayez
plugin-files-changed = Arrêté, car ses fichiers ont changé. Appuyez de nouveau sur « Activer »
plugin-no-command = Ce plugin n'a pas de commande
plugin-jack-gone = Ce plugin n'utilise plus ce point d'accroche
plugin-jack-needs-resident = Seul un plugin résident (UseCache=1 dans [Wsh] ou Resident=1 dans [Matsu] de plugin.def) peut utiliser ce point d'accroche
plugin-unknown-handler = { $handler } ne peut pas être exécuté. Le gestionnaire d'un plugin doit avoir l'une des extensions suivantes : .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript (macOS seulement), .lua, .mruby, .upy
plugin-stopped = Arrêté après des échecs répétés. Appuyez de nouveau sur « Activer » pour le rétablir
plugin-stopped-short = Arrêté après des échecs répétés
plugin-call-running = L'appel précédent n'est pas encore terminé
plugin-handler-outside = { $handler } est en dehors du dossier du plugin. Seuls les fichiers de ce dossier peuvent être exécutés
plugin-file-not-agreed = { $path } a changé depuis que vous avez donné votre accord. Appuyez de nouveau sur « Activer »
plugin-files-too-large = Impossible de transmettre les fichiers du plugin : ils dépassent { $size } Mio
plugin-files-too-many = Impossible de transmettre les fichiers du plugin : ils sont trop nombreux

## Texts of MATSU Editor: the call of a plugin, in the panel, the status bar and the outline
## $name: the name of the plugin; $jack: the event, or Command; $handler: the file of the handler

plugin-busy = Plugin { $name } : exécution impossible pendant qu'un autre plugin ou une macro s'exécute
plugin-started = Plugin { $name } : { $jack } ({ $handler }) démarre
plugin-call = Plugin { $name } : { $jack } ({ $handler })
plugin-result-ended = Terminé normalement
plugin-result-failed = Terminé avec une erreur
plugin-result-died = Le processus du plugin s'est terminé ({ $reason })
plugin-message = Plugin { $name } : { $message }
plugin-jack-message = Plugin { $name } : { $jack } : { $message }
plugin-failed-because = Plugin { $name } : { $result } : { $reason }
plugin-ended-early = Plugin { $name } : arrêté avant la fin
plugin-now-stopped = Ce plugin a été arrêté après des échecs répétés. Appuyez de nouveau sur « Activer » pour le rétablir

## Texts of MATSU Editor: why a ZIP file of a plugin is not installed
## They stand after a line of settings-plugin-zip-not-installed or settings-plugin-zip-not-unpacked.
## $name: a path in the ZIP file

plugin-zip-not-zip = Impossible de le lire comme un fichier ZIP
plugin-zip-zip64 = Les fichiers ZIP64 ne sont pas pris en charge
plugin-zip-split = Les fichiers ZIP en plusieurs parties ne sont pas pris en charge
plugin-zip-encrypted = Les fichiers ZIP chiffrés ne sont pas pris en charge
plugin-zip-method = La méthode de compression de ce fichier ZIP n'est pas prise en charge
plugin-zip-too-large = Le fichier ZIP est trop volumineux (maximum : { $size } Mio)
plugin-zip-too-many-files = Le fichier ZIP contient trop de fichiers (maximum : { $count })
plugin-zip-contents-too-large = Le contenu du fichier ZIP est trop volumineux (maximum : { $size } Mio par fichier, { $total } Mio au total)
plugin-zip-not-one-folder = Le premier niveau du fichier ZIP doit contenir un seul dossier, celui du plugin
plugin-zip-bad-folder-name = Le nom du dossier d'un plugin est limité à { $max } caractères et ne peut pas commencer par un point
plugin-zip-unsafe-path = Un chemin n'est pas utilisable : { $name }
plugin-zip-special-file = Les liens et les fichiers de périphérique sont interdits : { $name }
plugin-zip-duplicate = Le même chemin existe deux fois : { $name }
plugin-zip-corrupt = Le contenu du fichier ZIP est endommagé : { $name }
plugin-zip-cannot-write = La décompression a échoué ({ $reason })
plugin-zip-id-characters = Plugin.ID contient un caractère interdit
