//! Runs a macro as a child process. All the I/O happens on threads of its own, so a caller that
//! lives on a UI thread never blocks: it gets `HostEvent`s from a sink and answers a request
//! with `Session::send`.

use std::ffi::{OsStr, OsString};
use std::io;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use matsu_i18n::tr;

use crate::applescript;
use crate::boot;
use crate::protocol::{self, InitializeInfo, ScriptSource};

/// The time that a macro may run if the editor does not say otherwise.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// How long to wait for the rest of the output after the child has ended. A grandchild that
/// inherited the pipes can hold them open for much longer.
const OUTPUT_GRACE: Duration = Duration::from_millis(1000);

/// A language that runs on an interpreter the user installs (ADR-0025). To add one (the same
/// steps for PowerShell, Perl, Emacs Lisp and AppleScript):
///
/// 1. a variant here, with its extension in [`Language::FILE_EXTENSIONS`] (the file types of the dialogs follow), its name in
///    [`Language::display_name`], the usual interpreter in [`Language::default_interpreter`],
///    a way to ask for the real path in [`Language::real_interpreter_path`] and the start
///    arguments in [`start`]; the compiler points at the other `match`es;
/// 2. the boot script in `boot/` (`boot.*`), listed in `boot.rs`: the JSON-RPC lines of
///    docs/poc/json-rpc.md, `Editor` and `EditorError`, the line numbers of the user's file;
/// 3. the generated API (`api_gen.*`) in `codegen.rs`, from `catalog::entries()`;
/// 4. the extension in the texts that list them (`macros.ftl` of every language: the text of
///    [`StartError::UnknownLanguage`] and the ones beside it) and in the lists of `matsu-ui`
///    (`macros/mod.rs`, `lib.rs`, `exec_ext_macro.rs`);
/// 5. a sample in `samples/` and the tests in `tests.rs` (skipped when the interpreter is
///    missing), and the interpreter on the runners that have it: `MATSU_REQUIRE_INTERPRETERS`
///    makes a missing one on Linux x64 a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    JavaScript,
    /// `.ts`, run by Node.js 22.18 or later, which strips the types itself (ADR-0025). The boot
    /// and the generated API are the JavaScript ones; the types become white space, so the line
    /// numbers stay.
    TypeScript,
    Python,
    Ruby,
    Php,
    /// `.ps1`: PowerShell 7 (`pwsh`), or Windows PowerShell 5.1 where `pwsh` is not installed.
    /// The editor sends the text of the script in `initialize` (a file would meet the execution
    /// policy and the ANSI code page of 5.1), and the boot compiles it with
    /// `[scriptblock]::Create`, which the execution policy does not govern.
    PowerShell,
    /// `.pl`: Perl. The editor starts `perl -` and sends the boot program, the API and the
    /// `initialize` line (with the text of the script) on the standard input, so there is no
    /// file whose path a Windows perl would have to open with the ANSI code page.
    Perl,
    /// `.el`: Emacs Lisp, run by `emacs -Q --batch --load boot.el` (Emacs 30 or later, whose JSON
    /// functions are built in; 29 works if it was built with JSON support). The boot reads the
    /// script, which the editor sends in `initialize`, one top-level form at a time, so that an
    /// error says the line where its form began.
    EmacsLisp,
    /// `.applescript`: AppleScript, macOS only (`osascript`). The editor builds one script from the
    /// boot, the user's script and an `on run` ([`crate::applescript`]); the boot talks to the editor
    /// through AppleScriptObjC. On another OS the macro does not start, and says why.
    AppleScript,
    /// Run by the bundled script host (`matsu-script --engine <name>`), which sits next to the
    /// editor's executable.
    Bundled(Engine),
}

/// The engines of the bundled script host. A new engine adds a variant here, its names below
/// and its extension in [`Language::of_file`]; the rest of the code handles every engine alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Engine {
    Lua,
    QuickJs,
    Mruby,
    MicroPython,
}

impl Engine {
    /// The name that `matsu-script --engine` takes.
    pub fn name(self) -> &'static str {
        match self {
            Self::Lua => "lua",
            Self::QuickJs => "quickjs",
            Self::Mruby => "mruby",
            Self::MicroPython => "micropython",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Lua => "Lua (matsu-script)",
            Self::QuickJs => "QuickJS (matsu-script)",
            Self::Mruby => "mruby (matsu-script)",
            Self::MicroPython => "MicroPython (matsu-script)",
        }
    }
}

/// The file name of the bundled script host.
pub const SCRIPT_HOST: &str = if cfg!(windows) {
    "matsu-script.exe"
} else {
    "matsu-script"
};

