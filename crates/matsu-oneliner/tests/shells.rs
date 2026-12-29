//! One-liners run in real shells: `/bin/sh`, `zsh` and `bash` on macOS and Linux; Windows
//! PowerShell 5.1, PowerShell 7 and `cmd` on Windows. Every wait has a limit that says what was
//! seen.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use matsu_oneliner::{
    Event, Finished, Input, OutputKind, Request, Run, RunError, StartError, TextFor, start,
};

const LIMIT: Duration = Duration::from_secs(120);

/// The text as an input, in chunks of 64 KiB the way a document gives it.
fn input_of(text: &str) -> Input {
    let text: Arc<str> = Arc::from(text);
    Arc::new(move |sink: &mut dyn FnMut(&str) -> bool| {
        let mut rest: &str = &text;
        while !rest.is_empty() {
            let mut end = rest.len().min(64 * 1024);
            while !rest.is_char_boundary(end) {
                end += 1;
            }
            let (chunk, tail) = rest.split_at(end);
            if !sink(chunk) {
                break;
            }
            rest = tail;
        }
        Ok(())
    })
}

fn request(shell: &str, line: &str, text: &str, output: OutputKind) -> Request {
    Request {
        shell: shell.to_owned(),
        line: line.to_owned(),
        folder: None,
        input: input_of(text),
        text_for: TextFor::Line,
        output,
        path: None,
    }
}

/// Waits for the end of a run, saying what it saw when it does not come.
fn wait(mut run: Run, what: &str) -> Event {
    let begun = Instant::now();
    loop {
        if let Some(event) = run.poll(Duration::from_millis(50)) {
            return event;
        }
        assert!(begun.elapsed() < LIMIT, "{what}: no result after {LIMIT:?}");
    }
}

fn finished(event: Event, what: &str) -> Finished {
    match event {
        Event::Finished(done) => done,
        Event::Failed(error) => panic!("{what}: failed: {error}"),
    }
}

/// Runs `line` in `shell` with `text` as the input; the output as one string.
fn run(shell: &str, line: &str, text: &str, output: OutputKind) -> (Finished, String) {
    let what = format!("{shell}: {line}");
    let run = start(request(shell, line, text, output)).unwrap_or_else(|e| panic!("{what}: {e}"));
    let done = finished(wait(run, &what), &what);
    let text = done.output.concat();
    (done, text)
}

// ---------------------------------------------------------------------------------------------
// The same on every OS
// ---------------------------------------------------------------------------------------------

#[test]
fn an_empty_line_does_not_start() {
    for line in ["", "   ", "\n\t"] {
        let result = start(request("", line, "x", OutputKind::Replace));
        assert!(matches!(result, Err(StartError::EmptyLine)), "{line:?}");
    }
}

#[test]
fn a_setting_with_an_unclosed_quote_does_not_start() {
    let result = start(request("\"C:\\no end", "echo", "", OutputKind::Replace));
    assert!(matches!(result, Err(StartError::Shell(_))));
}

#[test]
fn a_shell_that_is_not_there_does_not_start() {
    let shell = if cfg!(windows) {
        "C:\\no\\such\\shell.exe"
    } else {
        "/no/such/shell"
    };
    match start(request(shell, "echo", "", OutputKind::Replace)) {
        Err(StartError::Process { program, message }) => {
            assert_eq!(program, shell);
            assert!(!message.is_empty());
        }
        other => panic!("expected a start error: {:?}", other.map(|_| ())),
    }
}

