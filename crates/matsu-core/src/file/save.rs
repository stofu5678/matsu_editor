//! Saving: check, write a temporary file, replace the target.
//!
//! Saving is where user data can be lost (ADR-0014). The order is chosen so that nothing is
//! touched until everything that can be checked has been checked:
//!
//! 1. Refuse a read-only target and a directory.
//! 2. Unless the caller allows it, find the characters the encoding cannot write and refuse
//!    ([`FileError::Unmappable`]) before any file is created.
//! 3. Write the whole content to a new temporary file in the folder of the target (the same file
//!    system, so that the last step is a rename), flush it and ask the OS to put it on disk.
//! 4. Copy what the old file carried (the owner and group and the extended attributes on Unix, the
//!    permissions everywhere), then put the temporary file in place of the target (`replace.rs`:
//!    POSIX `rename`, which is atomic; on Windows `ReplaceFileW`, which keeps the creation time, the
//!    named streams and the ACL of the old file, and the rename for a target that is not there yet).
//!    If any step fails the temporary file is removed and the old file is as it was.
//!
//! # Writing into the file
//!
//! In two cases the file is written in place instead (`in_place.rs`, ADR-0005 addendum of
//! 2026-11-29): the temporary file cannot be created in the folder of the target while the target
//! can be written, and the target has two or more hard links. The old content is copied first,
//! and is written back when the write fails or is stopped. Only the editor's save of a document
//! read whole ([`TextFile::save_as`], [`SaveSnapshot::write`]) does this.
//!
//! A file read by ranges (a huge file), Grep 置換 ([`TextFile::save_as_replacing`],
//! [`StreamWrite`]), [`TextFile::save_copy`] (`F_PUTFILE` of the whole document) and
//! [`write_bytes`] never write in place: the document reads its
//! unedited ranges from the file, and every source and every older generation that reads the file
//! would have to be found and diverted (the user, 2026-11-30). With two or more hard links it is
//! replaced as always, and the report says that the other names keep the old content
//! ([`SaveReport::other_names_keep_old`]); in a folder that takes no temporary file the save is
//! refused ([`FileError::NeedsTempFile`]). Grep 置換 reads the files it replaces in the same run,
//! and a file with links is in its scope under each of its names: a write into the file would
//! be replaced again under the other name.
//!
//! # What this does not do
//!
//! * By default the permissions of the old file are kept, and on Unix its owner and group
//!   ([`Preserve::owner_and_group`]) and its extended attributes ([`Preserve::extended_attributes`]),
//!   both best effort; on Windows `ReplaceFileW` keeps the creation time, the named streams and the
//!   ACL. What is still lost: the file ID, and the macOS ACLs. (A file with hard links is written
//!   in place instead, which keeps everything.) A symbolic link is followed, so the link stays and
//!   its target is replaced.
//! * It does not lock the file or detect that another program changed it after it was opened.
//! * It does not make a backup (Sakura's backup options are another feature).
//! * The check and the replace are not atomic with each other: a file that becomes read-only
//!   between them is replaced anyway if the folder allows it.
//!
//! # Bytes that are copied and bytes that are written
//!
//! If the target encoding is the encoding the document was read in and the line endings are not
//! converted, the unedited parts of the original file are copied byte for byte ([`Chunk::Original`])
//! and only the text added by editing is encoded. Invalid bytes in the original therefore survive.
//!
//! Otherwise (another encoding, or line endings converted) every line is decoded and encoded
//! again. The 256 stand-ins for invalid bytes (`INVALID_BYTE_BASE`) are then written as their raw
//! byte, which is what Sakura does too (`CCodeBase::TextToBin`): the bytes survive, but they are
//! now bytes of the new encoding and usually invalid there as well. They are not reported as
//! unmappable.
//!
//! [`Chunk::Original`]: crate::buffer::Chunk::Original

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::error::{FileError, Result};
use super::in_place::{self, Guarded, Plan, Why};
use super::replace::{self, ReplaceReport};
use super::source::OffsetSource;
use super::space::{self, FreeSpaceProbe};
use super::{Progress, READ_CHUNK, RangedFile, TextFile, no_progress};
use crate::buffer::{
    Chunk, Document, EncodingCodec, INVALID_BYTE_BASE, Pos, ScanOptions, StreamScanner,
    col_to_utf16, utf16_len,
};
use crate::encoding::{Codec, Encoding, Eol};
use std::sync::Arc;

/// How many unmappable characters a report lists (the total is always counted).
pub const MAX_REPORTED: usize = 100;

/// What a save keeps of the file it replaces.
///
/// A save writes a temporary file and renames it over the target (ADR-0005), so the file that ends
/// up on disk is a new file. Everything the old file had that is not copied is lost. The
/// permissions (Unix mode, Windows read-only flag) are always copied. Sakura writes in place and so
/// keeps everything; the choices below say what we can add, one by one, and what each costs. Adding
/// one means a new field here, one function that applies it and one call in `write_file`.
///
/// `Preserve::default()` is the default of [`SaveOptions`]: the permissions, and on Unix the owner
/// and group and the extended attributes (best effort). The struct is
/// `non_exhaustive`: start from `Preserve::default()` and use the `with_*` methods.
///
/// ```
/// use matsu_core::file::Preserve;
/// assert!(Preserve::default().owner_and_group);
/// assert!(!Preserve::default().with_owner_and_group(false).owner_and_group);
/// assert!(Preserve::default().extended_attributes);
/// assert!(!Preserve::default().with_extended_attributes(false).extended_attributes);
/// ```
///
/// # Implemented
///
/// * `owner_and_group` (Unix): `chown` the new file to the owner and group of the old one. Only
///   root can give a file to another owner, and a user can only choose a group they belong to, so
///   this is best effort: what the OS refuses is skipped, and the save still succeeds.
///   It does nothing on Windows. On by default (the user, 2026-11-29).
/// * `extended_attributes` (Unix): copy every extended attribute of the old file to the new one
///   (`xattr.rs`): on Linux `user.*`, the SELinux label and the POSIX ACLs (`system.posix_acl_*`,
///   copied as they are), on macOS Finder tags, `com.apple.quarantine` and the resource fork.
///   Best effort: what the OS refuses is skipped and the save still succeeds. It does nothing on
///   Windows, where the replace itself keeps the creation time, the named streams and the ACL
///   (`replace.rs`; not a choice, `ReplaceFileW` does it). On by default.
///
/// # Future choices
///
/// * ACLs (POSIX ACLs, macOS ACLs, Windows security descriptors): needs OS calls beyond the standard
///   library. On Windows the new file gets the ACL inherited from the folder, which is usually
///   what is wanted, so copying is only needed for files with a hand-made ACL.
/// * Writing in place (Sakura's way): keeps the inode, hard links, owner, xattrs, ACLs and streams
///   at once, but a crash or a full disk during the write leaves a half-written file. It would be a
///   different save strategy rather than another flag here, and is the one choice that gives up
///   the safety that ADR-0005 chose.
///
/// # Settings
///
/// A `matsu.ini` key comes with the settings work, in a MATSU-only section (ADR-0010) so that Sakura
/// does not see it: `[MATSU] SavePreserveOwnerGroup=0|1` (on when the key is absent), and one more key per
/// choice, named `SavePreserve<Choice>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Preserve {
    /// Give the new file the owner and group of the old one (Unix only; best effort). On by
    /// default.
    pub owner_and_group: bool,
    /// Copy the extended attributes of the old file to the new one (Unix only; best effort). On by
    /// default.
    pub extended_attributes: bool,
}

impl Default for Preserve {
    fn default() -> Self {
        Self {
            owner_and_group: true,
            extended_attributes: true,
        }
    }
}

