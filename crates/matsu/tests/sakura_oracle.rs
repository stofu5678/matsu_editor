//! Sakura Editor as the oracle: run the same key macro on the same input in the real Sakura Editor
//! and in MATSU Editor, and compare the bytes of the saved files (the encoding, the line endings and
//! the BOM included).
//!
//! The agents read Sakura's behavior from its source, and a misreading shows late. The real Sakura
//! gives the expected result directly. The test is `#[ignore]` because it needs Windows, Sakura's
//! release binary and a display; `.github/workflows/sakura-oracle.yml` runs it.
//!
//! ```sh
//! cargo build --release --locked -p matsu -p matsu-script
//! SAKURA_DIR=C:/path/to/the/unzipped/sakura-release \
//!   cargo test --release --locked -p matsu --test sakura_oracle -- --ignored --nocapture
//! ```
//!
//! # The cases
//!
//! `sakura_oracle/cases/<name>.mac` is a key macro that both editors run (a `.mac` file, started
//! with `-M=`). Its comment lines at the top say what to open:
//!
//! * `// input: <file>`: a file of `sakura_oracle/inputs/`, copied to `input.txt` for each editor;
//! * `// code: <n>`: Sakura's number of the encoding of the input (`-CODE=`; 0 is Shift_JIS, 2 EUC,
//!   3 UTF-16 LE, 4 UTF-8, 6 UTF-16 BE).
//!
//! The macro ends with `FileSaveAs('@OUT@', <encoding>, <line ending>);` and `ExitAll();`, and
//! `@OUT@` becomes the output file of each editor. The macros are ASCII only (a Japanese text is
//! written as `\uXXXX`), so that the encoding of the macro file does not matter.
//!
//! A case that saves in the middle (to see an Undo past a save, or a second save in another code)
//! writes to `@OUT@.first` or `@OUT@.second`; only `@OUT@`, the last save, is compared.
//!
//! A case must not make Sakura open a dialog that a macro cannot answer (the harness stops on
//! it and reports the case as a Sakura failure, never as a difference).
//!
//! # Known differences
//!
//! `sakura_oracle/known_differences.txt` lists the cases in which MATSU differs from Sakura on
//! purpose or for now, each with the reason. A case that differs and is not listed fails the test,
//! and so does a listed case that no longer differs (delete the line then). So the job passes while
//! the known differences stand, and a new difference fails it.
//!
//! # Where the files go
//!
//! `$ORACLE_OUT` (default: this crate's `target/tmp`) gets `report.txt` and, for each case that
//! differs, `<case>/sakura.out`, `<case>/matsu.out` and the macro; the workflow keeps it as an
//! artifact. `$ORACLE_ONLY` (a part of a case name) runs only the cases whose name contains it.
//! `$ORACLE_SHARD` (`k/n`, for example `1/4`) runs every n-th case starting at the k-th, so that
//! the workflow can split the cases over parallel jobs (the list of known differences is then
//! checked only for the cases of the shard).
//!
//! # Extra cases kept outside the repository
//!
//! `$ORACLE_EXTRA` names a folder with the same layout (`cases/*.mac`, `inputs/` and an optional
//! `known_differences.txt`). Its cases run after the repository's cases (with
//! `$ORACLE_EXTRA_ONLY=1`, instead of them), with the same rules: `// input:`, `// code:`, `@OUT@`
//! and the dialog guard. Its `known_differences.txt` is checked only for its own cases, and a case
//! name that is also a repository case name is an error.
//!
//! What the folder is for: the coordinator keeps cases there that are not in the repository, so
//! that a change is checked against cases its author did not see (an author who can see every
//! case tunes the code to them). `report.txt` puts these cases in their own section; for each
//! difference it gives the case, the first differing byte offset, the lengths, the first differing
//! line of both outputs (escaped, at most 200 bytes each) and whether the encoding, the BOM or the
//! line endings differ. The comparison itself is byte-exact; the line and the line ends are only a
//! reading of the bytes, and the report says which one it used for each output (`read as:` a UTF-16
//! BOM, or the case's `// code:` 3 or 6 for UTF-16 without a BOM, or bytes), and shows the bytes
//! around the first difference (16 before and after, `\xNN` for all but printable ASCII). Fix the
//! behavior, not the example in the report. The outputs of a
//! difference go to `<ORACLE_OUT>/extra/<name>/` as `sakura.out` and `matsu.out` only: the macro
//! and the input of an extra case are not copied there (the cases are hidden on purpose, and
//! `$ORACLE_OUT` may be readable by the people who change MATSU; the coordinator reads the source
//! from the extra folder).
//!
//! `known_differences.txt` in the repository takes a new line only with a reason and the decision
//! type of ADR-0018 (A: a Sakura bug fixed, B: the nearest form the OS allows or a MATSU-only
//! feature, D: postponed); the coordinator checks the line against the real Sakura.
//!
//! # Running the test executable on a copy (the Windows Sandbox)
//!
//! `cargo test --release --locked -p matsu --test sakura_oracle --no-run` builds the test
//! executable (`target/release/deps/sakura_oracle-<hash>.exe`; `--message-format=json` prints its
//! path). It does not need the build tree when `$ORACLE_EXTRA_ONLY=1` and `$ORACLE_MATSU_DIR` are
//! set: `$ORACLE_MATSU_DIR` is a folder with `matsu.exe` and `matsu-script.exe` (without it the
//! test takes them from the paths compiled in, `CARGO_BIN_EXE_matsu` and the file next to it), and
//! the repository's cases and known differences are not read in the extra-only mode. Copy
//! the test executable, `matsu.exe` and `matsu-script.exe` (release builds of `-p matsu -p
//! matsu-script`), the unzipped Sakura release and the extra folder, then run, from any folder:
//!
//! ```sh
//! SAKURA_DIR=C:/sakura-release ORACLE_EXTRA=C:/extra ORACLE_EXTRA_ONLY=1 \
//!   ORACLE_MATSU_DIR=C:/oracle-bin ORACLE_OUT=C:/oracle-out \
//!   C:/oracle-bin/sakura_oracle.exe --ignored --nocapture
//! ```
//!
//! # Safety
//!
//! Both editors run copies in a scratch folder, with their settings in the scratch folder
//! (a Sakura profile of its own, with its `sakura.ini`; `HOME`, `APPDATA` and so on for MATSU), so they never read the
//! settings of the user who runs the test. A Sakura that does not end (a dialog waits for a click)
//! is stopped by the process ids of the programs that run from the scratch folder, never by name.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// How long one editor may run for one case.
const TIME_LIMIT: Duration = Duration::from_secs(60);

/// MATSU ends at once when its macro works (about a second, a few more on a slow start); one that
/// stops at an error stays open, so do not wait as long as for Sakura.
const MATSU_TIME_LIMIT: Duration = Duration::from_secs(25);

/// `sakura.ini` of the test: nothing asks for a confirmation (`bExitConfirm`, `bCloseAllConfirm`
/// in `CShareData_IO.cpp`), and the search starts without options.
const SAKURA_INI: &str =
    "[Common]\r\nbExitConfirm=0\r\nbCloseAllConfirm=0\r\nbSearchRegularExp=0\r\n";

fn oracle_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sakura_oracle")
}

/// One case: the macro and what to open.
struct Case {
    name: String,
    input: String,
    code: String,
    mac: String,
    /// The `inputs` folder of the set the case belongs to.
    inputs_dir: PathBuf,
    /// A case of `$ORACLE_EXTRA` (not of the repository).
    extra: bool,
}

