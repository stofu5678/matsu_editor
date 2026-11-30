//! Writing into the file itself, after a copy of it (ADR-0005, the addendum of 2026-11-29).
//!
//! A save writes a temporary file and renames it over the target. That cannot be done in two
//! cases, and only in those two the save writes into the file instead:
//!
//! * [`Why::NoTemp`]: the temporary file cannot be created in the folder of the target
//!   (permission denied, or a read-only folder), while the target itself can be opened for
//!   writing. Sakura saves such a file, so MATSU must too.
//! * [`Why::Links`]: the file has two or more names (hard links). A rename gives the saved name a
//!   new file, and the other names keep the old content.
//!
//! Writing into a file is the one thing that gives up the safety of ADR-0005 (a crash or a full
//! disk leaves a half-written file), so it is done after a copy:
//!
//! 1. [`begin`] opens the target for writing, checks the free space, and copies the whole old
//!    content to a new file (the *copy*, 控え) that is flushed to the disk. The copy goes to the
//!    folder of the target when the file has links and the folder takes it, and otherwise to the
//!    temporary folder of the OS ([`scratch_dir`]). It is made with the mode 0600 on Unix: it
//!    holds what the file held, and may lie in a folder that others can read.
//! 2. [`Session::run`] lets the caller write: the new content over the old, then the length (the
//!    new content can be shorter), then the flush to the disk.
//! 3. When that succeeds the copy is removed. When it fails or is stopped the copy is written
//!    back into the target, and the error says so ([`FileError::InPlace`]). When even that fails
//!    the copy is kept, and the error has its path ([`Restore::Failed`]).
//!
//! The copy is not removed while it may be the only copy of the old content: [`Session::run`]
//! sets `keep` on it for the time of the write, so a panic leaves it where it is.
//!
//! Only the editor's save of a document read whole is written this way (`Placement::InPlaceAllowed`
//! in `save.rs`: `save_as` and `SaveSnapshot::write`; not `save_copy`, `write_bytes`, Grep 置換). A file read by ranges is
//! not (the user, 2026-11-30): its document reads the unedited ranges from the file while the new
//! content is made, and so may older generations of it that the undo history keeps, so every
//! source that reads the file would have to be found and diverted; see `save.rs`.
//!
//! Owner, group, permissions, extended attributes and the file's identity stay as they are, because
//! the file is the same file.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use super::error::{FileError, Restore, Result};
use super::save::{FileStamp, TempFile, create_named, ensure_unchanged, sync_dir};
use super::space::{self, FreeSpaceProbe, MARGIN};
use super::{identity, sync_file};

/// Why the save writes into the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// The file has two or more names.
    Links,
    /// The temporary file cannot be made in the folder of the target.
    NoTemp,
}

/// Whether the file at `real` has two or more names.
pub(super) fn has_other_names(real: &Path) -> bool {
    File::open(real)
        .ok()
        .and_then(|file| identity::links(&file))
        .is_some_and(|links| links >= 2)
}

/// Whether the error of making a temporary file in a folder is the one of a folder that does not
/// take new files, and the target can be written all the same.
pub(super) fn is_no_temp(error: &io::Error, real: &Path) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
    ) && File::options().write(true).open(real).is_ok()
}

/// The folder for what is kept while a save is under way and cannot go next to the target: the
/// temporary folder of the OS.
pub(super) fn scratch_dir() -> PathBuf {
    #[cfg(test)]
    if let Some(dir) = probe::scratch_dir() {
        return dir;
    }
    std::env::temp_dir()
}

/// What [`begin`] needs to know.
pub(super) struct Plan<'a> {
    /// The target, with symbolic links resolved.
    pub real: &'a Path,
    pub why: Why,
    /// The most bytes the new content will have, for the free space.
    pub new_len: u64,
    pub free_space: Option<FreeSpaceProbe>,
    /// The state the caller saw the target in; checked once the copy is made, before anything is
    /// written into the target.
    pub expect: Option<&'a FileStamp>,
}