impl Preserve {
    /// Sets [`Preserve::owner_and_group`].
    #[must_use]
    pub fn with_owner_and_group(mut self, on: bool) -> Self {
        self.owner_and_group = on;
        self
    }

    /// Sets [`Preserve::extended_attributes`].
    #[must_use]
    pub fn with_extended_attributes(mut self, on: bool) -> Self {
        self.extended_attributes = on;
        self
    }
}

/// What a caller saw of a file before it read it: the length, the modification time and, where the
/// OS gives it cheaply (Unix), the identity (device and inode). Taken with [`FileStamp::of`] and
/// given back to a write ([`SaveOptions::unchanged_since`], [`StreamWrite::expect_unchanged`]) so
/// that a file that another program changed while the new content was made is not replaced.
///
/// What it cannot see: a write that keeps the length and lands within the resolution of the time
/// stamp (FAT keeps 2 s; others a few ms to 100 ns), and on Windows a file replaced by another
/// one of the same length and time (there the identity is not compared).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStamp {
    len: u64,
    modified: Option<std::time::SystemTime>,
    #[cfg(unix)]
    id: (u64, u64),
}

impl FileStamp {
    /// The stamp of the file at `path` (a symbolic link is followed, as a save does).
    ///
    /// # Errors
    ///
    /// When the file cannot be looked at.
    pub fn of(path: &Path) -> io::Result<Self> {
        Ok(Self::from_metadata(&fs::metadata(path)?))
    }

    fn from_metadata(meta: &fs::Metadata) -> Self {
        Self {
            len: meta.len(),
            modified: meta.modified().ok(),
            #[cfg(unix)]
            id: {
                use std::os::unix::fs::MetadataExt;
                (meta.dev(), meta.ino())
            },
        }
    }

    /// Whether the file at `real` (already resolved) is still the one stamped.
    fn holds(&self, real: &Path) -> bool {
        fs::metadata(real).is_ok_and(|meta| Self::from_metadata(&meta) == *self)
    }
}

/// The last look before the rename (or before the write into the file): fails with
/// [`FileError::Changed`] when the target is not what `expect` stamped (a file that is gone
/// included).
pub(super) fn ensure_unchanged(real: &Path, expect: Option<&FileStamp>) -> Result<()> {
    match expect {
        Some(stamp) if !stamp.holds(real) => Err(FileError::Changed),
        _ => Ok(()),
    }
}

/// How to save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveOptions {
    /// The encoding to write.
    pub encoding: Encoding,
    /// Write the BOM. Ignored for encodings that have none (`Encoding::bom` is empty).
    pub bom: bool,
    /// Convert every line ending to this one while writing. `None` keeps them as they are
    /// (a plain save in Sakura). The last line, which has no ending, stays without one.
    pub eol: Option<Eol>,
    /// Save even if characters cannot be written in `encoding`: they become `?` (Sakura's "yes").
    pub allow_unmappable: bool,
    /// What to keep of the file that is replaced, besides its permissions.
    pub preserve: Preserve,
    /// Tells the free space of the folder of the target, for the check before anything is written
    /// ([`FileError::NoSpace`]). `None` takes the probe of the process
    /// ([`set_default_free_space_probe`](super::set_default_free_space_probe)), and no check
    /// when there is none.
    pub free_space: Option<FreeSpaceProbe>,
    /// The state of the target when the caller read it. When it is set, the save looks at the
    /// target again right before the new file replaces it, and fails with
    /// [`FileError::Changed`] (leaving the target as it is) when it is not that file any more.
    /// `None` (the editor's own save) replaces whatever is there.
    pub unchanged_since: Option<FileStamp>,
}

impl SaveOptions {
    /// A plain save ("上書き保存"): the encoding and BOM of the file. Line endings are kept as they
    /// are, unless an earlier save converted them ([`TextFile::eol_on_save`]).
    pub fn keep(file: &TextFile) -> Self {
        Self {
            encoding: file.encoding,
            bom: file.bom,
            eol: file.eol_on_save,
            allow_unmappable: false,
            preserve: Preserve::default(),
            free_space: None,
            unchanged_since: None,
        }
    }

    /// Save in another encoding. The BOM is on or off as Sakura's `m_bIsBomDefOn` says for it
    /// (`CDocFileOperation::FileSaveAs`).
    pub fn for_encoding(encoding: Encoding) -> Self {
        Self {
            encoding,
            bom: encoding.bom_default_on(),
            eol: None,
            allow_unmappable: false,
            preserve: Preserve::default(),
            free_space: None,
            unchanged_since: None,
        }
    }
}

/// A character that the encoding cannot write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnmappableChar {
    /// Where it is. `col` is a byte column of the decoded text of the line. A line ending that
    /// cannot be written is at the end of the text of its line.
    pub pos: Pos,
    /// The column in UTF-16 units, which is what Sakura shows (`CCodeChecker::OnCheckSave`).
    pub col_utf16: usize,
    pub ch: char,
}

/// The characters that cannot be written, found before anything is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnmappableReport {
    /// How many characters there are in all.
    pub total: usize,
    /// The first [`MAX_REPORTED`] of them, in document order.
    pub first: Vec<UnmappableChar>,
}

impl UnmappableReport {
    /// Counts one more character. `make` builds the entry and only runs while the list is not
    /// full, so a line with very many problems is not scanned again for each of them.
    fn push_with(&mut self, make: impl FnOnce() -> UnmappableChar) {
        self.total += 1;
        if self.first.len() < MAX_REPORTED {
            self.first.push(make());
        }
    }
}

/// What a save did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveReport {
    pub bytes_written: u64,
    /// The document of a file read by ranges now reads the file that was written, which is a new
    /// file: [`TextFile::take_rebased`] gives it. The old file is read by what refers to the old
    /// document (the undo history) and is closed when they are gone.
    pub rebased: bool,
    /// The new file has other text than the document had (another encoding or line endings, or
    /// characters written as `?`), so the document is the new file read again and the undo
    /// history of the old one must be dropped: its positions mean something else now.
    /// Only with `rebased`.
    pub reloaded: bool,
    /// How many characters were written as `?` because the encoding cannot write them (only with
    /// `allow_unmappable`; Sakura's `SAVED_LOSESOME`).
    pub substituted: usize,
    /// How many characters were silently written as the nearest character that Windows gives
    /// (the best-fit tables of Latin1, Shift_JIS, EUC and ISO-2022-JP; Sakura does not warn about
    /// them, so nothing shows it to the user). Only counted for a document read by ranges, where
    /// it makes the document the new file read again (`reloaded`).
    pub approximated: usize,
    /// The file has two or more names (hard links) and a huge file is replaced, never written
    /// into: the other names keep the old content. The caller tells the user.
    pub other_names_keep_old: bool,
    /// What the replace could not do (Windows): the caller tells the user.
    pub replace: ReplaceReport,
}

impl TextFile {
    /// Finds the characters that `options` cannot write. Nothing is written. Call it to ask the
    /// user before [`TextFile::save`] (which does the same check itself and refuses).
    pub fn check_save(
        &self,
        options: &SaveOptions,
        progress: Progress<'_>,
    ) -> Result<UnmappableReport> {
        self.ensure_complete()?;
        check(&self.document, self.source_encoding(), options, progress)
    }

    /// A document that shows only the scanned start of a file ([`Document::is_read_only`]) is
    /// never written: the file would lose the rest.
    fn ensure_complete(&self) -> Result<()> {
        if self.document.is_read_only() {
            return Err(FileError::Buffer(crate::buffer::BufferError::ReadOnly));
        }
        Ok(())
    }

