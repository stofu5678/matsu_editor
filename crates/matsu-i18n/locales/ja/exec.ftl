## The dialog 「ファイル名を指定して実行」, the box of the running command and their messages
## (`crates/matsu-ui/src/exec`).

exec-dialog-title = ファイル名を指定して実行
exec-dialog-name = 名前(N)
exec-dialog-command-placeholder = コマンド
exec-dialog-history = 履歴
exec-dialog-command-history = コマンドの履歴
exec-dialog-cur-dir-history = カレントディレクトリの履歴
exec-dialog-no-history = (履歴なし)
exec-dialog-browse-command = コマンドを参照
exec-dialog-browse-cur-dir = カレントディレクトリを参照
exec-dialog-note = [Note] $Fで編集中ファイル名, $$で$
exec-dialog-get-stdout = 標準出力を得る(S)
exec-dialog-redirect = 標準出力リダイレクト先
exec-dialog-to-output = アウトプットウィンドウ(O)
exec-dialog-to-window = 編集中のウィンドウ(C)
exec-dialog-send-stdin = 標準入力に送る(I)
exec-dialog-cur-dir = カレントディレクトリ(R)
exec-dialog-cur-dir-placeholder = カレントディレクトリ
exec-button-run = 実行(E)
exec-button-cancel = キャンセル(X)

exec-running-name = コマンド実行中
exec-running-title = コマンド実行中・・・
exec-running-stopping = 中断しています…

exec-error-busy = 別のコマンドを実行中です。終了してから実行してください。
# $command: the command line. $error: what the OS said.
exec-error-start =
    コマンド実行は失敗しました。

    { $command }

    { $error }