/// The copy, and the target open for writing.
#[derive(Debug)]
pub(super) struct Session {
    /// The target with symbolic links resolved, to ask what the path names right before the write.
    real: PathBuf,
    target: File,
    copy: TempFile,
    len: u64,
    /// The permissions the target had. A write by a user without privilege clears the setuid and
    /// setgid bits (Linux and macOS), so they are set again after the write and after a put back,
    /// before the save reports.
    permissions: fs::Permissions,
}

fn mode_for_copy() -> Option<fs::Permissions> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Some(fs::Permissions::from_mode(0o600))
    }
    #[cfg(not(unix))]
    None
}

/// Opens the target for writing and makes the copy. `stop` is asked after each piece of the copy
/// and says whether to give up ([`FileError::Cancelled`]); the target is as it was then.
///
/// # Errors
///
/// The target cannot be opened for writing (on Windows: another program has it open without write
/// sharing; the error is the one the rename would have given), the free space is not enough for the
/// copy and for what the file grows by ([`FileError::NoSpace`]), the copy cannot be made, or the
/// target is not what the caller saw ([`FileError::Changed`]). Nothing of the target is touched.
pub(super) fn begin(plan: &Plan<'_>, stop: &mut dyn FnMut(u64) -> bool) -> Result<Session> {
    let target = File::options().write(true).open(plan.real)?;
    let mut old = File::open(plan.real)?;
    let meta = old.metadata()?;
    let len = meta.len();
    let permissions = meta.permissions();
    let dir = plan
        .real
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mode = mode_for_copy();
    let near = match plan.why {
        Why::Links => create_named(dir, "keep", mode.as_ref()).ok(),
        Why::NoTemp => None,
    };
    let (mut file, copy, copy_dir) = match near {
        Some((file, copy)) => (file, copy, dir.to_path_buf()),
        None => {
            let far = scratch_dir();
            let (file, copy) = create_named(&far, "keep", mode.as_ref())?;
            (file, copy, far)
        }
    };
    // The copy takes `len`; the target grows by what the new content has more.
    ensure_room(
        &[(&copy_dir, len), (dir, plan.new_len.saturating_sub(len))],
        plan.free_space,
    )?;
    let copied = copy_stoppable(&mut old, &mut file, stop)?;
    file.flush()?;
    sync_file(&file)?;
    drop(file);
    // The name of the copy must survive a power loss too, before anything is written into the
    // target: on Unix the folder is flushed (the name is in the folder). Windows has no such
    // call for a folder, and NTFS journals its metadata, so nothing is done there.
    sync_dir(&copy_dir);
    // The file was read to its end; it must be the file the caller saw, with nothing added or cut
    // meanwhile.
    if copied != len || fs::metadata(plan.real).map(|m| m.len()).ok() != Some(len) {
        return Err(FileError::Changed);
    }
    ensure_unchanged(plan.real, plan.expect)?;
    Ok(Session {
        real: plan.real.to_path_buf(),
        target,
        copy,
        len,
        permissions,
    })
}

/// Refuses with [`FileError::NoSpace`] when a folder has less free space than the bytes asked of
/// it (plus the margin of every check). What is asked of one volume by more than one folder is added
/// up.
pub(super) fn ensure_room(uses: &[(&Path, u64)], free_space: Option<FreeSpaceProbe>) -> Result<()> {
    // Folders of one volume share its free space, whatever their paths: the OS temporary folder is
    // often on the volume of the target. A folder whose volume is not known is told by its path.
    let mut folders: Vec<(&Path, u64)> = Vec::new();
    for &(dir, bytes) in uses {
        let same = |known: &Path| match (identity::volume(known), identity::volume(dir)) {
            (Some(a), Some(b)) => a == b,
            _ => known == dir,
        };
        match folders.iter_mut().find(|(known, _)| same(known)) {
            Some((_, total)) => *total = total.saturating_add(bytes),
            None => folders.push((dir, bytes)),
        }
    }
    for (dir, bytes) in folders {
        space::ensure_with(dir, bytes.saturating_add(MARGIN), free_space)?;
    }
    Ok(())
}