    /// Saves to the path of the file. Fails with [`FileError::NoPath`] for a new document.
    pub fn save(&mut self, options: &SaveOptions, progress: Progress<'_>) -> Result<SaveReport> {
        let path = self.path.clone().ok_or(FileError::NoPath)?;
        self.save_as(path, options, progress)
    }

    /// Saves to `path`. When it succeeds the document takes the path, the encoding, the BOM and
    /// the line ending of `options` for later saves (`CSaveAgent::OnSave`). When it fails, nothing
    /// of the document changes.
    pub fn save_as(
        &mut self,
        path: impl Into<PathBuf>,
        options: &SaveOptions,
        progress: Progress<'_>,
    ) -> Result<SaveReport> {
        let path = path.into();
        let written = self.save_snapshot()?.write(&path, options, progress)?;
        Ok(self.finish_save_as(path, options, written))
    }

    /// [`TextFile::save_as`] for a caller that must never have the file written into: the new
    /// content is a new file that replaces the target (Grep 置換: it finds a file with links under
    /// each name and replaces each name, which a write into the file would do twice). The
    /// document is not saved when the folder takes no temporary file ([`FileError::NeedsTempFile`]),
    /// and [`SaveReport::other_names_keep_old`] is set when the target has other names. There is
    /// no way to ask this function for a write into the file.
    pub fn save_as_replacing(
        &mut self,
        path: impl Into<PathBuf>,
        options: &SaveOptions,
        progress: Progress<'_>,
    ) -> Result<SaveReport> {
        let path = path.into();
        let written =
            self.save_snapshot()?
                .write_placed(&path, options, progress, Placement::ReplaceOnly)?;
        Ok(self.finish_save_as(path, options, written))
    }

    /// What a save of the document needs, taken so that the work can run elsewhere (another
    /// thread, while the window goes on drawing): the check ([`SaveSnapshot::check_save`]) and the
    /// write ([`SaveSnapshot::write`]) are slow for a big file. The document must not change
    /// between this and [`TextFile::finish_save_as`]. Fails for a document that shows only the
    /// scanned start of a file.
    pub fn save_snapshot(&self) -> Result<SaveSnapshot> {
        self.ensure_complete()?;
        Ok(SaveSnapshot {
            document: self.document.clone(),
            source_encoding: self.source_encoding(),
            ranged: self.ranged,
            scan_options: self.scan_options,
        })
    }

    /// Makes the file what a save did: [`TextFile::save_as`] after the write. The document takes
    /// the path, the encoding, the BOM and the line ending of `options` for later saves
    /// (`CSaveAgent::OnSave`).
    pub fn finish_save_as(
        &mut self,
        path: PathBuf,
        options: &SaveOptions,
        written: Written,
    ) -> SaveReport {
        let Written {
            mut report,
            document,
        } = written;
        if let Some(document) = document {
            // The document reads the file that was written from now on (ADR-0020, chapter 4,
            // plan A). The old document stays valid for whoever holds it (the undo history).
            // The history is kept only when the new file certainly has the text of the document.
            // In an encoding where bytes of the original and of added text can join into one
            // character (a Shift_JIS lead byte at the end of a piece, UTF-16 surrogates), it may
            // not: the file is read again then.
            report.reloaded = !copies_original(self.source_encoding(), options)
                || report.substituted > 0
                || report.approximated > 0
                || !pieces_never_join(options.encoding);
            report.rebased = true;
            self.document = document;
            self.source_encoding = options.encoding;
            self.rebased = true;
        }
        self.path = Some(path);
        self.encoding = options.encoding;
        self.bom = options.bom;
        if let Some(eol) = options.eol {
            // Sakura converts the lines of the document itself, so a later plain save keeps the
            // converted endings. We only convert while writing, so remember to do it again.
            self.new_line = eol;
        }
        // The next plain save writes the endings as this one did, unless the document is the file
        // that has them now.
        self.eol_on_save = if report.reloaded { None } else { options.eol };
        report
    }

    /// Writes a copy of the document to `path` and changes nothing of the document: not its path,
    /// encoding or line ending, and it goes on reading the file it read ([`TextFile::save_as`]
    /// does all that; this is for `F_PUTFILE`). The path can be any file, so the copy is a new file
    /// that replaces it: it never writes into the file (a file with links is replaced and the
    /// other names keep the old content; a folder that takes no temporary file is refused with
    /// [`FileError::NeedsTempFile`]).
    pub fn save_copy(
        &mut self,
        path: impl Into<PathBuf>,
        options: &SaveOptions,
        progress: Progress<'_>,
    ) -> Result<SaveReport> {
        let path = path.into();
        self.ensure_complete()?;
        let (report, _) = write_file(
            &self.document,
            self.source_encoding(),
            &path,
            options,
            progress,
            None,
            Placement::ReplaceOnly,
        )?;
        Ok(report)
    }

    /// The document that [`TextFile::save_as`] put in place of the old one when it reported
    /// [`SaveReport::rebased`], once. For a caller that keeps the document elsewhere and only
    /// lends it to the file (`self.document` already is it).
    pub fn take_rebased(&mut self) -> Option<Document> {
        std::mem::take(&mut self.rebased).then(|| self.document.clone())
    }
}

/// What a save needs of a [`TextFile`] ([`TextFile::save_snapshot`]). It owns a cheap copy of the
/// document (the pieces are shared), so it can be sent to another thread: the slow parts of a save
/// run on it, and the file takes the result with [`TextFile::finish_save_as`].
#[derive(Debug)]
pub struct SaveSnapshot {
    document: Document,
    source_encoding: Encoding,
    ranged: bool,
    scan_options: ScanOptions,
}

/// What [`SaveSnapshot::write`] did, for [`TextFile::finish_save_as`].
#[derive(Debug)]
pub struct Written {
    report: SaveReport,
    document: Option<Document>,
}

impl SaveSnapshot {
    /// Finds the characters that `options` cannot write ([`TextFile::check_save`]).
    pub fn check_save(
        &self,
        options: &SaveOptions,
        progress: Progress<'_>,
    ) -> Result<UnmappableReport> {
        check(&self.document, self.source_encoding, options, progress)
    }

    /// Whether the document has line endings of more than one kind
    /// ([`TextFile::has_mixed_line_endings`]); `progress` may stop it ([`FileError::Cancelled`]).
    pub fn has_mixed_line_endings(&self, progress: Progress<'_>) -> Result<bool> {
        mixed_line_endings(&self.document, self.source_encoding, progress)
    }

    /// Writes the file, and makes the document over it for a file read by ranges when that can be
    /// done as the bytes are written. `progress` may stop the write (`ControlFlow::Break`): the
    /// target is then as it was ([`FileError::Cancelled`]).
    pub fn write(
        &self,
        path: &Path,
        options: &SaveOptions,
        progress: Progress<'_>,
    ) -> Result<Written> {
        self.write_placed(path, options, progress, Placement::InPlaceAllowed)
    }

    fn write_placed(
        &self,
        path: &Path,
        options: &SaveOptions,
        progress: Progress<'_>,
        placement: Placement,
    ) -> Result<Written> {
        let placement = placement_for(self.ranged, placement);
        // The line endings of the new file are found with the setting that made the lines of the
        // document; a document that has lines of both settings is not made again.
        // A line ending that the setting does not know (NEL, LS, PS with the setting off) would
        // join the lines when the file is read again: the caller converts the document instead.
        let unknown_eol =
            |ext_eol: bool| !ext_eol && matches!(options.eol, Some(Eol::Nel | Eol::Ls | Eol::Ps));
        let rebase = self
            .ranged
            .then(|| self.document.uniform_ext_eol())
            .flatten()
            .filter(|&ext_eol| !unknown_eol(ext_eol))
            .map(|ext_eol| ScanOptions {
                ext_eol,
                ..self.scan_options
            });
        let (report, document) = write_file(
            &self.document,
            self.source_encoding,
            path,
            options,
            progress,
            rebase,
            placement,
        )?;
        Ok(Written { report, document })
    }
}