/// The `.mac` files of `dir/cases`, sorted.
fn case_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let cases = dir.join("cases");
    let entries =
        fs::read_dir(&cases).map_err(|e| format!("cannot read {}: {e}", cases.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| format!("cannot read {}: {e}", cases.display()))?
            .path();
        if path.extension().is_some_and(|e| e == "mac") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// The names of all case files of `dir`, whatever `$ORACLE_ONLY` and `$ORACLE_SHARD` select.
fn case_names(dir: &Path) -> Result<Vec<String>, String> {
    Ok(case_files(dir)?
        .iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect())
}

/// Reads the header lines of a macro (`// input: x`, `// code: n`) into a case.
fn parse_case(name: &str, mac: String, dir: &Path, extra: bool) -> Result<Case, String> {
    let header = |key: &str| {
        mac.lines()
            .find_map(|l| l.strip_prefix(&format!("// {key}: ")))
            .map(|v| v.trim().to_string())
            .ok_or_else(|| format!("{name}: no `// {key}:` line"))
    };
    let input = header("input")?;
    let code = header("code")?;
    let inputs_dir = dir.join("inputs");
    if !inputs_dir.join(&input).is_file() {
        return Err(format!(
            "{name}: the input {input} is not in {}",
            inputs_dir.display()
        ));
    }
    Ok(Case {
        name: name.to_string(),
        input,
        code,
        mac,
        inputs_dir,
        extra,
    })
}

/// The cases of the set in `dir` whose name contains `only`, in name order.
fn load_set(dir: &Path, extra: bool, only: &str) -> Result<Vec<Case>, String> {
    let mut cases = Vec::new();
    for path in case_files(dir)? {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        if !name.contains(only) {
            continue;
        }
        let mac = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        cases.push(parse_case(&name, mac, dir, extra)?);
    }
    Ok(cases)
}

/// A case name in both sets is an error (the report and the output folders go by name).
fn check_name_clash(repo: &[String], extra: &[String]) -> Result<(), String> {
    let clashes: Vec<_> = extra.iter().filter(|n| repo.contains(n)).collect();
    if clashes.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "ORACLE_EXTRA has case names that are also cases of the repository: {clashes:?}"
        ))
    }
}

/// `$ORACLE_EXTRA`, if set.
fn extra_dir() -> Option<PathBuf> {
    std::env::var_os("ORACLE_EXTRA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// `$ORACLE_EXTRA_ONLY=1`: run only the cases of `$ORACLE_EXTRA`.
fn extra_only() -> bool {
    std::env::var("ORACLE_EXTRA_ONLY").is_ok_and(|v| v == "1")
}

/// The cases to run: the repository's, then `$ORACLE_EXTRA`'s, cut by `$ORACLE_ONLY` and
/// `$ORACLE_SHARD`.
fn load_cases() -> Vec<Case> {
    let only = std::env::var("ORACLE_ONLY").unwrap_or_default();
    let extra = extra_dir();
    assert!(
        extra.is_some() || !extra_only(),
        "ORACLE_EXTRA_ONLY=1 needs ORACLE_EXTRA"
    );
    let mut cases = Vec::new();
    if !extra_only() {
        cases = load_set(&oracle_dir(), false, &only).unwrap_or_else(|e| panic!("{e}"));
    }
    if let Some(dir) = &extra {
        // The clash is checked against every case file, not only those `$ORACLE_ONLY` selects.
        if !extra_only() {
            check_name_clash(
                &case_names(&oracle_dir()).unwrap_or_else(|e| panic!("{e}")),
                &case_names(dir).unwrap_or_else(|e| panic!("{e}")),
            )
            .unwrap_or_else(|e| panic!("{e}"));
        }
        cases.extend(load_set(dir, true, &only).unwrap_or_else(|e| panic!("{e}")));
    }
    apply_shard(cases, shard())
}

/// Every n-th case starting at the k-th (`(k, n)` from `$ORACLE_SHARD`).
fn apply_shard(cases: Vec<Case>, shard: Option<(usize, usize)>) -> Vec<Case> {
    let Some((k, n)) = shard else {
        return cases;
    };
    cases
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % n == k - 1)
        .map(|(_, c)| c)
        .collect()
}

/// `$ORACLE_SHARD`: `k/n` with `1 <= k <= n`.
fn parse_shard(value: &str) -> Result<(usize, usize), String> {
    value
        .split_once('/')
        .and_then(|(k, n)| {
            Some((
                k.trim().parse::<usize>().ok()?,
                n.trim().parse::<usize>().ok()?,
            ))
        })
        .filter(|&(k, n)| 1 <= k && k <= n)
        .ok_or_else(|| format!("ORACLE_SHARD must look like 2/4, not {value:?}"))
}

fn shard() -> Option<(usize, usize)> {
    let value = std::env::var("ORACLE_SHARD").ok()?;
    Some(parse_shard(&value).unwrap_or_else(|e| panic!("{e}")))
}

/// `known_differences.txt`: `case-name | reason`, `#` starts a comment line.
fn parse_known(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut known = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, reason) = line
            .split_once('|')
            .ok_or_else(|| format!("known_differences.txt: no `|` in {line:?}"))?;
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(format!("no reason for {}", name.trim()));
        }
        known.insert(name.trim().to_string(), reason.to_string());
    }
    Ok(known)
}

/// The known differences of the set in `dir`. The list of an extra folder is optional.
fn load_known(dir: &Path, optional: bool) -> BTreeMap<String, String> {
    let path = dir.join("known_differences.txt");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(_) if optional => return BTreeMap::new(),
        Err(e) => panic!("cannot read {}: {e}", path.display()),
    };
    parse_known(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The reason a case is listed as a known difference. Each set has its own list: a name in the
/// repository's list says nothing about an extra case.
fn known_for<'a>(
    case: &Case,
    repo: &'a BTreeMap<String, String>,
    extra: &'a BTreeMap<String, String>,
) -> Option<&'a String> {
    let list = if case.extra { extra } else { repo };
    list.get(&case.name)
}

/// Names in a list that match no case file are typos.
fn unknown_known(known: &BTreeMap<String, String>, files: &[String]) -> Vec<String> {
    known
        .keys()
        .filter(|k| !files.contains(*k))
        .cloned()
        .collect()
}

/// A scratch folder that is removed at the end, also when the test fails.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        // The long form of the path (no `RUNNER~1`, no `\\?\`): `processes_in` compares it with
        // the path Windows reports for a running program.
        let base = fs::canonicalize(std::env::temp_dir()).unwrap();
        let base = base.to_str().unwrap();
        let base = PathBuf::from(base.strip_prefix(r"\\?\").unwrap_or(base));
        let dir = base.join(format!("matsu-oracle-{name}-{}", std::process::id()));
        // The path goes into a macro string and a PowerShell string, both in single quotes.
        assert!(
            !dir.to_str().unwrap().contains('\''),
            "the temporary folder {} has an apostrophe in its path: set TEMP to another folder",
            dir.display()
        );
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A path in a macro string: forward slashes, so that no backslash needs an escape.
fn macro_path(path: &Path) -> String {
    path.to_str().unwrap().replace('\\', "/")
}

/// The ids of the processes that run a program from inside `dir`. Sakura starts a resident process
/// and the editor in another process, and the first process ends at once, so the child handle is
/// not enough to find them. The folder is private to the case, so this finds only our own
/// processes (and nothing by name).
fn processes_in(dir: &Path) -> Vec<u32> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let prefix = format!("{}\\", dir.display());
    let script = format!(
        "Get-CimInstance Win32_Process | Where-Object {{ $_.ExecutablePath -and $_.ExecutablePath.StartsWith('{prefix}', [System.StringComparison]::OrdinalIgnoreCase) }} | ForEach-Object {{ $_.ProcessId }}"
    );
    let Ok(output) = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|l| l.trim().parse().ok())
        .collect()
}

/// Stops the programs of `dir` by process id. Returns what was running (process id, name and the
/// title of its window, to see which dialog waited), or `None` if nothing was.
fn stop_all(dir: &Path) -> Option<String> {
    let ids = processes_in(dir);
    if ids.is_empty() {
        return None;
    }
    let list = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let script = format!(
        "Get-Process -Id {list} -ErrorAction SilentlyContinue | ForEach-Object {{ \"$($_.Id) $($_.ProcessName) [$($_.MainWindowTitle)]\" }}"
    );
    let what = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).replace(['\r', '\n'], " "))
        .unwrap_or_default();
    for id in &ids {
        let _ = Command::new("taskkill")
            .args(["/F", "/PID", &id.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    thread::sleep(Duration::from_millis(500));
    Some(what)
}

/// How long an editor runs before the harness starts to look for a window that waits for an
/// answer (a normal case ends within a few seconds), and how often it looks after that.
const WAIT_CHECK_FROM: Duration = Duration::from_secs(4);
const WAIT_CHECK_EVERY: Duration = Duration::from_secs(2);

/// The visible top-level windows of the processes `pids`, as `pid [class] title`. Windows only (the
/// list is empty elsewhere). A case where an editor waits for a click shows a window (a dialog, a
/// panel in its own window) that a case which works does not, so the harness can stop the case at
/// once and say which window it was, instead of waiting for the time limit.
fn visible_windows(pids: &[u32]) -> Vec<String> {
    if !cfg!(windows) || pids.is_empty() {
        return Vec::new();
    }
    let list = pids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        r#"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class OracleWindows {{
    delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    public static List<string> Find(uint[] pids) {{
        var found = new List<string>();
        EnumWindows((h, l) => {{
            uint pid;
            GetWindowThreadProcessId(h, out pid);
            if (Array.IndexOf(pids, pid) >= 0 && IsWindowVisible(h)) {{
                var title = new StringBuilder(256);
                var cls = new StringBuilder(256);
                GetWindowText(h, title, 256);
                GetClassName(h, cls, 256);
                found.Add(pid + " [" + cls + "] " + title);
            }}
            return true;
        }}, IntPtr.Zero);
        found.Sort();
        return found;
    }}
}}
"@
[OracleWindows]::Find([uint32[]]({list})) | ForEach-Object {{ $_ }}"#
    );
    let Ok(output) = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Looks for a window that waits for an answer, now and then. `Some(windows)` when the same
