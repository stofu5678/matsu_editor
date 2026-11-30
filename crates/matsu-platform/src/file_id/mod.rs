//! Whether two paths are the same file as the OS sees it: the same file system and the same file
//! index, so a hard link to a file is the file, and so is the file under another name.
//!
//! Sakura does not ask (its `CopyFile` just fails on the same file); the backup of MATSU Editor must
//! never write into the file it protects (`CBackupAgent`, `crates/matsu-ui/src/file_ops/backup.rs`).
//!
//! * Unix: the device and the inode.
//! * Windows: the serial number of the volume and the index of the file
//!   (`GetFileInformationByHandle`).

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::path::Path;

/// The identity the OS gives a file: the file system (device, volume serial number) and the file in it
/// (inode, file index). Two files with equal ids are one file.
///
/// An id exists only when the OS gave a real one: a file index of 0 is what FAT and exFAT, and some
/// network file systems, report when they have none, so it makes no id (`None`: unknown, and unknown
/// is never "the same file").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileId {
    volume: u64,
    index: u64,
}

impl FileId {
    /// The id for a file system number and a file number, or `None` when the file number is 0
    /// (the OS gave none).
    pub fn new(volume: u64, index: u64) -> Option<Self> {
        (index != 0).then_some(Self { volume, index })
    }
}

/// The id of the file at `path` (symbolic links are followed), or `None` when the file does not
/// exist, cannot be asked, or the OS gives it no real id.
pub fn file_id(path: &Path) -> Option<FileId> {
    #[cfg(unix)]
    {
        unix::file_id(path)
    }
    #[cfg(windows)]
    {
        windows::file_id(path)
    }
}

/// Whether `a` and `b` are the same file. A path that does not exist is not the same file as any
/// other path, unless the two paths are equal. A file with no id (see [`FileId`]) is not the same
/// file as another path either.
pub fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((file_id(a), file_id(b)), (Some(a), Some(b)) if a == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hard_link_and_a_symbolic_path_are_the_same_file() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        std::fs::write(&a, "abc").unwrap();
        let b = dir.path().join("b.txt");
        std::fs::hard_link(&a, &b).unwrap();
        let c = dir.path().join("c.txt");
        std::fs::write(&c, "abc").unwrap();
        assert!(same_file(&a, &b));
        assert!(same_file(&a, &dir.path().join(".").join("a.txt")));
        assert!(!same_file(&a, &c));
        assert!(!same_file(&a, &dir.path().join("missing")));
        assert!(!same_file(
            &dir.path().join("missing"),
            &dir.path().join("other")
        ));
    }

    #[test]
    fn a_file_index_of_zero_is_no_id_and_never_the_same_file() {
        assert_eq!(FileId::new(1, 0), None);
        assert!(FileId::new(1, 7).is_some());
        assert_eq!(FileId::new(1, 7), FileId::new(1, 7));
        assert_ne!(FileId::new(1, 7), FileId::new(2, 7));
        assert_ne!(FileId::new(1, 7), FileId::new(1, 8));
    }

    #[test]
    fn a_file_has_an_id_that_a_hard_link_shares() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        std::fs::write(&a, "abc").unwrap();
        let b = dir.path().join("b.txt");
        std::fs::hard_link(&a, &b).unwrap();
        assert!(file_id(&a).is_some());
        assert_eq!(file_id(&a), file_id(&b));
        assert_eq!(file_id(&dir.path().join("missing")), None);
    }
}