impl TextFile {
    /// Whether the document has line endings of more than one kind (`_CheckSavingEolcode` in
    /// `sakura_core/env/CCodeChecker.cpp`). Sakura asks "unify the line endings?" when this is true
    /// and the save does not convert them. It compares every line ending with the first line's.
    pub fn has_mixed_line_endings(&self) -> Result<bool> {
        mixed_line_endings(&self.document, self.source_encoding(), &mut no_progress)
    }
}

fn mixed_line_endings(
    document: &Document,
    source: Encoding,
    progress: Progress<'_>,
) -> Result<bool> {
    let mut first = None;
    let mut mixed = false;
    walk_events(document, source, 0, progress, &mut |event| {
        if let Event::Eol(eol) = event
            && !mixed
        {
            match first {
                None => first = Some(eol),
                Some(f) => mixed = f != eol,
            }
        }
        Ok(())
    })?;
    Ok(mixed)
}

/// Whether the unedited original bytes can be copied as they are.
fn copies_original(source: Encoding, options: &SaveOptions) -> bool {
    options.encoding == source && options.eol.is_none()
}

fn check(
    doc: &Document,
    source: Encoding,
    options: &SaveOptions,
    progress: Progress<'_>,
) -> Result<UnmappableReport> {
    let codec = options.encoding.codec();
    let mut scratch = Vec::new();
    if copies_original(source, options) {
        // Only added text is encoded, and the original is in the target encoding. If none of
        // the added text is a problem there is nothing to report and no need to decode the file.
        let mut clean = true;
        let mut done = 0u64;
        'scan: for chunk in doc.chunks_added() {
            if let Chunk::Added(text) = chunk? {
                for part in slices(&text) {
                    scratch.clear();
                    if codec.encode(part, &mut scratch).is_err() {
                        clean = false;
                        break 'scan;
                    }
                    done += part.len() as u64;
                    // The total is not known before the scan, so it is reported as the amount so far.
                    if progress(done, done).is_break() {
                        return Err(FileError::Cancelled);
                    }
                }
            }
        }
        if clean {
            return Ok(UnmappableReport::default());
        }
    }

    // Decode in bounded slices to find where the problems are. A line is never held whole, so a
    // file without line breaks does not need memory for its whole text.
    let total = total_len(doc)?;
    let mut report = UnmappableReport::default();
    let (mut line, mut col, mut col16) = (0usize, 0usize, 0usize);
    walk_events(doc, source, total, progress, &mut |event| {
        scratch.clear();
        match event {
            Event::Text(text) => {
                if let Err(e) = codec.encode(text, &mut scratch) {
                    for offset in e.offsets {
                        if let Some(ch) = text.get(offset..).and_then(|s| s.chars().next()) {
                            report.push_with(|| UnmappableChar {
                                pos: Pos::new(line, col + offset),
                                col_utf16: col16 + col_to_utf16(text, offset),
                                ch,
                            });
                        }
                    }
                }
                col += text.len();
                col16 += utf16_len(text);
            }
            Event::Eol(kind) => {
                let eol = options.eol.unwrap_or(kind);
                if codec.encode(eol.as_str(), &mut scratch).is_err() {
                    report.push_with(|| UnmappableChar {
                        pos: Pos::new(line, col),
                        col_utf16: col16,
                        ch: eol.as_str().chars().next().unwrap_or('\n'),
                    });
                }
                line += 1;
                col = 0;
                col16 = 0;
            }
        }
        Ok(())
    })?;
    Ok(report)
}

/// A piece of the text of the document: text without line endings, or one line ending.
enum Event<'a> {
    Text(&'a str),
    Eol(Eol),
}

/// Finds line endings in text that arrives in slices (a CR at the end of a slice may be joined
/// with an LF at the start of the next). NEL, LS and PS are line endings only when `ext_eol` is
/// set (the setting of the document, `m_bEnableExtEol`); the added text of a document is UTF-8
/// whatever the file's encoding is, and the codecs that cannot decode to them never produce them.
#[derive(Default)]
struct EolScanner {
    pending_cr: bool,
    ext_eol: bool,
}

impl EolScanner {
    fn scan<'a>(
        &mut self,
        mut text: &'a str,
        f: &mut dyn FnMut(Event<'a>) -> Result<()>,
    ) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        if self.pending_cr {
            self.pending_cr = false;
            if let Some(rest) = text.strip_prefix('\n') {
                f(Event::Eol(Eol::CrLf))?;
                text = rest;
            } else {
                f(Event::Eol(Eol::Cr))?;
            }
        }
        let bytes = text.as_bytes();
        let (mut start, mut i) = (0, 0);
        while i < bytes.len() {
            let (kind, len) = match bytes[i] {
                b'\n' => (Eol::Lf, 1),
                b'\r' => match bytes.get(i + 1) {
                    Some(b'\n') => (Eol::CrLf, 2),
                    Some(_) => (Eol::Cr, 1),
                    None => {
                        // The last unit of the slice: the next slice decides.
                        if i > start {
                            f(Event::Text(&text[start..i]))?;
                        }
                        self.pending_cr = true;
                        return Ok(());
                    }
                },
                0xC2 if self.ext_eol && bytes.get(i + 1) == Some(&0x85) => (Eol::Nel, 2),
                0xE2 if self.ext_eol && bytes.get(i + 1) == Some(&0x80) => match bytes.get(i + 2) {
                    Some(0xA8) => (Eol::Ls, 3),
                    Some(0xA9) => (Eol::Ps, 3),
                    _ => {
                        i += 1;
                        continue;
                    }
                },
                _ => {
                    i += 1;
                    continue;
                }
            };
            if i > start {
                f(Event::Text(&text[start..i]))?;
            }
            f(Event::Eol(kind))?;
            i += len;
            start = i;
        }
        if start < text.len() {
            f(Event::Text(&text[start..]))?;
        }
        Ok(())
    }

    fn finish(&mut self, f: &mut dyn FnMut(Event<'_>) -> Result<()>) -> Result<()> {
        if std::mem::take(&mut self.pending_cr) {
            f(Event::Eol(Eol::Cr))?;
        }
        Ok(())
    }
}

/// The number of bytes in the pieces of the document (the total for progress reports). It is the
/// sum the document keeps for its pieces: reading every piece only to count it would double the
/// reads of a save.
fn total_len(doc: &Document) -> Result<u64> {
    Ok(doc.raw_len() as u64)
}

