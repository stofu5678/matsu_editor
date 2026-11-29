//! The association on Linux (and the other systems that follow the freedesktop.org
//! specifications), for the user only: the state is read from, and the changes are written to,
//! the user's `mimeapps.list`, and for an extension without a MIME type the user's own
//! shared-mime-info XML. Nothing outside the user's folders is written.
//!
//! * Making MATSU the default for a type of the list: for each extension of the type that has a
//!   MIME type ([`mimes_of`]), `[Default Applications]` of `$XDG_CONFIG_HOME/mimeapps.list` gets
//!   `<mime>=<desktop id>;<what was there>`: MATSU goes first, the other applications stay behind it
//!   as fall backs, so turning it off gives the old list back. The default must be associated with
//!   the type: the `.desktop` file says so in `MimeType=` (the package does for every extension of
//!   the default type list); for a MIME type it does not name, `[Added Associations]` gets the
//!   entry. A `[Removed Associations]` entry that names MATSU for the type is taken out.
//! * An extension that has no MIME type of shared-mime-info (`Mime::Own`; for the default list the
//!   XML of the package declares it, and then nothing is written): when no database of the system
//!   has the type, it is written to `$XDG_DATA_HOME/mime/packages/<USER_XML>` and
//!   `update-mime-database $XDG_DATA_HOME/mime` makes it known. Where that program is missing the XML is written but the type is not active;
//!   [`state`] says so (`TypeState::inactive`).
//! * Turning it off removes the desktop id from the lists it is in (and a line that becomes empty),
//!   the entry of `[Added Associations]` only for a type that the `.desktop` file does not name
//!   (MATSU added it), and MATSU's types from the user XML (the file goes when it is empty). Any
//!   line that names another application stays as it is.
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
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use super::super::{Change, TypeState};
use super::mime_map::{Mime, mimes_of, own_type_by_name, own_type_names, packages_xml};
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
}

/// The programs this module runs.
pub(crate) trait Tools {
    /// `update-mime-database <dir>`. `Ok(false)` when the program is not installed.
    fn update_mime_database(&self, dir: &Path) -> io::Result<bool>;
}

/// The real thing.
pub(crate) struct Real;

/// How long `update-mime-database` may take. It reads and writes a few small files, so this is far
/// more than it needs; a hung one (a home folder on a network drive that does not answer) is
/// killed instead of holding the lock and the dialog for ever.
const UPDATE_TIMEOUT: Duration = Duration::from_secs(30);

/// How long [`apply`] waits for the lock of another MATSU that is changing the same files.
const LOCK_WAIT: Duration = Duration::from_secs(10);

impl Tools for Real {
    fn update_mime_database(&self, dir: &Path) -> io::Result<bool> {
        let mut command = Command::new("update-mime-database");
        command.arg(dir);
        match run_with_deadline(command, UPDATE_TIMEOUT) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
            Ok((status, _)) if status.success() => Ok(true),
            Ok((status, stderr)) => Err(io::Error::other(format!(
                "update-mime-database: {status} {}",
                stderr.trim()
            ))),
        }
    }
}

/// Runs `command` (no input; its error output is kept), and kills it when it has not ended after
/// `limit` (the same loop as `tags_make.rs` of `matsu-core`: `try_wait` and a short sleep, then
/// `kill` and `wait`). `NotFound` when the program is not installed, `TimedOut` after the kill.
pub(crate) fn run_with_deadline(
    mut command: Command,
    limit: Duration,
) -> io::Result<(ExitStatus, String)> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("{:?} did not end within {limit:?}", command.get_program()),
            ));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    // The child is gone, so the pipe holds what it wrote (a writer that fills the pipe waits, and
    // is killed above).
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr);
    }
    Ok((status, stderr))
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

