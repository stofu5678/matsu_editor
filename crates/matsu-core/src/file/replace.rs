//! The last step of a save that writes a new file: the new file takes the name of the target.
//!
//! * Unix: `rename`, which replaces the target atomically.
//! * Windows, the target exists: `ReplaceFileW`. `std::fs::rename` is `MoveFileExW` with
//!   `MOVEFILE_REPLACE_EXISTING`, and what it makes is a new file: the creation time, the named
//!   streams (`Zone.Identifier`, "downloaded from the internet") and explicitly set ACL entries of
//!   the old file are lost. `ReplaceFileW` keeps them (measured in the Windows Sandbox on
//!   2026-11-29: the target had a creation time in 2020, two named streams and an ACL entry; all
//!   were kept, and a stream of the same name in the new file wins). Hard links still keep the old
//!   content, as with the rename.
//! * Windows, the target does not exist (the first save of a new file): the plain rename.
//! * Windows, a document read by ranges (a huge file): the plain rename. The document holds the old
//!   file open (without sharing the delete) while it is saved, and `ReplaceFileW` fails on it
//!   (seen on the Windows host and CI of #637); to let go of it first, the document would have to
//!   switch to the new file before the replace, with every failure path undone. A huge file on
//!   Windows therefore keeps the creation time, streams and ACL no better than before (type D).
//!   This is the one case that is not reported ([`ReplaceReport::attributes_lost`]); the help says it.
//!
//! Whatever happens, the target is either as it was or the new file as a whole, never missing: the
//! reasoning is next to the code of `windows::over`, per error code.
//!
//! `over` also decides what happens to the temporary file: after every `Ok` it is not removed on
//! drop (it has the name of the target, or it is the only copy of the new content).

use super::save::TempFile;
use std::io;
use std::path::{Path, PathBuf};

/// What the replace could not do, for the caller to tell the user (Windows only; always the default
/// on Unix).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplaceReport {
    /// `ReplaceFileW` could not be used and the plain rename was made: the creation time, the named
    /// streams and the ACL entries of the old file are lost. Not set for a document read by ranges
    /// (see above: the help says so).
    pub attributes_lost: bool,
    /// The old file was moved aside for the moment of the replace, and the copy could not be
    /// removed: the file that is left in the folder.
    pub leftover: Option<PathBuf>,
}

/// Puts the temporary file in place of `real`. `existed` is whether the target was there when the
/// save began; `carry_attributes` is false for a document read by ranges (above).
///
/// When this fails the target is as it was, and `temp` is removed when dropped, except when that
/// would lose data: see `windows::over`.
pub(super) fn over(
    temp: &mut TempFile,
    real: &Path,
    existed: bool,
    carry_attributes: bool,
) -> io::Result<ReplaceReport> {
    #[cfg(windows)]
    {
        windows::over(temp, real, existed, carry_attributes)
    }
    #[cfg(not(windows))]
    {
        let _ = (existed, carry_attributes);
        std::fs::rename(&temp.path, real)?;
        temp.keep_on_drop();
        Ok(ReplaceReport::default())
    }
}