impl Language {
    /// The extensions of the macro files, with the language that runs each: the one place that
    /// maps them. [`Language::of_file`] reads it, and so do the file types of the dialogs
    /// ([`Language::file_types`]). The order is that of the dialogs; the extensions of one
    /// language are next to each other.
    pub const FILE_EXTENSIONS: [(&'static str, Self); 14] = [
        ("mjs", Self::JavaScript),
        ("cjs", Self::JavaScript),
        ("ts", Self::TypeScript),
        ("py", Self::Python),
        ("rb", Self::Ruby),
        ("php", Self::Php),
        ("ps1", Self::PowerShell),
        ("pl", Self::Perl),
        ("el", Self::EmacsLisp),
        ("applescript", Self::AppleScript),
        ("lua", Self::Bundled(Engine::Lua)),
        ("js", Self::Bundled(Engine::QuickJs)),
        ("mruby", Self::Bundled(Engine::Mruby)),
        ("upy", Self::Bundled(Engine::MicroPython)),
    ];

    /// The language of a macro file, by its extension.
    pub fn of_file(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?;
        let lower = extension.to_ascii_lowercase();
        Self::FILE_EXTENSIONS
            .iter()
            .find(|(known, language)| {
                // Node.js strips types only from a file named `.ts` in lower case (`B.TS` is parsed
                // as JavaScript, even on a file system that ignores case), so no other spelling is
                // a TypeScript macro.
                *known == lower && (*language != Self::TypeScript || extension == "ts")
            })
            .map(|(_, language)| *language)
    }

    /// Whether this OS can run the language. AppleScript runs only on macOS.
    pub fn runs_here(self) -> bool {
        self != Self::AppleScript || cfg!(target_os = "macos")
    }

    /// The languages that this OS can run, each with its extensions (no dot), in the order of
    /// [`Language::FILE_EXTENSIONS`].
    pub fn file_types() -> Vec<(Self, Vec<&'static str>)> {
        let mut types: Vec<(Self, Vec<&'static str>)> = Vec::new();
        for (extension, language) in Self::FILE_EXTENSIONS {
            if !language.runs_here() {
                continue;
            }
            match types.iter_mut().find(|(known, _)| *known == language) {
                Some((_, extensions)) => extensions.push(extension),
                None => types.push((language, vec![extension])),
            }
        }
        types
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::JavaScript => "Node.js",
            Self::TypeScript => "Node.js (TypeScript)",
            Self::Python => "Python",
            Self::Ruby => "Ruby",
            Self::Php => "PHP",
            Self::PowerShell => "PowerShell",
            Self::Perl => "Perl",
            Self::EmacsLisp => "Emacs Lisp",
            Self::AppleScript => "AppleScript",
            Self::Bundled(engine) => engine.display_name(),
        }
    }

    /// The usual name of the interpreter on this OS, which the system finds on the `PATH`.
    pub fn default_interpreter(self) -> OsString {
        match self {
            // Next to the editor; if that fails, the system looks on the `PATH`.
            Self::Bundled(_) => std::env::current_exe()
                .ok()
                .map(|exe| exe.with_file_name(SCRIPT_HOST))
                .filter(|host| host.is_file())
                .map_or_else(|| SCRIPT_HOST.into(), PathBuf::into_os_string),
            Self::JavaScript | Self::TypeScript => "node".into(),
            Self::Python if cfg!(windows) => "python".into(),
            Self::Python => "python3".into(),
            Self::Ruby => "ruby".into(),
            Self::Php => "php".into(),
            Self::PowerShell => powershell_interpreter(),
            Self::Perl => "perl".into(),
            Self::EmacsLisp => "emacs".into(),
            Self::AppleScript => "osascript".into(),
        }
    }

    /// Asks the interpreter for the path of its real executable, once. On Windows the `python`
    /// of the Install Manager starts through a launcher process and costs about 100 ms at every
    /// start (docs/poc/json-rpc.md); the editor may call this once, keep the result and put it
    /// in `MacroConfig::interpreter`. Nothing calls it by default.
    pub fn real_interpreter_path(self, interpreter: &OsStr) -> io::Result<PathBuf> {
        let (flag, code) = match self {
            // The host is the executable itself; there is no launcher to see through.
            Self::Bundled(_) | Self::PowerShell | Self::EmacsLisp | Self::AppleScript => {
                return Ok(PathBuf::from(interpreter));
            }
            Self::JavaScript | Self::TypeScript => ("-p", "process.execPath"),
            Self::Python => ("-c", "import sys; print(sys.executable)"),
            // A version manager (asdf, rbenv) answers with a shim; this is the real one.
            Self::Ruby => ("-e", "require 'rbconfig'; puts RbConfig.ruby"),
            Self::Php => ("-r", "echo PHP_BINARY;"),
            // The interpreter, as Perl itself knows it.
            Self::Perl => ("-e", "print $^X"),
        };
        let output = Command::new(interpreter)
            .arg(flag)
            .arg(code)
            // A pipe gets the ANSI code page on Windows by default (the same as in `start`).
            .env("PYTHONUTF8", "1")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let line = protocol::trim_line_end(text.lines().next().unwrap_or_default());
        if !output.status.success() || line.is_empty() {
            return Err(io::Error::other(format!(
                "the interpreter did not tell its path ({})",
                output.status
            )));
        }
        Ok(PathBuf::from(line))
    }
}

/// Whether a Node.js version runs `.ts` files without a flag: 22.18.0 or later on the 22 line,
/// 23.6.0 or later on the 23 line, and every later line
/// (<https://nodejs.org/api/typescript.html>). The boot script (`boot/boot.cjs`) makes the same
/// check when a `.ts` macro starts, and says so in words if the Node.js is too old.
pub fn node_strips_types(version: (u32, u32, u32)) -> bool {
    version >= (22, 18, 0) && !(version.0 == 23 && version < (23, 6, 0))
}

/// The version in the output of `node --version` (`v22.23.3`). `None` for anything else: Deno
/// and Bun answer in other words, and the user may point the macro at one of them.
pub fn parse_node_version(output: &str) -> Option<(u32, u32, u32)> {
    let mut parts = output.trim().strip_prefix('v')?.split('.');
    let mut next = || parts.next()?.parse().ok();
    Some((next()?, next()?, next()?))
}

/// `pwsh` (PowerShell 7), or on Windows, where Windows PowerShell 5.1 is part of the system,
/// `powershell` when `pwsh` is not installed. A user who wants the other one points the macro
/// at it with `MacroConfig::interpreter`.
fn powershell_interpreter() -> OsString {
    if cfg!(windows) && !on_path("pwsh.exe") {
        "powershell".into()
    } else {
        "pwsh".into()
    }
}

/// Whether a file of this name is in one of the directories of the `PATH`.
fn on_path(file: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(file).is_file()))
}

