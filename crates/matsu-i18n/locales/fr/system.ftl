### The texts of the parts without a window of their own: the output of commands, printing, the dialogs and the
### windows of the system, and the settings of an older place. The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## Texts of Sakura Editor

system-box-title = MATSU Editor ({ $bits })
system-exec-stopped = Arrêté.
system-exec-exit-code = Code de sortie : { $code }

## Texts of MATSU Editor: the dialogs of the system for files

system-dialog-unavailable = La boîte de dialogue de fichiers est inutilisable : { $reason }
system-dialog-failed = La boîte de dialogue de fichiers a échoué : { $reason }
system-portal-failed = le portail a renvoyé un échec
system-portal-no-name = La connexion D-Bus n'a pas de nom
system-portal-no-answer = Le portail ne répond pas

## Texts of MATSU Editor: printing

system-print-no-dialog = Impossible d'afficher la boîte de dialogue d'impression
system-print-no-token = La réponse du portail d'impression ne contient pas de jeton
system-print-failed = L'impression a échoué
system-print-saved-instead = Le portail d'impression est inutilisable ({ $reason }). Le PDF a été enregistré dans { $path }
system-print-not-saved = Le portail d'impression est inutilisable ({ $reason }). Le PDF ne peut pas non plus être enregistré : { $error }
system-print-bad-paper = La taille du papier n'est pas valide
system-print-no-pdf = Impossible de créer le PDF : { $reason }
system-print-unreadable-font = Impossible de lire la police
system-print-no-font = La police d'impression { $font } est introuvable ({ $variable } permet d'en indiquer une)
system-print-dialog-error = Erreur { $code } de la boîte de dialogue d'impression
system-print-no-printer = Impossible d'ouvrir l'imprimante { $printer }
system-print-no-resolution = Impossible d'obtenir la résolution de l'imprimante
system-print-cannot-make-font = Impossible de créer la police d'impression { $font }
system-print-cannot-start = Impossible de commencer l'impression
system-print-cannot-start-page = Impossible de commencer une page
system-print-cannot-draw = Impossible de dessiner le texte
system-print-cannot-end-page = Impossible de terminer une page
system-print-cannot-end = Impossible de terminer l'impression

## Texts of MATSU Editor: the association of file types (Linux)

system-association-not-installed = { $file } est introuvable. Installez MATSU Editor à partir du .deb ou du .rpm, ou placez ce fichier dans ~/.local/share/applications/ comme l'indique le README.txt du tar.gz.
system-association-busy = Une autre instance de MATSU Editor modifie les mêmes associations. Attendez qu'elle ait terminé, puis cliquez de nouveau.

## Texts of MATSU Editor: what the system cannot do with a window or an input method

system-not-win32-window = ce n'est pas une fenêtre Win32
system-doc-icon-unsupported = sur ce système, l'icône d'une fenêtre ne peut pas changer selon le document
system-ime-unsupported = sur ce système, un programme ne peut pas activer ou désactiver l'IME ni choisir son mode de saisie
system-ime-no-context = impossible d'obtenir le contexte de saisie
system-reconvert-unsupported = sur ce système, un programme ne peut pas lancer une reconversion (lancez-la depuis la méthode de saisie du japonais)
system-reconvert-not-accepted = la méthode de saisie du japonais utilisée n'accepte pas la reconversion
system-reconvert-refused = la méthode de saisie du japonais n'a pas accepté la reconversion
system-window-placement = Disposition des fenêtres (un compositeur Wayland n'autorise pas un programme à déplacer ses fenêtres)
system-window-topmost = Toujours au premier plan
system-window-restore = Rétablissement de la taille de la fenêtre
system-window-work-area = Obtention de la zone de travail
system-window-position = Obtention de la position de la fenêtre
system-window-move = Déplacement de la fenêtre
system-window-change-topmost = Changement de « Toujours au premier plan »
system-window-not-appkit = Fenêtre qui n'est pas une fenêtre AppKit
system-window-main-thread = Obtention de l'écran sur le thread principal
system-window-screen = Obtention de l'écran

## Texts of MATSU Editor: the settings of an older place, told once at the start
## $from and $to: a file or a folder

system-settings-copied = Les paramètres du dossier du programme ont été copiés dans l'emplacement de l'utilisateur (de { $from } vers { $to } ; le fichier d'origine est conservé tel quel)
system-settings-not-copied = Les paramètres du dossier du programme ({ $from }) n'ont pas pu être repris dans l'emplacement de l'utilisateur ({ $to }) : { $reason }. MATSU Editor démarre avec les paramètres initiaux. Si nécessaire, copiez-les à la main
system-settings-migrated = Les paramètres de { $old } ont été repris (copiés de { $from } vers { $to } ; les anciens fichiers sont conservés tels quels)
system-settings-migrated-partly = Les paramètres de { $old } ont été repris (copiés de { $from } vers { $to } ; les anciens fichiers sont conservés tels quels). Nombre d'autres fichiers qui n'ont pas pu être copiés : { $count }
system-settings-not-migrated = Les paramètres de { $old } n'ont pas pu être repris : { $reason } (les fichiers de { $from } n'ont pas été modifiés)