/// `path` (absolute) as an extended-length path: `C:\a` is `\\?\C:\a`, `\\server\share\a` is
/// `\\?\UNC\server\share\a`. `ReplaceFileW` takes at most `MAX_PATH` characters of a plain path,
/// and a process without the long path opt-in gets `ERROR_PATH_NOT_FOUND` beyond it (the rename
/// of the standard library adds the prefix itself, so it would succeed and the attributes would be
/// lost without a word). A path that has the prefix, or is not of either form, is left as it is.
#[cfg(any(windows, test))]
fn extended(path: &str) -> String {
    if path.starts_with(r"\\?\") || path.starts_with(r"\\.\") {
        path.to_owned()
    } else if let Some(rest) = path.strip_prefix(r"\\") {
        format!(r"\\?\UNC\{rest}")
    } else if path.as_bytes().get(1) == Some(&b':') {
        format!(r"\\?\{path}")
    } else {
        path.to_owned()
    }
}

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "ReplaceFileW is declared here by hand: the standard library has only MoveFileExW (rename)"
)]
mod windows {
    use super::{ReplaceReport, TempFile, extended};
    use std::ffi::{OsString, c_void};
    use std::fs;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};

    /// `REPLACEFILE_IGNORE_MERGE_ERRORS`: a failure to merge the attributes and ACL of the old
    /// file into the new one does not fail the replace; the new file still takes the name, with
    /// what could not be merged lost, which is what the plain rename does every time. Without it
    /// the call would end in `ERROR_UNABLE_TO_MOVE_REPLACEMENT_2`, with the target half done.
    ///
    /// `REPLACEFILE_IGNORE_ACL_ERRORS` (0x4) is not used: the documentation lists it as not
    /// supported (reserved), and the merge errors flag above already covers the ACL.
    const REPLACEFILE_IGNORE_MERGE_ERRORS: u32 = 0x2;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn ReplaceFileW(
            replaced: *const u16,
            replacement: *const u16,
            backup: *const u16,
            flags: u32,
            exclude: *mut c_void,
            reserved: *mut c_void,
        ) -> i32;
    }

    /// The path as the NUL-ended wide string of an absolute extended-length path.
    fn wide(path: &Path) -> Vec<u16> {
        let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let long: OsString = match absolute.to_str() {
            Some(s) => extended(s).into(),
            None => absolute.into_os_string(),
        };
        long.encode_wide().chain(std::iter::once(0)).collect()
    }

    /// One call of `ReplaceFileW`.
    fn call(replaced: &Path, replacement: &Path, backup: &Path) -> io::Result<()> {
        let (replaced, replacement, backup) = (wide(replaced), wide(replacement), wide(backup));
        // SAFETY: the three names end with NUL and live until the call returns; the exclude and
        // reserved arguments must be null.
        let ok = unsafe {
            ReplaceFileW(
                replaced.as_ptr(),
                replacement.as_ptr(),
                backup.as_ptr(),
                REPLACEFILE_IGNORE_MERGE_ERRORS,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// The name the old file takes for the moment of the replace: in the folder of the target
    /// (the same volume), and derived from the name of the temporary file, which is unique.
    fn backup_name(temp: &Path) -> PathBuf {
        let mut name = OsString::from(temp.file_name().unwrap_or_default());
        name.push(".old");
        temp.with_file_name(name)
    }

    /// The old file under its backup name. It exists only between the two moves of `ReplaceFileW`
    /// (and after a 1177 error), and is the old content, which the new file has replaced: it is
    /// removed when this is dropped, or by [`Backup::finish`], which says whether it could be. The
    /// one time it must stay is when it is the only copy of the old content ([`Backup::leave`]).
    struct Backup {
        path: PathBuf,
        armed: bool,
    }

    impl Backup {
        fn new(path: PathBuf) -> Self {
            Self { path, armed: true }
        }

        /// A scanner may hold the file for a moment: a short, bounded retry.
        fn remove(&self) -> bool {
            for attempt in 0..5 {
                match fs::remove_file(&self.path) {
                    Ok(()) => return true,
                    Err(e) if e.kind() == io::ErrorKind::NotFound => return true,
                    Err(_) if attempt == 4 => return false,
                    Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
                }
            }
            false
        }

        /// Removes the file; its path when it is still there.
        fn finish(mut self) -> Option<PathBuf> {
            self.armed = false;
            (!self.remove()).then(|| self.path.clone())
        }

        /// Keeps the file: it is the only copy of the old content.
        fn leave(mut self) {
            self.armed = false;
        }
    }

    impl Drop for Backup {
        fn drop(&mut self) {
            if self.armed {
                self.remove();
            }
        }
    }

    /// `ReplaceFileW(real, temp, backup, IGNORE_MERGE_ERRORS)` when the target exists and the
    /// attributes are to be carried, the rename when not.
    ///
    /// The call is made WITH a backup name, because the documented error states differ
    /// (`ReplaceFileW`, "Return value", Microsoft Learn):
    ///
    /// | error | without a backup name | with a backup name |
    /// |---|---|---|
    /// | `ERROR_UNABLE_TO_REMOVE_REPLACED` (1175) | both files keep their names | both keep their names |
    /// | `ERROR_UNABLE_TO_MOVE_REPLACEMENT` (1176) | the target is gone, the new file keeps its name | both keep their names |
    /// | `ERROR_UNABLE_TO_MOVE_REPLACEMENT_2` (1177) | the new file keeps its name, with the streams and attributes of the old one | the same, and the old file is under the backup name |
    ///
    /// So with a backup name the first two leave the target untouched. 1177 is the only one that
    /// leaves the target missing, and the flag above is there to avoid it (the merge is what it
    /// reports); if it comes anyway, the new file (already complete and flushed) is renamed to the
    /// target, and when that fails too the old file is renamed back from the backup name.
    ///
    /// Any other error (a sharing violation, access denied, not supported by the volume or the
    /// share, not found) is a failure before anything was changed, as far as the documentation
    /// says; the code does not rely on it: after every failure it looks whether the target is
    /// there. If it is, the plain rename (atomic, and the same as before this function existed)
    /// is tried, so that a volume or a handle that `ReplaceFileW` does not like still saves, only
    /// without the attributes; the report says so. If it is not, the new file is renamed over its
    /// place, or the old file is brought back from the backup name.
    ///
    /// The one outcome that is not a clean failure: the target is missing, and neither the rename
    /// of the new file nor the restore from the backup name works. Then both files are left in
    /// the folder (the temporary file and the backup are kept) and the error names them, so that
    /// the content is not lost.
    pub(super) fn over(
        temp: &mut TempFile,
        real: &Path,
        existed: bool,
        carry_attributes: bool,
    ) -> io::Result<ReplaceReport> {
        if !existed || !carry_attributes {
            fs::rename(&temp.path, real)?;
            temp.keep_on_drop();
            return Ok(ReplaceReport::default());
        }
        let backup = Backup::new(backup_name(&temp.path));
        match call(real, &temp.path, &backup.path) {
            Ok(()) => {
                temp.keep_on_drop();
                Ok(ReplaceReport {
                    attributes_lost: false,
                    leftover: backup.finish(),
                })
            }
            Err(error) => recover(temp, real, backup, error),
        }
    }

    fn recover(
        temp: &mut TempFile,
        real: &Path,
        backup: Backup,
        error: io::Error,
    ) -> io::Result<ReplaceReport> {
        if fs::symlink_metadata(real).is_ok() {
            // The target is there: nothing was changed (see above). The plain rename; its error
            // says why the replace is impossible, as it did before this function. The backup is
            // removed by its guard.
            fs::rename(&temp.path, real)?;
            temp.keep_on_drop();
            return Ok(ReplaceReport {
                attributes_lost: true,
                leftover: backup.finish(),
            });
        }
        // The target is missing: the target never existed (it was removed after the save looked),
        // or 1177 took it. The new file goes in its place.
        let Err(rename_error) = fs::rename(&temp.path, real) else {
            temp.keep_on_drop();
            return Ok(ReplaceReport {
                attributes_lost: true,
                leftover: backup.finish(),
            });
        };
        if !backup.path.exists() {
            // Nothing was moved aside: the save fails as a save of a missing target would.
            return Err(rename_error);
        }
        if fs::rename(&backup.path, real).is_ok() {
            // The old file is back; the temporary file is removed when `temp` is dropped.
            backup.leave();
            return Err(error);
        }
        // Neither file is at the name of the target: both are the only copy of a content.
        temp.keep_on_drop();
        let message = format!(
            "the file could not be replaced and is not at its place: the old content is in {} and the new content in {} ({error}; {rename_error})",
            backup.path.display(),
            temp.path.display(),
        );
        backup.leave();
        Err(io::Error::other(message))
    }
}

#[cfg(test)]
mod tests {
    use super::extended;

    #[test]
    fn a_path_becomes_an_extended_length_path() {
        assert_eq!(extended(r"C:\a\b.txt"), r"\\?\C:\a\b.txt");
        assert_eq!(
            extended(r"\\server\share\a\b.txt"),
            r"\\?\UNC\server\share\a\b.txt"
        );
    }

    #[test]
    fn a_path_that_has_the_prefix_or_no_drive_is_left_alone() {
        assert_eq!(extended(r"\\?\C:\a"), r"\\?\C:\a");
        assert_eq!(extended(r"\\?\UNC\s\h\a"), r"\\?\UNC\s\h\a");
        assert_eq!(extended(r"\\.\pipe\x"), r"\\.\pipe\x");
        assert_eq!(extended("relative.txt"), "relative.txt");
    }
}