/// What the PowerShell macros start with. `-Command` runs the text as it is; a script file would
/// be held back by the execution policy (Restricted is the default of Windows clients), and
/// text that is compiled to a script block is not. The boot files are read from the folder that
/// the editor made (`MATSU_BOOT_DIR`), so no path is quoted into this text.
const POWERSHELL_BOOTSTRAP: &str = "$d = $env:MATSU_BOOT_DIR; \
    . ([scriptblock]::Create([IO.File]::ReadAllText([IO.Path]::Combine($d, 'boot.ps1'), [Text.Encoding]::UTF8)))";

/// What the editor tells the host about one run. `for_script` fills in the defaults; the
/// editor then changes the fields it has settings for.
pub struct MacroConfig {
    pub script: PathBuf,
    pub language: Language,
    /// The interpreter to start: a name found on the `PATH`, or a path.
    pub interpreter: OsString,
    /// The longest time that the macro may run.
    pub timeout: Duration,
    /// The directory in which the boot files get their own folder. `None` is the user's
    /// temporary directory.
    pub temp_dir: Option<PathBuf>,
    /// The path of the document for `initialize`, `None` when it is not a file.
    pub document_path: Option<String>,
    /// Set for a plugin host (ADR-0026): the process waits for `plugin/invoke` calls instead of
    /// running a script, and `script` is only its place in the error messages.
    pub plugin: Option<crate::protocol::PluginIdentity>,
    /// The `PATH` for the interpreter (and what it starts), `None` for the one of this process.
    /// The editor gives the `PATH` of the login shell here on macOS (`matsu_platform::login_path`).
    pub path: Option<OsString>,
}

/// A plugin host lives as long as the plugin is used; the time limits are the invokes' (see
/// [`crate::plugin_host`]). This is the time after which the process is stopped anyway.
pub const PLUGIN_LIFETIME: Duration = Duration::from_secs(60 * 60 * 24 * 365);

impl MacroConfig {
    /// The configuration of a host for the plugin `plugin`, run by `language`. Every language serves
    /// plugins (ADR-0026).
    pub fn for_plugin(
        plugin: crate::protocol::PluginIdentity,
        language: Language,
        document_path: Option<String>,
    ) -> Self {
        Self {
            script: PathBuf::from(&plugin.dir),
            language,
            interpreter: language.default_interpreter(),
            timeout: PLUGIN_LIFETIME,
            temp_dir: None,
            document_path,
            plugin: Some(plugin),
            path: None,
        }
    }

    /// A configuration from the file's extension: the usual interpreter and the default timeout.
    pub fn for_script(script: &Path, document_path: Option<String>) -> Result<Self, StartError> {
        let language = Language::of_file(script).ok_or_else(|| StartError::UnknownLanguage {
            script: script.to_path_buf(),
        })?;
        Ok(Self {
            script: script.to_path_buf(),
            language,
            interpreter: language.default_interpreter(),
            timeout: DEFAULT_TIMEOUT,
            temp_dir: None,
            document_path,
            plugin: None,
            path: None,
        })
    }
}

#[derive(Debug)]
pub enum StartError {
    UnknownLanguage {
        script: PathBuf,
    },
    Boot(std::io::Error),
    /// The language runs only on some operating systems, and this is not one of them.
    NotSupportedHere {
        language: Language,
    },
    /// The script could not be read (the bundled host gets its text from the editor).
    ReadScript {
        script: PathBuf,
        source: std::io::Error,
    },
    Spawn {
        language: Language,
        interpreter: OsString,
        source: std::io::Error,
    },
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownLanguage { script } => f.write_str(&tr!(
                "macro-unknown-script-extension",
                path = script.display().to_string(),
            )),
            Self::NotSupportedHere { language } => f.write_str(&tr!(
                "macro-only-on-macos",
                language = language.display_name(),
            )),
            Self::Boot(err) => f.write_str(&tr!("macro-cannot-prepare", reason = err.to_string())),
            Self::ReadScript { script, source } => f.write_str(&cannot_read(script, source)),
            Self::Spawn {
                language,
                interpreter,
                source,
            } => f.write_str(&tr!(
                "macro-cannot-start",
                language = language.display_name(),
                program = interpreter.to_string_lossy().into_owned(),
                reason = source.to_string(),
            )),
        }
    }
}

/// The file of a macro or of a plugin could not be read.
pub(crate) fn cannot_read(path: &Path, source: &std::io::Error) -> String {
    tr!(
        "macro-cannot-read",
        path = path.display().to_string(),
        reason = source.to_string(),
    )
}

