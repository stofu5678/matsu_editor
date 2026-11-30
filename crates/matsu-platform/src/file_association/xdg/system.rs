//! The association on Linux (and the other systems that follow the freedesktop.org
//! specifications), for the user only: the state is read from, and the changes are written to,
//! the user's `mimeapps.list`, and for an extension without a MIME type the user's own
//! shared-mime-info XML. Nothing outside the user's folders is written.
//!
//! The state shown comes only from MATSU's own file (`$XDG_CONFIG_HOME/mimeapps.list`: is MATSU
//! the default there), the `.desktop` file of MATSU (installed, and not `Hidden`) and the types of
//! MATSU's own (active). MATSU does not work out the answer of the whole lookup order of the
//! specification (the files of the desktop, of `$XDG_CONFIG_DIRS`, of the system): that is the
//! desktop's job, and copying it was the source of one finding after the other. After a write the
//! desktop is asked (`xdg-mime query default`, [`Tools::query_default`]); an answer that is not
//! MATSU is handed back ([`Applied`]) so that the user is told that another setting wins.
//!
//! * Making MATSU the default for a type of the list: for each extension of the type that has a
//!   MIME type ([`mimes_of_in`]), `[Default Applications]` of `$XDG_CONFIG_HOME/mimeapps.list` gets
//!   `<mime>=<desktop id>;<what was there>`: MATSU goes first, the other applications stay behind it
//!   as fall backs, so turning it off gives the old list back. The default must be associated with
//!   the type: the `.desktop` file says so in `MimeType=` (the package names the standard types
//!   of the default type list, and no other); for a MIME type it does not name,
//!   `[Added Associations]` gets the entry. A `[Removed Associations]` entry that names MATSU for
//!   the type is taken out.
//! * An extension that nobody has a MIME type for (`Mime::Own`; a user's extension is looked up in
//!   the installed databases first, `MimeDb`): the type is written to
//!   `$XDG_DATA_HOME/mime/packages/<USER_XML>` and `update-mime-database $XDG_DATA_HOME/mime`
//!   makes it known. The package installs no type of MATSU's own: such a type, advertised in the
//!   `.desktop` file, would make MATSU the default for the files of the type without a click, and
//!   a package must not change what the user's files open with (ADR-0032 decision 3). Where the
//!   program is missing the XML is written but the type is not active; [`state`] says so
//!   (`TypeState::inactive`) and does not show the type as on, so that the next click retries.
//! * Turning it off removes the desktop id from the lists it is in (and a line that becomes empty),
//!   the entry of `[Added Associations]` only for a type that the `.desktop` file does not name
//!   (MATSU added it), and MATSU's types from the user XML (the file stays, with no type in it: it
//!   may be a link of a dotfiles manager, and a link is never removed). Any line that names another
//!   application stays as it is.
//!
//! The file is edited in place of `xdg-mime default`: that needs `xdg-utils`, may ask the desktop
//! environment for approval, and on GNOME and KDE writes the same file; the file needs nothing
//! installed and is written the way the specification asks (the user's own `mimeapps.list` is the
//! place for the settings of a program, `mime-apps/latest/file.html`).
//!
//! What the file writing does like the saving of a document (`matsu-core`, `file/save.rs`): the
//! content goes to a temporary file in the same folder, is flushed to the disk (`sync_all`), the
//! file gets the permissions, and the owner and group where the OS lets us, of the old file, and
//! the rename replaces it; a symbolic link (a dotfiles manager) is followed, so the link stays.
//! A file that was changed by another program while we edited is read again and edited again.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use super::super::{Applied, Change, TypeState};
use super::mime_map::{Mime, MimeDb, mimes_of_in, own_type_by_name, own_type_names, packages_xml};
use super::mimeapps::{Edit, Section, edit, ids};

/// The ID of the `.desktop` file: its file name (`packaging/linux/`).
pub(crate) const DESKTOP_ID: &str = crate::file_association::LINUX_DESKTOP_ID;
/// The user's XML of the types: `$XDG_DATA_HOME/mime/packages/<this>`. Not the name of the
/// package's XML, so that the two never replace each other.
pub(crate) const USER_XML: &str = "io.github.stofu5678.matsu-editor-user.xml";