/// Copies `from` to `to` in pieces; `stop(done)` is asked after each one.
pub(super) fn copy_stoppable(
    from: &mut File,
    to: &mut dyn Write,
    stop: &mut dyn FnMut(u64) -> bool,
) -> Result<u64> {
    let mut buf = vec![0u8; super::READ_CHUNK];
    let mut done = 0u64;
    loop {
        let n = match from.read(&mut buf) {
            Ok(0) => return Ok(done),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        to.write_all(&buf[..n])?;
        done += n as u64;
        if stop(done) {
            return Err(FileError::Cancelled);
        }
    }
}

impl Session {
    /// Lets `write` put the new content into the target (its position is the start of the file),
    /// and cuts the file to `len` of what it wrote; see the module comment for what happens when
    /// it fails.
    ///
    /// # Errors
    ///
    /// [`FileError::Changed`] when the path does not name the file that was opened and copied any
    /// more (another program replaced it, or removed it): nothing is written, the copy is removed.
    pub(super) fn run<T>(mut self, write: impl FnOnce(&mut File) -> Result<(T, u64)>) -> Result<T> {
        // Right before the first write, whatever the caller's stamp says (the editor's save has
        // none): the handle must still be the file the path names, or the write would go into a
        // file that another program replaced by a rename (or into its other names) and the save
        // would report success. A window remains between this look and the write, and it is
        // accepted: the editor saves a document read whole, a short write, in the instants after a
        // look that came after the copy. Nothing is touched yet: the copy goes with `self`.
        #[cfg(test)]
        probe::before_first_write();
        if identity::names(&self.target, &self.real) == Some(false) {
            return Err(FileError::Changed);
        }
        // From here the copy may be the only copy of the old content: it stays unless this ends
        // well.
        self.copy.keep_on_drop();
        // Whatever way this ends (a good write, a put back, a failed put back, a panic), the mode
        // is set again at the end: see `ModeGuard`.
        let _mode = ModeGuard::new(&self.target, self.permissions.clone());
        let result = write(&mut self.target).and_then(|(value, written)| {
            self.target.set_len(written)?;
            self.target.flush()?;
            sync_file(&self.target)?;
            Ok(value)
        });
        let cause = match result {
            Ok(value) => {
                self.copy.remove_on_drop();
                return Ok(value);
            }
            Err(cause) => cause,
        };
        match self.put_back() {
            Ok(()) => {
                self.copy.remove_on_drop();
                match cause {
                    // Nothing was wrong with the write: the caller stopped it, or the file was not
                    // what it saw. The file is as it was; there is nothing more to say.
                    FileError::Cancelled | FileError::Changed => Err(cause),
                    cause => Err(FileError::InPlace {
                        cause: Box::new(cause),
                        restore: Restore::Done,
                    }),
                }
            }
            Err(error) => Err(FileError::InPlace {
                cause: Box::new(cause),
                restore: Restore::Failed {
                    copy: self.copy.path.clone(),
                    error,
                },
            }),
        }
    }

    /// Writes the copy back over the target and cuts it to the old length.
    fn put_back(&mut self) -> io::Result<()> {
        #[cfg(test)]
        if probe::restore_fails() {
            return Err(io::Error::other("the copy cannot be written back (test)"));
        }
        let mut copy = File::open(&self.copy.path)?;
        self.target.seek(SeekFrom::Start(0))?;
        io::copy(&mut copy, &mut self.target)?;
        self.target.set_len(self.len)?;
        self.target.flush()?;
        sync_file(&self.target)
    }
}

/// Sets the permissions the target had again when it is dropped, so that every way out of
/// [`Session::run`] reaches it, a panic too (the copy is kept then).
///
/// A write by a user without privilege clears the setuid and setgid bits (Linux and macOS). It is
/// best effort and never decides whether the save or the put back worked: a user can write a file
/// that others own (a group-writable one, or one with an ACL) but cannot change its mode, even to
/// the mode it has, and the content is saved or restored all the same. So the mode is only set
/// when it differs, and a refusal (`EPERM`) is ignored.
struct ModeGuard {
    /// Another handle of the target (the permissions belong to the file).
    file: Option<File>,
    permissions: fs::Permissions,
}

impl ModeGuard {
    fn new(target: &File, permissions: fs::Permissions) -> Self {
        Self {
            file: target.try_clone().ok(),
            permissions,
        }
    }
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        let Some(file) = &self.file else {
            return;
        };
        #[cfg(test)]
        if probe::chmod_fails() {
            return;
        }
        if file
            .metadata()
            .is_ok_and(|meta| meta.permissions() == self.permissions)
        {
            return;
        }
        // Not an error of the save: see above.
        let _ = file.set_permissions(self.permissions.clone());
    }
}