impl std::error::Error for StartError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    /// The macro ended by itself (with any exit code).
    Exited,
    TimedOut,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub reason: EndReason,
    /// `None` when the process was killed by a signal.
    pub exit_code: Option<i32>,
    /// The exit status in words, such as "exit status: 1".
    pub status: String,
}

#[derive(Debug)]
pub enum HostEvent {
    /// A line of user output, without its line break. Output without a line break is held
    /// until its line ends or the macro exits.
    Output { stream: Stream, text: String },
    /// A JSON-RPC message from the macro (the text after the RS).
    Message(String),
    /// The last event.
    Finished(Finished),
}

/// The time that the macro has spent waiting for the window (a dialog, `Sleep`), which does not
/// count against its timeout.
#[derive(Debug, Default)]
struct Waiting {
    /// How many calls are being waited for now.
    holds: usize,
    /// When the oldest wait began.
    since: Option<Instant>,
    /// The time of the waits that are over.
    spent: Duration,
}

/// A running macro: answer requests with `send` and stop it with `cancel`.
pub struct Session {
    pid: u32,
    /// The process, shared with the supervisor thread, so that it can be killed on the spot.
    child: Arc<Mutex<Child>>,
    writer: mpsc::Sender<String>,
    cancel: Arc<AtomicBool>,
    waiting: Arc<Mutex<Waiting>>,
}

impl Session {
    /// The id of the operating system's process of the macro.
    pub fn process_id(&self) -> u32 {
        self.pid
    }

    /// The window starts to wait for the user on behalf of the macro (a dialog is open): the
    /// timeout stops running until the matching [`release`](Self::release). A macro that is
    /// stopped by the timeout while the user reads its message box would be a bug.
    pub fn hold(&self) {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.holds += 1;
        waiting.since.get_or_insert_with(Instant::now);
    }

    /// Ends one [`hold`](Self::hold). The time of the wait is added to the time the macro may
    /// run.
    pub fn release(&self) {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.holds = waiting.holds.saturating_sub(1);
        if waiting.holds == 0
            && let Some(since) = waiting.since.take()
        {
            waiting.spent += since.elapsed();
        }
    }

    /// Whether the window is waiting on behalf of the macro now (the timeout is not running).
    pub fn is_held(&self) -> bool {
        self.waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .holds
            > 0
    }

    /// Queues a line for the macro's standard input. It does not block.
    pub fn send(&self, line: String) {
        let _ = self.writer.send(line);
    }

    /// Kills the macro. `Finished` follows with `EndReason::Cancelled`.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.kill_now();
    }

    /// Kills the process before returning. The supervisor thread would do it within 10 ms, but a
    /// caller that ends right after (a test, the editor quitting) must not leave a handler that
    /// loops behind: nothing else stops it, as it does not read its input.
    fn kill_now(&self) {
        let mut child = self.child.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = child.kill();
    }
}

impl Drop for Session {
    /// A macro whose owner has gone (the window closed, for one) is stopped.
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.kill_now();
    }
}

pub type Sink = Arc<dyn Fn(HostEvent) + Send + Sync>;