/// The folders of the user and the system, as the XDG Base Directory specification has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Dirs {
    /// `$XDG_CONFIG_HOME` (`~/.config`).
    pub(crate) config_home: PathBuf,
    /// `$XDG_DATA_HOME` (`~/.local/share`).
    pub(crate) data_home: PathBuf,
    /// `$XDG_DATA_DIRS` (`/usr/local/share:/usr/share`).
    pub(crate) data_dirs: Vec<PathBuf>,
}

impl Dirs {
    /// From the environment variables, read through `get`. A variable that is empty or not an
    /// absolute path counts as not set (the specification says so).
    pub(crate) fn from_lookup(get: impl Fn(&str) -> Option<OsString>) -> io::Result<Self> {
        let absolute = |name: &str| {
            get(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        let home = || {
            absolute("HOME").ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "HOME is not set, and XDG_CONFIG_HOME or XDG_DATA_HOME is missing",
                )
            })
        };
        let config_home = match absolute("XDG_CONFIG_HOME") {
            Some(path) => path,
            None => home()?.join(".config"),
        };
        let data_home = match absolute("XDG_DATA_HOME") {
            Some(path) => path,
            None => home()?.join(".local/share"),
        };
        let data_dirs = get("XDG_DATA_DIRS")
            .map(|v| {
                std::env::split_paths(&v)
                    .filter(|path| path.is_absolute())
                    .collect::<Vec<_>>()
            })
            .filter(|dirs| !dirs.is_empty())
            .unwrap_or_else(|| vec!["/usr/local/share".into(), "/usr/share".into()]);
        Ok(Self {
            config_home,
            data_home,
            data_dirs,
        })
    }

    /// From the real environment. Only Linux has the check boxes, so only Linux calls it (the
    /// tests of the other Unix systems build the rest of this module).
    #[cfg(target_os = "linux")]
    pub(crate) fn from_env() -> io::Result<Self> {
        Self::from_lookup(|name| std::env::var_os(name))
    }

    fn mimeapps(&self) -> PathBuf {
        self.config_home.join("mimeapps.list")
    }

    fn user_mime_dir(&self) -> PathBuf {
        self.data_home.join("mime")
    }

    fn user_xml(&self) -> PathBuf {
        self.user_mime_dir().join("packages").join(USER_XML)
    }

    /// The installed MIME databases (`globs2`: the user's, then the system's), to look up the
    /// extensions that the tables do not have and to tell which types are active. Each file is
    /// read once, whatever the number of types asked about.
    fn mime_db(&self) -> io::Result<MimeDb> {
        let user = read_text(&self.user_mime_dir().join("globs2"))?;
        let system = self
            .data_dirs
            .iter()
            .map(|dir| read_text(&dir.join("mime/globs2")))
            .collect::<io::Result<Vec<_>>>()?;
        Ok(MimeDb::from_globs2_files(
            &user,
            system.iter().map(String::as_str),
        ))
    }
}

/// The programs this module runs.
pub(crate) trait Tools {
    /// `update-mime-database <dir>`. `Ok(false)` when the program is not installed.
    fn update_mime_database(&self, dir: &Path) -> io::Result<bool>;

    /// The desktop's own answer for the default application of the type
    /// (`xdg-mime query default <mime>`, the desktop file ID; empty for none). `Ok(None)` when
    /// `xdg-mime` is not there or does not answer: nothing is then known, and nothing is said.
    fn query_default(&self, _mime: &str) -> io::Result<Option<String>> {
        Ok(None)
    }
}

/// The real thing.
pub(crate) struct Real;

/// How long `update-mime-database` may take. It reads and writes a few small files, so this is far
/// more than it needs; a hung one (a home folder on a network drive that does not answer) is
/// killed instead of holding the lock and the dialog for ever.
const UPDATE_TIMEOUT: Duration = Duration::from_secs(30);

/// How much of the error output of a program is kept, and how long it is waited for once the
/// program has ended.
const STDERR_LIMIT: u64 = 64 * 1024;
const STDERR_GRACE: Duration = Duration::from_millis(500);

/// How long [`apply`] waits for the lock of another MATSU that is changing the same files.
const LOCK_WAIT: Duration = Duration::from_secs(10);

/// How long one `xdg-mime query default` may take.
const QUERY_TIMEOUT: Duration = Duration::from_secs(5);

