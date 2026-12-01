//! The settings file `matsu.ini` as the session sees it: one [`IniStore`] for every reader and writer.
//!
//! Sakura keeps its settings in shared memory and writes `sakura.ini` when the last window closes
//! (and never, with `bIniReadOnly`). MATSU Editor windows are not tied to one process, and the file
//! is where the user's settings and the history are, so a change is made like this:
//!
//! * **Writing on** (the default): [`IniStore::update`] takes a lock (a file `<settings file>.mru-lock`
//!   made with `create_new`), reads the file again, applies the change to what is in the file now,
//!   writes it back as a whole ([`Profile::save`]: a crash leaves the old file or the new one) and
//!   releases the lock. Two windows that write different sections at the same moment both end up in
//!   the file; neither overwrites the other with an old copy. A lock older than 20 seconds is left
//!   by a process that died and is taken over. [`IniStore::read`] reads the file. The store keeps no
//!   copy of the content.
//! * **Writing off**: the session's copy is the truth. It is read from the file once, when the store
//!   is opened. [`IniStore::update`] changes only that copy and [`IniStore::read`] gives it back, so
//!   a later read in the session sees the change. Nothing is created, changed or deleted in the
//!   settings folder: not the file, not its temporary file, not the lock file.
//!
//! The mode is fixed when the store is made: a store that went from off to on would lose what the
//! session changed, because the file would be read again over it.
//!
//! The functions given to [`IniStore::update`] must not call the same store again (the lock of the
//! file, or the mutex of the copy, is held while they run).

use std::fs::OpenOptions;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use crate::profile::Profile;

/// A lock this old is taken over.
const STALE_LOCK: Duration = Duration::from_secs(20);
/// How long to wait for the lock before giving up.
pub(crate) const LOCK_TIMEOUT: Duration = Duration::from_secs(3);
const POLL: Duration = Duration::from_millis(5);

/// Whether an error only says "try again in a moment". On Windows a file that another handle has
/// open or that is waiting to be deleted cannot be replaced, deleted or created again: that is
/// `ERROR_ACCESS_DENIED` (5), `ERROR_SHARING_VIOLATION` (32) or `ERROR_LOCK_VIOLATION` (33). Other
/// systems report a real permission problem, which retrying does not cure.
fn is_busy(e: &io::Error) -> bool {
    cfg!(windows)
        && (e.kind() == io::ErrorKind::PermissionDenied
            || matches!(e.raw_os_error(), Some(5 | 32 | 33)))
}

/// Runs `op` again while it fails with a busy error, until `timeout` has passed.
fn retry<T>(timeout: Duration, mut op: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let start = std::time::Instant::now();
    loop {
        match op() {
            Err(e) if is_busy(&e) && start.elapsed() < timeout => std::thread::sleep(POLL),
            other => return other,
        }
    }
}

/// Removes the lock file when it goes out of scope.
struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        // On Windows a file that was just read may not be deleted for a moment.
        for _ in 0..200 {
            match std::fs::remove_file(&self.0) {
                Err(e) if is_busy(&e) => std::thread::sleep(POLL),
                _ => break,
            }
        }
    }
}

/// The lock file of a settings file. One lock covers the whole file, whichever section is written.
pub(crate) fn lock_path(settings: &Path) -> PathBuf {
    let mut name = settings.as_os_str().to_owned();
    name.push(".mru-lock");
    PathBuf::from(name)
}

fn read_profile(path: &Path, timeout: Duration) -> io::Result<Profile> {
    match retry(timeout, || Profile::load(path)) {
        Ok(profile) => Ok(profile),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Profile::new()),
        Err(e) => Err(e),
    }
}

fn lock(settings: &Path, timeout: Duration) -> io::Result<Lock> {
    let path = lock_path(settings);
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let start = std::time::Instant::now();
    loop {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(Lock(path)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists || is_busy(&e) => {
                let age = std::fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| SystemTime::now().duration_since(t).ok());
                if age.is_some_and(|a| a > STALE_LOCK) {
                    // Two processes may take over the same dead lock; that is rare (the lock
                    // is held for milliseconds) and the cost is one lost addition.
                    match std::fs::remove_file(&path) {
                        Ok(()) => continue,
                        Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                        // Busy: the owner is deleting it right now; wait below.
                        Err(e) if is_busy(&e) => {}
                        Err(e) => return Err(e),
                    }
                }
                if start.elapsed() > timeout {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "the history is locked by another window",
                    ));
                }
                std::thread::sleep(POLL);
            }
            Err(e) => return Err(e),
        }
    }
}

/// The locked update of the file: takes the lock, reads the file again, lets `change` edit its
/// [`Profile`] and writes it back if `change` returns `true`. With a time to wait (for the lock,
/// and for a file that Windows says is busy).
fn update_profile_within(
    path: &Path,
    timeout: Duration,
    change: impl FnOnce(&mut Profile) -> io::Result<bool>,
) -> io::Result<()> {
    let _lock = lock(path, timeout)?;
    let mut profile = read_profile(path, timeout)?;
    if change(&mut profile)? {
        retry(timeout, || profile.save(path))?;
    }
    Ok(())
}

