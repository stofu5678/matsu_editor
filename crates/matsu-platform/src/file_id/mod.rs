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

use std::cell::OnceCell;
use std::path::{Path, PathBuf};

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

/// Whether `a` and `b` are the same file: the same path, or the same real path (symbolic links,
/// `.` and `..`, and case where the file system ignores it), or else the same id (see [`FileId`]).
/// A path that does not exist is not the same file as any other path, unless the two paths are
/// equal. A file with no id is the same as another path only by the real path.
///
/// This is the one rule for "the same file" in MATSU Editor. To compare one path with many, use
/// [`SameFileAs`], which resolves that path once.
pub fn same_file(a: &Path, b: &Path) -> bool {
    SameFileAs::new(a).is(b)
}

/// One path to compare with many others by the rule of [`same_file`]. The real path and the id of
/// this path are read the first time they are needed, and only once; the other path is resolved on
/// every call. Nothing is meant to be kept: a save by rename gives a file a new id, so build one of
/// these for one search and drop it.
pub struct SameFileAs<'a, F = fn(&Path) -> Option<FileId>> {
    path: &'a Path,
    real: OnceCell<Option<PathBuf>>,
    id: OnceCell<Option<FileId>>,
    read_id: F,
}

impl<'a> SameFileAs<'a> {
    /// For `path`, reading ids from the OS.
    pub fn new(path: &'a Path) -> Self {
        Self::with_id_reader(path, file_id)
    }
}

impl<'a, F: Fn(&Path) -> Option<FileId>> SameFileAs<'a, F> {
    /// For `path`, with the way to read an id as a parameter (a seam for tests).
    pub fn with_id_reader(path: &'a Path, read_id: F) -> Self {
        Self {
            path,
            real: OnceCell::new(),
            id: OnceCell::new(),
            read_id,
        }
    }

    /// Whether `other` is the same file as the path of `self`.
    pub fn is(&self, other: &Path) -> bool {
        if self.path == other {
            return true;
        }
        let real = self.real.get_or_init(|| self.path.canonicalize().ok());
        if let (Some(real), Ok(other_real)) = (real, other.canonicalize())
            && *real == other_real
        {
            return true;
        }
        let id = self.id.get_or_init(|| (self.read_id)(self.path));
        matches!((id, (self.read_id)(other)), (Some(a), Some(b)) if *a == b)
    }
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

    #[test]
    fn one_search_reads_the_id_of_the_searched_path_once() {
        use std::cell::Cell;
        let reads = Cell::new(0usize);
        let searched_reads = Cell::new(0usize);
        let searched = Path::new("/no/searched.txt");
        let matcher = SameFileAs::with_id_reader(searched, |path| {
            reads.set(reads.get() + 1);
            if path == searched {
                searched_reads.set(searched_reads.get() + 1);
            }
            // the faked ids: "dup.txt" is another name of the searched file
            match path.file_name()?.to_str()? {
                "searched.txt" | "dup.txt" => FileId::new(1, 10),
                "other.txt" => FileId::new(1, 11),
                _ => None,
            }
        });
        let others = ["/no/a/other.txt", "/no/b/other.txt", "/no/c/none.txt"];
        for other in others {
            assert!(!matcher.is(Path::new(other)));
        }
        assert!(matcher.is(Path::new("/no/d/dup.txt")));
        // one read of the searched path, and one for each of the four others
        assert_eq!(searched_reads.get(), 1);
        assert_eq!(reads.get(), 5);
        // an equal path needs no read at all
        assert!(matcher.is(searched));
        assert_eq!(reads.get(), 5);
    }

    #[test]
    fn a_file_without_an_id_is_the_same_as_its_real_path_only() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        std::fs::write(&a, "abc").unwrap();
        let dotted = dir.path().join(".").join("a.txt");
        let no_id = |_: &Path| None;
        assert!(SameFileAs::with_id_reader(&a, no_id).is(&dotted));
        assert!(!SameFileAs::with_id_reader(&a, no_id).is(&dir.path().join("b.txt")));
    }
}
