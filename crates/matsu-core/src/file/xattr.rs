//! Extended attributes of the file a save replaces, copied to the new file (Unix).
//!
//! A save writes a new file and renames it over the target, so everything the old file carried
//! besides its content is lost unless it is copied first. Extended attributes are where the OS
//! keeps, among others:
//!
//! * Linux: `user.*` (what programs and users set), `security.*` (the SELinux label
//!   `security.selinux`, file capabilities `security.capability`) and `system.posix_acl_access`
//!   and `system.posix_acl_default` (POSIX ACLs; their value is copied as it is, which is why
//!   neither `libacl` nor the `exacl` crate is needed).
//! * macOS: `com.apple.quarantine` (the "downloaded from the internet" mark), `com.apple.metadata:*`
//!   (Finder tags, "where from"), `com.apple.FinderInfo` and `com.apple.ResourceFork`.
//!
//! Every name that can be listed is copied. It is best effort, like the owner and group: a name
//! that cannot be read or set (`EPERM`, `ENOTSUP`, `E2BIG`, `EACCES`, ...) is skipped and the save
//! goes on. For example the label of a security module that the process may not set, `trusted.*`
//! (not even listed to a user), and on macOS the names that the system protects
//! (`com.apple.rootless`, `com.apple.macl`, `com.apple.provenance`: the kernel refuses a set from
//! a program without the entitlement) are skipped by that rule. No name is skipped by its name:
//! this was not checked against Apple's source here, only the rule above (the refusal of the OS)
//! is relied on. `com.apple.quarantine` is carried like the others, as Windows carries
//! `Zone.Identifier` in `ReplaceFileW`.
//!
//! A value larger than [`MAX_VALUE`] is skipped, so that one huge resource fork cannot take the
//! memory of the save. Linux itself stops at 64 KiB per value, so there the limit never applies.
//!
//! The functions work on the open files, not on paths (`flistxattr`, `fgetxattr`, `fsetxattr`),
//! so that the names are asked of the file that was opened and not of whatever a path names a
//! moment later.

use std::ffi::CStr;
#[cfg(test)]
use std::ffi::CString;
use std::fs::File;
use std::io;
use std::path::Path;

/// The most bytes of one value that is copied: 64 MiB. A resource fork can be large; anything
/// above this is skipped and the save goes on without it.
pub(super) const MAX_VALUE: usize = 64 * 1024 * 1024;

/// Copies the extended attributes of the file `old` to the file `new`. Best effort: nothing it
/// meets fails the save. Returns how many were copied.
///
/// The old file is opened here, by its path, a moment before the replace (the owner and group
/// come from the metadata that the save took when it began). Both are the file the save is about
/// to replace; the save looks at it once more right before the replace (`ensure_unchanged`) and
/// refuses when another program replaced it meanwhile.
///
/// Run after `chown` (which clears file capabilities) and before the permissions are set (setting
/// a POSIX ACL changes the mode, and the exact mode of the old file is set afterwards).
pub(super) fn copy(new: &Path, old: &Path) -> usize {
    let Ok(from) = File::open(old) else {
        return 0;
    };
    // Opened for writing where the file allows it: some systems want that for a set.
    let Some(to) = File::options()
        .write(true)
        .open(new)
        .or_else(|_| File::open(new))
        .ok()
    else {
        return 0;
    };
    let Ok(names) = sys::list(&from) else {
        return 0;
    };
    carry(
        &names,
        |name, value| sys::get(&from, name, MAX_VALUE, value),
        |name, value| sys::set(&to, name, value),
    )
}

/// The names in the list of `flistxattr`: each ends with a NUL, and the list borrows from it.
fn split_names(list: &[u8]) -> impl Iterator<Item = &CStr> {
    let mut rest = list;
    std::iter::from_fn(move || {
        while !rest.is_empty() {
            let name = CStr::from_bytes_until_nul(rest).ok()?;
            rest = &rest[name.to_bytes_with_nul().len()..];
            if !name.is_empty() {
                return Some(name);
            }
        }
        None
    })
}