/// Decodes the document in slices of about `READ_CHUNK` bytes (cut at the character boundaries of
/// the original's encoding, so that decoding a slice gives what decoding the whole would) and
/// hands them to `f` as text and line endings. Reports progress after each slice and stops when
/// asked to, also in the middle of a very long line.
fn walk_events(
    doc: &Document,
    source: Encoding,
    total: u64,
    progress: Progress<'_>,
    f: &mut dyn FnMut(Event<'_>) -> Result<()>,
) -> Result<()> {
    let codec = source.codec();
    let mut scanner = EolScanner::default();
    let mut buf = String::new();
    let mut done = 0u64;
    let mut chunks = doc.chunks();
    while let Some(next) = chunks.next_with_ext_eol() {
        // Each chunk is scanned under the setting its line endings were found with (Sakura writes
        // every line with the ending recorded when it was made, `CDocLine::m_cEol`).
        let (chunk, ext_eol) = next?;
        scanner.ext_eol = ext_eol;
        match chunk {
            Chunk::Original(bytes) => {
                let mut i = 0;
                while i < bytes.len() {
                    let mut j = i;
                    while j < bytes.len() && (j == i || j - i < READ_CHUNK) {
                        j += codec.char_len(&bytes, j).clamp(1, bytes.len() - j);
                    }
                    buf.clear();
                    codec.decode(&bytes[i..j], &mut buf);
                    scanner.scan(&buf, f)?;
                    done += (j - i) as u64;
                    if progress(done, total).is_break() {
                        return Err(FileError::Cancelled);
                    }
                    i = j;
                }
            }
            Chunk::Added(text) => {
                for part in slices(&text) {
                    scanner.scan(part, f)?;
                    done += part.len() as u64;
                    if progress(done, total).is_break() {
                        return Err(FileError::Cancelled);
                    }
                }
            }
        }
    }
    scanner.finish(f)
}

/// Cuts `text` into slices of about `READ_CHUNK` bytes at char boundaries.
fn slices(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let mut n = rest.len().min(READ_CHUNK);
        while !rest.is_char_boundary(n) {
            n -= 1;
        }
        let (head, tail) = rest.split_at(n);
        rest = tail;
        Some(head)
    })
}

/// Counts the bytes that pass through.
#[derive(Debug)]
struct Counting<W> {
    inner: W,
    written: u64,
    /// Finds the line endings of what is written (not of what was written before it was set), so
    /// that the new file need not be read again. A failure only drops it: the save goes on.
    scan: Option<StreamScanner>,
}

impl<W: Write> Write for Counting<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.written += n as u64;
        if let Some(scan) = &mut self.scan
            && scan.feed(&buf[..n]).is_err()
        {
            self.scan = None;
        }
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// A temporary file that is removed when dropped, unless it was renamed away (or, for the copy of a
/// write into the file, unless it may be the only copy of the old content).
#[derive(Debug)]
pub(super) struct TempFile {
    pub(super) path: PathBuf,
    keep: bool,
}

impl TempFile {
    /// Leaves the file where it is when this is dropped (it was renamed away, or it may be the only
    /// copy of the old content).
    pub(super) fn keep_on_drop(&mut self) {
        self.keep = true;
    }

