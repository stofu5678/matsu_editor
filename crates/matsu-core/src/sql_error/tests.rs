use super::*;

fn at(file: Option<&str>, line: usize, column: Option<usize>) -> Option<ErrorSpot> {
    Some(ErrorSpot {
        file: file.map(str::to_owned),
        line,
        column,
    })
}

#[test]
fn psql_names_the_file_and_the_line() {
    let p = |t| parse(ErrorStyle::PostgreSql, t);
    assert_eq!(
        p("psql:/work/a.sql:12: ERROR:  syntax error at or near \"x\""),
        at(Some("/work/a.sql"), 12, None)
    );
    // a drive letter's colon is not the end of the file name
    assert_eq!(
        p("psql:C:\\work\\a.sql:3: ERROR:  relation \"t\" does not exist"),
        at(Some("C:\\work\\a.sql"), 3, None)
    );
    // the standard input has no file
    assert_eq!(p("psql:<stdin>:7: ERROR:  x"), at(None, 7, None));
    // the line of the statement (`LINE 1:`) is not a place in the file
    assert_eq!(p("LINE 1: select * frm t;"), None);
    assert_eq!(p("ERROR:  syntax error"), None);
}

#[test]
fn mysql_says_at_line() {
    let p = |t| parse(ErrorStyle::MySql, t);
    assert_eq!(
        p("ERROR 1064 (42000) at line 3: You have an error in your SQL syntax"),
        at(None, 3, None)
    );
    assert_eq!(
        p("ERROR 1146 (42S02) at line 9 in file: '/w/a.sql': Table 'd.t' doesn't exist"),
        at(Some("/w/a.sql"), 9, None)
    );
    assert_eq!(p("ERROR 1045 (28000): Access denied"), None);
    assert_eq!(p("Warning: at line 3"), None);
}

#[test]
fn sqlcmd_says_line() {
    let p = |t| parse(ErrorStyle::SqlServer, t);
    assert_eq!(
        p("Msg 102, Level 15, State 1, Server DB1, Line 4"),
        at(None, 4, None)
    );
    assert_eq!(
        p("Msg 208, Level 16, State 1, Procedure p, Line 12"),
        at(None, 12, None)
    );
    assert_eq!(p("Invalid object name 'x'."), None);
}

#[test]
fn sqlite_says_near_line() {
    let p = |t| parse(ErrorStyle::Sqlite, t);
    assert_eq!(
        p("Parse error near line 3: near \"frm\": syntax error"),
        at(None, 3, None)
    );
    assert_eq!(
        p("Runtime error near line 5: no such table: t (1)"),
        at(None, 5, None)
    );
    assert_eq!(p("Error: near line 2: in prepare"), at(None, 2, None));
    assert_eq!(p("sqlite> near line 2"), None);
}

#[test]
fn bq_says_the_line_and_column_in_brackets() {
    let p = |t| parse(ErrorStyle::BigQuery, t);
    assert_eq!(
        p(
            "BigQuery error in query operation: Error processing job 'p:j': Syntax error: Unexpected identifier \"x\" at [3:5]"
        ),
        at(None, 3, Some(5))
    );
    assert_eq!(p("Unexpected end of script at [2:"), None);
    assert_eq!(
        p("Not found: Table p:d.t was not found in location US"),
        None
    );
}

#[test]
fn oracle_clients() {
    let p = |t| parse(ErrorStyle::Oracle, t);
    assert_eq!(p("ERROR at line 3:"), at(None, 3, None));
    assert_eq!(
        p("Error starting at line : 7 in command -"),
        at(None, 7, None)
    );
    assert_eq!(
        p("Error at Command Line : 7 Column : 12"),
        at(None, 7, Some(12))
    );
    assert_eq!(
        p("5/3     PLS-00103: Encountered the symbol \"X\""),
        at(None, 5, Some(3))
    );
    assert_eq!(p("ORA-00942: table or view does not exist"), None);
    assert_eq!(p("10/12 rows selected"), None);
    assert_eq!(p("Error report -"), None);
}