/// How many times a size that was asked first is asked again when the list or the value grew
/// between the two calls.
const TRIES: usize = 4;

/// Fills `buf` with what `read` gives. `read(out)` is the call of the OS with `out` as its buffer:
/// it returns how many bytes it wrote, or, when `out` is too small (empty included), `ERANGE` or,
/// for a size query (an empty `out`), the size that is needed. A length larger than the buffer
/// that was passed means that the value grew since the size was asked: nothing was written, and
/// the length is the size for the next try; it is never taken as the value. `E2BIG` when a size is
/// over `max`.
fn fill(
    max: usize,
    buf: &mut Vec<u8>,
    read: &mut dyn FnMut(&mut [u8]) -> io::Result<usize>,
) -> io::Result<()> {
    let mut size = read(&mut [])?;
    for _ in 0..TRIES {
        if size > max {
            return Err(io::Error::from_raw_os_error(libc::E2BIG));
        }
        buf.clear();
        buf.resize(size, 0);
        match read(buf) {
            Ok(n) if n <= buf.len() => {
                buf.truncate(n);
                return Ok(());
            }
            Ok(n) => size = n,
            Err(e) if e.raw_os_error() == Some(libc::ERANGE) => size = read(&mut [])?,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::from_raw_os_error(libc::ERANGE))
}

/// Reads each name with `get` into one buffer (owned here and reused for every name) and writes
/// it with `set`; a name that fails either way is skipped. Returns how many were copied.
fn carry(
    list: &[u8],
    mut get: impl FnMut(&CStr, &mut Vec<u8>) -> io::Result<()>,
    mut set: impl FnMut(&CStr, &[u8]) -> io::Result<()>,
) -> usize {
    let mut value = Vec::new();
    let mut copied = 0;
    for name in split_names(list) {
        if get(name, &mut value).is_err() {
            continue;
        }
        if set(name, &value).is_ok() {
            copied += 1;
        }
    }
    copied
}

#[expect(
    unsafe_code,
    reason = "listxattr and its relatives are not in the standard library; they are called through libc"
)]
mod sys {
    use std::ffi::{CStr, c_char, c_void};
    use std::fs::File;
    use std::io;
    use std::os::fd::AsRawFd;

    // The calls differ on macOS: the extra `options` (and, for a value, `position`) arguments.
    // `position` is only used for the resource fork, whose value is read and written whole at 0.
    #[cfg(target_vendor = "apple")]
    fn raw_list(fd: i32, buf: *mut c_char, size: usize) -> isize {
        // SAFETY: `buf` is null with size 0 or points to `size` writable bytes (the callers).
        unsafe { libc::flistxattr(fd, buf, size, 0) }
    }

    #[cfg(not(target_vendor = "apple"))]
    fn raw_list(fd: i32, buf: *mut c_char, size: usize) -> isize {
        // SAFETY: `buf` is null with size 0 or points to `size` writable bytes (the callers).
        unsafe { libc::flistxattr(fd, buf, size) }
    }

    #[cfg(target_vendor = "apple")]
    fn raw_get(fd: i32, name: &CStr, buf: *mut c_void, size: usize) -> isize {
        // SAFETY: `name` ends with NUL; `buf` is null with size 0 or points to `size` writable bytes.
        unsafe { libc::fgetxattr(fd, name.as_ptr(), buf, size, 0, 0) }
    }

    #[cfg(not(target_vendor = "apple"))]
    fn raw_get(fd: i32, name: &CStr, buf: *mut c_void, size: usize) -> isize {
        // SAFETY: `name` ends with NUL; `buf` is null with size 0 or points to `size` writable bytes.
        unsafe { libc::fgetxattr(fd, name.as_ptr(), buf, size) }
    }