/// windows are seen at two looks in a row (so a window that comes and goes is not taken for one).
struct WaitWatch {
    last_look: Instant,
    previous: Vec<String>,
}

impl WaitWatch {
    fn new() -> Self {
        WaitWatch {
            last_look: Instant::now(),
            previous: Vec::new(),
        }
    }

    /// `pids` gives the processes to look at (called only when it is time to look); `is_waiting`
    /// picks the windows that mean "waiting" out of the list.
    fn look(
        &mut self,
        started: Instant,
        pids: impl FnOnce() -> Vec<u32>,
        is_waiting: impl Fn(&[String]) -> Vec<String>,
    ) -> Option<Vec<String>> {
        if started.elapsed() < WAIT_CHECK_FROM || self.last_look.elapsed() < WAIT_CHECK_EVERY {
            return None;
        }
        let waiting = is_waiting(&visible_windows(&pids()));
        self.last_look = Instant::now();
        let confirmed = !waiting.is_empty() && waiting == self.previous;
        self.previous = waiting.clone();
        confirmed.then_some(waiting)
    }
}

/// What one editor did.
enum Outcome {
    Saved(Vec<u8>),
    /// It did not write the file (the macro stopped, a dialog waited, ...), with the reason.
    Failed(String),
}

/// Empties the clipboard, so that a case does not paste what an earlier case (or the other editor)
/// copied, in whatever format. Windows only.
fn clear_clipboard() {
    if !cfg!(windows) {
        return;
    }
    let _ = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-STA",
            "-Command",
            "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Clipboard]::Clear()",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Prepares `<scratch>/<side>` for `case` and returns the folder, the macro path and the output.
fn prepare(scratch: &Scratch, side: &str, case: &Case) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    clear_clipboard();
    let dir = scratch.0.join(side);
    fs::create_dir_all(&dir).unwrap();
    let input = dir.join("input.txt");
    fs::copy(case.inputs_dir.join(&case.input), &input).unwrap();
    let out = dir.join("out.bin");
    let mac = dir.join("case.mac");
    fs::write(
        &mac,
        case.mac
            .replace("@OUT@", &macro_path(&out))
            .replace("\r\n", "\n"),
    )
    .unwrap();
    (dir, input, mac, out)
}

fn run_sakura(scratch: &Scratch, case: &Case, sakura_dir: &Path) -> Outcome {
    let (dir, input, mac, out) = prepare(scratch, "sakura", case);
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    for file in ["sakura.exe", "bregonig.dll", "sakura_lang_en_US.dll"] {
        let from = sakura_dir.join(file);
        if from.is_file() {
            fs::copy(&from, bin.join(file)).unwrap();
        }
    }
    // A profile of its own: Sakura names its shared memory and its resident process after the
    // profile (`CShareData::InitShareData`, `CControlProcess::InitializeProcess`), not after the
    // folder of the exe, so without it this run would join a Sakura the user has open, and its
    // `ExitAll` would close that one. The settings of a profile are in `<exe folder>/<profile>/`
    // (`CControlProcess::GetIniFileName`).
    static RUN: AtomicUsize = AtomicUsize::new(0);
    let profile = format!(
        "umeoracle{}x{}",
        std::process::id(),
        RUN.fetch_add(1, Ordering::Relaxed)
    );
    fs::create_dir_all(bin.join(&profile)).unwrap();
    fs::write(bin.join(&profile).join("sakura.ini"), SAKURA_INI).unwrap();

    let result = Command::new(bin.join("sakura.exe"))
        .arg(format!("-M={}", mac.display()))
        .arg(format!("-PROF={profile}"))
        .arg(format!("-CODE={}", case.code))
        .arg(&input)
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match result {
        Ok(child) => child,
        Err(e) => return Outcome::Failed(format!("could not start sakura.exe: {e}")),
    };
    // The first process hands the work to the resident one and ends, so the child handle says
    // little. Wait until the editor has saved and every program of the folder has ended (`ExitAll`
    // ends the resident one too; the next case needs it to be gone), or until nothing runs any
    // more and nothing was saved.
    let started = Instant::now();
    let mut idle = 0;
    let mut watch = WaitWatch::new();
    let mut dialog = None;
    let stopped = loop {
        let running = !processes_in(&bin).is_empty();
        if !running && out.is_file() {
            break None;
        }
        // Nothing runs and no file after a few looks: Sakura ended without saving.
        idle = if running { 0 } else { idle + 1 };
        if idle >= 4 {
            break None;
        }
        if started.elapsed() > TIME_LIMIT {
            break stop_all(&bin);
        }
        // A message box or a dialog (class `#32770`) that waits for a click: stop at once.
        if let Some(windows) = watch.look(
            started,
            || processes_in(&bin),
            |all| {
                all.iter()
                    .filter(|w| w.contains("[#32770]"))
                    .cloned()
                    .collect()
            },
        ) {
            dialog = Some(windows.join("; "));
            break stop_all(&bin);
        }
        thread::sleep(Duration::from_millis(250));
    };
    let _ = child.try_wait();
    if let Some(windows) = dialog {
        return Outcome::Failed(format!(
            "sakura waits in a dialog (stopped at once): {windows}"
        ));
    }
    match (fs::read(&out), stopped) {
        (Ok(bytes), None) => Outcome::Saved(bytes),
        (Ok(_), Some(what)) => Outcome::Failed(format!(
            "sakura did not end by itself; stopped by process id: {what}"
        )),
        (Err(_), Some(what)) => Outcome::Failed(format!(
            "sakura did not save the file and did not end; stopped by process id: {what}"
        )),
        (Err(_), None) => Outcome::Failed("sakura ended without saving the file".into()),
    }
}

fn run_matsu(scratch: &Scratch, case: &Case) -> Outcome {
    let (dir, input, mac, out) = prepare(scratch, "matsu", case);
    let (matsu_name, host_name) = if cfg!(windows) {
        ("matsu.exe", "matsu-script.exe")
    } else {
        ("matsu", "matsu-script")
    };
    // `$ORACLE_MATSU_DIR` lets the test executable run on a copy, away from the build tree.
    let built = match std::env::var_os("ORACLE_MATSU_DIR").filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir).join(matsu_name),
        None => PathBuf::from(env!("CARGO_BIN_EXE_matsu")),
    };
    assert!(
        built.is_file(),
        "no {} (ORACLE_MATSU_DIR?)",
        built.display()
    );
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let exe = bin.join(built.file_name().unwrap());
    fs::copy(&built, &exe).unwrap();
    let host = built.with_file_name(host_name);
    if host.is_file() {
        fs::copy(&host, bin.join(host_name)).unwrap();
    }

    let log = dir.join("output.log");
    let log_file = fs::File::create(&log).unwrap();
    let mut child = Command::new(&exe)
        .arg("--separate-process")
        .arg(format!("-M={}", mac.display()))
        .arg(format!("-CODE={}", case.code))
        .arg(&input)
        .current_dir(&dir)
        // whatever the language of the machine is: Sakura runs in Japanese too
        .env("MATSU_LANGUAGE", "ja")
        .env("HOME", &dir)
        .env("USERPROFILE", &dir)
        .env("APPDATA", dir.join("appdata"))
        .env("XDG_CONFIG_HOME", dir.join("config"))
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .env("XDG_DATA_HOME", dir.join("data"))
        .env("RUST_BACKTRACE", "1")
        .stdin(Stdio::null())
        .stdout(log_file.try_clone().unwrap())
        .stderr(log_file)
        .spawn()
        .expect("start matsu");
    let started = Instant::now();
    let mut watch = WaitWatch::new();
    let mut waiting = None;
    let mut timed_out_with = None;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if started.elapsed() > MATSU_TIME_LIMIT {
            // Say which windows were open: the title of a dialog that nobody answered.
            timed_out_with = Some(visible_windows(&[child.id()]).join("; "));
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        // A macro that works ends MATSU without a second window; a dialog (or any other window of
        // its own) that stays means MATSU waits for an answer: stop at once and say which window.
        if let Some(windows) = watch.look(
            started,
            || vec![child.id()],
            |all| {
                if all.len() >= 2 {
                    all.to_vec()
                } else {
                    Vec::new()
                }
            },
        ) {
            waiting = Some(windows.join("; "));
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        thread::sleep(Duration::from_millis(100));
    };
    let mut log_text = String::new();
    if let Ok(mut f) = fs::File::open(&log) {
        let mut bytes = Vec::new();
        let _ = f.read_to_end(&mut bytes);
        log_text = String::from_utf8_lossy(&bytes).into_owned();
    }
    let tail: String = log_text
        .lines()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .join(" / ");
    let tail = match timed_out_with {
        Some(windows) => format!("windows at the time limit: [{windows}]: {tail}"),
        None => tail,
    };
    if let Some(windows) = waiting {
        return Outcome::Failed(format!(
            "matsu waits for an answer (stopped at once), windows: {windows}: {tail}"
        ));
    }
    match (fs::read(&out), status) {
        (Ok(bytes), Some(s)) if s.success() => Outcome::Saved(bytes),
        (Ok(_), Some(s)) => Outcome::Failed(format!("matsu ended with {s}: {tail}")),
        (Ok(_), None) => Outcome::Failed(format!("matsu did not end in time: {tail}")),
        (Err(_), Some(s)) => {
            Outcome::Failed(format!("matsu ended with {s} without saving: {tail}"))
        }
        (Err(_), None) => Outcome::Failed(format!("matsu did not save and did not end: {tail}")),
    }
}