#[test]
fn a_text_that_cannot_be_read_stops_the_run() {
    let (line, shell) = if cfg!(windows) {
        ("$input | Out-Null", "powershell.exe")
    } else {
        ("cat", "/bin/sh")
    };
    let input: Input = Arc::new(|sink: &mut dyn FnMut(&str) -> bool| {
        sink("first\n");
        Err("the document went away".to_owned())
    });
    let mut r = request(shell, line, "", OutputKind::Replace);
    r.input = input;
    let run = start(r).unwrap();
    match wait(run, "an unreadable text") {
        Event::Failed(RunError::Input(message)) => {
            assert_eq!(message, "the document went away");
        }
        other => panic!("expected an input error: {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// macOS and Linux
// ---------------------------------------------------------------------------------------------

#[cfg(unix)]
mod unix {
    use std::path::PathBuf;

    use super::*;

    const SH: &str = "/bin/sh";

    /// 200 000 lines of 100 bytes: 20 MB.
    fn twenty_megabytes() -> String {
        format!("{}\n", "x".repeat(99)).repeat(200_000)
    }

    #[test]
    fn tr_changes_the_text_and_replace_drops_the_break_it_did_not_add() {
        let (done, output) = run(SH, "tr a-z A-Z", "hello\nworld", OutputKind::Replace);
        assert_eq!(output, "HELLO\nWORLD");
        assert_eq!(done.exit.code, Some(0));
        assert!(!done.exit.stopped);
        assert!(!done.input_ended_with_break);
        assert!(done.error.is_empty());
    }

    #[test]
    fn sort_sorts_and_the_break_that_sort_adds_is_dropped() {
        let (_, output) = run(SH, "sort", "b\nc\na", OutputKind::Replace);
        assert_eq!(output, "a\nb\nc");
        // the input had its own break: the output keeps its break
        let (done, output) = run(SH, "sort", "b\nc\na\n", OutputKind::Replace);
        assert_eq!(output, "a\nb\nc\n");
        assert!(done.input_ended_with_break);
    }

    #[test]
    fn next_line_ends_with_a_break_and_the_window_is_as_it_is() {
        let (_, output) = run(SH, "printf 'x\\ny'", "in", OutputKind::NextLine);
        assert_eq!(output, "x\ny\n");
        let (_, output) = run(SH, "printf 'x\\ny'", "in", OutputKind::Window);
        assert_eq!(output, "x\ny");
        let (_, output) = run(SH, "printf 'x\\n'", "in", OutputKind::NextLine);
        assert_eq!(output, "x\n");
    }

    #[test]
    fn the_exit_code_is_kept_and_the_output_with_it() {
        let (done, output) = run(SH, "echo partial; exit 3", "x", OutputKind::Replace);
        assert_eq!(done.exit.code, Some(3));
        assert_eq!(output, "partial");
    }

    #[test]
    fn the_error_comes_apart_from_the_output() {
        let (done, output) = run(
            SH,
            "echo out; echo err 1>&2; echo out2",
            "",
            OutputKind::Window,
        );
        assert_eq!(output, "out\nout2\n");
        assert_eq!(done.error, "err\n");
        assert!(!done.error_truncated);
    }

    #[test]
    fn a_flood_of_error_keeps_its_first_part() {
        let (done, output) = run(
            SH,
            "yes err | head -c 1000000 1>&2; echo done",
            "",
            OutputKind::Window,
        );
        assert_eq!(output, "done\n");
        assert!(done.error_truncated);
        assert_eq!(done.error.len(), matsu_core::oneliner::ERROR_CAP_BYTES);
        assert!(done.error.starts_with("err\nerr\n"));
    }

    #[test]
    fn japanese_and_emoji_go_there_and_back() {
        let text = "日本語のテキスト\n😀 emoji 👨‍👩‍👧 ｱｲｳ\n\n終わり";
        let (_, output) = run(SH, "cat", text, OutputKind::Replace);
        assert_eq!(output, text);
    }

    #[test]
    fn crlf_in_the_output_becomes_lf() {
        let (_, output) = run(SH, "printf 'a\\r\\nb\\rc\\n'", "", OutputKind::Window);
        assert_eq!(output, "a\nb\nc\n");
    }

    #[test]
    fn bytes_that_are_not_utf8_become_replacement_characters() {
        let (_, output) = run(SH, "printf 'a\\377b'", "", OutputKind::Window);
        assert_eq!(output, "a\u{FFFD}b");
    }

    #[test]
    fn twenty_megabytes_go_through_cat_without_a_deadlock() {
        let text = twenty_megabytes();
        let (done, output) = run(SH, "cat", &text, OutputKind::Window);
        assert_eq!(done.exit.code, Some(0));
        assert_eq!(output.len(), text.len());
        assert!(output == text, "the output is not the input");
    }

    #[test]
    fn a_command_that_does_not_read_its_input_is_given_a_large_one() {
        let text = twenty_megabytes();
        let (done, output) = run(SH, "echo hi", &text, OutputKind::Replace);
        // the text ends with a line break, so the break of `echo` stays
        assert_eq!(output, "hi\n");
        assert_eq!(done.exit.code, Some(0));
        // the text is read to its end even though nobody reads it
        assert!(done.input_ended_with_break);
    }

    #[test]
    fn a_descendant_that_keeps_the_input_open_does_not_hold_the_run_back() {
        // the shell ends at once; a background process still holds the input pipe, unread, and
        // the text is far larger than the pipe: sending it must be given up. The descendant
        // lets go only when the `release` file is made (or after a minute, as a last resort), so
        // the run ends before that only if it did not wait for it: no clock decides the result.
        // The guard makes the file on every way out of the test, panics included, and waits a
        // bounded time for the descendant to write `ended`, its last step, before the folder
        // goes.
        struct Release {
            release: PathBuf,
            ended: PathBuf,
        }
        impl Drop for Release {
            fn drop(&mut self) {
                let _ = std::fs::write(&self.release, b"");
                let limit = Instant::now() + Duration::from_secs(10);
                while !self.ended.exists() && Instant::now() < limit {
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
        let dir = tempfile::tempdir().unwrap();
        // declared after `dir`, so it is dropped (and the descendant ended) before the folder
        let guard = Release {
            release: dir.path().join("release"),
            ended: dir.path().join("ended"),
        };
        let release = &guard.release;
        let line = format!(
            "exec 3<&0; (n=0; while [ ! -e '{}' ] && [ $n -lt 600 ]; do sleep 0.1; n=$((n+1)); done; : > '{}') <&3 >/dev/null 2>&1 &",
            guard.release.display(),
            guard.ended.display()
        );
        let mut run = start(request(SH, &line, &twenty_megabytes(), OutputKind::Replace)).unwrap();
        let begun = Instant::now();
        let event = loop {
            if let Some(event) = run.poll(Duration::from_millis(50)) {
                break event;
            }
            // far below the minute the descendant lives: a run that waits for it fails here
            assert!(
                begun.elapsed() < Duration::from_secs(40),
                "the run waited for the descendant"
            );
        };
        let done = finished(event, "descendant");
        assert!(!release.exists());
        assert_eq!(done.exit.code, Some(0));
        assert!(done.output.concat().is_empty());
        assert!(done.input_ended_with_break);
        // the guard lets the descendant go
    }

    #[test]
    fn a_command_that_writes_a_lot_before_it_reads_does_not_lock_up() {
        // 30 MB out, and only then the input is read
        let (done, output) = run(
            SH,
            "head -c 30000000 /dev/zero | tr '\\0' x; cat >/dev/null",
            &twenty_megabytes(),
            OutputKind::Window,
        );
        assert_eq!(done.exit.code, Some(0));
        assert_eq!(output.len(), 30_000_000);
    }

    #[test]
    fn a_command_that_never_ends_is_stopped() {
        let mut run = start(request(SH, "sleep 1000", "", OutputKind::Replace)).unwrap();
        let stopper = run.stopper();
        // it must not end by itself
        assert!(run.poll(Duration::from_millis(300)).is_none());
        stopper.stop();
        let begun = Instant::now();
        loop {
            if let Some(event) = run.poll(Duration::from_millis(50)) {
                let done = finished(event, "sleep");
                assert!(done.exit.stopped);
                break;
            }
            assert!(begun.elapsed() < LIMIT, "a stopped command did not end");
        }
    }

    #[test]
    fn the_processes_it_started_are_stopped_too() {
        let mut run = start(request(SH, "sleep 1000 & wait", "", OutputKind::Replace)).unwrap();
        let stopper = run.stopper();
        assert!(run.poll(Duration::from_millis(300)).is_none());
        stopper.stop();
        let begun = Instant::now();
        loop {
            if run.poll(Duration::from_millis(50)).is_some() {
                break;
            }
            assert!(begun.elapsed() < LIMIT, "the group was not stopped");
        }
    }

    #[test]
    fn output_over_the_cap_stops_the_command_and_changes_nothing() {
        let run = start(request(SH, "yes", "", OutputKind::Replace)).unwrap();
        match wait(run, "yes") {
            Event::Failed(RunError::OutputTooLarge) => {}
            other => panic!("expected the cap to fail the run: {other:?}"),
        }
    }

    #[test]
    fn the_command_runs_in_the_folder_it_is_given() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("marker.txt"), "x").unwrap();
        let mut r = request(SH, "ls", "", OutputKind::Window);
        r.folder = Some(PathBuf::from(dir.path()));
        let done = finished(wait(start(r).unwrap(), "ls"), "ls");
        assert_eq!(done.output.concat(), "marker.txt\n");
    }

    #[test]
    fn only_the_program_of_the_setting_is_used() {
        // the arguments of the shell tab must not reach the one-liner's shell
        let (done, output) = run("/bin/sh -x -c false", "echo ok", "", OutputKind::Window);
        assert_eq!(output, "ok\n");
        assert_eq!(done.exit.code, Some(0));
        assert!(done.error.is_empty(), "{}", done.error);
    }

    #[test]
    fn an_empty_setting_runs_in_the_default_shell() {
        let (done, output) = run("", "echo ok", "", OutputKind::Window);
        assert_eq!(output, "ok\n");
        assert_eq!(done.exit.code, Some(0));
    }

    #[test]
    fn the_environment_is_inherited_and_nothing_is_added() {
        let (_, output) = run(SH, "env", "", OutputKind::Window);
        assert!(output.lines().any(|l| l.starts_with("PATH=")), "{output}");
        // what the shell itself sets is not ours; the rest of what the child has is ours
        let ours: Vec<String> = std::env::vars_os()
            .map(|(k, _)| k.to_string_lossy().into_owned())
            .collect();
        for line in output.lines() {
            let Some((key, _)) = line.split_once('=') else {
                continue; // the continuation of a value with a line break
            };
            if key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                let shell_own = ["PWD", "OLDPWD", "SHLVL", "_"].contains(&key);
                assert!(shell_own || ours.iter().any(|k| k == key), "added: {key}");
            }
        }
    }

    #[test]
    fn the_input_is_the_standard_input_only() {
        let (_, output) = run(SH, "echo \"[$1][$#]\"", "secret", OutputKind::Window);
        assert_eq!(output, "[][0]\n");
        let (_, output) = run(SH, "env", "secret-text", OutputKind::Window);
        assert!(!output.contains("secret-text"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn zsh_runs_a_one_liner() {
        let (done, output) = run("/bin/zsh", "tr a-z A-Z | sort", "b\na", OutputKind::Replace);
        assert_eq!(output, "A\nB");
        assert_eq!(done.exit.code, Some(0));
        let (done, output) = run("/bin/zsh", "echo err 1>&2; exit 4", "", OutputKind::Window);
        assert_eq!(done.exit.code, Some(4));
        assert!(output.is_empty());
        assert_eq!(done.error, "err\n");
        let text = "日本語 😀\n";
        let (_, output) = run("/bin/zsh", "cat", text, OutputKind::Replace);
        assert_eq!(output, text);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn bash_runs_a_one_liner() {
        let bash = ["/bin/bash", "/usr/bin/bash"]
            .into_iter()
            .find(|p| std::path::Path::new(p).exists())
            .expect("bash is not installed");
        let (done, output) = run(bash, "tr a-z A-Z | sort", "b\na", OutputKind::Replace);
        assert_eq!(output, "A\nB");
        assert_eq!(done.exit.code, Some(0));
        // bash-only syntax
        let (_, output) = run(
            bash,
            "while read -r l; do echo \"<${l^^}>\"; done",
            "ab\ncd\n",
            OutputKind::Window,
        );
        assert_eq!(output, "<AB>\n<CD>\n");
        let (done, output) = run(bash, "echo err 1>&2; exit 4", "", OutputKind::Window);
        assert_eq!(done.exit.code, Some(4));
        assert!(output.is_empty());
        assert_eq!(done.error, "err\n");
        let text = "日本語 😀\n";
        let (_, output) = run(bash, "cat", text, OutputKind::Replace);
        assert_eq!(output, text);
    }
}

// ---------------------------------------------------------------------------------------------
// Windows
// ---------------------------------------------------------------------------------------------

// PowerShell: Windows PowerShell 5.1 and 7 on Windows, 7 elsewhere ------------------------------

mod powershell {
    use super::*;

    /// Windows: Windows PowerShell 5.1 and, when it is installed, PowerShell 7. Elsewhere:
    /// PowerShell 7 when it is installed (the runners of GitHub have it).
    fn powershells() -> Vec<String> {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let pwsh = if cfg!(windows) { "pwsh.exe" } else { "pwsh" };
        let mut shells = Vec::new();
        if cfg!(windows) {
            shells.push("powershell.exe".to_owned());
        }
        if matsu_terminal::shell::find_on_path(pwsh, &path).is_some() {
            shells.push(pwsh.to_owned());
        } else {
            eprintln!("{pwsh} is not on the PATH: PowerShell 7 is not tested");
        }
        shells
    }

    /// Runs `line` in every PowerShell of [`powershells`]. PowerShell 7 on the Linux ARM64 runners has died
    /// by a signal now and then on a trivial script (SIGSEGV, exit 139, 2026-11-13): that is pwsh itself, not
    /// the one-liner. Outside Windows a run that a signal ended (128 and up, not stopped by the test) is tried
    /// once more, and a shell that dies twice is left out of the test with a note.
    fn ps(line: &str, text: &str, output: OutputKind) -> Vec<(String, Finished, String)> {
        ps_with(|shell| run(shell, line, text, output))
    }

    /// [`ps`] for a run that `run` makes with the shell it is given.
    fn ps_with(run: impl Fn(&str) -> (Finished, String)) -> Vec<(String, Finished, String)> {
        powershells()
            .into_iter()
            .filter_map(|shell| {
                for attempt in 1..=2 {
                    let (done, out) = run(&shell);
                    let died = !cfg!(windows)
                        && !done.exit.stopped
                        && done.exit.code.is_some_and(|code| code >= 128);
                    if !died {
                        return Some((shell, done, out));
                    }
                    eprintln!(
                        "{shell} died by a signal (exit {:?}), attempt {attempt}",
                        done.exit.code
                    );
                }
                eprintln!("{shell} died twice: not tested by this test here");
                None
            })
            .collect()
    }

    /// A native program that exits with `code`.
    fn native_exit(code: i32) -> String {
        if cfg!(windows) {
            format!("cmd /c exit {code}")
        } else {
            format!("/bin/sh -c 'exit {code}'")
        }
    }

    #[test]
    fn powershell_sorts_its_input() {
        for (shell, done, output) in ps("$input | Sort-Object", "b\nc\na", OutputKind::Replace) {
            assert_eq!(output, "a\nb\nc", "{shell}");
            assert_eq!(done.exit.code, Some(0), "{shell}");
            assert!(done.error.is_empty(), "{shell}: {}", done.error);
        }
        for (shell, _, output) in ps("$input | Sort-Object", "b\nc\na\n", OutputKind::Replace) {
            assert_eq!(output, "a\nb\nc\n", "{shell}");
        }
    }

    #[test]
    fn powershell_changes_each_line() {
        for (shell, _, output) in ps(
            "$input | % { $_.ToUpper() }",
            "abc\r\ndef",
            OutputKind::Replace,
        ) {
            assert_eq!(output, "ABC\nDEF", "{shell}");
        }
    }

    #[test]
    fn powershell_keeps_empty_lines_and_adds_no_last_one() {
        for (shell, _, output) in ps("$input", "a\n\nb\n\n\nc\n", OutputKind::Window) {
            assert_eq!(output, "a\n\nb\n\n\nc\n", "{shell}");
        }
        // a text that is one empty line
        for (shell, _, output) in ps("@($input).Count", "\n", OutputKind::Window) {
            assert_eq!(output, "1\n", "{shell}");
        }
        // no text, no line
        for (shell, _, output) in ps("@($input).Count", "", OutputKind::Window) {
            assert_eq!(output, "0\n", "{shell}");
        }
    }

    #[test]
    fn powershell_round_trips_japanese_and_emoji() {
        let text = "日本語のテキスト\n😀 emoji 👨‍👩‍👧 ｱｲｳ\n\n終わり";
        for (shell, _, output) in ps("$input", text, OutputKind::Replace) {
            assert_eq!(output, text, "{shell}");
        }
    }

    #[test]
    fn a_line_that_starts_with_a_filter_gets_the_text() {
        for (line, text, want) in [
            ("ForEach-Object { $_.ToUpper() }", "b\nc\na", "B\nC\nA"),
            ("% { $_ * 2 }", "ab\ncd", "abab\ncdcd"),
            ("? { $_ -like 'a*' }", "ab\ncd\nax", "ab\nax"),
            ("Sort-Object", "b\nc\na", "a\nb\nc"),
        ] {
            for (shell, done, output) in ps(line, text, OutputKind::Replace) {
                assert_eq!(output, want, "{shell}: {line}");
                assert_eq!(done.exit.code, Some(0), "{shell}: {line}");
                assert!(done.error.is_empty(), "{shell}: {line}: {}", done.error);
            }
        }
    }

    #[test]
    fn a_line_that_is_not_a_filter_does_not_get_the_text() {
        for (shell, done, output) in ps("Get-Date -Format yyyy", "abc", OutputKind::Replace) {
            assert_eq!(done.exit.code, Some(0), "{shell}");
            assert_eq!(output.trim().len(), 4, "{shell}: {output:?}");
            assert!(done.error.is_empty(), "{shell}: {}", done.error);
        }
    }

    /// [`ps`] with the text meant for a program in the line (a send to an AI), in `folder`.
    fn ps_program(line: &str, text: &str, folder: &Path) -> Vec<(String, Finished, String)> {
        ps_with(|shell| {
            let what = format!("{shell}: {line}");
            let mut r = request(shell, line, text, OutputKind::Window);
            r.text_for = TextFor::Program;
            r.folder = Some(folder.to_owned());
            let run = start(r).unwrap_or_else(|e| panic!("{what}: {e}"));
            let done = finished(wait(run, &what), &what);
            let text = done.output.concat();
            (done, text)
        })
    }

    /// This test program as a tool of an AI: [`the_tool`] writes what it gets on its standard input, byte for byte,
    /// to [`GOT`] in the folder it runs in.
    const TOOL_ARGS: &str = "powershell::the_tool --exact --ignored --quiet";
    const GOT: &str = "got.bin";

    #[test]
    #[ignore = "a helper that the tests below start"]
    fn the_tool() {
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut std::io::stdin(), &mut bytes).unwrap();
        std::fs::write(GOT, bytes).unwrap();
    }

    fn tool_path() -> String {
        std::env::current_exe().unwrap().display().to_string()
    }

    /// Runs `line` in every PowerShell and gives what [`the_tool`] got.
    fn bytes_got(line: &str, text: &str) -> Vec<(String, Vec<u8>)> {
        let folder = tempfile::tempdir().unwrap();
        // the shims of npm: they look whether there is a pipeline input
        std::fs::write(
            folder.path().join("a shim.ps1"),
            format!(
                "if ($MyInvocation.ExpectingInput) {{ $input | & '{0}' {TOOL_ARGS} }} else {{ & '{0}' {TOOL_ARGS} }}",
                tool_path()
            ),
        )
        .unwrap();
        let got = folder.path().join(GOT);
        ps_with(|shell| {
            let _ = std::fs::remove_file(&got);
            let what = format!("{shell}: {line}");
            let mut r = request(shell, line, text, OutputKind::Window);
            r.text_for = TextFor::Program;
            r.folder = Some(folder.path().to_owned());
            let run = start(r).unwrap_or_else(|e| panic!("{what}: {e}"));
            let done = finished(wait(run, &what), &what);
            if done.exit.code.is_some_and(|code| code < 128) {
                assert_eq!(done.exit.code, Some(0), "{what}: {}", done.error);
            }
            let bytes = std::fs::read(&got).unwrap_or_default();
            // the bytes travel in the place of the output, one character for each
            (done, bytes.into_iter().map(char::from).collect())
        })
        .into_iter()
        .map(|(shell, _, got)| (shell, got.chars().map(|c| c as u8).collect()))
        .collect()
    }

    #[test]
    fn a_program_gets_the_bytes_that_were_sent() {
        let line = format!("& '{}' {TOOL_ARGS}", tool_path());
        let large = "日本語の行です。\n".repeat(13_000);
        assert!(large.len() > 300_000);
        for text in [
            "a\nあ\n\nb",
            "a\nあ\n\nb\n",
            "\n\n",
            "😀 é",
            "",
            large.as_str(),
        ] {
            for (shell, got) in bytes_got(&line, text) {
                assert!(
                    got == text.as_bytes(),
                    "{shell}: {} bytes sent, {} got: {:?}",
                    text.len(),
                    got.len(),
                    String::from_utf8_lossy(&got[..got.len().min(80)])
                );
            }
        }
    }

    #[test]
    fn a_program_gets_the_bytes_wherever_it_is_in_the_line() {
        let text = "a\nあ 😀\n\nb";
        let tool = format!("& '{}' {TOOL_ARGS}", tool_path());
        let mut lines = vec![
            format!("$env:MATSU_TEST_X = \"1\"; {tool}"),
            format!("{tool} | % {{ $_ }}"),
            format!("$tool = '{}'; & \"$tool\" {TOOL_ARGS}", tool_path()),
            format!("{tool} # $inputs is another variable"),
            // the `$input` of a later block of the pipeline is the output of the tool
            format!("{tool} | & {{ $input | % {{ $_ }} }}"),
            format!("{tool} | . {{ if ($true) {{ $input }} }}"),
            format!("{tool} | % {{ $input }}"),
            format!("{tool} | ? {{ $input }}"),
            format!("{tool} | ForEach-Object -Process:{{ $input }}"),
            // so is the one of a function, wherever it is called
            format!("function Reply {{ $input }}; {tool} | Reply"),
            format!("filter Reply {{ $input }}; {tool} | Reply"),
            format!("function Reply {{ process {{ if ($true) {{ $input }} }} }}; {tool} | Reply"),
            // a block that is called has an input of its own, first in the pipeline too: an empty one
            format!("& {{ $input; {tool} }}"),
            format!(". {{ $input; {tool} }}"),
            format!("& {{ 1 | % {{ $input }}; {tool} }}"),
            format!("Invoke-Command {{ $input; {tool} }}"),
        ];
        // Windows may not run scripts, so it is not tried there
        if !cfg!(windows) {
            lines.push("& './a shim.ps1'".to_owned());
            lines.push("& \"$PWD/a shim.ps1\"".to_owned());
        }
        for line in lines {
            for (shell, got) in bytes_got(&line, text) {
                assert_eq!(String::from_utf8_lossy(&got), text, "{shell}: {line}");
            }
        }
    }

    #[test]
    fn a_program_after_input_gets_the_lines_with_the_line_breaks_of_powershell() {
        let line = format!("$input | & '{}' {TOOL_ARGS}", tool_path());
        for line in [
            line.clone(),
            format!("{line} | & {{ $input }}"),
            format!("if ($true) {{ {line} }}"),
        ] {
            for (shell, got) in bytes_got(&line, "a\nあ\n\nb") {
                let got = String::from_utf8_lossy(&got).replace("\r\n", "\n");
                assert_eq!(got, "a\nあ\n\nb\n", "{shell}: {line}");
            }
        }
    }

    #[test]
    fn a_block_with_an_input_of_its_own_gives_the_program_that_input() {
        // PowerShell gives the program the `$input` of the block, which is empty: the text does not get there
        let tool = format!("& '{}' {TOOL_ARGS}", tool_path());
        for line in [
            format!("& {{ $input | {tool} }}"),
            format!("function Ask {{ $input | {tool} }}; Ask"),
        ] {
            for (shell, got) in bytes_got(&line, "a\nb") {
                assert_eq!(String::from_utf8_lossy(&got), "", "{shell}: {line}");
            }
        }
        // with the text given to the block it does
        for line in [
            format!("$input | & {{ $input | {tool} }}"),
            format!("function Ask {{ $input | {tool} }}; $input | Ask"),
        ] {
            for (shell, got) in bytes_got(&line, "a\nb") {
                let got = String::from_utf8_lossy(&got).replace("\r\n", "\n");
                assert_eq!(got, "a\nb\n", "{shell}: {line}");
            }
        }
    }

    #[test]
    fn a_failing_line_whose_text_is_for_a_program_gets_no_hint_about_the_input() {
        let folder = tempfile::tempdir().unwrap();
        let hint = matsu_oneliner::powershell::HINT.text();
        for (line, code, says) in [
            (native_exit(4), 4, ""),
            ("no-such-tool-qzx -p".to_owned(), 1, "no-such-tool-qzx"),
        ] {
            for (shell, done, _) in ps_program(&line, "abc", folder.path()) {
                assert_eq!(done.exit.code, Some(code), "{shell}: {line}");
                assert!(!done.error.contains(hint), "{shell}: {}", done.error);
                assert!(done.error.contains(says), "{shell}: {}", done.error);
            }
        }
    }

    #[test]
    fn a_text_for_a_program_changes_nothing_for_a_line_that_takes_the_text() {
        let folder = tempfile::tempdir().unwrap();
        for (line, want) in [
            // a filter gets it as in a one-liner, and `$input` is the user's own
            ("Sort-Object", "a\nb"),
            ("$input | Sort-Object", "a\nb"),
            // so does a block that takes pipeline input
            ("process { $_ }", "b\na"),
            (
                "param([Parameter(ValueFromPipeline)]$x) process { $x }",
                "b\na",
            ),
            (
                "begin { 'top' } process { $_ } end { 'end' }",
                "top\nb\na\nend",
            ),
            // a block without an input of its own has the `$input` of the line
            ("if ($true) { $input }", "b\na"),
            ("\"$($input)\"", "b a"),
            ("{ $input }.Invoke()", "b\na"),
            ("$b = { $input }; $b.Invoke()", "b\na"),
            ("1 | group { \"$input\" } | % Name", "b a"),
            ("1 | select @{ n = 'x'; e = { \"$input\" } } | % x", "b a"),
            // the default value of a parameter is worked out before the block gets its input
            ("function f($x = \"$input\") { $x }; f", "b a"),
            ("function f { param($x = \"$input\") $x }; f", "b a"),
            ("& { param($x = \"$input\") $x }", "b a"),
            (
                "class C { static [object] m() { return \"$input\" } }; [C]::m()",
                "b a",
            ),
            // a cmdlet does not take the text
            ("Write-Output own", "own"),
        ] {
            for (shell, done, output) in ps_program(line, "b\na", folder.path()) {
                assert_eq!(output.trim_end(), want, "{shell}: {line}: {}", done.error);
            }
        }
    }

    #[test]
    fn a_one_liner_that_starts_with_a_program_does_not_get_the_text() {
        // the rule of the one-liners (ADR-0029, addendum of 2026-11-16)
        let program = if cfg!(windows) {
            "findstr \"^\""
        } else {
            "cat"
        };
        for (shell, _, output) in ps(program, "abc", OutputKind::Replace) {
            assert_eq!(output, "", "{shell}");
        }
    }

    #[test]
    fn a_line_with_its_own_input_or_a_block_declaration_still_runs() {
        for (line, want) in [
            ("Sort-Object -InputObject @(3,2,1)", "3\n2\n1"),
            ("Sort-Object -inputo @(3,2,1)", "3\n2\n1"),
            ("process { $_.ToUpper() }", "X"),
            ("param(); 'ok'", "ok"),
            (
                "[CmdletBinding()] param([Parameter(ValueFromPipeline)]$x) process { \"$x!\" }",
                "x!",
            ),
        ] {
            for (shell, done, output) in ps(line, "x", OutputKind::Replace) {
                assert_eq!(done.exit.code, Some(0), "{shell}: {line}: {}", done.error);
                assert_eq!(output, want, "{shell}: {line}");
            }
        }
    }

    /// The cases of the parser's decision: (line, text, the output that replaces the text). The
    /// text is piped into a line when the output shows it; an input given by the line itself, a
    /// comment, a here-string, a second statement and a statement that is not a pipeline must not
    /// change that.
    #[test]
    fn the_parser_decides_whether_the_text_is_piped() {
        let manifest = format!("{}/Cargo.toml", env!("CARGO_MANIFEST_DIR"));
        let select_path = format!("Select-String '^name = ' '{manifest}' | % {{ $_.Line }}");
        let select_pattern =
            format!("Select-String -Pattern '^name = ' '{manifest}' | % {{ $_.Line }}");
        let select_dash_path =
            format!("Select-String '^name = ' -Path '{manifest}' | % {{ $_.Line }}");
        let cases: Vec<(String, &str, &str)> = vec![
            // piped: each kind of first command, case and spaces
            ("ForEach-Object { $_.ToUpper() }".into(), "b\na", "B\nA"),
            ("  % { $_ + '!' }".into(), "b\na", "b!\na!"),
            ("%{ $_ }".into(), "b\na", "b\na"),
            ("FOREACH-OBJECT { $_ }".into(), "b", "b"),
            ("? { $_ -like 'a*' }".into(), "b\na", "a"),
            ("where { $_ -ne 'b' }".into(), "b\na", "a"),
            ("Where-Object { $_ -in 'a','z' }".into(), "b\na", "a"),
            ("Sort-Object".into(), "b\na", "a\nb"),
            ("sort".into(), "b\na", "a\nb"),
            ("Select-Object -First 1".into(), "b\na", "b"),
            ("select -Last 1".into(), "b\na", "a"),
            ("Select-String a | % { $_.Line }".into(), "b\na", "a"),
            ("sls b | % { $_.Line }".into(), "b\na", "b"),
            (
                "Select-String -Pattern b | % { $_.Line }".into(),
                "b\na",
                "b",
            ),
            (
                // (5.1 keeps the order of first appearance, 7 sorts by name: sort here)
                "Group-Object | Sort-Object Name | ForEach-Object { $_.Name }".into(),
                "b\na",
                "a\nb",
            ),
            (
                "Measure-Object -Line | ForEach-Object { $_.Lines }".into(),
                "b\na",
                "2",
            ),
            ("group | % { $_.Count }".into(), "b\nb", "2"),
            ("measure | % { $_.Count }".into(), "b\na", "2"),
            ("Get-Unique".into(), "b\nb\na", "b\na"),
            ("gu".into(), "b\nb", "b"),
            ("ConvertTo-Json -Compress".into(), "b\na", "[\"b\",\"a\"]"),
            ("ConvertFrom-Json | % { $_.x }".into(), "{\"x\":5}", "5"),
            ("ConvertFrom-Csv | % { $_.x }".into(), "x\n1\n2", "1\n2"),
            // (5.1 writes a `#TYPE` line first unless told not to; 7 ignores the switch)
            (
                "ConvertTo-Csv -NoTypeInformation | Select-Object -Skip 1".into(),
                "b",
                "\"1\"",
            ),
            (
                "ft | Out-String | % { $_.Length -gt 0 }".into(),
                "b",
                "True",
            ),
            (
                "fl | Out-String | % { $_.Length -gt 0 }".into(),
                "b",
                "True",
            ),
            (
                "fw | Out-String | % { $_.Length -gt 0 }".into(),
                "b",
                "True",
            ),
            (
                "fc | Out-String | % { $_.Length -gt 0 }".into(),
                "b",
                "True",
            ),
            ("Out-String | % { $_.Trim() }".into(), "b", "b"),
            // piped although later statements and commands mention -InputObject
            (
                "Sort-Object; Write-Output -InputObject done".into(),
                "b\na",
                "a\nb\ndone",
            ),
            (
                "Sort-Object # -InputObject is intentionally omitted".into(),
                "b\na",
                "a\nb",
            ),
            (
                "ForEach-Object { Write-Output -InputObject $_ }".into(),
                "b\na",
                "b\na",
            ),
            (
                "ForEach-Object { @'\n-InputObject\n'@ + $_ }".into(),
                "x",
                "-InputObjectx",
            ),
            (
                "Select-String -Pattern x -CaseSensitive | % { $_.Line }".into(),
                "x\ny",
                "x",
            ),
            // not piped: the line gives its input, or reads the text with $input
            ("Sort-Object -InputObject @(3,2,1)".into(), "b", "3\n2\n1"),
            ("Sort-Object -inputo @(3,2,1)".into(), "b", "3\n2\n1"),
            ("Sort-Object -inp @(3,2,1)".into(), "b", "3\n2\n1"),
            ("Sort-Object -InputObject:'foo'".into(), "b", "foo"),
            ("$input | Sort-Object".into(), "b\na", "a\nb"),
            ("Sort-Object -InputObject \"$input\"".into(), "b", "b"),
            ("% { $_ } # $input is in a comment".into(), "b\na", "b\na"),
            ("foreach ($x in 1..2) { $x }".into(), "b", "1\n2"),
            ("Get-Date -Format yyyy | % { $_.Length }".into(), "b", "4"),
            ("@'\n-InputObject\n'@".into(), "b", "-InputObject"),
            // Select-String with the file by position, by name, and -Path
            (select_path, "b", "name = \"matsu-oneliner\""),
            (select_pattern, "b", "name = \"matsu-oneliner\""),
            (select_dash_path, "b", "name = \"matsu-oneliner\""),
            // the binder of PowerShell knows the aliases, the prefixes and the switches
            (
                format!("Select-String -Pattern '^name = ' -PSPath '{manifest}' | % {{ $_.Line }}"),
                "b",
                "name = \"matsu-oneliner\"",
            ),
            (
                format!("Select-String '^name = ' -LiteralP '{manifest}' | % {{ $_.Line }}"),
                "b",
                "name = \"matsu-oneliner\"",
            ),
            (
                format!("Select-String -vb '^name = ' '{manifest}' | % {{ $_.Line }}"),
                "b",
                "name = \"matsu-oneliner\"",
            ),
            // an input by position (`ConvertTo-Json x`, `ConvertFrom-Json x`)
            ("ConvertTo-Json @(1,2) -Compress".into(), "b", "[1,2]"),
            ("ConvertFrom-Json '{\"x\":5}' | % { $_.x }".into(), "b", "5"),
            // `$input` under any scope name or in braces is still `$input`: nothing may consume it first
            (
                "Sort-Object; $local:input | % { $_.ToUpper() }".into(),
                "b\na",
                "B\nA",
            ),
            // (`$script:input` and `$global:input` are not the automatic variable and are empty, but
            // the line still mentions `$input`: it is not piped, so the first command prints nothing)
            (
                "Sort-Object; $script:input | % { $_.ToUpper() }".into(),
                "b\na",
                "",
            ),
            (
                "Sort-Object; $GLOBAL:INPUT | % { $_.ToUpper() }".into(),
                "b\na",
                "",
            ),
            (
                "Sort-Object; ${input} | % { $_.ToUpper() }".into(),
                "b\na",
                "B\nA",
            ),
            // a trap before the first statement stays in front of the prefix
            ("trap { continue }; Sort-Object".into(), "b\na", "a\nb"),
            (
                "trap { continue }; ForEach-Object { $_.ToUpper() }".into(),
                "b\na",
                "B\nA",
            ),
            (
                "trap { continue }; Get-Date -Format yyyy | % { $_.Length }".into(),
                "b",
                "4",
            ),
            // block declarations: the block must start with the text of the line
            ("process { $_.ToUpper() }".into(), "x", "X"),
            ("param(); 'ok'".into(), "x", "ok"),
            (
                "[CmdletBinding()] param([Parameter(ValueFromPipeline)]$x) process { \"$x!\" }"
                    .into(),
                "x",
                "x!",
            ),
        ];
        for (line, text, want) in &cases {
            for (shell, done, output) in ps(line, text, OutputKind::Replace) {
                assert_eq!(done.exit.code, Some(0), "{shell}: {line:?}: {}", done.error);
                assert_eq!(output.trim_end(), *want, "{shell}: {line:?}");
            }
        }
    }

    #[test]
    fn a_line_that_cannot_be_bound_is_left_as_written() {
        // an unknown parameter and an ambiguous prefix: the line fails by itself, with its own error
        for line in ["Sort-Object -Bogus 1", "Select-Object -i 3"] {
            for (shell, done, output) in ps(line, "b", OutputKind::Replace) {
                assert_eq!(done.exit.code, Some(1), "{shell}: {line:?}");
                assert!(output.is_empty(), "{shell}: {line:?}: {output:?}");
                assert!(!done.error.is_empty(), "{shell}: {line:?}");
            }
        }
    }

    #[test]
    fn a_line_that_does_not_parse_is_not_piped_and_fails_with_the_parser_message() {
        for line in ["ForEach-Object { $_ ", "Sort-Object )", "% { 'unclosed }"] {
            for (shell, done, output) in ps(line, "b", OutputKind::Replace) {
                assert_eq!(done.exit.code, Some(1), "{shell}: {line:?}");
                assert!(output.is_empty(), "{shell}: {line:?}: {output:?}");
                assert!(!done.error.is_empty(), "{shell}: {line:?}");
                assert!(!done.error.contains("CLIXML"), "{shell}: {line:?}");
            }
        }
    }

    #[test]
    fn a_failing_line_without_input_gets_the_hint() {
        let hint = matsu_oneliner::powershell::HINT.text();
        // (an `exit` in the line ends the script before the hint: the user chose that code)
        for line in [
            "throw 'boom'",
            "Write-Error 'x'",
            "Get-Item /no/such/path-qzx",
        ] {
            for (shell, done, output) in ps(line, "abc", OutputKind::Window) {
                assert!(done.exit.code.is_some_and(|c| c != 0), "{shell}: {line}");
                assert!(done.error.contains(hint), "{shell}: {line}: {}", done.error);
                assert!(!output.contains(hint), "{shell}: {line}");
            }
        }
        // a line that uses `$input`, a piped line and a line that succeeds get none
        for line in [
            "$input | % { throw 'boom' }",
            "% { throw 'boom' }",
            "'fine'",
        ] {
            for (shell, done, _) in ps(line, "abc", OutputKind::Window) {
                assert!(
                    !done.error.contains(hint),
                    "{shell}: {line}: {}",
                    done.error
                );
            }
        }
    }
    #[test]
    fn powershell_exit_codes() {
        for (line, code) in [
            ("exit 3", 3),
            (&native_exit(5), 5),
            ("Get-Item C:\\no\\such\\path-qzx", 1),
            ("throw 'boom'", 1),
            ("Write-Error 'x'; 'after'", 1),
            ("'fine'", 0),
            ("return 'early'", 0),
            ("if ($true) { return }", 0),
        ] {
            for (shell, done, _) in ps(line, "x", OutputKind::Window) {
                assert_eq!(done.exit.code, Some(code), "{shell}: {line}");
            }
        }
    }

    #[test]
    fn a_native_program_that_writes_to_its_error_is_not_a_failure() {
        let line = if cfg!(windows) {
            "cmd /c \"echo native-err 1>&2 & echo native-out\""
        } else {
            "/bin/sh -c 'echo native-err 1>&2; echo native-out'"
        };
        for (shell, done, output) in ps(line, "", OutputKind::Window) {
            assert_eq!(done.exit.code, Some(0), "{shell}");
            assert_eq!(output.trim(), "native-out", "{shell}");
            assert_eq!(done.error.trim(), "native-err", "{shell}");
        }
    }

    #[test]
    fn powershell_error_comes_apart_as_plain_text() {
        for (shell, done, output) in ps(
            "[Console]::Error.WriteLine('エラー'); Write-Error 'oops'; 'out'",
            "",
            OutputKind::Window,
        ) {
            assert_eq!(output, "out\n", "{shell}");
            assert!(done.error.contains("エラー"), "{shell}: {:?}", done.error);
            assert!(done.error.contains("oops"), "{shell}: {:?}", done.error);
            assert!(!done.error.contains("CLIXML"), "{shell}: {:?}", done.error);
            assert!(!done.error.contains("<Objs"), "{shell}: {:?}", done.error);
        }
    }

    #[test]
    fn the_other_streams_come_apart_as_plain_text_too() {
        for (shell, done, output) in ps(
            "Write-Warning 'warn'; Write-Host 'hosted'; Write-Verbose 'v' -Verbose; 'ok'",
            "",
            OutputKind::Window,
        ) {
            assert_eq!(output, "ok\n", "{shell}");
            assert_eq!(done.exit.code, Some(0), "{shell}");
            assert!(
                done.error.contains("WARNING: warn"),
                "{shell}: {:?}",
                done.error
            );
            assert!(done.error.contains("hosted"), "{shell}: {:?}", done.error);
            assert!(
                done.error.contains("VERBOSE: v"),
                "{shell}: {:?}",
                done.error
            );
            assert!(!done.error.contains("CLIXML"), "{shell}: {:?}", done.error);
        }
    }

    #[test]
    fn objects_are_formatted_whole_before_the_end_and_without_colors() {
        for (shell, done, output) in ps(
            "[pscustomobject]@{Name='abc';Value=3}",
            "",
            OutputKind::Window,
        ) {
            assert_eq!(done.exit.code, Some(0), "{shell}");
            assert!(output.contains("abc"), "{shell}: {output:?}");
            assert!(output.contains("Value"), "{shell}: {output:?}");
            assert!(!output.contains('\u{1b}'), "{shell}: {output:?}");
        }
        for (shell, _, output) in ps(
            "$input | Measure-Object -Line",
            "a\nb\n",
            OutputKind::Window,
        ) {
            assert!(output.contains("Lines"), "{shell}: {output:?}");
        }
    }

    #[test]
    fn a_large_input_goes_through_console_out() {
        let text = format!("{}\n", "x".repeat(99)).repeat(100_000);
        for (shell, done, output) in ps(
            "[Console]::Out.Write((@($input) -join \"`n\"))",
            &text,
            OutputKind::Window,
        ) {
            assert_eq!(done.exit.code, Some(0), "{shell}");
            assert_eq!(output.len(), text.len() - 1, "{shell}");
            let want = &text[..text.len() - 1];
            if output != want {
                let at = output.bytes().zip(want.bytes()).position(|(a, b)| a != b);
                panic!(
                    "{shell}: not the input, first difference at {at:?}: {:?} / {:?}",
                    &output[at.unwrap_or(0).saturating_sub(5)
                        ..(at.unwrap_or(0) + 20).min(output.len())],
                    &want
                        [at.unwrap_or(0).saturating_sub(5)..(at.unwrap_or(0) + 20).min(want.len())]
                );
            }
        }
    }

    #[test]
    fn the_command_that_ignores_its_input_is_given_a_large_one() {
        let line = "0123456789".repeat(9);
        let text = format!("{line}\n").repeat(100_000);
        for (shell, done, output) in ps("'hi'", &text, OutputKind::Replace) {
            // the text ends with a line break, so the break of the output stays
            assert_eq!(output, "hi\n", "{shell}");
            assert_eq!(done.exit.code, Some(0), "{shell}");
        }
    }

    #[test]
    fn a_command_that_never_ends_is_stopped() {
        let Some(shell) = powershells().into_iter().next() else {
            return;
        };
        let mut run = start(request(&shell, "Start-Sleep 1000", "", OutputKind::Replace)).unwrap();
        let stopper = run.stopper();
        assert!(run.poll(Duration::from_millis(500)).is_none());
        stopper.stop();
        let begun = Instant::now();
        loop {
            if let Some(event) = run.poll(Duration::from_millis(50)) {
                assert!(finished(event, "Start-Sleep").exit.stopped);
                break;
            }
            assert!(begun.elapsed() < LIMIT, "a stopped command did not end");
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::*;

    // cmd -------------------------------------------------------------------------------------

    /// Text that the OEM code page can hold: ASCII, and the letters of the code page when it has
    /// some (CP932 has Japanese, CP437 has `é`). The runners of GitHub are not Japanese. It ends
    /// with a line break: `findstr` drops a last line that has none.
    fn oem_text() -> (String, String) {
        let extra = ["あいう", "é"]
            .into_iter()
            .find(|sample| matsu_platform::exec::oem::encode(sample).is_some())
            .unwrap_or("");
        (format!("b{extra}"), format!("b{extra}\nc\na\n"))
    }

    #[test]
    fn cmd_numbers_lines_with_findstr() {
        let (first, text) = oem_text();
        let (done, output) = run("cmd.exe", "findstr /n .", &text, OutputKind::Replace);
        assert_eq!(output, format!("1:{first}\n2:c\n3:a\n"));
        assert_eq!(done.exit.code, Some(0));
        assert!(done.error.is_empty(), "{}", done.error);
    }

    #[test]
    fn cmd_sorts_in_the_oem_code_page() {
        // `sort` adds a line break at the end; the input had none
        let (done, output) = run("cmd.exe", "sort", "b\nc\na", OutputKind::Replace);
        assert_eq!(output, "a\nb\nc");
        assert!(!done.input_ended_with_break);
        // a line of the code page comes back as it went in
        let (_, text) = oem_text();
        let (_, output) = run("cmd.exe", "findstr .", &text, OutputKind::Window);
        assert_eq!(output, text);
    }

    #[test]
    fn cmd_keeps_the_exit_code_and_the_error_apart() {
        let (done, output) = run(
            "cmd.exe",
            "echo out& echo err 1>&2& exit /b 7",
            "",
            OutputKind::Window,
        );
        assert_eq!(done.exit.code, Some(7));
        assert_eq!(output.trim(), "out");
        assert_eq!(done.error.trim(), "err");
    }

    #[test]
    fn cmd_gets_its_command_line_verbatim() {
        let (_, output) = run(
            "cmd.exe",
            "echo \"a  b\" & echo \"c|d\"",
            "",
            OutputKind::Window,
        );
        assert_eq!(output, "\"a  b\" \n\"c|d\"\n");
    }

    #[test]
    fn an_emoji_is_refused_for_cmd_before_anything_starts() {
        if matsu_platform::exec::oem::code_page() == 65001 {
            eprintln!("the OEM code page is UTF-8: an emoji can be written");
            return;
        }
        let result = start(request(
            "cmd.exe",
            "findstr .",
            "ok\n😀\n",
            OutputKind::Replace,
        ));
        assert!(
            matches!(result, Err(StartError::CannotEncode)),
            "{:?}",
            result.map(|_| ())
        );
    }
}