    #[cfg(target_vendor = "apple")]
    fn raw_set(fd: i32, name: &CStr, value: &[u8]) -> i32 {
        // SAFETY: `name` ends with NUL; `value` is a readable slice of the length given.
        unsafe { libc::fsetxattr(fd, name.as_ptr(), value.as_ptr().cast(), value.len(), 0, 0) }
    }

    #[cfg(not(target_vendor = "apple"))]
    fn raw_set(fd: i32, name: &CStr, value: &[u8]) -> i32 {
        // SAFETY: `name` ends with NUL; `value` is a readable slice of the length given.
        unsafe { libc::fsetxattr(fd, name.as_ptr(), value.as_ptr().cast(), value.len(), 0) }
    }

    fn size_of(result: isize) -> io::Result<usize> {
        usize::try_from(result).map_err(|_| io::Error::last_os_error())
    }

    /// The most bytes of the list of names that is read (a name is at most 255 bytes).
    const MAX_LIST: usize = 1024 * 1024;

    /// The raw list of names: each name ends with a NUL.
    pub(super) fn list(file: &File) -> io::Result<Vec<u8>> {
        let fd = file.as_raw_fd();
        let mut buf = Vec::new();
        super::fill(MAX_LIST, &mut buf, &mut |out| {
            size_of(raw_list(fd, out.as_mut_ptr().cast::<c_char>(), out.len()))
        })?;
        Ok(buf)
    }

    /// The value of `name` in `buf` (its old content is replaced); `E2BIG` when it is larger than
    /// `max`.
    pub(super) fn get(file: &File, name: &CStr, max: usize, buf: &mut Vec<u8>) -> io::Result<()> {
        let fd = file.as_raw_fd();
        super::fill(max, buf, &mut |out| {
            size_of(raw_get(
                fd,
                name,
                out.as_mut_ptr().cast::<c_void>(),
                out.len(),
            ))
        })
    }