#[test]
fn a_jump_does_not_reach_a_network_path_or_a_device() {
    for path in [
        "a.sql",
        "sub/b.sql",
        "/work/a.sql",
        "C:\\work\\a.sql",
        "../up/a.sql",
        "日本語/ファイル.sql",
        "console.sql",
        "com10.sql",
        "com0.sql",
    ] {
        assert!(is_safe_jump_path(path), "{path}");
    }
    for path in [
        "",
        "\\\\evil\\share\\x.sql",
        "//evil/share/x.sql",
        "\\\\?\\C:\\x.sql",
        "\\\\.\\COM1",
        "\\/evil/x.sql",
        "/\\evil\\x.sql",
        "NUL",
        "nul.txt",
        "dir/CON.sql",
        "C:\\x\\com1",
        "LPT9.sql",
        "AUX",
        "a\0b.sql",
    ] {
        assert!(!is_safe_jump_path(path), "{path:?}");
    }
}

#[test]
fn the_common_form_works_for_every_style() {
    for style in [
        ErrorStyle::Generic,
        ErrorStyle::Oracle,
        ErrorStyle::PostgreSql,
    ] {
        assert_eq!(
            parse(style, "a.sql:2: ERROR: boom"),
            at(Some("a.sql"), 2, None)
        );
        assert_eq!(
            parse(style, "sub/b.sql:14:7: error: boom"),
            at(Some("sub/b.sql"), 14, Some(7))
        );
        assert_eq!(
            parse(style, "C:\\w\\c.sql:5: boom"),
            at(Some("C:\\w\\c.sql"), 5, None)
        );
    }
    for text in [
        "no numbers here",
        "12:30:45 started",
        "note: 3: not a file",
        ":3: x",
        "a.sql:0: zero",
        "a.sql:3 no second colon",
        "-v:3: option",
        "#CmdLine  : psql -f a.sql:3: x",
    ] {
        assert_eq!(parse(ErrorStyle::Generic, text), None, "{text}");
    }
}

// ---- what the real clients wrote (2026-12-29; the folders are shortened) ----

/// The places of all the lines of an output, as `line` or `file:line`.
fn places(style: ErrorStyle, output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|text| parse(style, text))
        .map(|spot| match spot.file {
            Some(file) => format!("{file}:{}", spot.line),
            None => spot.line.to_string(),
        })
        .collect()
}

#[test]
fn real_psql_16_and_18() {
    let p = |t| places(ErrorStyle::PostgreSql, t);
    // `-f FILE`: a notice, a warning, errors, an unknown command, a multi-line statement; the lines
    // `LINE 3:` and `CONTEXT:` are not places. psql gives the line where the statement ends.
    let output = "\
psql:/w/日本 語's & a.sql:1: NOTICE:  こんにちは
psql:/w/日本 語's & a.sql:1: WARNING:  warn
DO
psql:/w/日本 語's & a.sql:2: ERROR:  division by zero
psql:/w/日本 語's & a.sql:3: error: invalid command \\foo
hi
psql:/w/日本 語's & a.sql:8: ERROR:  division by zero
CONTEXT:  SQL statement \"SELECT 1/0\"
PL/pgSQL function inline_code_block line 3 at PERFORM
psql:/w/日本 語's & a.sql:12: ERROR:  syntax error at or near \"xreturn\"
LINE 3:   xreturn 1;
          ^
psql:/w/日本 語's & a.sql:16: ERROR:  invalid input syntax for type oid: \"xx\"
CONTEXT:  COPY pg_class, line 1, column oid: \"xx\"
 ?column? 
----------
        5
(1 row)
";
    let lines = [1, 1, 2, 3, 8, 12, 16];
    assert_eq!(
        p(output),
        lines.map(|n| format!("/w/日本 語's & a.sql:{n}"))
    );
    // psql 18 with the messages in Japanese (psql's own and the server's)
    let output = "\
psql:/tmp/pgmisc.sql:2: ERROR:  0 による除算が行われました
psql:/tmp/pgmisc.sql:3: エラー: 不正なコマンド \\foo 
CONTEXT:  SQL文 \"SELECT 1/0\"
PL/pgSQL関数inline_code_blockの3行目 - PERFORM
psql:/tmp/pgmisc.sql:12: ERROR:  \"xreturn\"またはその近辺で構文エラー
行 3:   xreturn 1;
        ^
CONTEXT:  pg_classのCOPY、行 1、列 oid: \"xx\"
(1 行)
";
    assert_eq!(
        p(output),
        [2, 3, 12].map(|n| format!("/tmp/pgmisc.sql:{n}"))
    );
    // a file that the script reads (`\i`), and `-f -`
    assert_eq!(
        p(
            "psql:emid.sql:3: ERROR:  relation \"nothere\" does not exist\n\
           psql:/w/inc.sql:3: error: nofile.sql: No such file or directory\n"
        ),
        ["emid.sql:3", "/w/inc.sql:3"]
    );
    assert_eq!(
        p("psql:<stdin>:9: ERROR:  relation \"nothere\" does not exist\nLINE 5:   nothere\n"),
        ["9"]
    );
    // the standard input without `-f -`, and what is wrong before the SQL runs: no line
    assert!(
        p("ERROR:  relation \"nothere\" does not exist\n\
           LINE 1: select * from nothere;\n\
           psql: error: connection to server at \"172.20.0.2\", port 5432 failed: fe_sendauth: no password supplied\n\
           psql: error: connection to server at \"172.20.0.2\", port 5999 failed: Connection refused\n\
           \tIs the server running on that host and accepting TCP/IP connections?\n\
           psql: error: nofile.sql: No such file or directory\n")
        .is_empty()
    );
}