/// Starts the macro. The events go to `sink` from other threads, in order, ending with
/// `Finished`.
pub fn start(config: &MacroConfig, sink: Sink) -> Result<Session, StartError> {
    if config.language == Language::AppleScript && !cfg!(target_os = "macos") {
        return Err(StartError::NotSupportedHere {
            language: config.language,
        });
    }
    // AppleScript: the user's script goes into the program that osascript runs, so it is not sent in
    // `initialize`.
    // A plugin host has no script of its own: its program serves the calls ([`applescript::Program::plugin`]).
    let program = if config.language == Language::AppleScript {
        if config.plugin.is_some() {
            Some(applescript::Program::plugin())
        } else {
            let user = read_script(&config.script)?;
            Some(applescript::Program::build(&user.source, &user.name))
        }
    } else {
        None
    };
    let script = match config.language {
        // A plugin host brings no script: the handlers come with each call.
        Language::Bundled(_) | Language::PowerShell | Language::Perl | Language::EmacsLisp
            if config.plugin.is_some() =>
        {
            None
        }
        Language::Bundled(_) | Language::PowerShell | Language::Perl | Language::EmacsLisp => {
            Some(read_script(&config.script)?)
        }
        Language::AppleScript => None,
        Language::JavaScript
        | Language::TypeScript
        | Language::Python
        | Language::Ruby
        | Language::Php => None,
    };
    // The bundled host needs no boot files, and Perl gets its program on the standard input.
    let boot_dir = if matches!(config.language, Language::Bundled(_) | Language::Perl) {
        None
    } else {
        Some(boot::write_boot_files(config.temp_dir.as_deref()).map_err(StartError::Boot)?)
    };
    if let (Some(dir), Some(program)) = (&boot_dir, &program) {
        std::fs::write(dir.path().join(boot::AS_PROGRAM), &program.text)
            .map_err(StartError::Boot)?;
    }
    let boot_files = |name: &str| {
        boot_dir
            .as_ref()
            .map(|dir| dir.path().join(name))
            .unwrap_or_default()
    };
    let mut command = Command::new(&config.interpreter);
    match config.language {
        Language::Bundled(engine) => {
            // The text goes in `initialize`, so there is no path to open.
            command.arg("--engine").arg(engine.name());
        }
        Language::JavaScript | Language::TypeScript => {
            command.arg("--require").arg(boot_files(boot::JS_BOOT));
            if config.plugin.is_some() {
                // A plugin host has no main script: the boot serves the calls itself, and
                // `-e` only gives Node.js something to run after the boot is loaded.
                command.args(["-e", "0"]);
            } else {
                command.arg(&config.script);
            }
        }
        Language::Python => {
            // -u: no buffering, so the user's output and the requests stay in order.
            command.arg("-u").arg(boot_files(boot::PY_BOOT));
            // A plugin host brings no script (`initialize` says it is a plugin).
            if config.plugin.is_none() {
                command.arg(&config.script);
            }
        }
        Language::Ruby => {
            // -E UTF-8: the user's strings and files are UTF-8 whatever the OS locale is.
            command
                .arg("-E")
                .arg("UTF-8")
                .arg(boot_files(boot::RB_BOOT));
            // A plugin host brings no script (`initialize` says it is a plugin).
            if config.plugin.is_none() {
                command.arg(&config.script);
            }
        }
        Language::PowerShell => {
            // The text of the script goes in `initialize`, so there is no path to open. No
            // profile and no prompt: the user's profile would change the output and may wait
            // for input.
            command
                .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"])
                .arg(POWERSHELL_BOOTSTRAP)
                .env(
                    "MATSU_BOOT_DIR",
                    boot_dir
                        .as_ref()
                        .map(|dir| dir.path())
                        .unwrap_or(Path::new("")),
                );
        }
        Language::EmacsLisp => {
            // -Q: neither the user's init file nor the site's. The boot is the only thing that
            // runs; it ends the process itself.
            command
                .args(["-Q", "--batch", "--load"])
                .arg(boot_files(boot::EL_BOOT));
        }
        Language::AppleScript => {
            // One script file; the stdin and stdout are the conversation. A plugin host reads the
            // boot text again for each handler (`boot::AS_BOOT`), from this folder.
            command.arg(boot_files(boot::AS_PROGRAM)).env(
                "MATSU_BOOT_DIR",
                boot_dir
                    .as_ref()
                    .map(|dir| dir.path())
                    .unwrap_or(Path::new("")),
            );
        }
        Language::Perl => {
            // The program comes from the standard input (`-`); the rest of the input, after its
            // `__END__`, is the conversation. No PERL5OPT: it can switch modules and options on.
            command.arg("-").env_remove("PERL5OPT");
        }
        Language::Php => {
            // The errors go to the standard error (the output panel shows them as the macro's
            // output, with the line number), once, and as plain text.
            command
                .args([
                    "-d",
                    "display_errors=stderr",
                    "-d",
                    "log_errors=0",
                    "-d",
                    "html_errors=0",
                    "-d",
                    "error_reporting=E_ALL",
                    "-d",
                    "output_buffering=0",
                ])
                .arg(boot_files(boot::PHP_BOOT));
            // A plugin host brings no script (`initialize` says it is a plugin).
            if config.plugin.is_none() {
                command.arg(&config.script);
            }
        }
    }
    if let Some(path) = &config.path {
        command.env("PATH", path);
    }
    command
        // Python writes to a pipe in the ANSI code page of Windows by default.
        .env("PYTHONUTF8", "1")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: no console window for the interpreter.
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().map_err(|source| StartError::Spawn {
        language: config.language,
        interpreter: config.interpreter.clone(),
        source,
    })?;
    let pid = child.id();
    let stdin = child.stdin.take().expect("stdin is piped");
    let stdout = child.stdout.take().expect("stdout is piped");
    let stderr = child.stderr.take().expect("stderr is piped");

    // The writer: the lines go out in order, and a macro that does not read never blocks the
    // caller. When the child is gone the writes fail and the rest is dropped.
    let (writer, lines) = mpsc::channel::<String>();
    if config.language == Language::Perl {
        // The program, up to its `__END__`; what follows is read by the program as data.
        writer
            .send(boot::PERL_PROGRAM.to_owned())
            .expect("the receiver is alive");
    }
    writer
        .send(protocol::initialize_message(&InitializeInfo {
            editor_name: "MATSU Editor".into(),
            editor_version: env!("CARGO_PKG_VERSION").into(),
            process_id: std::process::id(),
            document_path: config.document_path.clone(),
            script,
            plugin: config.plugin.clone(),
        }))
        .expect("the receiver is alive");
    thread::spawn(move || {
        let mut stdin = stdin;
        for line in lines {
            // Only LF ends a line (Emacs on Linux reads a CR as a line end too).
            if stdin
                .write_all(line.as_bytes())
                .and_then(|()| stdin.write_all(b"\n"))
                .and_then(|()| stdin.flush())
                .is_err()
            {
                break;
            }
        }
        // Dropping stdin closes it: the macro sees EOF.
    });

    // `Finished` must be the last event. A grandchild that inherited the pipes can keep a reader
    // running after the grace period, so the readers send through a gate that the supervisor
    // closes (while it sends `Finished`) and that drops what comes later.
    let ended = Arc::new(Mutex::new(false));
    let gated: Sink = {
        let sink = sink.clone();
        let ended = ended.clone();
        Arc::new(move |event| {
            let ended = ended.lock().unwrap_or_else(PoisonError::into_inner);
            if !*ended {
                sink(event);
            }
        })
    };

    let is_applescript = config.language == Language::AppleScript;
    let (done_tx, done_rx) = mpsc::channel::<()>();
    {
        let sink = gated.clone();
        let done = done_tx.clone();
        thread::spawn(move || {
            forward_stdout(stdout, is_applescript, &*sink);
            let _ = done.send(());
        });
    }
    {
        let sink = gated;
        thread::spawn(move || {
            read_lines(stderr, |line| {
                sink(HostEvent::Output {
                    stream: Stream::Stderr,
                    text: match &program {
                        Some(program) => program.translate_error(line),
                        None => line.to_string(),
                    },
                });
            });
            let _ = done_tx.send(());
        });
    }

    let child = Arc::new(Mutex::new(child));
    let supervised = child.clone();
    let cancel = Arc::new(AtomicBool::new(false));
    let supervisor_cancel = cancel.clone();
    let deadline = Instant::now() + config.timeout;
    let waiting = Arc::new(Mutex::new(Waiting::default()));
    let supervisor_waiting = waiting.clone();
    thread::spawn(move || {
        // The boot files live as long as the child.
        let mut boot_dir = boot_dir;
        let mut reason = EndReason::Exited;
        let status = loop {
            let polled = supervised
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .try_wait();
            match polled {
                Ok(Some(status)) => {
                    // Killed by `cancel` or by the drop of the session, before the loop saw the flag.
                    if supervisor_cancel.load(Ordering::SeqCst) {
                        reason = EndReason::Cancelled;
                    }
                    break Some(status);
                }
                Ok(None) => {}
                Err(_) => break None,
            }
            if supervisor_cancel.load(Ordering::SeqCst) {
                reason = EndReason::Cancelled;
            } else {
                // The time spent waiting for the window does not count.
                let waiting = supervisor_waiting
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                if waiting.holds == 0 && Instant::now() >= deadline + waiting.spent {
                    reason = EndReason::TimedOut;
                }
            }
            if reason != EndReason::Exited {
                let mut child = supervised.lock().unwrap_or_else(PoisonError::into_inner);
                let _ = child.kill();
                break child.wait().ok();
            }
            thread::sleep(Duration::from_millis(10));
        };
        // The readers end when the pipes close. Wait for the rest of the output, but not
        // forever.
        let grace_end = Instant::now() + OUTPUT_GRACE;
        for _ in 0..2 {
            let left = grace_end.saturating_duration_since(Instant::now());
            let _ = done_rx.recv_timeout(left);
        }
        // The folder goes before the end is reported. The caller may exit the process as soon as
        // it has seen `Finished`, which would cut the removal short and leave the folder.
        // A folder that cannot be removed is tried once more when this thread drops it.
        if let Some(dir) = &mut boot_dir {
            let _ = dir.remove();
        }
        let mut ended = ended.lock().unwrap_or_else(PoisonError::into_inner);
        *ended = true;
        sink(HostEvent::Finished(Finished {
            reason,
            exit_code: status.and_then(|s| s.code()),
            status: status.map_or_else(|| "unknown".into(), |s| s.to_string()),
        }));
    });

    Ok(Session {
        pid,
        child,
        writer,
        cancel,
        waiting,
    })
}