    /// Removes the file when this is dropped (the default).
    pub(super) fn remove_on_drop(&mut self) {
        self.keep = false;
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if self.keep {
            return;
        }
        // A file that was just written can be held for a moment by a scanner or an indexer
        // (Windows refuses the removal then), and a cancelled save must not leave its file in the
        // folder: try again for a short, bounded time (this runs on the thread of the write).
        for attempt in 0..20 {
            match fs::remove_file(&self.path) {
                Ok(()) => return,
                Err(e) if e.kind() == io::ErrorKind::NotFound => return,
                Err(_) if attempt == 19 => return,
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
    }
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Creates a new file in `dir` that did not exist (`create_new`, so another file is never
/// overwritten by accident).
///
/// On Unix `mode` (the mode of the file being replaced) is applied at creation, so that the new
/// content is never readable by more users than the old content was, not even for a moment. The
/// umask can only remove bits from it; the exact mode is set before the rename.
fn create_temp(dir: &Path, mode: Option<&fs::Permissions>) -> io::Result<(File, TempFile)> {
    create_named(dir, "save", mode)
}

/// [`create_temp`] with a word of its own in the name (`label`): `save` for the new file of a
/// replace, `keep` for the copy of a write into the file.
pub(super) fn create_named(
    dir: &Path,
    label: &str,
    mode: Option<&fs::Permissions>,
) -> io::Result<(File, TempFile)> {
    let mut last = None;
    for _ in 0..100 {
        let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".matsu-{label}-{}-{n}.tmp", std::process::id()));
        let mut options = File::options();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if let Some(mode) = mode {
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            options.mode(mode.mode());
        }
        #[cfg(not(unix))]
        let _ = mode;
        match options.open(&path) {
            Ok(file) => return Ok((file, TempFile { path, keep: false })),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap_or_else(|| io::Error::other("cannot create a temporary file")))
}

#[cfg(test)]
thread_local! {
    /// Makes [`copy_chunks`] cut as saves did before (at character boundaries), as the reference
    /// that the tests compare the new cut with.
    pub(super) static REFERENCE_CHUNKS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The pieces of the document for a save that copies the original bytes. The original is cut
/// without a walk over its characters (a character walk of every byte costs more than the copy);
/// for UTF-8 at the start of a sequence, which the check for invalid bytes needs.
fn copy_chunks(doc: &Document, encoding: Encoding) -> crate::buffer::Chunks<'_> {
    #[cfg(test)]
    if REFERENCE_CHUNKS.with(std::cell::Cell::get) {
        return doc.chunks();
    }
    doc.chunks_raw(encoding == Encoding::Utf8)
}

/// Whether a save counts the silent best-fit characters: only for a document read by ranges (the
/// others report them in the check before the save) and only for an encoding that has a best-fit
/// table (for any other `encode_exact` is `encode`, so the count would encode every piece twice
/// for nothing).
pub(super) fn counts_best_fit(ranged: bool, codec: &dyn Codec) -> bool {
    ranged && codec.has_best_fit()
}

/// Buffers that `count_approximated` reuses from one piece to the next.
#[derive(Default)]
struct FitBuffers {
    exact: Vec<u8>,
    with: Vec<u8>,
    without: Vec<u8>,
}

/// How many characters `codec` writes as a best-fit character (silently) in `text`: the ones that
/// its exact encoding refuses and its encoding writes without a report. `scratch` holds the
/// encoding of `text`.
fn count_approximated(
    codec: &dyn Codec,
    text: &str,
    scratch: &[u8],
    buffers: &mut FitBuffers,
) -> usize {
    let FitBuffers {
        exact,
        with,
        without,
    } = buffers;
    // Most text has none: one comparison of the whole piece says so.
    exact.clear();
    let _ = codec.encode_exact(text, exact);
    if exact.as_slice() == scratch {
        return 0;
    }
    text.chars()
        .filter(|c| !c.is_ascii())
        .filter(|c| {
            let mut buf = [0u8; 4];
            let one = c.encode_utf8(&mut buf);
            with.clear();
            without.clear();
            let reported = codec.encode(one, with).is_err();
            let _ = codec.encode_exact(one, without);
            !reported && with != without
        })
        .count()
}

/// What `write_body` counted: the characters that became `?`, and the ones written as a best-fit
/// character without a report (only for a document read by ranges).
#[derive(Clone, Copy, Default)]
struct Counts {
    substituted: usize,
    approximated: usize,
}

/// Writes the content of the document into `out`, and counts the characters that did not fit.
fn write_body(
    doc: &Document,
    source: Encoding,
    options: &SaveOptions,
    out: &mut dyn Write,
    progress: Progress<'_>,
    invalid_original: &mut bool,
) -> Result<Counts> {
    let codec = options.encoding.codec();
    let mut counts = Counts::default();
    let count_fits = counts_best_fit(doc.is_ranged(), codec);
    let mut fit_buffers = FitBuffers::default();
    // Added text can hold stand-ins for invalid bytes too (pasted from the document): they are
    // written as the raw bytes, which can join with what is next to them.
    let mut invalid_added = false;
    let mut pending = String::new();
    let mut scratch = Vec::new();
    let mut flush = |pending: &mut String, out: &mut dyn Write| -> Result<()> {
        if pending.is_empty() {
            return Ok(());
        }
        if pending
            .chars()
            .any(|c| (INVALID_BYTE_BASE..INVALID_BYTE_BASE + 256).contains(&u32::from(c)))
        {
            invalid_added = true;
        }
        scratch.clear();
        if let Err(e) = codec.encode(pending, &mut scratch) {
            counts.substituted += e.offsets.len();
        }
        if count_fits {
            counts.approximated += count_approximated(codec, pending, &scratch, &mut fit_buffers);
        }
        out.write_all(&scratch)?;
        pending.clear();
        Ok(())
    };

    if copies_original(source, options) {
        let total = total_len(doc)?;
        let mut done = 0u64;
        for chunk in copy_chunks(doc, options.encoding) {
            match chunk? {
                Chunk::Original(bytes) => {
                    // Invalid bytes shown as stand-ins can join into a character once what was
                    // between them is gone (UTF-8: `C2 x A2` without the `x`).
                    if !*invalid_original
                        && options.encoding == Encoding::Utf8
                        && std::str::from_utf8(&bytes).is_err()
                    {
                        *invalid_original = true;
                    }
                    // Text added just before is written first (it comes before in the document).
                    flush(&mut pending, out)?;
                    for part in bytes.chunks(READ_CHUNK) {
                        out.write_all(part)?;
                        done += part.len() as u64;
                        if progress(done, total).is_break() {
                            return Err(FileError::Cancelled);
                        }
                    }
                }
                Chunk::Added(text) => {
                    // One piece can be huge (a big paste, or a whole file of a stateful
                    // encoding), so it is taken in slices to keep the buffers small.
                    for part in slices(&text) {
                        pending.push_str(part);
                        done += part.len() as u64;
                        if pending.len() >= READ_CHUNK {
                            flush(&mut pending, out)?;
                            if progress(done, total).is_break() {
                                return Err(FileError::Cancelled);
                            }
                        }
                    }
                }
            }
        }
        flush(&mut pending, out)?;
        *invalid_original |= invalid_added;
        return Ok(counts);
    }

    let total = total_len(doc)?;
    walk_events(doc, source, total, progress, &mut |event| {
        match event {
            Event::Text(text) => pending.push_str(text),
            Event::Eol(kind) => pending.push_str(options.eol.unwrap_or(kind).as_str()),
        }
        if pending.len() >= READ_CHUNK {
            flush(&mut pending, out)?;
        }
        Ok(())
    })?;
    flush(&mut pending, out)?;
    Ok(counts)
}

/// Follows symbolic links (also dangling ones) so that the link itself is kept and the file it
/// points to is replaced. A path that does not exist is used as it is.
fn resolve_target(path: &Path) -> io::Result<PathBuf> {
    let mut current = path.to_path_buf();
    for _ in 0..40 {
        match fs::symlink_metadata(&current) {
            Ok(meta) if meta.file_type().is_symlink() => {
                let link = fs::read_link(&current)?;
                current = match current.parent() {
                    Some(parent) => parent.join(link),
                    None => link,
                };
            }
            _ => return Ok(current),
        }
    }
    Err(io::Error::other("too many levels of symbolic links"))
}

/// A new file that will be renamed over the target.
struct Replace {
    file: File,
    temp: TempFile,
    /// The target has two or more names, and they keep the old content.
    linked: bool,
}

/// How a file is put in place of the target: a new file that is renamed over it, or a write into
/// the target itself (see `in_place.rs`).
enum Mode {
    Replace(Replace),
    InPlace(Why),
}

/// Where a save may put the new content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placement {
    /// A new file replaces the target, or the target is written into in the two cases of
    /// `in_place.rs`: the editor's save.
    InPlaceAllowed,
    /// Only a new file that replaces the target: Grep 置換.
    ReplaceOnly,
}

/// Where a save of a document may put the new content: a document read by ranges is never
/// written into, whatever the caller asks. The one value for the gate and for the rebase
/// (`ranged`), so that they cannot disagree.
fn placement_for(ranged: bool, wanted: Placement) -> Placement {
    if ranged {
        Placement::ReplaceOnly
    } else {
        wanted
    }
}

/// The new file for a replace. For a save that never writes into the file (a huge file, Grep
/// 置換, [`StreamWrite`]): where the folder takes no temporary file, and the target could be
/// written, it is refused ([`FileError::NeedsTempFile`]); a target with two or more names is
/// replaced, and the other names keep the old content (`linked`).
fn choose_replace(
    real: &Path,
    dir: &Path,
    existing: Option<&fs::Metadata>,
    permissions: Option<&fs::Permissions>,
) -> Result<Replace> {
    let linked = existing.is_some() && in_place::has_other_names(real);
    match create_temp(dir, permissions) {
        Ok((file, temp)) => Ok(Replace { file, temp, linked }),
        Err(e) if existing.is_some() && in_place::is_no_temp(&e, real) => {
            Err(FileError::NeedsTempFile)
        }
        Err(e) => Err(e.into()),
    }
}

/// Chooses between the replace and the write into the file, for the saves that may write into it.
/// The replace is the way; the write into the file is for a file with two or more names, and for
/// a folder that does not take the temporary file while the file itself can be written (a target
/// that does not exist yet has neither).
fn choose_mode(
    real: &Path,
    dir: &Path,
    existing: Option<&fs::Metadata>,
    permissions: Option<&fs::Permissions>,
) -> Result<Mode> {
    if existing.is_some() && in_place::has_other_names(real) {
        return Ok(Mode::InPlace(Why::Links));
    }
    match create_temp(dir, permissions) {
        Ok((file, temp)) => Ok(Mode::Replace(Replace {
            file,
            temp,
            linked: false,
        })),
        Err(e) if existing.is_some() && in_place::is_no_temp(&e, real) => {
            Ok(Mode::InPlace(Why::NoTemp))
        }
        Err(e) => Err(e.into()),
    }
}

/// What writing the content of a document into a file gave (the bytes are in the file already).
struct Emitted {
    written: u64,
    counts: Counts,
    /// The index of the new file, when it is the text of the document (see `rebase`).
    scan: Option<StreamScanner>,
}

/// Writes the BOM and the content of `doc` into `out`, and flushes it. The part of a save that is
/// the same whether the bytes go to a new file or into the target.
fn emit<W: Write>(
    out: &mut Counting<W>,
    doc: &Document,
    source: Encoding,
    options: &SaveOptions,
    progress: Progress<'_>,
    rebase: Option<ScanOptions>,
) -> Result<Emitted> {
    if options.bom {
        out.write_all(options.encoding.bom())?;
    }
    // From here the bytes are the text of the file.
    out.scan = rebase.and_then(|scan_options| {
        StreamScanner::new(Arc::new(EncodingCodec(options.encoding)), scan_options).ok()
    });
    let mut invalid_original = false;
    let counts = write_body(doc, source, options, out, progress, &mut invalid_original)?;
    out.flush()?;
    let written = out.written;
    // The last chance to cancel, before the target is touched. (A short document may have
    // reported no progress at all.)
    if progress(written, written).is_break() {
        return Err(FileError::Cancelled);
    }
    // A document whose original has invalid bytes is not put on the new file: the new file may
    // read as other text than the document has (and the history would be wrong). It goes on
    // reading the old file, as before generations.
    let scan = out.scan.take().filter(|_| !invalid_original);
    Ok(Emitted {
        written,
        counts,
        scan,
    })
}

fn write_file(
    doc: &Document,
    source: Encoding,
    target: &Path,
    options: &SaveOptions,
    progress: Progress<'_>,
    rebase: Option<ScanOptions>,
    placement: Placement,
) -> Result<(SaveReport, Option<Document>)> {
    let real = resolve_target(target)?;
    let existing = fs::metadata(&real).ok();
    if let Some(meta) = &existing {
        // A folder, a pipe or a device must not be replaced by a regular file.
        if !meta.is_file() {
            return Err(FileError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the target is not a regular file",
            )));
        }
        if meta.permissions().readonly() {
            return Err(FileError::ReadOnly);
        }
    }

