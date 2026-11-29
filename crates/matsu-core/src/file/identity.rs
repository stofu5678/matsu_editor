//! Which file an open handle is, and how many names it has: what a save needs to know before it
//! chooses between replacing the file and writing into it (ADR-0005, the addendum of 2026-11-29).
//!
//! * Unix: the device, the inode and `nlink`, from the metadata of the standard library.
//! * Windows: the serial number of the volume, the index of the file and `nNumberOfLinks` of
//!   `GetFileInformationByHandle`. The standard library has them only as unstable items, so the
//!   function is declared here by hand (it is in `kernel32`, which every program links). It is the
//!   call that `matsu-platform`'s `file_id` makes; the core does not depend on that crate.

use std::fs::File;

/// What the OS says about the file behind a handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Identity {
    /// The volume (Unix: the device) and the index of the file on it (Unix: the inode).
    pub id: (u64, u64),
    /// How many names (hard links) the file has.
    pub links: u64,
}

/// The identity of the file `file` is open on. `None` when the OS cannot say.
pub(crate) fn of(file: &File) -> Option<Identity> {
    imp::of(file)
}

/// The volume (Unix: the device) a folder is on, to tell which free space a folder shares with
/// another. `None` when the OS cannot say.
pub(crate) fn volume(dir: &std::path::Path) -> Option<u64> {
    imp::volume(dir)
}

/// Whether the two handles are open on one file.
///
/// # Errors
///
/// The OS cannot say which file one of them is: the answer is not "no".
pub(crate) fn compare(a: &File, b: &File) -> std::io::Result<bool> {
    #[cfg(test)]
    if probe::unknown() {
        return Err(std::io::Error::other(
            "the identity of the file is unknown (test)",
        ));
    }
    match (of(a), of(b)) {
        (Some(a), Some(b)) => Ok(a.id == b.id),
        _ => Err(std::io::Error::other("the identity of the file is unknown")),
    }
}

/// What the tests can do to the identity, on their own thread.
#[cfg(test)]
pub(super) mod probe {
    use std::cell::Cell;

    thread_local! {
        static UNKNOWN: Cell<bool> = const { Cell::new(false) };
    }

    /// Runs `f` with [`super::compare`] unable to tell.
    pub fn with_unknown<R>(f: impl FnOnce() -> R) -> R {
        UNKNOWN.with(|c| c.set(true));
        let result = f();
        UNKNOWN.with(|c| c.set(false));
        result
    }

    pub fn unknown() -> bool {
        UNKNOWN.with(Cell::get)
    }
}

#[cfg(unix)]
mod imp {
    use super::Identity;
    use std::fs::File;
    use std::os::unix::fs::MetadataExt;

    pub(super) fn volume(dir: &std::path::Path) -> Option<u64> {
        Some(std::fs::metadata(dir).ok()?.dev())
    }

    pub(super) fn of(file: &File) -> Option<Identity> {
        let meta = file.metadata().ok()?;
        Some(Identity {
            id: (meta.dev(), meta.ino()),
            links: meta.nlink(),
        })
    }
}

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "GetFileInformationByHandle is declared here by hand: the standard library has the link count only as an unstable item"
)]
mod imp {
    use super::Identity;
    use std::ffi::c_void;
    use std::fs::File;
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    /// `BY_HANDLE_FILE_INFORMATION` of `fileapi.h`.
    #[repr(C)]
    #[derive(Default)]
    struct ByHandleFileInformation {
        file_attributes: u32,
        creation_time: FileTime,
        last_access_time: FileTime,
        last_write_time: FileTime,
        volume_serial_number: u32,
        file_size_high: u32,
        file_size_low: u32,
        number_of_links: u32,
        file_index_high: u32,
        file_index_low: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(
            handle: *mut c_void,
            information: *mut ByHandleFileInformation,
        ) -> i32;
    }

    /// A folder is opened with `FILE_FLAG_BACKUP_SEMANTICS`, which Windows wants for a directory.
    pub(super) fn volume(dir: &std::path::Path) -> Option<u64> {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        let folder = File::options()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(dir)
            .ok()?;
        of(&folder).map(|id| id.id.0)
    }

    pub(super) fn of(file: &File) -> Option<Identity> {
        let mut info = ByHandleFileInformation::default();
        // SAFETY: the handle is open for as long as `file` is borrowed, and `info` has the layout
        // of the structure the function fills.
        let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut info) };
        (ok != 0).then(|| Identity {
            id: (
                u64::from(info.volume_serial_number),
                (u64::from(info.file_index_high) << 32) | u64::from(info.file_index_low),
            ),
            links: u64::from(info.number_of_links),
        })
    }
}

#[cfg(not(any(unix, windows)))]
mod imp {
    use super::Identity;
    use std::fs::File;

    pub(super) fn volume(_dir: &std::path::Path) -> Option<u64> {
        None
    }

    pub(super) fn of(_file: &File) -> Option<Identity> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hard_link_is_the_same_file_and_counts_as_a_name() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        std::fs::write(&a, "abc").unwrap();
        let b = dir.path().join("b.txt");
        std::fs::hard_link(&a, &b).unwrap();
        let other = dir.path().join("other.txt");
        std::fs::write(&other, "abc").unwrap();
        let (fa, fb, fo) = (
            File::open(&a).unwrap(),
            File::open(&b).unwrap(),
            File::open(&other).unwrap(),
        );
        assert_eq!(of(&fa).unwrap().links, 2);
        assert_eq!(of(&fo).unwrap().links, 1);
        assert!(compare(&fa, &fb).unwrap());
        assert!(!compare(&fa, &fo).unwrap());
        assert!(probe::with_unknown(|| compare(&fa, &fb)).is_err());
    }
}