/// Reads the script for a host that gets its text in `initialize`. It must be UTF-8; a BOM is
/// dropped.
fn read_script(path: &Path) -> Result<ScriptSource, StartError> {
    let fail = |source| StartError::ReadScript {
        script: path.to_path_buf(),
        source,
    };
    let bytes = std::fs::read(path).map_err(fail)?;
    let source = String::from_utf8(bytes)
        .map_err(|e| fail(io::Error::new(io::ErrorKind::InvalidData, e)))?;
    Ok(ScriptSource {
        name: path.display().to_string(),
        source: source
            .strip_prefix('\u{feff}')
            .unwrap_or(&source)
            .to_string(),
    })
}

/// Forwards the macro's standard output as events. The user's text and the protocol messages
/// share this stream, and a macro that wrote text without a line break just before a call to the
/// editor leaves `text<RS>{json}` on the pipe. That text is held and joined with the rest of its
/// line, so the user's line stays whole across the call; it is flushed as a line of its own before
/// a message that ends a call (a response, which has no `method`) and at the end of the stream.
fn forward_stdout(
    stream: impl std::io::Read,
    is_applescript: bool,
    sink: &(dyn Fn(HostEvent) + Send + Sync),
) {
    let mut held = String::new();
    let output = |text: String| {
        sink(HostEvent::Output {
            stream: Stream::Stdout,
            text,
        });
    };
    read_lines(stream, |line| {
        let split = protocol::split_output_line(line);
        let Some(message) = split.message else {
            // osascript prints the value that the program returns: not the macro's output. It
            // ends the held line (if any), and is dropped.
            if is_applescript && line == applescript::END_MARK {
                if !held.is_empty() {
                    output(std::mem::take(&mut held));
                }
                return;
            }
            // A plain line (also the empty one of `print()`) ends the held line.
            held.push_str(split.user.unwrap_or_default());
            output(std::mem::take(&mut held));
            return;
        };
        held.push_str(split.user.unwrap_or_default());
        if !held.is_empty() && !has_method(message) {
            output(std::mem::take(&mut held));
        }
        sink(HostEvent::Message(message.to_string()));
    });
    if !held.is_empty() {
        output(held);
    }
}

/// Whether a JSON-RPC message has a `method`: a request or notification to the editor. One
/// without it (a response) ends a call. A message that does not parse counts as a request,
/// which the host rejects.
fn has_method(message: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(message)
        .map_or(true, |value| value.get("method").is_some())
}