    if !options.allow_unmappable {
        let report = check(doc, source, options, &mut *progress)?;
        if report.total > 0 {
            return Err(FileError::Unmappable(report));
        }
    }

    let dir = real
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let permissions = existing.as_ref().map(fs::Metadata::permissions);
    // A document read by ranges is never written into (see the top of this file).
    let mode = if placement == Placement::ReplaceOnly {
        Mode::Replace(choose_replace(
            &real,
            dir,
            existing.as_ref(),
            permissions.as_ref(),
        )?)
    } else {
        choose_mode(&real, dir, existing.as_ref(), permissions.as_ref())?
    };
    let needed = space::estimate(doc, copies_original(source, options), options);
    let bom_len = if options.bom {
        options.encoding.bom().len()
    } else {
        0
    };
    let (report, generation) = match mode {
        Mode::InPlace(why) => {
            // The document is read whole (a huge file is never written into), so nothing reads
            // the target while it is written: the copy is made, and then the new content goes
            // in.
            let session = in_place::begin(
                &Plan {
                    real: &real,
                    why,
                    new_len: needed,
                    free_space: options.free_space,
                    expect: options.unchanged_since.as_ref(),
                },
                // The size of the copy is not known to the caller as a total: the amount so far.
                &mut |done| progress(done, done).is_break(),
            )?;
            let emitted = session.run(|target| {
                let mut out = Counting {
                    inner: BufWriter::with_capacity(READ_CHUNK, Guarded(target)),
                    written: 0,
                    scan: None,
                };
                // No scan for a new generation: only a document read by ranges has one.
                let emitted = emit(&mut out, doc, source, options, &mut *progress, None)?;
                let written = emitted.written;
                Ok((emitted, written))
            })?;
            (
                save_report(
                    emitted.written,
                    emitted.counts,
                    false,
                    ReplaceReport::default(),
                ),
                None,
            )
        }
        Mode::Replace(Replace {
            file,
            mut temp,
            linked,
        }) => {
            // Before anything is written: a disk that cannot hold the new file is refused at
            // once, not after the time it takes to write most of it.
            space::ensure_with(dir, needed, options.free_space)?;
            let mut out = Counting {
                inner: BufWriter::with_capacity(READ_CHUNK, file),
                written: 0,
                scan: None,
            };
            let mut emitted = emit(&mut out, doc, source, options, &mut *progress, rebase)?;
            let written = emitted.written;
            let file = out
                .inner
                .into_inner()
                .map_err(io::IntoInnerError::into_error)?;
            super::sync_file(&file)?;
            drop(file);
            if let Some(meta) = &existing {
                carry_over(&temp.path, &real, meta, options.preserve)?;
            }
            // Open the new file for reading before it takes the name: the open file goes with it,
            // and nothing can take the name in between.
            let generation = emitted
                .scan
                .take()
                .and_then(|scan| new_generation(scan, &temp.path, bom_len as u64));
            // The flush to the disk and the copy of the permissions can take long on slow storage:
            // one more look right before the target is replaced, so that a cancel in that time
            // still keeps the original (the temporary file is removed with `temp`).
            if progress(written, written).is_break() {
                return Err(FileError::Cancelled);
            }
            // Right before the rename, so that nothing a program wrote while the file was made is
            // lost.
            ensure_unchanged(&real, options.unchanged_since.as_ref())?;
            // A document read by ranges holds the old file open, which `ReplaceFileW` cannot
            // replace (replace.rs): its save is the plain rename on Windows.
            let replaced = replace::over(&mut temp, &real, existing.is_some(), !doc.is_ranged())?;
            sync_dir(dir);
            (
                save_report(written, emitted.counts, linked, replaced),
                generation,
            )
        }
    };
    Ok((report, generation))
}

/// The report of a save that wrote `written` bytes (it has not been rebased or reloaded yet).
fn save_report(
    written: u64,
    counts: Counts,
    other_names_keep_old: bool,
    replace: ReplaceReport,
) -> SaveReport {
    SaveReport {
        bytes_written: written,
        rebased: false,
        reloaded: false,
        substituted: counts.substituted,
        approximated: counts.approximated,
        other_names_keep_old,
        replace,
    }
}

/// The document over the file `path` that a save wrote, with the index the scan made as it was
/// written. `None` when the file is not what the scan saw (the save then goes on as it did before
/// there were generations: the document keeps reading the old file).
fn new_generation(scan: StreamScanner, path: &Path, bom_len: u64) -> Option<Document> {
    let source = Arc::new(OffsetSource::new(RangedFile::open(path).ok()?, bom_len));
    // An empty file is a generation too: the document must let go of the old file.
    let index = scan.finish(source).ok()?;
    Document::from_block_index(index).ok()
}

/// Writes `bytes` to `path` the way a save does (ADR-0005): to a new file next to the target,
/// which then replaces it, so a failed write leaves the old file as it was. A symbolic link is
/// followed, and the permissions (and with `preserve` the owner and group) of the replaced file
/// are kept. It never writes into the file: a file with two or more hard links is replaced (the
/// other names keep the old content), and in a folder that takes no temporary file the write is
/// refused ([`FileError::NeedsTempFile`]). For bytes that are not the text of a document (the
/// output of Base64 and uudecode, `F_PUTFILE`). The report says what the replace could not do
/// (Windows): the caller tells the user, as a save does.
pub fn write_bytes(path: &Path, bytes: &[u8], preserve: Preserve) -> Result<ReplaceReport> {
    let real = resolve_target(path)?;
    let existing = fs::metadata(&real).ok();
    if let Some(meta) = &existing {
        if !meta.is_file() {
            return Err(FileError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the target is not a regular file",
            )));
        }
        if meta.permissions().readonly() {
            return Err(FileError::ReadOnly);
        }
    }
    let dir = real
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let permissions = existing.as_ref().map(fs::Metadata::permissions);
    let Replace {
        mut file, mut temp, ..
    } = choose_replace(&real, dir, existing.as_ref(), permissions.as_ref())?;
    file.write_all(bytes)?;
    super::sync_file(&file)?;
    drop(file);
    if let Some(meta) = &existing {
        carry_over(&temp.path, &real, meta, preserve)?;
    }
    let replaced = replace::over(&mut temp, &real, existing.is_some(), true)?;
    sync_dir(dir);
    Ok(replaced)
}

/// A file that is written a piece at a time, and replaces its target only when it is
/// [committed](StreamWrite::commit): for a caller that makes the new content of a file it reads in
/// order (Grep 置換 of a huge file, ADR-0020, chapter 5), where there is no document to save.
///
/// It is the write of [`TextFile::save_as`] without the document: the target is checked (a
/// regular file that is not read-only; a symbolic link is followed), the free space of the folder
/// is checked against what the caller says it needs, the bytes go to a new temporary file in the
/// folder, and the commit flushes it, copies the permissions of the old file and renames it over
/// the target. Dropping it, or a failed commit, removes the temporary file and leaves the target
/// as it was.
///
/// It is for a huge file, which is never written into: a file with two or more hard links is
/// replaced, and the other names keep the old content ([`StreamWrite::other_names_keep_old`]); in a
/// folder that takes no temporary file [`StreamWrite::create`] refuses
/// ([`FileError::NeedsTempFile`]).
#[derive(Debug)]
pub struct StreamWrite {
    real: PathBuf,
    dir: PathBuf,
    existing: Option<fs::Metadata>,
    out: Counting<BufWriter<File>>,
    temp: TempFile,
    linked: bool,
    preserve: Preserve,
    unchanged_since: Option<FileStamp>,
}