/// The `.desktop` file of MATSU in the folders of applications, the user's first.
fn find_desktop(dirs: &Dirs) -> Option<PathBuf> {
    std::iter::once(&dirs.data_home)
        .chain(&dirs.data_dirs)
        .map(|dir| dir.join("applications").join(DESKTOP_ID))
        .find(|path| path.is_file())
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

/// A text file; a missing file is an empty one. A file that is not UTF-8 is an error: it would
/// not come back unchanged.
fn read_text(path: &Path) -> io::Result<String> {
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

/// Is the type in the compiled database of the user (`globs2`)?
fn active(globs2: &str, mime: &str) -> bool {
    globs2
        .lines()
        .any(|line| line.split(':').nth(1) == Some(mime))
}

/// Does a database of the system (`<data dir>/mime/globs2`, which the package's XML and
/// `update-mime-database` make) know the type?
fn active_in_system(dirs: &Dirs, mime: &str) -> io::Result<bool> {
    for dir in &dirs.data_dirs {
        if active(&read_text(&dir.join("mime/globs2"))?, mime) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The types of the user XML.
fn user_types(dirs: &Dirs) -> io::Result<Vec<Mime>> {
    Ok(own_type_names(&read_text(&dirs.user_xml())?)
        .iter()
        .filter_map(|name| own_type_by_name(name))
        .collect())
}

/// What the check boxes show for the type with the extension list `type_exts`.
pub(crate) fn state(dirs: &Dirs, type_exts: &str) -> io::Result<TypeState> {
    let mimes = mimes_of(type_exts);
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
        .map(|m| m.name().to_owned())
        .collect();
    let globs2 = read_text(&dirs.user_mime_dir().join("globs2"))?;

    let mut state = TypeState {
        available: true,
        menu: true,
        default: true,
        not_installed: desktop.is_none(),
        ..TypeState::default()
    };
    for (ext, mime) in &mimes {
        let name = mime.name();
        let named_by_desktop = in_desktop.contains(name);
        // A type of MATSU's own is known by the XML of the package (a database of the system has
        // it) or by the user's XML once `update-mime-database` has made it active.
        let known = match mime {
            Mime::Standard(_) => true,
            Mime::Own(_) if active_in_system(dirs, name)? => true,
            Mime::Own(_) if user.contains(name) => {
                let ok = active(&globs2, name);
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
        state.default &= ids(&apps, Section::Default, name)
            .first()
            .is_some_and(|id| id == DESKTOP_ID);
    }
    Ok(state)
}

/// Turns the association of the type on or off (both check boxes do the same here).
pub(crate) fn apply(
    dirs: &Dirs,
    tools: &dyn Tools,
    type_exts: &str,
    change: Change,
) -> io::Result<()> {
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
) -> io::Result<()> {
    let (Change::Menu(on) | Change::Default(on)) = change;
    let mimes = mimes_of(type_exts);
    if mimes.is_empty() {
        return Ok(());
    }
    let _lock = lock(dirs, lock_wait)?;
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
            if !active_in_system(dirs, mime.name())? {
                missing.push(mime);
            }
        }
        if !missing.is_empty() {
            declare_types(dirs, tools, &missing)?;
        }
        update_file(&dirs.mimeapps(), |text| {
            let mut text = text.to_owned();
            for (_, mime) in &mimes {
                let name = mime.name();
                text = edit(&text, Section::Removed, name, DESKTOP_ID, Edit::Remove);
                if !in_desktop.contains(name) {
                    text = edit(&text, Section::Added, name, DESKTOP_ID, Edit::Add);
                }
                text = edit(&text, Section::Default, name, DESKTOP_ID, Edit::Add);
            }
            text
        })
        .map(|_| ())
    } else {
        update_file(&dirs.mimeapps(), |text| {
            let mut text = text.to_owned();
            for (_, mime) in &mimes {
                let name = mime.name();
                text = edit(&text, Section::Default, name, DESKTOP_ID, Edit::Remove);
                if !in_desktop.contains(name) {
                    text = edit(&text, Section::Added, name, DESKTOP_ID, Edit::Remove);
                }
            }
            text
        })?;
        // Only what is in the user's XML is MATSU's to take out; the package's XML stays.
        if !own.is_empty() {
            forget_types(dirs, tools, &own)?;
        }
        Ok(())
    }
}

/// The types of the XML text `xml` (that MATSU wrote).
fn types_of(xml: &str) -> Vec<Mime> {
    own_type_names(xml)
        .iter()
        .filter_map(|name| own_type_by_name(name))
        .collect()
}

/// Adds the types to the user XML and makes the database know them.
fn declare_types(dirs: &Dirs, tools: &dyn Tools, add: &[&Mime]) -> io::Result<()> {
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
    // Also when the XML did not change: an earlier run may have had no program to update with.
    let globs2 = read_text(&dirs.user_mime_dir().join("globs2"))?;
    if written || add.iter().any(|m| !active(&globs2, m.name())) {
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
    if !written {
        return Ok(());
    }
    // Nothing of MATSU's is left in it: the file goes.
    if user_types(dirs)?.is_empty() {
        match fs::remove_file(dirs.user_xml()) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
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
        let target = resolve(path);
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

/// The file that `path` stands for: where a symbolic link leads, so that the link stays.
fn resolve(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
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