/// Reads lines until the end of the stream. The bytes are read as UTF-8, and anything that is
/// not (a console code page, for example) becomes U+FFFD. A line's CR LF or LF is dropped.
fn read_lines(stream: impl std::io::Read, mut on_line: impl FnMut(&str)) {
    let mut reader = BufReader::new(stream);
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&buffer);
                on_line(protocol::trim_line_end(&text));
            }
        }
    }
}

/// What a finished macro left behind.
#[derive(Debug)]
pub struct Report {
    pub output: Vec<(Stream, String)>,
    pub finished: Finished,
}

impl Report {
    /// The lines of one stream.
    pub fn lines(&self, stream: Stream) -> Vec<&str> {
        self.output
            .iter()
            .filter(|(s, _)| *s == stream)
            .map(|(_, text)| text.as_str())
            .collect()
    }
}

/// Runs a macro and waits for it, answering each request with `handler` (which returns the
/// response line, or `None` for a notification). This blocks the calling thread: the editor
/// uses `start` instead. The tests and the command line mode use this.
pub fn run_blocking(
    config: &MacroConfig,
    mut handler: impl FnMut(&str) -> Option<String>,
) -> Result<Report, StartError> {
    let (tx, rx) = mpsc::channel();
    let sink: Sink = Arc::new(move |event| {
        let _ = tx.send(event);
    });
    let session = start(config, sink)?;
    let mut output = Vec::new();
    for event in rx {
        match event {
            HostEvent::Output { stream, text } => output.push((stream, text)),
            HostEvent::Message(text) => {
                if let Some(response) = handler(&text) {
                    session.send(response);
                }
            }
            HostEvent::Finished(finished) => return Ok(Report { output, finished }),
        }
    }
    unreachable!("the supervisor always sends Finished")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_for_the_host_is_read_as_utf8_without_its_bom() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("あ.lua");
        std::fs::write(&path, "\u{feff}print('日本語')").unwrap();
        let script = read_script(&path).unwrap();
        assert_eq!(script.source, "print('日本語')");
        assert_eq!(script.name, path.display().to_string());

        std::fs::write(&path, b"print('\x82\xa0')").unwrap(); // Shift_JIS
        assert!(matches!(
            read_script(&path),
            Err(StartError::ReadScript { .. })
        ));
        assert!(read_script(&dir.path().join("none.lua")).is_err());
    }

    #[test]
    fn language_by_extension() {
        assert_eq!(
            Language::of_file(Path::new("a.cjs")),
            Some(Language::JavaScript)
        );
        assert_eq!(
            Language::of_file(Path::new("a.js")),
            Some(Language::Bundled(Engine::QuickJs))
        );
        assert_eq!(Language::of_file(Path::new("a.PY")), Some(Language::Python));
        assert_eq!(
            Language::of_file(Path::new("a.mjs")),
            Some(Language::JavaScript)
        );
        assert_eq!(Language::of_file(Path::new("a.rb")), Some(Language::Ruby));
        assert_eq!(Language::of_file(Path::new("a.PHP")), Some(Language::Php));
        assert_eq!(
            Language::of_file(Path::new("a.Lua")),
            Some(Language::Bundled(Engine::Lua))
        );
        assert_eq!(
            Language::of_file(Path::new("a.UPY")),
            Some(Language::Bundled(Engine::MicroPython))
        );
        assert_eq!(Language::of_file(Path::new("a.txt")), None);
        assert_eq!(Language::of_file(Path::new("noext")), None);
    }

    #[test]
    fn the_table_of_extensions_has_each_extension_once_in_lower_case() {
        let mut seen = std::collections::HashSet::new();
        for (extension, _) in Language::FILE_EXTENSIONS {
            assert_eq!(extension, extension.to_ascii_lowercase());
            assert!(seen.insert(extension), "{extension} twice");
        }
    }

    #[test]
    fn the_messages_about_an_unknown_extension_list_every_extension_in_every_language() {
        for language in matsu_i18n::Language::ALL {
            let macros = tr!("macro-unknown-extension", path = ""; language);
            let scripts = tr!("macro-unknown-script-extension", path = ""; language);
            let handlers = tr!("plugin-unknown-handler", handler = ""; language);
            for (text, others) in [
                (macros, &["mac"][..]),
                (scripts, &[][..]),
                (handlers, &[][..]),
            ] {
                let mut listed: Vec<&str> = text
                    .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.'))
                    .filter_map(|word| word.strip_prefix('.'))
                    // The end of a sentence is a dot alone.
                    .filter(|extension| !extension.is_empty())
                    .collect();
                let mut known: Vec<&str> = Language::FILE_EXTENSIONS
                    .iter()
                    .map(|(extension, _)| *extension)
                    .chain(others.iter().copied())
                    .collect();
                listed.sort_unstable();
                known.sort_unstable();
                assert_eq!(listed, known, "{language:?}: {text}");
            }
        }
    }

    #[test]
    fn file_types_group_the_extensions_by_language_and_leave_out_what_this_os_cannot_run() {
        let types = Language::file_types();
        let java_script = types.iter().find(|(l, _)| *l == Language::JavaScript);
        assert_eq!(java_script.unwrap().1, ["mjs", "cjs"]);
        let python = types.iter().find(|(l, _)| *l == Language::Python);
        assert_eq!(python.unwrap().1, ["py"]);
        let has_apple_script = types.iter().any(|(l, _)| *l == Language::AppleScript);
        assert_eq!(has_apple_script, cfg!(target_os = "macos"));
        let listed: usize = types.iter().map(|(_, extensions)| extensions.len()).sum();
        let runnable = Language::FILE_EXTENSIONS
            .iter()
            .filter(|(_, language)| language.runs_here())
            .count();
        assert_eq!(listed, runnable);
    }

    /// What `forward_stdout` makes of a piece of standard output: `O:` for output, `M:` for a message.
    fn forwarded(input: &str, is_applescript: bool) -> Vec<String> {
        let events = Mutex::new(Vec::new());
        forward_stdout(input.as_bytes(), is_applescript, &|event| match event {
            HostEvent::Output { stream, text } => {
                assert_eq!(stream, Stream::Stdout);
                events.lock().unwrap().push(format!("O:{text}"));
            }
            HostEvent::Message(text) => events.lock().unwrap().push(format!("M:{text}")),
            HostEvent::Finished(_) => unreachable!(),
        });
        events.into_inner().unwrap()
    }

    const REQUEST: &str = r#"{"jsonrpc":"2.0","id":1,"method":"Editor.X","params":[]}"#;
    const NOTE: &str = r#"{"jsonrpc":"2.0","method":"Editor.Y","params":[]}"#;
    const RESPONSE: &str = r#"{"jsonrpc":"2.0","id":7,"result":null}"#;

    #[test]
    fn a_line_is_joined_across_an_editor_call() {
        let input = format!("a\u{1e}{REQUEST}\nb\n");
        assert_eq!(
            forwarded(&input, false),
            [format!("M:{REQUEST}"), "O:ab".to_string()]
        );
        // A notification holds the text as a request does.
        let input = format!("a\u{1e}{NOTE}\nb\n");
        assert_eq!(
            forwarded(&input, false),
            [format!("M:{NOTE}"), "O:ab".to_string()]
        );
    }

    #[test]
    fn two_calls_in_a_row_keep_one_line() {
        let input = format!("a\u{1e}{REQUEST}\nb\u{1e}{REQUEST}\nc\n");
        assert_eq!(
            forwarded(&input, false),
            [
                format!("M:{REQUEST}"),
                format!("M:{REQUEST}"),
                "O:abc".to_string()
            ]
        );
        // A message with no text before it neither flushes nor breaks the line.
        let input = format!("a\u{1e}{REQUEST}\n\u{1e}{REQUEST}\nb\n");
        assert_eq!(
            forwarded(&input, false),
            [
                format!("M:{REQUEST}"),
                format!("M:{REQUEST}"),
                "O:ab".to_string()
            ]
        );
    }

    #[test]
    fn a_response_ends_the_held_line_before_it() {
        let input = format!("a\u{1e}{RESPONSE}\nb\n");
        assert_eq!(
            forwarded(&input, false),
            [
                "O:a".to_string(),
                format!("M:{RESPONSE}"),
                "O:b".to_string()
            ]
        );
        // Text held from an earlier call comes out with the text before the response.
        let input = format!("a\u{1e}{REQUEST}\nb\u{1e}{RESPONSE}\n");
        assert_eq!(
            forwarded(&input, false),
            [
                format!("M:{REQUEST}"),
                "O:ab".to_string(),
                format!("M:{RESPONSE}")
            ]
        );
        // A response with nothing held changes nothing.
        let input = format!("\u{1e}{RESPONSE}\n");
        assert_eq!(forwarded(&input, false), [format!("M:{RESPONSE}")]);
    }

    #[test]
    fn held_text_comes_out_at_the_end_of_the_stream() {
        let input = format!("a\u{1e}{REQUEST}\ntail");
        assert_eq!(
            forwarded(&input, false),
            [format!("M:{REQUEST}"), "O:atail".to_string()]
        );
        let input = format!("a\u{1e}{REQUEST}\n");
        assert_eq!(
            forwarded(&input, false),
            [format!("M:{REQUEST}"), "O:a".to_string()]
        );
    }

    #[test]
    fn lines_without_a_message_are_unchanged() {
        assert_eq!(
            forwarded("a\n\nb\r\nlast", false),
            ["O:a", "O:", "O:b", "O:last"]
        );
        assert!(forwarded("", false).is_empty());
        // The empty line of `print()` ends a held line and is not lost.
        let input = format!("a\u{1e}{REQUEST}\n\n");
        assert_eq!(
            forwarded(&input, false),
            [format!("M:{REQUEST}"), "O:a".to_string()]
        );
    }

    #[test]
    fn a_message_that_does_not_parse_holds_the_text() {
        let input = "a\u{1e}{oops\nb\n";
        assert_eq!(forwarded(input, false), ["M:{oops", "O:ab"]);
    }

    #[test]
    fn the_applescript_end_mark_is_not_output() {
        let input = format!("{}\n", applescript::END_MARK);
        assert!(forwarded(&input, true).is_empty());
        assert_eq!(forwarded(&input, false).len(), 1);
        // Text held across a call comes out as its own line; the mark is still dropped.
        let input = format!("a\u{1e}{REQUEST}\n{}\n", applescript::END_MARK);
        assert_eq!(
            forwarded(&input, true),
            [format!("M:{REQUEST}"), "O:a".to_string()]
        );
    }
}
