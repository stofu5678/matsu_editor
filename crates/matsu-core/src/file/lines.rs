//! Reading a file line by line in order, without an index (ADR-0020, chapter 5, "Grep").
//!
//! [`LineReader`] reads a [`Source`] in chunks, cuts the lines at their endings and decodes one
//! line at a time. Nothing but the chunk being cut (and the line that is not finished yet) is in
//! memory, so a file of any size is read with a small, steady amount of memory. The line number
//! is counted by the caller, as it reads. [`open_line_stream`] opens a file this way.
//!
//! A line ending, a character or a UTF-16 surrogate pair may sit across the edge of two chunks.
//! The reader never cuts a line before it has seen a few bytes past the ending (so that a CR at
//! the edge is joined with the LF that follows it) and looks for the next ending only from a
//! character boundary (so that the second byte of a Shift_JIS character is not taken for an
//! ending).
//!
//! The lines are the lines of [`Document::line`](crate::buffer::Document::line): the text without
//! its ending, and the ending. The text after the last ending is a line when it is not empty.

use std::io::{self, Write};
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use super::source::OffsetSource;
use super::{FileError, OpenOptions, RangedFile, Result};
use crate::buffer::{Codec, EncodingCodec, Eol, Line, Source, find_eol};
use crate::encoding::{ByteNeedle, DETECT_SAMPLE_LEN, Encoding, detect};

/// The bytes one read of a [`LineReader`] asks the source for, by default.
pub const DEFAULT_STREAM_CHUNK: usize = 1024 * 1024;

/// How far past an ending the reader looks before it cuts there: a CR at the edge of the bytes
/// read so far may be the first half of CR LF (8 bytes in UTF-32).
const LOOKAHEAD: usize = 16;

/// Reads the lines of a source, one after another. See the module documentation.
pub struct LineReader {
    source: Arc<dyn Source>,
    codec: Arc<dyn Codec>,
    ext_eol: bool,
    chunk: usize,
    /// The bytes read and not yet given out. The lines in `buf[start..]` are the next ones.
    buf: Vec<u8>,
    start: usize,
    /// Where the search for the next ending goes on: a character boundary of `buf`.
    scan_from: usize,
    /// The offset in the source of the end of `buf`.
    pos: u64,
    peak: usize,
    /// The bytes of the line being read that were dropped from `buf` because the line is longer
    /// than the limit of [`next_line_limited`](LineReader::next_line_limited). Not 0 means this
    /// line is being dropped, whatever limit the next call has: its start is gone, so the line
    /// can only be reported as too long.
    dropped: u64,
    /// Where in `buf` the bytes of the line last given out are, with its ending (see
    /// [`last_raw`](LineReader::last_raw)). Valid until the next call.
    last: Range<usize>,
}

/// What [`LineReader::next_line_limited`] gives: a line, or the news that a line is too long to be
/// given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Limited {
    /// A line of at most the limit.
    Line(Line),
    /// A line of more than the limit: `bytes` is its length in the source (without its ending),
    /// and `eol` its ending. Its text was not decoded and is not held.
    TooLong { bytes: u64, eol: Option<Eol> },
}

impl std::fmt::Debug for LineReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LineReader")
            .field("pos", &self.pos)
            .field("buffered", &(self.buf.len() - self.start))
            .finish_non_exhaustive()
    }
}

impl LineReader {
    /// A reader of `source` through `codec`, starting at its first byte (the source has no BOM
    /// in front). `ext_eol` is the setting `bEnableExtEol` (NEL, LS and PS end a line). Each read
    /// of the source asks for `chunk` bytes (rounded up to a multiple of 4, at least 4).
    ///
    /// # Panics
    ///
    /// When the codec keeps a state between characters (ISO-2022-JP, UTF-7): such a file cannot
    /// be cut anywhere, and is read whole.
    pub fn new(
        source: Arc<dyn Source>,
        codec: Arc<dyn Codec>,
        ext_eol: bool,
        chunk: usize,
    ) -> Self {
        assert!(codec.is_stateless(), "a stateful encoding is read whole");
        Self {
            source,
            codec,
            ext_eol,
            chunk: chunk.max(1).next_multiple_of(4),
            buf: Vec::new(),
            start: 0,
            scan_from: 0,
            pos: 0,
            peak: 0,
            dropped: 0,
            last: 0..0,
        }
    }

