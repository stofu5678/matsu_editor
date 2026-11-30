//! The device and the inode.

use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use super::FileId;

pub(super) fn file_id(path: &Path) -> Option<FileId> {
    let meta = std::fs::metadata(path).ok()?;
    FileId::new(meta.dev(), meta.ino())
}