    pub(super) fn set(file: &File, name: &CStr, value: &[u8]) -> io::Result<()> {
        if raw_set(file.as_raw_fd(), name, value) == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}

/// What the tests of the save paths use to put an attribute on a file and read it back.
#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Sets the attribute `name` of this test (`user.<name>` on Linux, `<name>` on macOS);
    /// `Ok(false)` when the file system has no extended attributes (the test then skips).
    pub(crate) fn set_user(path: &Path, name: &str, value: &[u8]) -> io::Result<bool> {
        let file = File::options().write(true).open(path)?;
        match sys::set(&file, &full(name), value) {
            Ok(()) => Ok(true),
            Err(e) if e.raw_os_error() == Some(libc::ENOTSUP) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// The value of the attribute `name` of this test, if the file has it.
    pub(crate) fn get_user(path: &Path, name: &str) -> Option<Vec<u8>> {
        let file = File::open(path).ok()?;
        let mut value = Vec::new();
        sys::get(&file, &full(name), MAX_VALUE, &mut value).ok()?;
        Some(value)
    }

    /// The value of an attribute as it is spelled (`system.posix_acl_access`).
    #[cfg(target_os = "linux")]
    pub(crate) fn get_raw(path: &Path, name: &str) -> Option<Vec<u8>> {
        let file = File::open(path).ok()?;
        let mut value = Vec::new();
        sys::get(&file, &CString::new(name).unwrap(), MAX_VALUE, &mut value).ok()?;
        Some(value)
    }

    fn full(name: &str) -> CString {
        #[cfg(target_vendor = "apple")]
        let name = name.to_owned();
        #[cfg(not(target_vendor = "apple"))]
        let name = format!("user.{name}");
        CString::new(name).unwrap()
    }

    #[test]
    fn names_are_split_at_the_nul() {
        let names: Vec<_> = split_names(b"user.a\0\0user.bc\0")
            .map(|n| n.to_str().unwrap())
            .collect();
        assert_eq!(names, ["user.a", "user.bc"]);
        assert_eq!(split_names(b"").count(), 0);
    }

    #[test]
    fn a_name_that_cannot_be_read_or_set_is_skipped_and_the_rest_is_copied() {
        let list = b"user.read-fails\0user.set-fails\0user.kept\0user.also\0";
        let set = RefCell::new(Vec::new());
        let copied = carry(
            list,
            |name, value| {
                if name.to_bytes() == b"user.read-fails" {
                    Err(io::Error::from_raw_os_error(libc::EPERM))
                } else {
                    value.clear();
                    value.extend_from_slice(name.to_bytes());
                    Ok(())
                }
            },
            |name, value| {
                if name.to_bytes() == b"user.set-fails" {
                    return Err(io::Error::from_raw_os_error(libc::ENOTSUP));
                }
                set.borrow_mut()
                    .push((name.to_bytes().to_vec(), value.to_vec()));
                Ok(())
            },
        );
        assert_eq!(copied, 2);
        assert_eq!(
            set.into_inner(),
            [
                (b"user.kept".to_vec(), b"user.kept".to_vec()),
                (b"user.also".to_vec(), b"user.also".to_vec())
            ]
        );
    }

    /// The value grows from empty to 5 bytes between the size query and the read: the answer to
    /// the read is the new length, with nothing written, and is not the value.
    #[test]
    fn a_value_that_grew_is_read_again_and_a_length_is_never_the_value() {
        let mut calls = 0;
        let mut buf = Vec::new();
        fill(64, &mut buf, &mut |out| {
            calls += 1;
            match calls {
                1 => Ok(0),
                2 => {
                    assert!(out.is_empty());
                    Ok(5)
                }
                _ => {
                    assert_eq!(out.len(), 5);
                    out.copy_from_slice(b"hello");
                    Ok(5)
                }
            }
        })
        .unwrap();
        assert_eq!(buf, b"hello");
        assert_eq!(calls, 3);
    }

    #[test]
    fn a_value_that_keeps_growing_or_is_too_big_is_an_error() {
        let mut buf = Vec::new();
        let mut calls = 0;
        let e = fill(1000, &mut buf, &mut |out| {
            calls += 1;
            // The size query says 0 and every read answers a length larger than its buffer.
            Ok(if calls == 1 { 0 } else { out.len() + 1 })
        })
        .unwrap_err();
        assert_eq!(e.raw_os_error(), Some(libc::ERANGE));
        let e = fill(4, &mut buf, &mut |_| Ok(5)).unwrap_err();
        assert_eq!(e.raw_os_error(), Some(libc::E2BIG));
    }

    #[test]
    fn a_value_over_the_cap_is_not_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a");
        std::fs::write(&path, b"x").unwrap();
        if !set_user(&path, "matsu.big", &[7u8; 100]).unwrap() {
            eprintln!("skipped: no extended attributes here");
            return;
        }
        let file = File::open(&path).unwrap();
        let mut value = Vec::new();
        let e = sys::get(&file, &full("matsu.big"), 99, &mut value).unwrap_err();
        assert_eq!(e.raw_os_error(), Some(libc::E2BIG));
        sys::get(&file, &full("matsu.big"), 100, &mut value).unwrap();
        assert_eq!(value.len(), 100);
    }

    #[test]
    fn copy_carries_every_listed_name_and_a_missing_file_is_not_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let (old, new) = (dir.path().join("old"), dir.path().join("new"));
        std::fs::write(&old, b"o").unwrap();
        std::fs::write(&new, b"n").unwrap();
        if !set_user(&old, "matsu.one", b"1").unwrap() {
            eprintln!("skipped: no extended attributes here");
            return;
        }
        set_user(&old, "matsu.two", &[0, 255, 0]).unwrap();
        assert_eq!(copy(&new, &old), 2);
        assert_eq!(get_user(&new, "matsu.one").as_deref(), Some(&b"1"[..]));
        assert_eq!(
            get_user(&new, "matsu.two").as_deref(),
            Some(&[0u8, 255, 0][..])
        );
        copy(&dir.path().join("none"), &old);
        copy(&new, &dir.path().join("none"));
    }
}