    /// The offset in the source of the first byte that was not given out yet: where the next line
    /// begins (the sum of the bytes of the lines given out, with their endings).
    pub fn consumed(&self) -> u64 {
        self.pos - (self.buf.len() - self.start) as u64
    }

    /// The bytes of the source of the line that the last call gave as [`Limited::Line`], with its
    /// ending, exactly as they are in the file. They are held until the next call. Empty when
    /// the last call gave no line (the end, [`Limited::TooLong`] or an error). For a caller that
    /// copies the lines it does not change.
    pub fn last_raw(&self) -> &[u8] {
        &self.buf[self.last.clone()]
    }

    /// The number of bytes of the source that have been read from it so far.
    pub fn bytes_read(&self) -> u64 {
        self.pos
    }

    /// The length of the source.
    pub fn total(&self) -> u64 {
        self.source.len()
    }

    /// The most bytes this reader has held at once (the chunk being cut and an unfinished line).
    /// For tests, and for a caller that wants to show how much memory a long line costs.
    pub fn peak_buffered(&self) -> usize {
        self.peak
    }

    /// The codec the lines are decoded with.
    pub fn codec(&self) -> &Arc<dyn Codec> {
        &self.codec
    }

    /// Skips the lines, from the next one on, that cannot have `needle` in their bytes, and says
    /// how many it skipped: the lines in the bytes held, up to the first one that has the bytes
    /// of the needle (which is not skipped) or, when there is none, all of them whose endings are
    /// sure. The skipped lines are not decoded. Call it before
    /// [`next_line`](Self::next_line) and its kin; it skips nothing while a line is being
    /// dropped (its start is gone), and reads on from the source only when no line is held.
    ///
    /// A line of more than `max_line_bytes` bytes (its text, without the ending) is not skipped,
    /// so that the caller sees it, as [`next_line_limited`](Self::next_line_limited) gives it.
    /// Give a needle only when the bytes of every match of the pattern are in the bytes of the line
    /// (see [`Encoding::byte_needle`](crate::encoding::Encoding::byte_needle)).
    ///
    /// # Errors
    ///
    /// When the source cannot be read.
    pub fn skip_clear(&mut self, needle: &ByteNeedle, max_line_bytes: usize) -> io::Result<u64> {
        // Nothing of an earlier line is kept for `last_raw`: the buffer may be drained below.
        self.last = 0..0;
        if self.dropped > 0 {
            return Ok(0);
        }
        if self.start >= self.buf.len() && self.pos < self.source.len() {
            self.fill()?;
        }
        let at_eof = self.pos >= self.source.len();
        let hit = needle
            .find(&self.buf[self.start..])
            .map(|at| self.start + at);
        let (mut from, mut skipped) = (self.start, 0u64);
        while let Some((off, kind)) = find_eol(&*self.codec, &self.buf, from, self.ext_eol) {
            let eol_len = self.codec.eol_bytes(kind).map_or(1, <[u8]>::len);
            // The ending is sure only with a few bytes after it (a CR may be half of CR LF).
            if !(at_eof || self.buf.len() - off >= LOOKAHEAD.max(eol_len)) {
                break;
            }
            let end = (off + eol_len).min(self.buf.len());
            if hit.is_some_and(|h| h < end) || off - from > max_line_bytes {
                break;
            }
            skipped += 1;
            from = end;
        }
        self.start = from;
        self.scan_from = from;
        Ok(skipped)
    }

    /// The next line, or `None` at the end.
    ///
    /// # Errors
    ///
    /// When the source cannot be read. The reader should not be used after that.
    pub fn next_line(&mut self) -> io::Result<Option<Line>> {
        self.next_line_until(&mut || false)
    }

