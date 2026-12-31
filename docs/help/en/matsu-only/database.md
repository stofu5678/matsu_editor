<!-- ja: 6e7ff17ec4698996 -->
# Database

This feature has a command-line client of a database (`psql`, `mysql`, `sqlcmd`, `sqlite3`, `sqlplus`, `bq` and so on) run the SQL that you are editing, and shows the output in the Output Window.

MATSU Editor does not connect to the database itself. It runs the command that you wrote in `databases.ini`, in the same way as Run External Command. MATSU Editor does not keep your password.

## Functions

| Menu (Tool) | Function name | Macro | Default key |
|---|---|---|---|
| Run on Database | `F_PLSQL_COMPILE_ON_SQLPLUS` | `ExecSQLPLUS()` | `F10` |
| Show Database Output | `F_ACTIVATE_SQLPLUS` | `ActivateSQLPLUS()` | `Shift+F11` |
| Choose a Connection and Run on Database... | `F_PLSQL_COMPILE_ON_DATABASE_CHOICE` | `ExecDatabaseChoice()` | None |

The first two correspond to the functions of SAKURA Editor for Oracle (running in SQL*Plus and activating SQL*Plus). The function names, the macro names and the keys are the same as in SAKURA Editor. Only the texts of the menu were changed to speak of databases. The third is only in MATSU Editor.

## Setting up connections: databases.ini

Write the settings of the connections in `databases.ini`, in the same folder as `matsu.ini`.

```ini
[Database]
Default=work

[Connection.work]
Kind=postgresql
Command=psql -w -h db.example.com -d app -f $F
Encoding=utf-8
Folder=
```

| Item | Meaning |
|---|---|
| `Default` in `[Database]` | The name of the connection that **Run on Database** (`F10`) uses |
| `Kind` | The kind of database: `oracle`, `mysql`, `postgresql`, `sqlserver`, `sqlite`, `bigquery`, `other`. It only selects the forms in which error lines are looked for and the check for passwords. `Command` decides which command runs |
| `Command` | The command line to run (a template) |
| `Encoding` | The encoding of the output of the client: `auto` (the default), `utf-8`, `shift_jis`, `utf-16` |
| `InputEncoding` | The encoding of the text sent to the standard input. If you leave it out, it is the same as `Encoding` (UTF-8 for `auto`) |
| `Folder` | The folder in which the command runs. If it is empty, the folder of the document |

- `$F` in the template becomes the file name of the document. MATSU Editor puts it in quotation marks as the shell of the system needs, so write it as it is, as in `-f $F`. Write `$$` for `$` itself.
- If the template has no `$F`, the text of the document is sent to the standard input. If there is a selection, the selection is sent, and otherwise the whole document.
- With `Encoding=auto`, each line of the output is read as UTF-8 if it can be, and otherwise as Shift_JIS (CP932).

If the file does not exist yet, running one of the functions asks "Create a file with examples?" If you choose **Create**, you get a file with examples for six kinds of databases. The examples for `psql`, `mysql` and `sqlite3` were checked with the real clients. The examples for `sqlplus`, `sqlcmd` and `bq` were not (see "What was checked with the real clients"). Change the host names, the database names and the like to your own. In a new file, `Default` is empty. Write the name of the connection to use.

### Passwords

Do not write a password in `databases.ini`. If a password seems to be written in the template, MATSU Editor does not run it (it looks for forms such as `-p…`, `--password=`, `PGPASSWORD=` and `user:pass@`; it cannot find all of them).

Use what the client itself provides, for example `~/.pgpass`, `mysql_config_editor`, Oracle Wallet, `gcloud auth`, or the integrated authentication of Windows. The MariaDB client has no `--login-path`, so use `~/.my.cnf` and write something like `mariadb --database=mydb`.

If the client asks for a password, the question does not appear on the screen of MATSU Editor, and you cannot answer it. The client may go on waiting where you cannot see it. In that case, stop it with **Cancel(X)** in the box "Running a command...". With `-w` (`--no-password`), `psql` does not ask but ends with an error when `~/.pgpass` or the like has no password. `mysql` and `mariadb` ask only when you use `-p`, so do not use `-p`.

## Run on Database (F10)

1. `databases.ini` is read. If there is no connection for `Default`, you are told how to write the setting, and that you can also use **Choose a Connection and Run on Database...**.
2. If the template has `$F`, the document must be a file.
   - If the document has changes, you are asked whether to save it before running. **Yes** saves it. With **No** and with cancel, nothing runs.
   - If you choose **Yes** for a document with changes that has no file, the dialog for saving appears. For a document without changes that has no file, you see "The SQL cannot be run on the database unless it is saved to a file.", and nothing runs.
3. The command runs, and its output is shown in the Output Window.

If the template has no `$F`, step 2 is not needed. The text is sent and run even if you do not save the document.

The Output Window shows the last 300 lines. If a line is longer than 2000 characters, it shows the first 2000 characters and the number of the remaining ones.

