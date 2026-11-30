//! How many names a file has, and which volume a folder is on: what a save needs to know before
//! it chooses between replacing the file and writing into it (ADR-0005, the addendum of
//! 2026-11-29).
//!
//! * Unix: `nlink` and the device, from the metadata of the standard library.
//! * Windows: `nNumberOfLinks` and the serial number of the volume of
//!   `GetFileInformationByHandle`. The standard library has them only as unstable items, so the
//!   function is declared here by hand (it is in `kernel32`, which every program links). It is the
//!   call that `matsu-platform`'s `file_id` makes; the core does not depend on that crate.

use std::fs::File;

/// How many names (hard links) the file `file` is open on has. `None` when the OS cannot say.
pub(crate) fn links(file: &File) -> Option<u64> {
    imp::links(file)
}

/// Whether the file that `file` is open on is the file that `path` names now. `Some(false)` when
/// the path names another file or nothing (another program replaced or removed it); `None` when
/// the OS cannot say.
///
/// Unix: the device and the inode of the handle and of the path. Windows: the volume serial number
/// and the file index, of the handle and of a handle opened on the path for its attributes only.
pub(crate) fn names(file: &File, path: &std::path::Path) -> Option<bool> {
    imp::names(file, path)
}

/// The identity of the file that `path` names (Windows only: volume serial
/// number and file index), taken without keeping the file open. `None` when the path names
/// nothing or the OS cannot say. For a caller that must know later whether a name is still that
/// file (the backup name of `ReplaceFileW`).
#[cfg(windows)]
pub(crate) fn file_id(path: &std::path::Path) -> Option<(u64, u64)> {
    imp::file_id(path)
}

/// The volume (Unix: the device) a folder is on, to tell which free space a folder shares with
/// another. `None` when the OS cannot say.
pub(crate) fn volume(dir: &std::path::Path) -> Option<u64> {
    imp::volume(dir)
}

#[cfg(unix)]
mod imp {
    use std::fs::File;
    use std::os::unix::fs::MetadataExt;

    pub(super) fn volume(dir: &std::path::Path) -> Option<u64> {
        Some(std::fs::metadata(dir).ok()?.dev())
    }

    pub(super) fn links(file: &File) -> Option<u64> {
        Some(file.metadata().ok()?.nlink())
    }

    pub(super) fn names(file: &File, path: &std::path::Path) -> Option<bool> {
        let held = file.metadata().ok()?;
        Some(match std::fs::metadata(path) {
            Ok(named) => held.dev() == named.dev() && held.ino() == named.ino(),
            Err(_) => false,
        })
    }
}

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "GetFileInformationByHandle is declared here by hand: the standard library has the link count only as an unstable item"
)]
mod imp {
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

    fn information(file: &File) -> Option<ByHandleFileInformation> {
        let mut info = ByHandleFileInformation::default();
        // SAFETY: the handle is open for as long as `file` is borrowed, and `info` has the layout
        // of the structure the function fills.
        let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut info) };
        (ok != 0).then_some(info)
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
        information(&folder).map(|info| u64::from(info.volume_serial_number))
    }

    pub(super) fn links(file: &File) -> Option<u64> {
        information(file).map(|info| u64::from(info.number_of_links))
    }

    pub(super) fn file_id(path: &std::path::Path) -> Option<(u64, u64)> {
        use std::os::windows::fs::OpenOptionsExt;
        // Attributes only, sharing everything, and closed when this returns: the file is not held.
        const FILE_READ_ATTRIBUTES: u32 = 0x80;
        const SHARE_ALL: u32 = 7;
        let file = File::options()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(SHARE_ALL)
            .open(path)
            .ok()?;
        let info = information(&file)?;
        Some((
            u64::from(info.volume_serial_number),
            u64::from(info.file_index_high) << 32 | u64::from(info.file_index_low),
        ))
    }

    pub(super) fn names(file: &File, path: &std::path::Path) -> Option<bool> {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_READ_ATTRIBUTES, and FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE: the
        // path is asked about without taking anything from the others.
        const FILE_READ_ATTRIBUTES: u32 = 0x80;
        const SHARE_ALL: u32 = 7;
        let held = information(file)?;
        let Ok(named) = File::options()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(SHARE_ALL)
            .open(path)
        else {
            return Some(false);
        };
        let named = information(&named)?;
        Some(
            (
                held.volume_serial_number,
                held.file_index_high,
                held.file_index_low,
            ) == (
                named.volume_serial_number,
                named.file_index_high,
                named.file_index_low,
            ),
        )
    }
}

#[cfg(not(any(unix, windows)))]
mod imp {
    use std::fs::File;

    pub(super) fn volume(_dir: &std::path::Path) -> Option<u64> {
        None
    }

    pub(super) fn links(_file: &File) -> Option<u64> {
        None
    }

    pub(super) fn names(_file: &File, _path: &std::path::Path) -> Option<bool> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hard_link_counts_as_a_name() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        std::fs::write(&a, "abc").unwrap();
        std::fs::hard_link(&a, dir.path().join("b.txt")).unwrap();
        let other = dir.path().join("other.txt");
        std::fs::write(&other, "abc").unwrap();
        assert_eq!(links(&File::open(&a).unwrap()), Some(2));
        assert_eq!(links(&File::open(&other).unwrap()), Some(1));
    }

    #[test]
    fn a_handle_and_a_path_name_one_file_or_not() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        std::fs::write(&a, "abc").unwrap();
        let b = dir.path().join("b.txt");
        std::fs::hard_link(&a, &b).unwrap();
        let other = dir.path().join("other.txt");
        std::fs::write(&other, "abc").unwrap();
        let held = File::open(&a).unwrap();
        // The same file through two handles (here: a handle and the path of the file, and of its
        // other name), and another file.
        assert_eq!(names(&held, &a), Some(true));
        assert_eq!(names(&held, &b), Some(true));
        assert_eq!(names(&held, &other), Some(false));
        assert_eq!(names(&held, &dir.path().join("missing")), Some(false));
        // Another program renames a file of the same length over the name: it is not the file.
        // (Unix; on Windows a rename over a file that is open is the business of the Sandbox.)
        #[cfg(unix)]
        {
            std::fs::rename(&other, &a).unwrap();
            assert_eq!(names(&held, &a), Some(false));
            assert_eq!(names(&held, &b), Some(true));
        }
    }

    #[test]
    fn two_folders_of_one_place_are_on_one_volume() {
        let dir = tempfile::tempdir().unwrap();
        let inner = dir.path().join("inner");
        std::fs::create_dir(&inner).unwrap();
        let volume = volume(dir.path());
        assert!(volume.is_some());
        assert_eq!(volume, super::volume(&inner));
    }
}