    /// Like [`next_line`](Self::next_line), asking `stop` before each read of the source: a line
    /// of any length needs many reads, and a caller that can be stopped must be able to stop
    /// inside one. When `stop` says so, the error has the kind [`io::ErrorKind::Interrupted`]
    /// and nothing is lost: the next call goes on with the same line.
    ///
    /// A line that [`next_line_limited`](Self::next_line_limited) began to drop is not given as its
    /// rest: the call fails with [`io::ErrorKind::InvalidData`] when it reaches the end of that line,
    /// and the next call gives the next line.
    pub fn next_line_until(&mut self, stop: &mut dyn FnMut() -> bool) -> io::Result<Option<Line>> {
        match self.next_limited(None, stop, &mut io::sink())? {
            None => Ok(None),
            Some(Limited::Line(line)) => Ok(Some(line)),
            // Only a line that `next_line_limited` has begun to drop gets here: its start is gone,
            // so the rest is not given as a line. The line is over, and the next call goes on.
            Some(Limited::TooLong { .. }) => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "a line that next_line_limited began to drop is not a line",
            )),
        }
    }

    /// Like [`next_line_until`](Self::next_line_until), but a line of more than `max_bytes` bytes
    /// in the source (its text, without the ending) is not decoded and not held: the reader goes
    /// on to its ending, dropping what it has read of it, and gives [`Limited::TooLong`] with the
    /// length. A caller that can say no to a line of any length asks for memory for `max_bytes`
    /// and a chunk at most, whatever the line is.
    ///
    /// # Errors
    ///
    /// As [`next_line_until`](Self::next_line_until).
    pub fn next_line_limited(
        &mut self,
        max_bytes: usize,
        stop: &mut dyn FnMut() -> bool,
    ) -> io::Result<Option<Limited>> {
        self.next_limited(Some(max_bytes), stop, &mut io::sink())
    }

    /// Like [`next_line_limited`](Self::next_line_limited), but the bytes of a line that is too
    /// long are written to `spill`, with its ending, as they are dropped (the reader holds no more
    /// than before). A caller that copies a file can pass such a line through unchanged. The bytes
    /// of the other lines are not written: [`last_raw`](Self::last_raw) has them. A line that
    /// begins to be dropped when `spill` fails is lost to the caller: its error is the error of
    /// the call, and the reader should not be used after that.
    ///
    /// # Errors
    ///
    /// As [`next_line_until`](Self::next_line_until), and what `spill` fails with.
    pub fn next_line_spilling(
        &mut self,
        max_bytes: usize,
        stop: &mut dyn FnMut() -> bool,
        spill: &mut dyn Write,
    ) -> io::Result<Option<Limited>> {
        self.next_limited(Some(max_bytes), stop, spill)
    }

    fn next_limited(
        &mut self,
        limit: Option<usize>,
        stop: &mut dyn FnMut() -> bool,
        spill: &mut dyn Write,
    ) -> io::Result<Option<Limited>> {
        // Nothing of an earlier line is kept for `last_raw`: the buffer is drained below.
        self.last = 0..0;
        loop {
            let at_eof = self.pos >= self.source.len();
            if let Some((off, kind)) =
                find_eol(&*self.codec, &self.buf, self.scan_from, self.ext_eol)
            {
                let eol_len = self.codec.eol_bytes(kind).map_or(1, <[u8]>::len);
                if at_eof || self.buf.len() - off >= LOOKAHEAD.max(eol_len) {
                    let bytes = self.dropped + (off - self.start) as u64;
                    let end = (off + eol_len).min(self.buf.len());
                    let next = if self.dropped > 0 || limit.is_some_and(|max| bytes > max as u64) {
                        spill.write_all(&self.buf[self.start..end])?;
                        Limited::TooLong {
                            bytes,
                            eol: Some(kind),
                        }
                    } else {
                        self.last = self.start..end;
                        let mut text = String::new();
                        self.codec.decode(&self.buf[self.start..off], &mut text);
                        Limited::Line(Line {
                            text,
                            eol: Some(kind),
                        })
                    };
                    self.dropped = 0;
                    self.start = end;
                    self.scan_from = self.start;
                    return Ok(Some(next));
                }
                // The ending is too near the edge to be sure of it: read on, and look again from
                // its start.
                self.scan_from = off;
            } else if at_eof {
                if self.start >= self.buf.len() && self.dropped == 0 {
                    return Ok(None);
                }
                let bytes = self.dropped + (self.buf.len() - self.start) as u64;
                let next = if self.dropped > 0 || limit.is_some_and(|max| bytes > max as u64) {
                    spill.write_all(&self.buf[self.start..])?;
                    Limited::TooLong { bytes, eol: None }
                } else {
                    self.last = self.start..self.buf.len();
                    let mut text = String::new();
                    self.codec.decode(&self.buf[self.start..], &mut text);
                    Limited::Line(Line { text, eol: None })
                };
                self.dropped = 0;
                self.start = self.buf.len();
                self.scan_from = self.start;
                return Ok(Some(next));
            } else {
                // No ending in what is held: the next search starts a little before the end (an
                // ending may begin there), at a character boundary.
                let target = self.buf.len().saturating_sub(LOOKAHEAD);
                if target > self.scan_from {
                    self.scan_from =
                        self.codec
                            .boundary_at_or_after(&self.buf, self.scan_from, target);
                }
                // A line that is over the limit already is not kept. Only what is before the place
                // where the search goes on counts: it is part of the line for certain, and a
                // character boundary. The bytes after it may be the start of a line ending (a
                // multibyte one, or the CR of CR LF), which are not part of the line.
                let known = self.dropped + (self.scan_from - self.start) as u64;
                if self.dropped > 0 || limit.is_some_and(|max| known > max as u64) {
                    spill.write_all(&self.buf[self.start..self.scan_from])?;
                    self.dropped += (self.scan_from - self.start) as u64;
                    self.buf.drain(..self.scan_from);
                    self.start = 0;
                    self.scan_from = 0;
                }
            }
            if stop() {
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            self.fill()?;
        }
    }

    /// Reads the next chunk of the source after the bytes held, dropping the lines already given
    /// out.
    fn fill(&mut self) -> io::Result<()> {
        if self.start > 0 {
            self.buf.drain(..self.start);
            self.scan_from -= self.start;
            self.start = 0;
        }
        let end = self
            .pos
            .saturating_add(self.chunk as u64)
            .min(self.source.len());
        let bytes = self.source.read(self.pos, end)?;
        if bytes.len() as u64 != end - self.pos {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
        }
        self.buf
            .try_reserve(bytes.len())
            .map_err(|e| io::Error::new(io::ErrorKind::OutOfMemory, e))?;
        self.buf.extend_from_slice(&bytes);
        self.pos = end;
        self.peak = self.peak.max(self.buf.len());
        Ok(())
    }
}