impl Tools for Real {
    fn update_mime_database(&self, dir: &Path) -> io::Result<bool> {
        let mut command = Command::new("update-mime-database");
        command.arg(dir);
        match run_with_deadline(command, UPDATE_TIMEOUT) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
            Ok(out) if out.status.success() => Ok(true),
            Ok(out) => Err(io::Error::other(format!(
                "update-mime-database: {} {}",
                out.status,
                out.stderr.trim()
            ))),
        }
    }

    fn query_default(&self, mime: &str) -> io::Result<Option<String>> {
        Ok(query_default_with(Path::new("xdg-mime"), mime))
    }
}

/// `<program> query default <mime>` (`xdg-mime`; a path in the tests): the answer without its line
/// end, or `None` when the program is not there, does not end in time, or fails (it does when it
/// does not know the desktop). The answer is extra information, so nothing here is an error.
pub(crate) fn query_default_with(program: &Path, mime: &str) -> Option<String> {
    let mut command = Command::new(program);
    command.args(["query", "default", mime]);
    let out = run_with_deadline(command, QUERY_TIMEOUT).ok()?;
    if !out.status.success() {
        return None;
    }
    // A real empty answer is `Some("")` (no application); an answer that did not arrive is `None`.
    Some(out.stdout?.trim().to_owned())
}

/// What a program wrote and how it ended.
#[derive(Debug)]
pub(crate) struct RunOutput {
    pub(crate) status: ExitStatus,
    /// At most `STDERR_LIMIT` bytes of what it wrote to its output. `None` when the reader did not
    /// deliver within the grace period after the program ended (a grandchild holds the pipe): an
    /// answer that is missing is not an answer that is empty.
    pub(crate) stdout: Option<String>,
    /// At most `STDERR_LIMIT` bytes of what it wrote to its error output.
    pub(crate) stderr: String,
}

/// Reads a pipe of a child on a thread of its own: at most `STDERR_LIMIT` bytes are kept and sent
/// on the channel, and the rest is read and dropped.
///
/// The thread is not joined, and that is safe: it owns only the read end of the pipe and the
/// sender of the channel, nothing that the caller owns. It ends when the pipe reaches its end,
/// which is when the last process that has the write end closes it: the child, or a grandchild
/// that inherited it (which then keeps the thread, and the pipe, alive until it ends itself). If
/// the caller is gone by then, `send` fails and is ignored. The rest is read, not left: a read
/// end that is closed while the program still writes would kill it with SIGPIPE.
fn read_pipe(mut pipe: impl Read + Send + 'static) -> std::sync::mpsc::Receiver<String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = (&mut pipe).take(STDERR_LIMIT).read_to_end(&mut bytes);
        let _ = sender.send(String::from_utf8_lossy(&bytes).into_owned());
        let _ = io::copy(&mut pipe, &mut io::sink());
    });
    receiver
}

/// Runs `command` (no input; what it writes is kept), and kills it when it has not ended after
/// `limit` (the same loop as `tags_make.rs` of `matsu-core`: `try_wait` and a short sleep, then
/// `kill` and `wait`). `NotFound` when the program is not installed, `TimedOut` after the kill.
///
/// Only the child is killed (a process group would need `unsafe` code, which this crate keeps
/// out of this module). A grandchild that the child started and that holds the pipes stays alive
/// as long as it lives, and with it the two reader threads, which own nothing but the pipe ends
/// and a sender (see `read_pipe`). That is bounded: it is at most two small threads (64 KiB at
/// most each) per run of a program, the runs are one at a time (the lock of [`apply`] and the
/// `write_task` of the list), and a program that does not end is killed after `limit`; the
/// threads end when the grandchild does. Nothing waits for them: what the readers have not
/// delivered after `STDERR_GRACE` is reported as missing (`None`).
pub(crate) fn run_with_deadline(mut command: Command, limit: Duration) -> io::Result<RunOutput> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // The output is read by threads of their own while the child runs, so that a child that fills
    // a pipe is not stuck, and what is waited for after its end has a time limit: a grandchild may
    // hold a pipe open.
    let stdout = child.stdout.take().map(read_pipe);
    let stderr = child.stderr.take().map(read_pipe);
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(20)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("{:?} did not end within {limit:?}", command.get_program()),
                ));
            }
            // The state of the child cannot be read: end it and reap it all the same.
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        }
    };
    let take = |receiver: Option<std::sync::mpsc::Receiver<String>>| {
        receiver.and_then(|r| r.recv_timeout(STDERR_GRACE).ok())
    };
    Ok(RunOutput {
        status,
        stdout: take(stdout),
        stderr: take(stderr).unwrap_or_default(),
    })
}