/// The section of the key that stops MATSU Editor from writing the settings file (`ShareData_IO_Other`,
/// `CShareData_IO.cpp:2393`).
pub const READ_ONLY_SECTION: &str = "Other";
/// The key: `bIniReadOnly` (`CShareData_IO.cpp:2434`).
pub const READ_ONLY_KEY: &str = "bIniReadOnly";

/// Whether the settings file asks not to be written: `bIniReadOnly` in `[Other]`. Sakura reads it as a
/// `bool` through `TryParse<bool>` (`CDataProfile.h`): the number at the start of the value (`wcstol`,
/// base 10) is true when it is not zero, so `1`, `2`, `-1` and `1abc` are true; `0`, an empty value and
/// text that does not start with a number leave the default, `false` (`CShareData.cpp:638`).
pub fn ini_read_only(profile: &Profile) -> bool {
    profile
        .get_bool(READ_ONLY_SECTION, READ_ONLY_KEY)
        .unwrap_or(false)
}

/// Whether the store writes the settings file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writing {
    /// The file is the truth; every change is written to it.
    On,
    /// The session's copy is the truth; nothing is written to the settings folder.
    Off,
}

enum Mode {
    On,
    /// The copy of the session. The mutex covers a whole `update`: the change is made on a clone
    /// that is published only when it succeeds, so a panic in a change leaves the copy as it was
    /// (a poisoned mutex is used as it is).
    Off(Mutex<Profile>),
}

struct Inner {
    path: PathBuf,
    mode: Mode,
}

/// The settings file of this session. A cheap handle: clones share one store.
#[derive(Clone)]
pub struct IniStore {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for IniStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IniStore")
            .field("path", &self.inner.path)
            .field("writing", &self.writing())
            .finish()
    }
}

impl IniStore {
    /// The store of the settings file at `path`, which may not exist yet (the first run writes it).
    /// A session makes exactly one store for its file (the application, at the start) and hands
    /// out clones of it; a second `open` of the same file is a second store, with its own copy
    /// when writing is off.
    /// With [`Writing::Off`] the file is read now, once, into the session's copy; a file that is
    /// missing or cannot be read starts an empty copy.
    pub fn open(path: impl Into<PathBuf>, writing: Writing) -> Self {
        let path = path.into();
        let mode = match writing {
            Writing::On => Mode::On,
            Writing::Off => Mode::Off(Mutex::new(Profile::load(&path).unwrap_or_default())),
        };
        Self {
            inner: Arc::new(Inner { path, mode }),
        }
    }

    /// The store of the settings file at `path`, with the mode that the file itself asks for: `[Other]`
    /// `bIniReadOnly` ([`ini_read_only`]). The file is read once; with writing off that read is the
    /// session's copy, and with writing on it is dropped (a file that is missing or cannot be read
    /// means writing on, as for Sakura, whose default is `false`).
    pub fn open_as_file_says(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let mode = match Profile::load(&path) {
            Ok(profile) if ini_read_only(&profile) => Mode::Off(Mutex::new(profile)),
            _ => Mode::On,
        };
        Self {
            inner: Arc::new(Inner { path, mode }),
        }
    }

    pub fn path(&self) -> &Path {
        &self.inner.path
    }

    pub fn writing(&self) -> Writing {
        match self.inner.mode {
            Mode::On => Writing::On,
            Mode::Off(_) => Writing::Off,
        }
    }

    fn session(copy: &Mutex<Profile>) -> MutexGuard<'_, Profile> {
        copy.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The settings as they are now. Writing on: the file (an error when it is missing or cannot
    /// be read, as [`Profile::load`] says; the callers decide what to use then). Writing off: the
    /// session's copy, which is never an error.
    pub fn read(&self) -> io::Result<Profile> {
        match &self.inner.mode {
            Mode::On => Profile::load(&self.inner.path),
            Mode::Off(copy) => Ok(Self::session(copy).clone()),
        }
    }

    /// [`read`](Self::read) for the history: a file that is missing is an empty profile, and a
    /// file that Windows says is busy is tried again for `timeout`.
    pub(crate) fn read_or_new(&self, timeout: Duration) -> io::Result<Profile> {
        match &self.inner.mode {
            Mode::On => read_profile(&self.inner.path, timeout),
            Mode::Off(copy) => Ok(Self::session(copy).clone()),
        }
    }

    /// Applies `change` to the settings and, with writing on, writes them back. `change` returns
    /// `true` when it changed something that is to be kept. `Ok(false)` and an error both leave
    /// the settings as they were (callers turn their own failures into `Ok(false)` after they
    /// edited part of the profile). A file that does not exist is an empty profile; one that
    /// cannot be read is an error (and is not touched).
    pub fn update(&self, change: impl FnOnce(&mut Profile) -> io::Result<bool>) -> io::Result<()> {
        self.update_within(LOCK_TIMEOUT, change)
    }

    /// [`update`](Self::update) with its own time to wait (for the lock, and for a file that
    /// Windows says is busy). The tests that make many writers fight for the lock give a long one.
    pub(crate) fn update_within(
        &self,
        timeout: Duration,
        change: impl FnOnce(&mut Profile) -> io::Result<bool>,
    ) -> io::Result<()> {
        match &self.inner.mode {
            Mode::On => update_profile_within(&self.inner.path, timeout, change),
            Mode::Off(copy) => {
                let mut session = Self::session(copy);
                let mut edited = session.clone();
                if change(&mut edited)? {
                    *session = edited;
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests;