/// The bytes as text for a log: printable ASCII as it is, the rest as `\xNN`, with the line ends
/// marked, cut around `at`.
fn show(bytes: &[u8], at: usize) -> String {
    let from = at.saturating_sub(40);
    let to = (at + 80).min(bytes.len());
    let mut s = String::new();
    if from > 0 {
        s.push_str("...");
    }
    for &b in &bytes[from..to] {
        match b {
            b'\r' => s.push_str("\\r"),
            b'\n' => s.push_str("\\n"),
            b'\t' => s.push_str("\\t"),
            0x20..=0x7e => s.push(b as char),
            _ => {
                let _ = write!(s, "\\x{b:02x}");
            }
        }
    }
    if to < bytes.len() {
        s.push_str("...");
    }
    s
}

/// A readable account of how two outputs differ.
fn describe(sakura: &[u8], matsu: &[u8]) -> String {
    let at = sakura
        .iter()
        .zip(matsu)
        .position(|(a, b)| a != b)
        .unwrap_or(sakura.len().min(matsu.len()));
    format!(
        "first difference at byte {at} (Sakura {} bytes, MATSU {} bytes)\n    Sakura: {}\n    MATSU:    {}",
        sakura.len(),
        matsu.len(),
        show(sakura, at),
        show(matsu, at)
    )
}

/// The longest piece of a line the report of an extra case shows.
const LINE_LIMIT: usize = 200;

/// Every byte escaped as in `show`, for at most `LINE_LIMIT` bytes of `bytes`.
fn escape_limited(bytes: &[u8]) -> String {
    let mut s = String::new();
    for &b in &bytes[..bytes.len().min(LINE_LIMIT)] {
        match b {
            b'\r' => s.push_str("\\r"),
            b'\n' => s.push_str("\\n"),
            b'\t' => s.push_str("\\t"),
            0x20..=0x7e => s.push(b as char),
            _ => {
                let _ = write!(s, "\\x{b:02x}");
            }
        }
    }
    if bytes.len() > LINE_LIMIT {
        s.push_str("...");
    }
    s
}

/// The line of `bytes` that holds the byte at `at` (without its line end). A line ends at `\n`,
/// at `\r\n` or at a lone `\r`.
fn line_at(bytes: &[u8], at: usize) -> &[u8] {
    let mut at = at.min(bytes.len());
    // On the `\n` of a `\r\n`: the line that the pair ends.
    if at > 0 && bytes.get(at) == Some(&b'\n') && bytes[at - 1] == b'\r' {
        at -= 1;
    }
    let start = bytes[..at]
        .iter()
        .rposition(|&b| b == b'\r' || b == b'\n')
        .map_or(0, |i| i + 1);
    let end = bytes[at..]
        .iter()
        .position(|&b| b == b'\r' || b == b'\n')
        .map_or(bytes.len(), |i| at + i);
    &bytes[start..end.max(start)]
}

/// The byte order mark at the start of `bytes`.
fn bom_of(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
        "UTF-8 BOM"
    } else if bytes.starts_with(&[0xff, 0xfe]) {
        "UTF-16LE BOM"
    } else if bytes.starts_with(&[0xfe, 0xff]) {
        "UTF-16BE BOM"
    } else {
        "no BOM"
    }
}

/// A guess at the encoding of `bytes`, from the bytes alone.
fn encoding_of(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) || bytes.contains(&0) {
        "UTF-16"
    } else if bytes.is_ascii() {
        "ASCII"
    } else if std::str::from_utf8(bytes).is_ok() {
        "UTF-8"
    } else {
        "not UTF-8 (Shift_JIS or EUC-JP?)"
    }
}

/// The byte order of a UTF-16 output.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Utf16 {
    Le,
    Be,
}

impl Utf16 {
    fn name(self) -> &'static str {
        match self {
            Utf16::Le => "UTF-16LE",
            Utf16::Be => "UTF-16BE",
        }
    }
}

/// How the report reads an output to find its lines and its line ends. It is a reading, not a
/// check: the comparison of the two outputs stays byte-exact, and the report says which reading it
/// used, so that a wrong one is visible.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Reading<'a> {
    /// A UTF-16 BOM at the start.
    Bom(Utf16),
    /// No BOM, and the case's `// code:` names UTF-16 (3 is LE, 6 is BE).
    Code(Utf16, &'a str),
    Bytes,
}

impl Reading<'_> {
    fn utf16(self) -> Option<Utf16> {
        match self {
            Reading::Bom(order) | Reading::Code(order, _) => Some(order),
            Reading::Bytes => None,
        }
    }

    fn label(self) -> String {
        match self {
            Reading::Bom(order) => format!("BOM {}", order.name()),
            Reading::Code(order, code) => format!("// code: {code} ({})", order.name()),
            Reading::Bytes => "bytes".to_string(),
        }
    }
}

/// The reading of `bytes`: a UTF-16 BOM, else the case's `// code:` when it names UTF-16, else
/// bytes.
fn reading_of<'a>(bytes: &[u8], code: &'a str) -> Reading<'a> {
    if bytes.starts_with(&[0xff, 0xfe]) {
        Reading::Bom(Utf16::Le)
    } else if bytes.starts_with(&[0xfe, 0xff]) {
        Reading::Bom(Utf16::Be)
    } else {
        match code {
            "3" => Reading::Code(Utf16::Le, code),
            "6" => Reading::Code(Utf16::Be, code),
            _ => Reading::Bytes,
        }
    }
}

/// The number of 16-bit units of `bytes` (a last odd byte is not a unit).
fn unit_count(bytes: &[u8]) -> usize {
    bytes.len() / 2
}

/// The `i`-th 16-bit unit of `bytes`, read in place (nothing is copied).
fn unit_at(bytes: &[u8], order: Utf16, i: usize) -> u16 {
    let pair = [bytes[2 * i], bytes[2 * i + 1]];
    match order {
        Utf16::Le => u16::from_le_bytes(pair),
        Utf16::Be => u16::from_be_bytes(pair),
    }
}

/// How many `\r\n`, lone `\n` and lone `\r` there are in `count` units that `unit` gives, in one
/// pass with a look at the next unit.
fn count_endings(count: usize, unit: impl Fn(usize) -> u32) -> (usize, usize, usize) {
    let (mut crlf, mut lf, mut cr) = (0, 0, 0);
    let mut i = 0;
    while i < count {
        match unit(i) {
            0x0d if i + 1 < count && unit(i + 1) == 0x0a => {
                crlf += 1;
                i += 1;
            }
            0x0d => cr += 1,
            0x0a => lf += 1,
            _ => {}
        }
        i += 1;
    }
    (crlf, lf, cr)
}