/// The error for a MATSU that is not installed as an application (a tar.gz that was only
/// unpacked): what to do about it.
fn not_installed() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "{DESKTOP_ID} が見つかりません。.deb か .rpm で MATSU Editor を入れるか、tar.gz の README.txt の\
             とおり、このファイルを ~/.local/share/applications/ に置いてください。"
        ),
    )
}

/// The `.desktop` file of MATSU in the folders of applications, the user's first. A file with
/// `Hidden=true` is an application that was deleted (the specification): it is not installed, and
/// it hides the files of the same name further on.
fn find_desktop(dirs: &Dirs) -> Option<PathBuf> {
    let path = std::iter::once(&dirs.data_home)
        .chain(&dirs.data_dirs)
        .map(|dir| dir.join("applications").join(DESKTOP_ID))
        .find(|path| path.is_file())?;
    (!desktop_hidden(&path)).then_some(path)
}

/// Does the `[Desktop Entry]` of the file say `Hidden=true`?
fn desktop_hidden(path: &Path) -> bool {
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    let mut in_entry = false;
    for line in String::from_utf8_lossy(&bytes).lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry && let Some(value) = line.strip_prefix("Hidden=") {
            return value.trim().eq_ignore_ascii_case("true");
        }
    }
    false
}

/// The `MimeType=` of a `.desktop` file.
fn desktop_mimes(path: &Path) -> io::Result<BTreeSet<String>> {
    let text = String::from_utf8_lossy(&fs::read(path)?).into_owned();
    let mut in_entry = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry && let Some(value) = line.strip_prefix("MimeType=") {
            return Ok(value
                .split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect());
        }
    }
    Ok(BTreeSet::new())
}

// The paths that [`read_text`] opened on this thread, in order (a test hook: it counts the reads of
// one call).
#[cfg(test)]
thread_local! {
    pub(super) static READS: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A text file; a missing file is an empty one. A file that is not UTF-8 is an error: it would
/// not come back unchanged.
fn read_text(path: &Path) -> io::Result<String> {
    #[cfg(test)]
    READS.with_borrow_mut(|reads| reads.push(path.to_path_buf()));
    match fs::read(path) {
        Ok(bytes) => String::from_utf8(bytes).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{} is not UTF-8", path.display()),
            )
        }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}

/// The types of the user XML.
fn user_types(dirs: &Dirs) -> io::Result<Vec<Mime>> {
    Ok(own_type_names(&read_text(&dirs.user_xml())?)
        .iter()
        .filter_map(|name| own_type_by_name(name))
        .collect())
}