/// A file opened to be read line by line ([`open_line_stream`]).
#[derive(Debug)]
pub struct LineStream {
    /// The encoding the lines are decoded in.
    pub encoding: Encoding,
    /// The file starts with the BOM of the encoding (it is not part of the first line).
    pub bom: bool,
    reader: LineReader,
}

impl LineStream {
    /// The next line, or `None` at the end. See [`LineReader::next_line`].
    pub fn next_line(&mut self) -> io::Result<Option<Line>> {
        self.reader.next_line()
    }

    /// The reader behind the stream.
    pub fn reader(&self) -> &LineReader {
        &self.reader
    }

    /// The reader behind the stream, to read it with [`LineReader::next_line_until`].
    pub fn into_reader(self) -> LineReader {
        self.reader
    }
}

/// Opens `path` to read its lines in order, without reading it whole (ADR-0020, chapter 5). The
/// encoding is `options.encoding`, or detected from the start of the file as
/// [`open_file_with`](super::open_file_with) does.
///
/// `None` when the file should be opened whole instead: it is smaller than
/// [`OpenOptions::huge_file_len`] (`None` there means every file is), it is empty, or its
/// encoding keeps a state between characters (ISO-2022-JP, UTF-7), which cannot be cut anywhere.
///
/// # Errors
///
/// When the file cannot be opened or read.
pub fn open_line_stream(
    path: impl AsRef<Path>,
    options: &OpenOptions,
    chunk: usize,
) -> Result<Option<LineStream>> {
    let path = path.as_ref();
    if !std::fs::metadata(path)?.is_file() {
        return Err(FileError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a regular file",
        )));
    }
    let ranged = RangedFile::open_with(path, options.ranged_options())?;
    let len = ranged.len();
    let Some(from) = options.huge_file_len else {
        return Ok(None);
    };
    if len < from || len == 0 {
        return Ok(None);
    }
    let head = ranged
        .read(0, len.min(DETECT_SAMPLE_LEN as u64))?
        .into_owned();
    let (encoding, bom) = match options.encoding {
        Some(encoding) => (encoding, encoding.bom_len(&head) > 0),
        None => {
            let d = detect(&head, &options.detect);
            (d.encoding, d.bom)
        }
    };
    if !encoding.codec().is_stateless() {
        return Ok(None);
    }
    let bom_len = if bom { encoding.bom().len() } else { 0 };
    let source = Arc::new(OffsetSource::new(ranged, bom_len as u64));
    Ok(Some(LineStream {
        encoding,
        bom,
        reader: LineReader::new(
            source,
            Arc::new(EncodingCodec(encoding)),
            options.ext_eol,
            chunk,
        ),
    }))
}

#[cfg(test)]
mod tests;