/// The line ends of `bytes`, counted on the units of the reading (bytes or UTF-16).
fn line_endings_of(bytes: &[u8], reading: Reading) -> (usize, usize, usize) {
    match reading.utf16() {
        Some(order) => count_endings(unit_count(bytes), |i| u32::from(unit_at(bytes, order, i))),
        None => count_endings(bytes.len(), |i| u32::from(bytes[i])),
    }
}

/// The line that holds the byte at `at`, for a UTF-16 reading: found by code units (a byte of
/// `\r` or `\n` can be half of another character, such as U+300D) with a backward and a forward
/// scan, and only the excerpt is decoded and escaped. A line shows at most `LINE_LIMIT / 2` units;
/// an odd last byte shows as `\xNN`.
fn utf16_line(bytes: &[u8], at: usize, order: Utf16) -> String {
    let count = unit_count(bytes);
    let unit = |i: usize| unit_at(bytes, order, i);
    let is_end = |u: u16| u == 0x0d || u == 0x0a;
    let mut at = (at / 2).min(count);
    // On the `\n` of a `\r\n`: the line that the pair ends.
    if at > 0 && at < count && unit(at) == 0x0a && unit(at - 1) == 0x0d {
        at -= 1;
    }
    let mut start = at;
    while start > 0 && !is_end(unit(start - 1)) {
        start -= 1;
    }
    let mut end = at;
    while end < count && !is_end(unit(end)) {
        end += 1;
    }
    let end = end.max(start);
    let shown = (end - start).min(LINE_LIMIT / 2);
    let excerpt: Vec<u16> = (start..start + shown).map(unit).collect();
    let mut s = String::new();
    for decoded in char::decode_utf16(excerpt) {
        match decoded {
            Ok('\t') => s.push_str("\\t"),
            Ok(c) if c.is_control() || c == '\u{feff}' => {
                let _ = write!(s, "\\u{{{:04x}}}", u32::from(c));
            }
            Ok(c) => s.push(c),
            Err(e) => {
                let _ = write!(s, "\\u{{{:04x}}}", e.unpaired_surrogate());
            }
        }
    }
    if end - start > LINE_LIMIT / 2 {
        s.push_str("...");
    }
    if end == count && bytes.len() % 2 == 1 {
        let _ = write!(s, "\\x{:02x}", bytes[bytes.len() - 1]);
    }
    s
}

/// The line that holds the byte at `at`, escaped for the report.
fn first_line(bytes: &[u8], at: usize, reading: Reading) -> String {
    match reading.utf16() {
        Some(order) => utf16_line(bytes, at, order),
        None => escape_limited(line_at(bytes, at)),
    }
}

/// How many bytes the hex window shows before and after the first differing byte.
const WINDOW: usize = 16;

/// The bytes around `at` (`WINDOW` before and after, the byte at `at` included): printable ASCII as
/// it is, every other byte as `\xNN`, whatever the encoding is. Also the range it shows.
fn hex_window(bytes: &[u8], at: usize) -> (std::ops::Range<usize>, String) {
    let from = at.saturating_sub(WINDOW).min(bytes.len());
    let to = (at + WINDOW + 1).min(bytes.len());
    let mut s = String::new();
    for &b in &bytes[from..to] {
        if (0x20..=0x7e).contains(&b) && b != b'\\' {
            s.push(b as char);
        } else {
            let _ = write!(s, "\\x{b:02x}");
        }
    }
    (from..to, s)
}

/// The report of a difference in an extra case: what the coordinator reads and passes on (only
/// the kind of the failure, not the case).
///
/// `code` is the `// code:` of the case: it says which byte order an output without a BOM has,
/// when the output is UTF-16 (see `Reading`). The byte offset in the report is always the offset
/// in the bytes, and the hex window shows the bytes whatever the encoding is.
fn describe_extra(sakura: &[u8], matsu: &[u8], code: &str) -> String {
    let (s16, m16) = (reading_of(sakura, code), reading_of(matsu, code));
    let at = sakura
        .iter()
        .zip(matsu)
        .position(|(a, b)| a != b)
        .unwrap_or(sakura.len().min(matsu.len()));
    let mut s = format!(
        "first difference at byte {at} (Sakura {} bytes, MATSU {} bytes)\n",
        sakura.len(),
        matsu.len()
    );
    let _ = writeln!(
        s,
        "first differing line, Sakura: {}",
        first_line(sakura, at, s16)
    );
    let _ = writeln!(
        s,
        "first differing line, MATSU:  {}",
        first_line(matsu, at, m16)
    );
    let _ = writeln!(s, "read as: Sakura {}, MATSU {}", s16.label(), m16.label());
    for (who, bytes) in [("Sakura: ", sakura), ("MATSU:  ", matsu)] {
        let (range, text) = hex_window(bytes, at);
        let _ = writeln!(
            s,
            "bytes {}..{} around the difference, {who}{text}",
            range.start, range.end
        );
    }
    let (se, me) = (encoding_of(sakura), encoding_of(matsu));
    // ASCII is also UTF-8.
    let ascii_utf8 = matches!((se, me), ("ASCII", "UTF-8") | ("UTF-8", "ASCII"));
    let encoding_differs = se != me && !ascii_utf8;
    let _ = writeln!(
        s,
        "encoding: {} (Sakura {se}, MATSU {me})",
        if encoding_differs { "DIFFERS" } else { "same" }
    );
    let (sb, mb) = (bom_of(sakura), bom_of(matsu));
    let _ = writeln!(
        s,
        "BOM: {} (Sakura {sb}, MATSU {mb})",
        if sb == mb { "same" } else { "DIFFERS" }
    );
    let (sl, ml) = (line_endings_of(sakura, s16), line_endings_of(matsu, m16));
    let kinds = |(crlf, lf, cr): (usize, usize, usize)| (crlf > 0, lf > 0, cr > 0);
    let fmt = |(crlf, lf, cr): (usize, usize, usize)| format!("CRLF {crlf}, LF {lf}, CR {cr}");
    let _ = write!(
        s,
        "line endings: {} (Sakura {}, MATSU {})",
        if kinds(sl) == kinds(ml) {
            "same kinds"
        } else {
            "DIFFER"
        },
        fmt(sl),
        fmt(ml)
    );
    s
}

/// The section of `report.txt` for the cases of `$ORACLE_EXTRA`: one entry per case, as the
/// `[label] name` line with its indented detail.
fn extra_section(entries: &str) -> String {
    let mut s = String::from("\n== Extra cases ($ORACLE_EXTRA) ==\n");
    if entries.is_empty() {
        s.push_str("(none run)\n");
    } else {
        s.push_str(entries);
    }
    s
}

/// Writes the files of a case that differs (or that Sakura failed on) into `case_out`. The source
/// of an extra case (its macro and its input) is not copied: the cases are hidden from the people
/// who change MATSU, and `$ORACLE_OUT` may be a folder they can read.
fn save_difference(case_out: &Path, case: &Case, sakura: &Outcome, matsu: &Outcome) {
    let _ = fs::create_dir_all(case_out);
    if !case.extra {
        let _ = fs::write(case_out.join("case.mac"), &case.mac);
        let _ = fs::copy(case.inputs_dir.join(&case.input), case_out.join("input"));
    }
    if let Outcome::Saved(b) = sakura {
        let _ = fs::write(case_out.join("sakura.out"), b);
    }
    if let Outcome::Saved(b) = matsu {
        let _ = fs::write(case_out.join("matsu.out"), b);
    }
}

