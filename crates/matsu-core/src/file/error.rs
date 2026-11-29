//! Errors of opening and saving.

use std::fmt;
use std::io;
use std::path::PathBuf;

use super::save::UnmappableReport;
use crate::buffer::BufferError;

pub type Result<T> = std::result::Result<T, FileError>;

#[derive(Debug)]
pub enum FileError {
    /// The file is larger than the limit the caller set (or than the address space). Nothing was
    /// read.
    TooLarge { len: u64, max: u64 },
    /// The file is over the size from which files are read by ranges, but its encoding
    /// (ISO-2022-JP, UTF-7) cannot be, and the caller asked to be told before it is read whole
    /// ([`crate::file::OpenOptions::ask_before_whole_read`]). Nothing was read.
    WholeReadNeeded {
        len: u64,
        encoding: crate::encoding::Encoding,
    },
    /// The progress callback asked to stop. A cancelled save leaves the target as it was.
    Cancelled,
    /// Saving was refused because characters cannot be written in the encoding. Nothing was
    /// written. Save again with `allow_unmappable` to write `?` for them (Sakura's "yes").
    Unmappable(UnmappableReport),
    /// The document has no path yet: use `save_as`.
    NoPath,
    /// The target is read-only. Nothing was written.
    ReadOnly,
    /// The disk of the target has less free space than the save is estimated to write (see
    /// `file/space.rs`). Nothing was written.
    NoSpace { needed: u64, available: u64 },
    /// The target is not the file the caller saw (its length, modification time or identity
    /// differ, or it is gone) when the new file was about to replace it: another program wrote to
    /// it meanwhile. Nothing was replaced and the temporary file is removed. See
    /// [`FileStamp`](crate::file::FileStamp).
    Changed,
    /// A huge file (read by ranges) cannot be saved: the folder of the target takes no temporary
    /// file, and a huge file is never written into (ADR-0005, the addendum of 2026-11-29).
    /// Nothing was written. Saving under another name works.
    HugeNeedsTempFile,
    /// Writing into the file itself failed after the old content was copied (ADR-0005, the
    /// addendum of 2026-11-29). `restore` says whether the file is as it was.
    InPlace {
        cause: Box<FileError>,
        restore: Restore,
    },
    /// Reading or writing failed. A temporary file is removed.
    Io(io::Error),
    /// The document could not be built or read.
    Buffer(BufferError),
}

/// What became of the old content when a write into the file itself failed.
#[derive(Debug)]
pub enum Restore {
    /// The copy was written back: the file is as it was, and the copy is removed.
    Done,
    /// Writing the copy back failed too. The file may be half written, and the old content is in
    /// the copy at `copy`, which is kept.
    Failed { copy: PathBuf, error: io::Error },
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { len, max } => write!(
                f,
                "the file is too large to open ({len} bytes; the limit is {max} bytes)"
            ),
            Self::WholeReadNeeded { len, encoding } => write!(
                f,
                "the file ({len} bytes, {encoding:?}) has to be read whole"
            ),
            Self::Cancelled => f.write_str("cancelled"),
            Self::Unmappable(r) => write!(
                f,
                "{} character(s) cannot be written in the chosen encoding",
                r.total
            ),
            Self::NoPath => f.write_str("the document has no file name yet"),
            Self::ReadOnly => f.write_str("the file is read-only"),
            Self::NoSpace { needed, available } => write!(
                f,
                "not enough free space on the disk (up to {needed} bytes are needed; {available} bytes are free)"
            ),
            Self::Changed => f.write_str("the file was changed by another program meanwhile"),
            Self::HugeNeedsTempFile => f.write_str(
                "the file is too large to be written into, and its folder takes no temporary file",
            ),
            Self::InPlace { cause, restore } => match restore {
                Restore::Done => write!(
                    f,
                    "writing into the file failed ({cause}); the file was put back as it was from the copy"
                ),
                Restore::Failed { copy, error } => write!(
                    f,
                    "writing into the file failed ({cause}) and putting it back failed too ({error}); the old content is kept in {}",
                    copy.display()
                ),
            },
            Self::Io(e) => write!(f, "file error: {e}"),
            Self::Buffer(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for FileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Buffer(e) => Some(e),
            Self::InPlace { cause, .. } => Some(&**cause),
            _ => None,
        }
    }
}

impl From<io::Error> for FileError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<BufferError> for FileError {
    fn from(e: BufferError) -> Self {
        match e {
            // Report the size problem the same way whichever layer found it.
            BufferError::SourceTooLarge { len, max } => Self::TooLarge { len, max },
            other => Self::Buffer(other),
        }
    }
}