/// What the check boxes show for the type with the extension list `type_exts`.
///
/// "Default" is what MATSU's own `mimeapps.list` says (MATSU is first in the list of the type), and
/// that the `.desktop` file of MATSU is installed. It is not the answer of the desktop, which may
/// have other settings that win (see [`apply`], which asks after a write). A type that is written
/// but not active (`TypeState::inactive`) is not on.
pub(crate) fn state(dirs: &Dirs, type_exts: &str) -> io::Result<TypeState> {
    let db = dirs.mime_db()?;
    let mimes = mimes_of_in(type_exts, Some(&db));
    if mimes.is_empty() {
        return Ok(TypeState::default());
    }
    let desktop = find_desktop(dirs);
    let in_desktop = match &desktop {
        Some(path) => desktop_mimes(path)?,
        None => BTreeSet::new(),
    };
    let apps = read_text(&dirs.mimeapps())?;
    let user: BTreeSet<String> = user_types(dirs)?
        .iter()
        .map(|m| m.name().into_owned())
        .collect();

    let mut state = TypeState {
        available: true,
        menu: true,
        default: true,
        not_installed: desktop.is_none(),
        ..TypeState::default()
    };
    for (ext, mime) in &mimes {
        let name = &*mime.name();
        let named_by_desktop = in_desktop.contains(name);
        // A type of MATSU's own is known by a database of the system or by the user's XML once
        // `update-mime-database` has made it active.
        let known = match mime {
            Mime::Standard(_) | Mime::Known(_) => true,
            Mime::Own(_) if db.in_system(name) => true,
            Mime::Own(_) if user.contains(name) => {
                let ok = db.in_user(name);
                if !ok {
                    state.inactive.push(ext.as_str().to_owned());
                }
                ok
            }
            Mime::Own(_) => false,
        };
        // `[Removed Associations]` takes MATSU away from the type, whatever the `.desktop` file says.
        let removed = ids(&apps, Section::Removed, name)
            .iter()
            .any(|id| id == DESKTOP_ID);
        let associated = !removed
            && (named_by_desktop
                || ids(&apps, Section::Added, name)
                    .iter()
                    .any(|id| id == DESKTOP_ID));
        state.menu &= desktop.is_some() && known && associated;

        let ours = ids(&apps, Section::Default, name)
            .first()
            .is_some_and(|id| id == DESKTOP_ID);
        state.default &= ours && known && desktop.is_some();
    }
    Ok(state)
}

/// Turns the association of the type on or off (both check boxes do the same here). After turning
/// it on, the desktop is asked for its default of each type ([`Tools::query_default`]), and the
/// answers that are not MATSU are in the result.
pub(crate) fn apply(
    dirs: &Dirs,
    tools: &dyn Tools,
    type_exts: &str,
    change: Change,
) -> io::Result<Applied> {
    apply_with(dirs, tools, type_exts, change, LOCK_WAIT)
}

/// The side lock of the files that [`apply`] changes: `$XDG_CONFIG_HOME/.matsu-mimeapps.lock`,
/// taken with `flock` (`File::try_lock`, in the standard library since Rust 1.89), tried again for
/// `wait`. It is released when the returned file is dropped (also when the process dies). Two MATSU
/// windows, or a second click while the tool of the first still runs, wait for each other.
fn lock(dirs: &Dirs, wait: Duration) -> io::Result<fs::File> {
    fs::create_dir_all(&dirs.config_home)?;
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dirs.config_home.join(".matsu-mimeapps.lock"))?;
    let start = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(fs::TryLockError::WouldBlock) if start.elapsed() < wait => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(fs::TryLockError::WouldBlock) => {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "もう 1 つの MATSU Editor が、同じ関連付けを変えています。\
                     終わってから、もう一度押してください。",
                ));
            }
            Err(fs::TryLockError::Error(e)) => return Err(e),
        }
    }
}