#[test]
#[ignore = "starts Sakura Editor and MATSU Editor: needs Windows, SAKURA_DIR and a display (see the module comment)"]
fn matsu_saves_the_same_bytes_as_sakura() {
    let sakura_dir = PathBuf::from(
        std::env::var("SAKURA_DIR").expect("SAKURA_DIR: the folder with the unzipped sakura.exe"),
    );
    assert!(
        sakura_dir.join("sakura.exe").is_file(),
        "{} has no sakura.exe",
        sakura_dir.display()
    );
    let out_dir = std::env::var_os("ORACLE_OUT")
        .map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    fs::create_dir_all(&out_dir).unwrap();

    let cases = load_cases();
    let extra = extra_dir();
    // With `$ORACLE_EXTRA_ONLY` the repository is not read at all (a copy has no repository).
    let known = if extra_only() {
        BTreeMap::new()
    } else {
        load_known(&oracle_dir(), false)
    };
    let extra_known = extra
        .as_deref()
        .map(|dir| load_known(dir, true))
        .unwrap_or_default();
    assert!(!cases.is_empty(), "no case to run");

    let mut report = String::new();
    let mut extra_report = String::new();
    let mut new_differences = Vec::new();
    let mut stale = Vec::new();
    let mut sakura_failures = Vec::new();
    let (mut same, mut known_count) = (0, 0);
    let mut sakura_ran = false;
    let mut processed = 0;
    for case in &cases {
        processed += 1;
        let scratch = Scratch::new(&case.name);
        let sakura = run_sakura(&scratch, case, &sakura_dir);
        let matsu = run_matsu(&scratch, case);
        sakura_ran |= matches!(sakura, Outcome::Saved(_));
        let (status, detail) = match (&sakura, &matsu) {
            (Outcome::Failed(why), _) => {
                // The test itself is wrong (or the machine): never allow-listed.
                sakura_failures.push(format!("{}: {why}", case.name));
                ("SAKURA-FAILED", why.clone())
            }
            (Outcome::Saved(s), Outcome::Saved(u)) if s == u => ("same", String::new()),
            (Outcome::Saved(s), Outcome::Saved(u)) if case.extra => {
                ("DIFF", describe_extra(s, u, &case.code))
            }
            (Outcome::Saved(s), Outcome::Saved(u)) => ("DIFF", describe(s, u)),
            (Outcome::Saved(s), Outcome::Failed(why)) => (
                "DIFF",
                format!(
                    "MATSU wrote no file: {why} (Sakura wrote {} bytes)",
                    s.len()
                ),
            ),
        };
        let is_diff = status == "DIFF";
        let reason = known_for(case, &known, &extra_known);
        let label = match (is_diff, reason) {
            (false, None) => {
                if status == "same" {
                    same += 1;
                }
                status.to_string()
            }
            (true, Some(_)) => {
                known_count += 1;
                "DIFF (known)".to_string()
            }
            (true, None) => {
                new_differences.push(case.name.clone());
                "DIFF (NEW)".to_string()
            }
            (false, Some(_)) => {
                if status == "same" {
                    stale.push(case.name.clone());
                }
                format!("{status} (listed as known!)")
            }
        };
        let mut entry = format!("[{label}] {}\n", case.name);
        if !detail.is_empty() {
            let _ = writeln!(entry, "    {}", detail.replace('\n', "\n    "));
        }
        if let Some(reason) = reason {
            let _ = writeln!(entry, "    known: {reason}");
        }
        if case.extra {
            extra_report.push_str(&entry);
        } else {
            report.push_str(&entry);
        }
        if is_diff || status == "SAKURA-FAILED" {
            // Extra cases get a folder of their own, so that a name never meets a repository case.
            let case_out = if case.extra {
                out_dir.join("extra").join(&case.name)
            } else {
                out_dir.join(&case.name)
            };
            save_difference(&case_out, case, &sakura, &matsu);
        }
        // Sakura fails on the first cases: a setup problem, not a result; do not wait for the rest.
        if !sakura_ran && sakura_failures.len() >= 3 {
            println!(
                "Sakura failed on the first {} cases: stopping",
                sakura_failures.len()
            );
            break;
        }
        // Print as we go: a hang in a later case must not hide the earlier results.
        print!("{entry}");
    }
    let summary = format!(
        "{processed} of {} cases run: {same} same, {known_count} known differences, {} new differences, {} stale list entries, {} Sakura failures",
        cases.len(),
        new_differences.len(),
        stale.len(),
        sakura_failures.len()
    );
    if extra.is_some() {
        report.push_str(&extra_section(&extra_report));
    }
    let _ = writeln!(report, "\n{summary}");
    fs::write(out_dir.join("report.txt"), &report).unwrap();
    println!("\n{summary}");

    // Names in a list that match no case file are typos. Checked against every case file of the
    // list's own set, also in a shard (which runs only some of them).
    let mut unknown = Vec::new();
    if std::env::var("ORACLE_ONLY").is_err() {
        if !extra_only() {
            unknown.extend(unknown_known(
                &known,
                &case_names(&oracle_dir()).unwrap_or_else(|e| panic!("{e}")),
            ));
        }
        if let Some(dir) = &extra {
            unknown.extend(unknown_known(
                &extra_known,
                &case_names(dir).unwrap_or_else(|e| panic!("{e}")),
            ));
        }
    }
    assert!(
        new_differences.is_empty()
            && stale.is_empty()
            && sakura_failures.is_empty()
            && unknown.is_empty(),
        "{summary}\nnew differences (add to known_differences.txt with a reason, or fix MATSU): {new_differences:?}\nlisted but no longer different (delete the line): {stale:?}\nSakura did not run: {sakura_failures:?}\nlisted but no such case: {unknown:?}"
    );
}

/// The parts that need neither Sakura nor a display: they run in the normal test suite on every OS.
/// The tests that touch paths are the ones that make a temporary folder (`extra_folder_*`,
/// `a_case_name_in_both_sets_is_an_error`, `a_missing_input_is_an_error`,
/// `the_repository_cases_are_parsed`, `an_extra_case_saves_no_source_into_the_output_folder`).
#[cfg(test)]
mod unit {
    use super::*;

    fn write(dir: &Path, rel: &str, content: &str) {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn mac(input: &str, code: u32) -> String {
        format!("// input: {input}\n// code: {code}\nFileSaveAs('@OUT@', 4, 0);\nExitAll();\n")
    }

    /// An extra folder with the cases `a` and `b`.
    fn extra_folder(scratch: &Scratch) -> PathBuf {
        let dir = scratch.0.join("extra");
        write(&dir, "cases/a.mac", &mac("one.txt", 4));
        write(&dir, "cases/b.mac", &mac("two.txt", 0));
        write(&dir, "cases/notes.txt", "not a case");
        write(&dir, "inputs/one.txt", "one\n");
        write(&dir, "inputs/two.txt", "two\n");
        write(&dir, "known_differences.txt", "# c\na | because\n");
        dir
    }

    #[test]
    fn extra_folder_cases_are_found_and_parsed() {
        let scratch = Scratch::new("unit-found");
        let dir = extra_folder(&scratch);
        let cases = load_set(&dir, true, "").unwrap();
        let names: Vec<_> = cases.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["a", "b"]);
        assert_eq!(cases[0].input, "one.txt");
        assert_eq!(cases[0].code, "4");
        assert_eq!(cases[1].code, "0");
        assert!(cases.iter().all(|c| c.extra));
        assert_eq!(cases[0].inputs_dir, dir.join("inputs"));
        assert_eq!(case_names(&dir).unwrap(), ["a", "b"]);
        // `$ORACLE_ONLY` picks by a part of the name.
        let only = load_set(&dir, true, "b").unwrap();
        assert_eq!(only.len(), 1);
        assert_eq!(only[0].name, "b");
    }

    #[test]
    fn the_repository_cases_are_parsed() {
        // The same code reads the repository's cases (a header or input that is wrong fails here
        // on every OS, not only in the oracle job).
        let cases = load_set(&oracle_dir(), false, "").unwrap();
        assert!(!cases.is_empty());
        assert!(cases.iter().all(|c| !c.extra));
        let repo_known = load_known(&oracle_dir(), false);
        assert!(
            unknown_known(&repo_known, &case_names(&oracle_dir()).unwrap()).is_empty(),
            "known_differences.txt names a case that does not exist"
        );
    }

    #[test]
    fn a_case_name_in_both_sets_is_an_error() {
        let scratch = Scratch::new("unit-clash");
        let dir = extra_folder(&scratch);
        let repo_names = case_names(&oracle_dir()).unwrap();
        let extra_names = case_names(&dir).unwrap();
        assert!(check_name_clash(&repo_names, &extra_names).is_ok());
        let mut clashing = extra_names;
        clashing.push(repo_names[0].clone());
        let error = check_name_clash(&repo_names, &clashing).unwrap_err();
        assert!(error.contains(&repo_names[0]), "{error}");
    }

    #[test]
    fn a_missing_input_is_an_error() {
        let scratch = Scratch::new("unit-input");
        let dir = scratch.0.join("extra");
        write(&dir, "cases/x.mac", &mac("missing.txt", 4));
        write(&dir, "inputs/other.txt", "x");
        let error = load_set(&dir, true, "").err().unwrap();
        assert!(error.contains("x: the input missing.txt"), "{error}");
        write(&dir, "cases/y.mac", "// input: other.txt\nExitAll();\n");
        fs::remove_file(dir.join("cases/x.mac")).unwrap();
        let error = load_set(&dir, true, "").err().unwrap();
        assert!(error.contains("y: no `// code:` line"), "{error}");
    }

