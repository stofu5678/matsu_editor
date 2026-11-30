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
//!
//! Whatever happens, the target is either as it was or the new file as a whole, never missing: the
//! reasoning is next to the code of `windows::over`, per error code.

use super::save::TempFile;
use std::io;
use std::path::Path;

/// Puts the temporary file in place of `real`. `existed` is whether the target was there when the
/// save began.
///
/// When this fails the target is as it was, and `temp` is removed when dropped, except when that
/// would lose data: see `windows::over`.
pub(super) fn over(temp: &mut TempFile, real: &Path, existed: bool) -> io::Result<()> {
    #[cfg(windows)]
    {
        windows::over(temp, real, existed)
    }
    #[cfg(not(windows))]
    {
        let _ = existed;
        std::fs::rename(&temp.path, real)
    }
}

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "ReplaceFileW is declared here by hand: the standard library has only MoveFileExW (rename)"
)]
mod windows {
    use super::TempFile;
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

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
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

    /// `ReplaceFileW(real, temp, backup, IGNORE_MERGE_ERRORS)` when the target exists, the rename
    /// when it does not.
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
    /// without the attributes. If it is not, the new file is renamed over its place, or the old
    /// file is brought back from the backup name.
    ///
    /// The one outcome that is not a clean failure: the target is missing, and neither the rename
    /// of the new file nor the restore from the backup name works. Then both files are left in
    /// the folder (the temporary file is kept) and the error names them, so that the content is
    /// not lost.
    pub(super) fn over(temp: &mut TempFile, real: &Path, existed: bool) -> io::Result<()> {
        if !existed {
            return fs::rename(&temp.path, real);
        }
        let backup = backup_name(&temp.path);
        match call(real, &temp.path, &backup) {
            Ok(()) => {
                remove_backup(&backup);
                Ok(())
            }
            Err(error) => recover(temp, real, &backup, error),
        }
    }

    /// Takes the backup away: it is the old content, which the new file has replaced. A scanner
    /// may hold it for a moment: a short, bounded retry; a copy that cannot be removed stays
    /// under its odd name.
    fn remove_backup(backup: &Path) {
        for attempt in 0..5 {
            match fs::remove_file(backup) {
                Ok(()) => return,
                Err(e) if e.kind() == io::ErrorKind::NotFound => return,
                Err(_) if attempt == 4 => return,
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
    }

    fn recover(
        temp: &mut TempFile,
        real: &Path,
        backup: &Path,
        error: io::Error,
    ) -> io::Result<()> {
        if fs::symlink_metadata(real).is_ok() {
            // The target is there: nothing was changed (see above). The plain rename.
            // Its error says why the replace is impossible, as it did before this function.
            return fs::rename(&temp.path, real);
        }
        // The target is missing: the target never existed (it was removed after the save looked),
        // or 1177 took it. The new file goes in its place.
        let Err(rename_error) = fs::rename(&temp.path, real) else {
            remove_backup(backup);
            return Ok(());
        };
        if !backup.exists() {
            // Nothing was moved aside: the save fails as a save of a missing target would.
            return Err(rename_error);
        }
        if fs::rename(backup, real).is_ok() {
            // The old file is back; the temporary file is removed when `temp` is dropped.
            return Err(error);
        }
        temp.keep_on_drop();
        Err(io::Error::other(format!(
            "the file could not be replaced and is not at its place: the old content is in {} and the new content in {} ({error}; {rename_error})",
            backup.display(),
            temp.path.display(),
        )))
    }
}