/// [`apply`] with the time to wait for the lock.
///
/// All of it runs under the lock: the user's XML, `mimeapps.list` and the run of
/// `update-mime-database`. Each file is also checked again just before the rename (`update_file`),
/// which covers a writer that does not take our lock (GNOME's settings, `xdg-mime`, the user's
/// editor). The window that remains is the time between that check and the rename, two system
/// calls, for such a writer; the specification has no lock to close it.
///
/// It is not all or nothing: the files are changed one after the other, and a failure in the
/// middle (the tool of the XML cannot run) leaves what was written before it. In particular a
/// failed `update-mime-database` leaves the XML behind, and [`state`] then says that the types are
/// not active (`TypeState::inactive`); the next turn on runs the tool again.
pub(crate) fn apply_with(
    dirs: &Dirs,
    tools: &dyn Tools,
    type_exts: &str,
    change: Change,
    lock_wait: Duration,
) -> io::Result<Applied> {
    let (Change::Menu(on) | Change::Default(on)) = change;
    let _lock = lock(dirs, lock_wait)?;
    // After the lock: what the databases hold may be changed by the run that held it.
    let db = dirs.mime_db()?;
    let mimes = mimes_of_in(type_exts, Some(&db));
    if mimes.is_empty() {
        return Ok(Applied::default());
    }
    let desktop = if on {
        Some(find_desktop(dirs).ok_or_else(not_installed)?)
    } else {
        find_desktop(dirs)
    };
    let in_desktop = match &desktop {
        Some(path) => desktop_mimes(path)?,
        None => BTreeSet::new(),
    };
    let own: Vec<&Mime> = mimes
        .iter()
        .map(|(_, mime)| mime)
        .filter(|mime| matches!(mime, Mime::Own(_)))
        .collect();

    if on {
        // The own types that no database of the system has (the package's XML is not installed, or
        // not processed): the user's XML.
        let mut missing = Vec::new();
        for mime in own {
            if !db.in_system(&mime.name()) {
                missing.push(mime);
            }
        }
        if !missing.is_empty() {
            declare_types(dirs, tools, &db, &missing)?;
        }
        update_file(&dirs.mimeapps(), |text| {
            let mut text = text.to_owned();
            for (_, mime) in &mimes {
                let name = &*mime.name();
                text = edit(&text, Section::Removed, name, DESKTOP_ID, Edit::Remove);
                if !in_desktop.contains(name) {
                    text = edit(&text, Section::Added, name, DESKTOP_ID, Edit::Add);
                }
                text = edit(&text, Section::Default, name, DESKTOP_ID, Edit::Add);
            }
            text
        })?;
        Ok(other_defaults(tools, &mimes))
    } else {
        update_file(&dirs.mimeapps(), |text| {
            let mut text = text.to_owned();
            for (_, mime) in &mimes {
                let name = &*mime.name();
                text = edit(&text, Section::Default, name, DESKTOP_ID, Edit::Remove);
                if !in_desktop.contains(name) {
                    text = edit(&text, Section::Added, name, DESKTOP_ID, Edit::Remove);
                }
            }
            text
        })?;
        // Only what is in the user's XML is MATSU's to take out; the package's XML stays.
        // The types come from `type_exts` as it is now. A type that MATSU declared for an extension
        // that has left the list since it was turned on stays in the user's XML. Windows has the
        // same limit (`RegistExt` / `UnregistExt` work on the extensions of the list), and so does
        // Sakura: nothing to fix.
        if !own.is_empty() {
            forget_types(dirs, tools, &own)?;
        }
        Ok(Applied::default())
    }
}

/// Asks the desktop for its default of each type and keeps the answers that are not MATSU. It
/// stops at the first type that has no answer: without `xdg-mime` there is none for any.
fn other_defaults(tools: &dyn Tools, mimes: &[(crate::file_association::Ext, Mime)]) -> Applied {
    let mut applied = Applied::default();
    let mut asked = BTreeSet::new();
    for (_, mime) in mimes {
        if !asked.insert(mime.name().into_owned()) {
            continue;
        }
        match tools.query_default(&mime.name()) {
            Ok(Some(answer)) if answer != DESKTOP_ID => applied
                .other_default
                .push((mime.name().into_owned(), answer)),
            Ok(Some(_)) => {}
            Ok(None) | Err(_) => break,
        }
    }
    applied
}

/// The types of the XML text `xml` (that MATSU wrote).
fn types_of(xml: &str) -> Vec<Mime> {
    own_type_names(xml)
        .iter()
        .filter_map(|name| own_type_by_name(name))
        .collect()
}

/// Adds the types to the user XML and makes the database know them.
fn declare_types(dirs: &Dirs, tools: &dyn Tools, db: &MimeDb, add: &[&Mime]) -> io::Result<()> {
    let written = update_file(&dirs.user_xml(), |old| {
        let mut all = types_of(old);
        let before = all.len();
        for mime in add {
            if !all.contains(mime) {
                all.push((*mime).clone());
            }
        }
        if all.len() == before {
            old.to_owned()
        } else {
            packages_xml(&all)
        }
    })?;
    // `db` was read before the XML was written, which does not change `globs2`.
    // Also when the XML did not change: an earlier run may have had no program to update with.
    if written || add.iter().any(|m| !db.in_user(&m.name())) {
        tools.update_mime_database(&dirs.user_mime_dir())?;
    }
    Ok(())
}