While the command runs, you can stop it with **Cancel(X)** in the box "Running a command...". It also stops when you close the window or exit MATSU Editor. What stops is the client. The server may go on working on the statement that was sent (this was seen with PostgreSQL and MySQL).

## Choosing a connection and running

**Choose a Connection and Run on Database...** shows a list of the connections in `databases.ini` (name, kind, command). Choose one and press OK, and the SQL runs on that connection in the same way as with `F10`.

- The list appears even if there is only one connection.
- `Default` does not change.
- In the list, choose with `↑` `↓` `Home` `End`. `Enter` is OK, and `Esc` is cancel. Double-clicking a row is the same as pressing **OK**.

## Show Database Output (Shift+F11)

This shows the Output Window. The function of SAKURA Editor brings the window of the running SQL*Plus to the front. The clients that MATSU Editor runs have no window of their own, so it shows the window with the output instead.

## Jumping from an error line in the output

When an error line in the Output Window has a line number of the SQL, you can click that line to move to the line in the document. The forms of each client are looked for.

| Kind | Examples of the forms |
|---|---|
| PostgreSQL | `psql:file:3: ERROR: ...` (`NOTICE` and `WARNING` too) |
| MySQL, MariaDB | `ERROR 1064 (42000) at line 3: ...`, `... at line 3 in file: 'file': ...` |
| SQL Server | `Msg 102, Level 15, State 1, Server S, Line 3` |
| SQLite | `Parse error near line 3: ...`, `... near line 3 of file: ...` |
| BigQuery | `... at [3:5]` |
| Oracle | `ERROR at line 3:`, `3/5 PLS-00103: ...` |
| All | `file:3: message` |

In the following cases, clicking the line does not move you.

- When you ran it from a document without a file
- When the template has no `$F` and you sent a box selection (the positions in the output do not match those in the document)

When the template has no `$F` and you sent a selection, the line number is counted from the start of the selection and converted to the line of the document.

The line number is the one that the client writes. For a statement of several lines, it is as follows.

- PostgreSQL writes the last line of the statement (the line with `;`). The `LINE 5:` that follows is a line counted within the statement and is not used for the jump.
- MySQL, MariaDB and SQLite write the first line of the statement.
- SQL Server and Oracle count lines within the units of the client (batch, statement), so the number can differ from the line in the document (this was not checked with the real clients).

Note the following too.

- `psql` gives no line numbers for errors in SQL from the standard input. When you do not write `$F` in the template, for example to run only the selection, add `-f -`, as in `psql -w -h localhost -d mydb -f -`.
- `sqlite3` 3.45 does not give the file name for errors in a file read with `.read`. Clicking such a line moves you to the line with the same number in the document. 3.54 gives the file name.

### What was checked with the real clients

The following clients were checked on 2026-12-29.

| Client | Environment | What was checked |
|---|---|---|
| `psql` 16.16 | Linux; the server was PostgreSQL 18.7 | The command of the example, Japanese, error lines |
| `psql` 18.7 | Linux; the server was PostgreSQL 18.7 | Error lines (also with messages in Japanese) |
| `mysql` 8.0.46 | Linux; the server was MySQL 8.0.46 | The command of the example, Japanese, error lines |
| `mariadb` 10.11.14 | Linux; the server was MariaDB 11.4.14 | Japanese, error lines. The command of the example cannot be used (see "Passwords") |
| `mariadb` 11.4.14 | Linux; the server was MariaDB 11.4.14 | Error lines |
| `sqlite3` 3.45.1 | Linux | The command of the example, Japanese, error lines |
| `sqlite3` 3.36.0, 3.54.1 | Linux | Error lines |
| `sqlite3` 3.55.0 | Windows 11 (ARM64) | The four forms: standard input, selection, `sqlite3 t.db ".read $F"` and `sqlite3 -init $F t.db .quit`. Japanese, error lines |

`sqlplus` and SQLcl of Oracle, `sqlcmd` of SQL Server and `bq` of BigQuery were not checked with the real clients. Nothing was checked on macOS either.

What appears in the Output Window can be text written by others, such as the content of a database. Places on the network (such as `\\host\share`) and names of Windows devices (such as `CON` and `NUL`) are not treated as the place of a file.

## Syntax coloring

There are file types that color SQL. The extension `.sql` is the general type "SQL". For the types of the dialects MySQL (MariaDB), PostgreSQL, SQL Server, SQLite and BigQuery, choose the type in the list of types, or use their own extensions (`mysql`, `pgsql`, `psql`, `tsql`, `sqlite3`, `bqsql`). "PL/SQL" of SAKURA Editor is still there as it was.

## Differences from SAKURA Editor

- SAKURA Editor looks for the window of a running SQL*Plus for Windows (`sqlplusw.exe`) and pastes `@file name` into it. MATSU Editor runs a command-line client, so it works on Windows, macOS and Linux.
- SAKURA Editor has functions only for Oracle. MATSU Editor has templates for Oracle, MySQL, PostgreSQL, SQL Server, SQLite and BigQuery, and can call any client.
- SAKURA Editor has no function to choose a connection and run.
- The result is text output. It does not become a table.