impl StreamWrite {
    /// Begins the new content of the file at `path`. `needed` is the most bytes it will take, for
    /// the check of the free space, with `free_space` or the probe of the process, as in a save.
    ///
    /// # Errors
    ///
    /// [`FileError::ReadOnly`] for a read-only target, [`FileError::NoSpace`] when `needed` does
    /// not fit, [`FileError::NeedsTempFile`] when the folder takes no temporary file but the
    /// target could be written, and an I/O error when the target is not a regular file or the temporary file
    /// cannot be made.
    pub fn create(path: &Path, needed: u64, free_space: Option<FreeSpaceProbe>) -> Result<Self> {
        let real = resolve_target(path)?;
        let existing = fs::metadata(&real).ok();
        if let Some(meta) = &existing {
            if !meta.is_file() {
                return Err(FileError::Io(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "the target is not a regular file",
                )));
            }
            if meta.permissions().readonly() {
                return Err(FileError::ReadOnly);
            }
        }
        let dir = real
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let permissions = existing.as_ref().map(fs::Metadata::permissions);
        let Replace { file, temp, linked } =
            choose_replace(&real, dir, existing.as_ref(), permissions.as_ref())?;
        space::ensure_with(dir, needed.saturating_add(space::MARGIN), free_space)?;
        let dir = dir.to_path_buf();
        Ok(Self {
            real,
            dir,
            existing,
            out: Counting {
                inner: BufWriter::with_capacity(READ_CHUNK, file),
                written: 0,
                scan: None,
            },
            temp,
            linked,
            preserve: Preserve::default(),
            unchanged_since: None,
        })
    }

    /// The target has two or more names, and they keep the old content: the commit replaces the
    /// file. The caller tells the user.
    pub fn other_names_keep_old(&self) -> bool {
        self.linked
    }

    /// What to keep of the replaced file besides its permissions, as in a save
    /// ([`SaveOptions::preserve`]).
    #[must_use]
    pub fn with_preserve(mut self, preserve: Preserve) -> Self {
        self.preserve = preserve;
        self
    }

    /// Makes the commit look at the target again right before the rename, and fail with
    /// [`FileError::Changed`] when it is not the file `stamp` describes: take the stamp before
    /// the file is read.
    #[must_use]
    pub fn expect_unchanged(mut self, stamp: FileStamp) -> Self {
        self.unchanged_since = Some(stamp);
        self
    }

    /// The bytes written so far.
    pub fn written(&self) -> u64 {
        self.out.written
    }

    /// Puts the new file in the place of the target. Returns the bytes it has. `stop` is asked
    /// after the flush to the disk, after the copy of the permissions and right before the
    /// rename, as the save of a document does: when it says so the target is as it was
    /// ([`FileError::Cancelled`]).
    ///
    /// # Errors
    ///
    /// When a write, the flush or the rename fails, or `stop` says so, or the target changed
    /// ([`FileError::Changed`], see [`StreamWrite::expect_unchanged`]); the target is as it was.
    pub fn commit(self, stop: &mut dyn FnMut() -> bool) -> Result<u64> {
        self.commit_reporting(stop).map(|(written, _)| written)
    }

    /// [`StreamWrite::commit`], and what the replace could not do (Windows): the caller tells the
    /// user.
    ///
    /// # Errors
    ///
    /// As [`StreamWrite::commit`].
    pub fn commit_reporting(
        mut self,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<(u64, ReplaceReport)> {
        self.out.flush()?;
        let written = self.out.written;
        let file = self
            .out
            .inner
            .into_inner()
            .map_err(io::IntoInnerError::into_error)?;
        super::sync_file(&file)?;
        drop(file);
        if stop() {
            return Err(FileError::Cancelled);
        }
        if let Some(meta) = &self.existing {
            carry_over(&self.temp.path, &self.real, meta, self.preserve)?;
        }
        if stop() {
            return Err(FileError::Cancelled);
        }
        ensure_unchanged(&self.real, self.unchanged_since.as_ref())?;
        let replaced = replace::over(&mut self.temp, &self.real, self.existing.is_some(), true)?;
        sync_dir(&self.dir);
        Ok((written, replaced))
    }
}

impl Write for StreamWrite {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.out.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

/// Gives the new file what the old one carried, then its permissions: the owner of this order
/// (`old` is the path of the old file, `meta` its metadata from the start of the save). `chown`
/// may clear the setuid and setgid bits and the file capabilities, so it comes first; the extended
/// attributes come next (a POSIX ACL changes the mode); the exact permissions are last.
///
/// The attributes can be large (a resource fork) and are written after the sync of the content, so
/// the file is synced again when any was copied (before the permissions are set): an error is
/// returned here, while the old file is still the target.
fn carry_over(new: &Path, old: &Path, meta: &fs::Metadata, preserve: Preserve) -> io::Result<()> {
    if preserve.owner_and_group {
        copy_owner_and_group(new, meta);
    }
    #[cfg(unix)]
    let copied = preserve.extended_attributes && {
        // Setting a `user.*` attribute needs write permission to the file, and the new file has
        // the mode of the old one (0o464 has no owner write bit): for the time of the copy the
        // owner may write, and the exact mode is set below.
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        if mode & 0o200 == 0 {
            let _ = fs::set_permissions(new, fs::Permissions::from_mode(mode | 0o200));
        }
        super::xattr::copy(new, old) > 0
    };
    #[cfg(not(unix))]
    let copied = {
        let _ = (old, preserve.extended_attributes);
        false
    };
    if copied {
        // Before the permissions: the file is still what the save made it, and a mode without the
        // owner's write bit (0o464) would refuse the open. A file that cannot be opened again is
        // not synced and the save goes on (the sync is for the durability of the attributes; the
        // content was synced already); an error of the sync itself is returned.
        let reopened = File::options()
            .write(true)
            .open(new)
            .or_else(|_| File::open(new));
        if let Ok(file) = reopened {
            super::sync_file(&file)?;
        }
    }
    fs::set_permissions(new, meta.permissions())?;
    Ok(())
}

/// Gives `new` the owner and group of the old file. What the OS refuses is skipped: only root may
/// change the owner, and a user may only pick a group they are in. If both cannot be set together,
/// the group alone is tried, so a plain user still keeps the group.
#[cfg(unix)]
fn copy_owner_and_group(new: &Path, old: &fs::Metadata) {
    use std::os::unix::fs::{MetadataExt, chown};
    let (uid, gid) = (old.uid(), old.gid());
    if chown(new, Some(uid), Some(gid)).is_err() {
        let _ = chown(new, None, Some(gid));
    }
}

#[cfg(not(unix))]
fn copy_owner_and_group(_new: &Path, _old: &fs::Metadata) {}

/// Asks the OS to record the rename. Best effort: the content is already safe, and not every OS
/// lets a directory be opened.
pub(super) fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(d) = File::open(dir) {
        let _ = super::sync_file(&d);
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// For the tests: creates a temporary file and leaves it to the caller (the folder is removed).
#[cfg(all(test, unix))]
pub(super) fn create_temp_for_test(dir: &Path, mode: Option<&fs::Permissions>) -> (File, PathBuf) {
    let (file, mut temp) = create_temp(dir, mode).unwrap();
    temp.keep_on_drop();
    (file, temp.path.clone())
}

/// Whether bytes of two pieces can never decode as one character: UTF-8 (a character starts with a
/// byte no earlier piece can complete) and the single-byte Latin1. Added text is whole characters,
/// and the original may end in a cut character, which joins with the next bytes in the others.
fn pieces_never_join(encoding: Encoding) -> bool {
    matches!(encoding, Encoding::Utf8 | Encoding::Latin1)
}
