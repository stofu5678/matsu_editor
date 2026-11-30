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
    fn two_folders_of_one_place_are_on_one_volume() {
        let dir = tempfile::tempdir().unwrap();
        let inner = dir.path().join("inner");
        std::fs::create_dir(&inner).unwrap();
        let volume = volume(dir.path());
        assert!(volume.is_some());
        assert_eq!(volume, super::volume(&inner));
    }
}