/// Takes the types out of the user XML and makes the database forget them.
fn forget_types(dirs: &Dirs, tools: &dyn Tools, remove: &[&Mime]) -> io::Result<()> {
    let written = update_file(&dirs.user_xml(), |old| {
        let all = types_of(old);
        let kept: Vec<Mime> = all
            .iter()
            .filter(|m| !remove.contains(m))
            .cloned()
            .collect();
        if kept.len() == all.len() {
            old.to_owned()
        } else {
            packages_xml(&kept)
        }
    })?;
    // When nothing of MATSU's is left, the file stays as an empty `<mime-info>`: it may be a
    // symbolic link of a dotfiles manager, and a link is never unlinked.
    if !written {
        return Ok(());
    }
    tools.update_mime_database(&dirs.user_mime_dir())?;
    Ok(())
}

/// Reads the text file `path`, makes the new text with `change`, and writes it when it differs
/// (`true`). If another program changed the file in between, starts again (a few times).
fn update_file(path: &Path, change: impl Fn(&str) -> String) -> io::Result<bool> {
    for _ in 0..5 {
        let old = read_text(path)?;
        let new = change(&old);
        if new == old {
            return Ok(false);
        }
        // The check and the rename are not atomic together: the window is the time between two
        // system calls (see `apply_with`).
        let target = resolve(path)?;
        let temp = write_temp(&target, &new)?;
        if read_text(path)? != old {
            continue;
        }
        temp.persist(&target).map_err(|e| e.error)?;
        sync_dir(&target);
        return Ok(true);
    }
    Err(io::Error::other(format!(
        "{} kept changing while it was written",
        path.display()
    )))
}

/// The file that `path` stands for, so that the link stays when it is written: where a symbolic
/// link leads (a dotfiles manager), also when the target does not exist yet. A link whose target
/// would be in a folder that does not exist is an error (it is not for us to make that folder,
/// and replacing the link with a file would break the setup). A path that is no link is itself,
/// existing or not.
fn resolve(path: &Path) -> io::Result<PathBuf> {
    match fs::canonicalize(path) {
        Ok(real) => return Ok(real),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    if !fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Ok(path.to_path_buf());
    }
    // A dangling link, perhaps through other links: follow it one step at a time.
    let mut current = path.to_path_buf();
    for _ in 0..40 {
        let target = fs::read_link(&current)?;
        let absolute = if target.is_absolute() {
            target
        } else {
            current
                .parent()
                .unwrap_or_else(|| Path::new("/"))
                .join(target)
        };
        if fs::symlink_metadata(&absolute).is_ok_and(|meta| meta.file_type().is_symlink()) {
            current = absolute;
            continue;
        }
        let (Some(folder), Some(name)) = (absolute.parent(), absolute.file_name()) else {
            return Err(io::Error::other(format!(
                "the link {} leads nowhere that a file can be written",
                path.display()
            )));
        };
        let folder = fs::canonicalize(folder).map_err(|e| {
            io::Error::new(
                e.kind(),
                format!(
                    "the link {} leads to {}, whose folder does not exist: {e}",
                    path.display(),
                    absolute.display()
                ),
            )
        })?;
        return Ok(folder.join(name));
    }
    Err(io::Error::other(format!(
        "{} is a link that leads through too many links",
        path.display()
    )))
}

/// A temporary file next to `target` with the new content, flushed, with the permissions and the
/// owner and group of `target` when it exists.
fn write_temp(target: &Path, text: &str) -> io::Result<tempfile::NamedTempFile> {
    let dir = target
        .parent()
        .ok_or_else(|| io::Error::other("the path has no folder"))?;
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::Builder::new()
        .prefix(".matsu-")
        .suffix(".tmp")
        .tempfile_in(dir)?;
    temp.write_all(text.as_bytes())?;
    if let Ok(meta) = fs::metadata(target) {
        use std::os::unix::fs::{MetadataExt, chown};
        // Before the permissions: `chown` may clear the setuid and setgid bits.
        if chown(temp.path(), Some(meta.uid()), Some(meta.gid())).is_err() {
            let _ = chown(temp.path(), None, Some(meta.gid()));
        }
        fs::set_permissions(temp.path(), meta.permissions())?;
    } else {
        // `tempfile` makes the file private (0600); a new file of settings is the usual 0644.
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o644))?;
    }
    temp.as_file().sync_all()?;
    Ok(temp)
}

/// Asks the OS to record the rename. Best effort: the content is safe already.
fn sync_dir(target: &Path) {
    if let Some(dir) = target.parent()
        && let Ok(handle) = fs::File::open(dir)
    {
        let _ = handle.sync_all();
    }
}