/// A writer that the tests can make fail after some bytes. It is the target of a write into a
/// file, and passes everything through outside the tests.
pub(super) struct Guarded<W>(pub W);

impl<W: Write> Write for Guarded<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        #[cfg(test)]
        probe::before_write(buf.len())?;
        self.0.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

/// What the tests can do to a write into a file, on their own thread.
#[cfg(test)]
pub(super) mod probe {
    use std::cell::{Cell, RefCell};

    type Hook = Box<dyn FnMut()>;
    use std::io;
    use std::path::PathBuf;

    thread_local! {
        static FAIL_AFTER: Cell<Option<u64>> = const { Cell::new(None) };
        static RESTORE_FAILS: Cell<bool> = const { Cell::new(false) };
        static CHMOD_FAILS: Cell<bool> = const { Cell::new(false) };
        static BEFORE_WRITE: RefCell<Option<Hook>> = const { RefCell::new(None) };
        static SCRATCH: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    }

    /// Runs `f` with every write into a file failing once `bytes` have gone in.
    pub fn with_write_failure<R>(bytes: u64, f: impl FnOnce() -> R) -> R {
        FAIL_AFTER.with(|c| c.set(Some(bytes)));
        let result = f();
        FAIL_AFTER.with(|c| c.set(None));
        result
    }

    /// Runs `f` with the copy that is written back failing.
    pub fn with_restore_failure<R>(f: impl FnOnce() -> R) -> R {
        RESTORE_FAILS.with(|c| c.set(true));
        let result = f();
        RESTORE_FAILS.with(|c| c.set(false));
        result
    }

    #[cfg(unix)]
    /// Runs `f` with the setting of the permissions failing (a file that is not the user's).
    pub fn with_chmod_failure<R>(f: impl FnOnce() -> R) -> R {
        CHMOD_FAILS.with(|c| c.set(true));
        let result = f();
        CHMOD_FAILS.with(|c| c.set(false));
        result
    }

    /// Runs `f` with `hook` called after the copy is made, right before the first write into the
    /// target (another program may replace the file in it).
    pub fn with_before_write<R>(hook: impl FnMut() + 'static, f: impl FnOnce() -> R) -> R {
        BEFORE_WRITE.with(|c| *c.borrow_mut() = Some(Box::new(hook)));
        let result = f();
        BEFORE_WRITE.with(|c| *c.borrow_mut() = None);
        result
    }

    pub fn before_first_write() {
        if let Some(mut hook) = BEFORE_WRITE.with(|c| c.borrow_mut().take()) {
            hook();
        }
    }

    pub fn chmod_fails() -> bool {
        CHMOD_FAILS.with(Cell::get)
    }

    #[cfg(unix)]
    /// Runs `f` with `dir` as the folder for the copies that do not go next to the target.
    pub fn with_scratch_dir<R>(dir: PathBuf, f: impl FnOnce() -> R) -> R {
        SCRATCH.with(|c| *c.borrow_mut() = Some(dir));
        let result = f();
        SCRATCH.with(|c| *c.borrow_mut() = None);
        result
    }

    pub fn scratch_dir() -> Option<PathBuf> {
        SCRATCH.with(|c| c.borrow().clone())
    }

    pub fn restore_fails() -> bool {
        RESTORE_FAILS.with(Cell::get)
    }

    pub fn before_write(len: usize) -> io::Result<()> {
        FAIL_AFTER.with(|c| match c.get() {
            Some(left) if left < len as u64 => {
                c.set(None);
                Err(io::Error::other("the disk is full (test)"))
            }
            Some(left) => {
                c.set(Some(left - len as u64));
                Ok(())
            }
            None => Ok(()),
        })
    }
}