#[test]
fn real_mysql_and_mariadb() {
    let p = |t| places(ErrorStyle::MySql, t);
    // the line in `near ... at line 4` counts from the statement and is not the place
    assert_eq!(
        p(
            "ERROR 1064 (42000) at line 2: You have an error in your SQL syntax; check the manual that corresponds to your MySQL server version for the right syntax to use near '2;\nend' at line 4\n"
        ),
        ["2"]
    );
    // errors of the client itself have no number
    assert_eq!(
        p("ERROR at line 2: Unknown command '\\f'.\n\
           ERROR at line 2: Failed to open file 'nofile.sql', error: 2\n\
           ERROR at line 3: DELIMITER must be followed by a 'delimiter' character or string\n"),
        ["2", "2", "3"]
    );
    // MariaDB writes the statement before the error
    assert_eq!(
        p(
            "--------------\nselect *\n  from nothere\n--------------\n\n\
           ERROR 1146 (42S02) at line 3: Table 'mydb.nothere' doesn't exist\n"
        ),
        ["3"]
    );
    // `source`: the name is not escaped
    assert_eq!(
        p(
            "ERROR 1146 (42S02) at line 3 in file: 'emid.sql': Table 'mydb.nothere' doesn't exist\n\
           ERROR 1146 (42S02) at line 4 in file: 'it's x.sql': Table 'mydb.nothere' doesn't exist\n"
        ),
        ["emid.sql:3", "it's x.sql:4"]
    );
    assert!(
        p("ERROR 2003 (HY000): Can't connect to MySQL server on '172.20.0.3:3999' (111)\n\
           ERROR 1049 (42000): Unknown database 'nodb'\n\
           Enter password: ERROR 1045 (28000): Access denied for user 'root'@'172.20.0.1' (using password: YES)\n\
           Warning (Code 1365): Division by 0\n")
        .is_empty()
    );
}

#[test]
fn real_sqlite3() {
    let p = |t| places(ErrorStyle::Sqlite, t);
    // 3.36
    assert_eq!(p("Error: near line 4: no such table: nothere\n"), ["4"]);
    // 3.45
    assert_eq!(
        p(
            "Parse error near line 1: near \"xselect\": syntax error\n  xselect 1;\n  ^--- error here\n\
           Runtime error near line 3: UNIQUE constraint failed: t.a (19)\n\
           Error: unknown command or invalid arguments:  \"foo\". Enter \".help\" for help\n\
           Error: cannot open \"nofile.sql\"\n\
           Error: unable to open database \"/nonexist/x.db\": unable to open database file\n"
        ),
        ["1", "3"]
    );
    // 3.54: a line of a file that the client reads names the file (`.read`, `-init`)
    assert_eq!(
        p("Parse error near line 4: no such table: nothere\n\
           Error near line 5: integer overflow\n\
           Parse error near line 3 of emid.sql: no such table: nothere\n\
           Parse error near line 4 of /tmp/a b/it is.sql: no such table: nothere\n\
           Error near line 9 of lite.sql: malformed JSON\n\
           Parse error in 2nd command line argument: no such table: q\n"),
        ["4", "5", "emid.sql:3", "/tmp/a b/it is.sql:4", "lite.sql:9"]
    );
}
