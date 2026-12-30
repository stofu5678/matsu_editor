### The texts of 外部コマンド実行.
###
### Sakura Editor has no French. All the texts were written for MATSU Editor (docs/translation/fr.md).

## The dialog 「ファイル名を指定して実行」

exec-dialog-title = Exécuter une commande externe
exec-dialog-name = Nom(N)
exec-dialog-note = [Note] $F=nom du fichier édité, $$=$
exec-dialog-get-stdout = Récupérer la sortie standard(S)
exec-dialog-redirect = Rediriger la sortie standard vers
exec-dialog-to-output = Fenêtre de sortie(O)
exec-dialog-to-window = Fenêtre en cours d'édition(C)
exec-dialog-send-stdin = Envoyer sur l'entrée standard(I)
exec-dialog-cur-dir = Répertoire courant(R)
exec-dialog-run = Exécuter(E)

## Texts of MATSU Editor in the same dialog

exec-dialog-command-hint = Commande
exec-dialog-cur-dir-hint = Répertoire courant
exec-dialog-history = Historique
exec-dialog-no-history = (Historique vide)
exec-dialog-command-history = Historique des commandes
exec-dialog-cur-dir-history = Historique des répertoires courants
exec-dialog-browse-command = Parcourir pour choisir la commande
exec-dialog-browse-cur-dir = Parcourir pour choisir le répertoire courant

## The box while a command runs (the first text is its name for a screen reader), and what stops a command from running

exec-running-name = Commande en cours d'exécution
exec-running-title = Commande en cours d'exécution...
exec-running-stopping = Arrêt en cours...
exec-busy = Une autre commande est en cours d'exécution. Attendez qu'elle soit terminée, puis réessayez.
exec-failed =
    L'exécution de la commande a échoué.
    { $command }
    { $reason }