    #[test]
    fn known_differences_are_scoped_to_their_own_set() {
        let scratch = Scratch::new("unit-known");
        let dir = extra_folder(&scratch);
        let cases = load_set(&dir, true, "").unwrap();
        let extra_known = load_known(&dir, true);
        assert_eq!(extra_known.len(), 1);
        // A repository list with the same names says nothing about the extra cases, and the
        // reverse.
        let repo_known = parse_known("b | a reason for the repository case\n").unwrap();
        assert_eq!(
            known_for(&cases[0], &repo_known, &extra_known).map(String::as_str),
            Some("because")
        );
        assert_eq!(known_for(&cases[1], &repo_known, &extra_known), None);
        let mut repo_case = parse_case("b", mac("one.txt", 4), &dir, false).unwrap();
        assert_eq!(
            known_for(&repo_case, &repo_known, &extra_known).map(String::as_str),
            Some("a reason for the repository case")
        );
        repo_case.name = "a".into();
        assert_eq!(known_for(&repo_case, &repo_known, &extra_known), None);
        // A name of the list that is not a case of its own set is reported.
        let typo = parse_known("a | r\nzzz | r\n").unwrap();
        assert_eq!(unknown_known(&typo, &case_names(&dir).unwrap()), ["zzz"]);
        // An extra folder needs no list.
        let empty = scratch.0.join("empty");
        assert!(load_known(&empty, true).is_empty());
    }

    #[test]
    fn known_differences_need_a_reason() {
        assert!(parse_known("a |\n").is_err());
        assert!(parse_known("a\n").is_err());
        assert_eq!(parse_known("\n# x\n a | r \n").unwrap()["a"], "r");
    }

    #[test]
    fn shards_cut_the_cases_in_turn() {
        assert_eq!(parse_shard("2/4").unwrap(), (2, 4));
        assert!(parse_shard("0/4").is_err());
        assert!(parse_shard("5/4").is_err());
        assert!(parse_shard("x").is_err());
        let scratch = Scratch::new("unit-shard");
        let dir = extra_folder(&scratch);
        let all = || load_set(&dir, true, "").unwrap();
        let names = |cases: Vec<Case>| cases.into_iter().map(|c| c.name).collect::<Vec<_>>();
        assert_eq!(names(apply_shard(all(), None)), ["a", "b"]);
        assert_eq!(names(apply_shard(all(), Some((1, 2)))), ["a"]);
        assert_eq!(names(apply_shard(all(), Some((2, 2)))), ["b"]);
    }

    #[test]
    fn the_report_names_the_offset_the_lines_and_the_kind() {
        let sakura = b"one\r\ntwo\r\nthree\r\n";
        let matsu = b"one\r\ntwo\nthree\r\n";
        let text = describe_extra(sakura, matsu, "4");
        assert!(
            text.starts_with("first difference at byte 8 (Sakura 17 bytes, MATSU 16 bytes)\n"),
            "{text}"
        );
        assert!(
            text.contains("first differing line, Sakura: two\n"),
            "{text}"
        );
        assert!(
            text.contains("first differing line, MATSU:  two\n"),
            "{text}"
        );
        assert!(text.contains("encoding: same (Sakura ASCII, MATSU ASCII)"));
        assert!(text.contains("BOM: same (Sakura no BOM, MATSU no BOM)"));
        assert!(
            text.contains(
                "line endings: DIFFER (Sakura CRLF 3, LF 0, CR 0, MATSU CRLF 2, LF 1, CR 0)"
            ),
            "{text}"
        );
    }

    #[test]
    fn the_report_tells_the_bom_and_the_encoding() {
        let text = describe_extra(b"\xef\xbb\xbf\xe3\x81\x82\n", "\u{3042}\n".as_bytes(), "4");
        assert!(text.starts_with("first difference at byte 0 "), "{text}");
        assert!(
            text.contains("BOM: DIFFERS (Sakura UTF-8 BOM, MATSU no BOM)"),
            "{text}"
        );
        assert!(text.contains("encoding: same (Sakura UTF-8, MATSU UTF-8)"));
        let text = describe_extra(b"\x82\xa0\r\n", "\u{3042}\r\n".as_bytes(), "4");
        assert!(
            text.contains(
                "encoding: DIFFERS (Sakura not UTF-8 (Shift_JIS or EUC-JP?), MATSU UTF-8)"
            ),
            "{text}"
        );
        assert!(
            text.contains("first differing line, Sakura: \\x82\\xa0\n"),
            "{text}"
        );
        let text = describe_extra(b"\xff\xfea\0\n\0", b"a\n", "4");
        assert!(
            text.contains("encoding: DIFFERS (Sakura UTF-16, MATSU ASCII)"),
            "{text}"
        );
        assert!(text.contains("BOM: DIFFERS (Sakura UTF-16LE BOM, MATSU no BOM)"));
    }

    #[test]
    fn a_prefix_and_a_long_line_are_reported_without_a_panic() {
        // One output ends where the other goes on.
        let text = describe_extra(b"abc", b"abc\ndef", "4");
        assert!(text.starts_with("first difference at byte 3 (Sakura 3 bytes, MATSU 7 bytes)"));
        assert!(
            text.contains("first differing line, Sakura: abc\n"),
            "{text}"
        );
        // A line of 250 bytes is cut at 200 bytes.
        let long = vec![b'x'; 250];
        let text = describe_extra(&long, b"y", "4");
        let shown = text
            .lines()
            .find_map(|l| l.strip_prefix("first differing line, Sakura: "))
            .unwrap();
        assert_eq!(shown, format!("{}...", "x".repeat(LINE_LIMIT)));
        // The bytes of a line are escaped.
        assert_eq!(escape_limited(b"a\tb\xff\r"), "a\\tb\\xff\\r");
    }

    #[test]
    fn the_first_differing_line_is_found_with_lf_crlf_and_cr() {
        for eol in ["\n", "\r\n", "\r"] {
            let a = format!("one{eol}two{eol}three");
            let b = format!("one{eol}Two{eol}three");
            let text = describe_extra(a.as_bytes(), b.as_bytes(), "4");
            assert!(text.contains("Sakura: two\n"), "{eol:?}: {text}");
            assert!(text.contains("MATSU:  Two\n"), "{eol:?}: {text}");
        }
        // A difference in the line end itself shows the line it ends.
        assert_eq!(line_at(b"one\r\ntwo", 3), b"one");
        assert_eq!(line_at(b"one\r\ntwo", 4), b"one");
        assert_eq!(line_at(b"one\rtwo", 3), b"one");
        assert_eq!(line_at(b"one\rtwo", 4), b"two");
        // Past 200 bytes the cut keeps the differing line, not the lines before it.
        let long = format!("{}\rtwo", "x".repeat(300));
        assert_eq!(line_at(long.as_bytes(), 301), b"two");
    }

    #[test]
    fn an_extra_case_saves_no_source_into_the_output_folder() {
        let scratch = Scratch::new("unit-save");
        let dir = extra_folder(&scratch);
        let extra = &load_set(&dir, true, "").unwrap()[0];
        let out = scratch.0.join("out-extra");
        save_difference(
            &out,
            extra,
            &Outcome::Saved(b"s".to_vec()),
            &Outcome::Saved(b"m".to_vec()),
        );
        let mut names: Vec<_> = fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["matsu.out", "sakura.out"]);
        // A repository case keeps its macro and input for the reader of the artifact.
        let repo = parse_case("r", mac("one.txt", 4), &dir, false).unwrap();
        let out = scratch.0.join("out-repo");
        save_difference(
            &out,
            &repo,
            &Outcome::Failed("x".into()),
            &Outcome::Saved(vec![]),
        );
        assert!(out.join("case.mac").is_file() && out.join("input").is_file());
        assert!(!out.join("sakura.out").exists());
    }

    /// `text` in UTF-16, with a BOM or without.
    fn utf16_bytes(text: &str, order: Utf16, bom: bool) -> Vec<u8> {
        let mut units: Vec<u16> = Vec::new();
        if bom {
            units.push(0xfeff);
        }
        units.extend(text.encode_utf16());
        units
            .into_iter()
            .flat_map(|u| match order {
                Utf16::Le => u.to_le_bytes(),
                Utf16::Be => u.to_be_bytes(),
            })
            .collect()
    }

    fn line_of<'a>(text: &'a str, who: &str) -> &'a str {
        let prefix = format!("first differing line, {who}");
        text.lines()
            .find(|l| l.starts_with(&prefix))
            .and_then(|l| l.split_once(": "))
            .map(|(_, line)| line.trim_start())
            .unwrap_or_else(|| panic!("no line for {who}: {text}"))
    }

    #[test]
    fn utf16_lines_are_found_by_code_unit_not_by_byte() {
        // U+300D is the bytes 0d 30 in UTF-16LE: the 0x0d is not a CR.
        for (order, code, bom) in [
            (Utf16::Le, "3", false),
            (Utf16::Le, "4", true),
            (Utf16::Be, "6", false),
            (Utf16::Be, "4", true),
        ] {
            let enc = |t: &str| utf16_bytes(t, order, bom);
            let a = enc("A\u{300d}\r\n\u{300d}B\r\nlast");
            let b = enc("A\u{300d}\r\n\u{300d}C\r\nlast");
            let text = describe_extra(&a, &b, code);
            assert_eq!(line_of(&text, "Sakura"), "\u{300d}B", "{order:?} {text}");
            assert_eq!(line_of(&text, "MATSU"), "\u{300d}C", "{order:?} {text}");
            // The offset is still the offset in the bytes.
            let offset = a.iter().zip(&b).position(|(x, y)| x != y).unwrap();
            assert!(
                text.starts_with(&format!("first difference at byte {offset} ")),
                "{text}"
            );
            // CRLF line ends are counted as units: 2 pairs, no lone CR or LF.
            assert!(
                text.contains("(Sakura CRLF 2, LF 0, CR 0, MATSU CRLF 2, LF 0, CR 0)"),
                "{text}"
            );
            // A difference inside a character (0d 30 against 0d 31) shows the whole line.
            let c = enc("x\r\n\u{300d}");
            let d = enc("x\r\n\u{310d}");
            let text = describe_extra(&c, &d, code);
            assert_eq!(line_of(&text, "Sakura"), "\u{300d}", "{order:?} {text}");
            assert_eq!(line_of(&text, "MATSU"), "\u{310d}", "{order:?} {text}");
        }
    }

    #[test]
    fn utf16_with_an_odd_tail_and_a_long_line() {
        // A last odd byte is shown as it is; nothing panics.
        let mut a = utf16_bytes("ab", Utf16::Le, false);
        let mut b = a.clone();
        a.push(0x41);
        b.push(0x42);
        let text = describe_extra(&a, &b, "3");
        assert!(text.starts_with("first difference at byte 4 "), "{text}");
        assert_eq!(line_of(&text, "Sakura"), "ab\\x41", "{text}");
        assert_eq!(line_of(&text, "MATSU"), "ab\\x42", "{text}");
        let mut be = utf16_bytes("\r\nab", Utf16::Be, true);
        be.push(0x7f);
        let text = describe_extra(&be, &be[..be.len() - 1], "6");
        assert_eq!(line_of(&text, "Sakura"), "ab\\x7f", "{text}");
        // A line is cut at 100 units (200 bytes).
        let long = utf16_bytes(&"x".repeat(150), Utf16::Le, true);
        let text = describe_extra(&long, &utf16_bytes("y", Utf16::Le, true), "3");
        assert_eq!(
            line_of(&text, "Sakura"),
            format!("\\u{{feff}}{}...", "x".repeat(99)),
            "{text}"
        );
        // An output with a NUL byte but no BOM and no UTF-16 code is read as bytes.
        let text = describe_extra(b"a\0b\nc", b"a\0b\nd", "4");
        assert_eq!(line_of(&text, "Sakura"), "c");
        assert!(
            text.contains("read as: Sakura bytes, MATSU bytes"),
            "{text}"
        );
    }

    #[test]
    fn japanese_only_utf16_without_a_bom_is_read_by_the_code() {
        // No NUL byte at all: U+300D is `0d 30` in LE and `30 0d` in BE, hiragana are `xx 30`.
        for (order, code, label) in [
            (Utf16::Le, "3", "// code: 3 (UTF-16LE)"),
            (Utf16::Be, "6", "// code: 6 (UTF-16BE)"),
        ] {
            let enc = |t: &str| utf16_bytes(t, order, false);
            let a = enc("\u{300c}\u{3042}\u{300d}\u{3044}");
            let b = enc("\u{300c}\u{3042}\u{300d}\u{3046}");
            assert!(!a.contains(&0), "the test wants no NUL byte");
            let text = describe_extra(&a, &b, code);
            assert_eq!(
                line_of(&text, "Sakura"),
                "\u{300c}\u{3042}\u{300d}\u{3044}",
                "{order:?} {text}"
            );
            assert_eq!(
                line_of(&text, "MATSU"),
                "\u{300c}\u{3042}\u{300d}\u{3046}",
                "{order:?} {text}"
            );
            assert!(
                text.contains(&format!("read as: Sakura {label}, MATSU {label}")),
                "{text}"
            );
            // No line end was found in the middle of the text.
            assert!(
                text.contains("(Sakura CRLF 0, LF 0, CR 0, MATSU CRLF 0, LF 0, CR 0)"),
                "{text}"
            );
            // The offset is the byte offset (the last unit differs).
            let offset = a.iter().zip(&b).position(|(x, y)| x != y).unwrap();
            assert!(
                text.starts_with(&format!("first difference at byte {offset} ")),
                "{text}"
            );
        }
        // The same bytes read as bytes (code 4) would take half of U+300D for a CR.
        let le = utf16_bytes("\u{300d}\u{3042}", Utf16::Le, false);
        assert_eq!(line_endings_of(&le, Reading::Bytes), (0, 0, 1));
        assert_eq!(
            line_endings_of(&le, Reading::Code(Utf16::Le, "3")),
            (0, 0, 0)
        );
    }

    #[test]
    fn the_report_says_how_each_output_was_read() {
        let bom = utf16_bytes("a", Utf16::Be, true);
        let bare = utf16_bytes("b", Utf16::Be, false);
        let text = describe_extra(&bom, &bare, "6");
        assert!(
            text.contains("read as: Sakura BOM UTF-16BE, MATSU // code: 6 (UTF-16BE)"),
            "{text}"
        );
        // A BOM wins over the code.
        let text = describe_extra(&bom, &bom, "3");
        assert!(text.contains("read as: Sakura BOM UTF-16BE, MATSU BOM UTF-16BE"));
        let text = describe_extra(b"a", b"b", "0");
        assert!(
            text.contains("read as: Sakura bytes, MATSU bytes"),
            "{text}"
        );
    }

    #[test]
    fn the_hex_window_shows_the_bytes_around_the_difference() {
        // In the middle: 16 bytes before and after, and the byte itself.
        let a: Vec<u8> = (0u8..100).collect();
        let mut b = a.clone();
        b[50] = b'Z';
        let (range, text) = hex_window(&a, 50);
        assert_eq!(range, 34..67);
        assert!(text.starts_with("\"#$%"), "{text}");
        // Printable ASCII as it is, a backslash and the rest as `\xNN`.
        assert_eq!(hex_window(b"a\\b\r\xff", 0).1, "a\\x5cb\\x0d\\xff");
        // At the start of an output.
        let (range, _) = hex_window(&a, 3);
        assert_eq!(range, 0..20);
        // At the end of an output (one is a prefix of the other).
        let (range, text) = hex_window(b"abc", 3);
        assert_eq!(range, 0..3);
        assert_eq!(text, "abc");
        let (range, _) = hex_window(&a, 99);
        assert_eq!(range, 83..100);
        // The report has it for both outputs, the encoding being whatever it is.
        let report = describe_extra(&a, &b, "4");
        assert!(
            report.contains("bytes 34..67 around the difference, Sakura: "),
            "{report}"
        );
        assert!(
            report.contains("bytes 34..67 around the difference, MATSU:  "),
            "{report}"
        );
        assert!(report.contains("1Z"), "{report}");
    }

    #[test]
    fn the_extra_section_is_separate() {
        assert_eq!(
            extra_section(""),
            "\n== Extra cases ($ORACLE_EXTRA) ==\n(none run)\n"
        );
        let entries = "[DIFF (NEW)] a\n    first difference at byte 1\n";
        assert_eq!(
            extra_section(entries),
            format!("\n== Extra cases ($ORACLE_EXTRA) ==\n{entries}")
        );
    }
}
