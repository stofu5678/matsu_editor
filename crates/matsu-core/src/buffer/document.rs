//! The document: a persistent piece tree over the original bytes and the add buffer.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;

use super::block::BlockIndex;
use super::codec::{Codec, EncodingCodec, Eol};
use super::error::{BufferError, Result};
use super::long_lines::FullIndex;
use super::position::{Pos, col_from_utf16, col_to_utf16};
use super::storage::{EolIndex, LineIndex, MemorySource, Original, Source, Storages};
use super::tree::{self, Store, Tree};
use crate::encoding::Encoding;

mod line_scan;
#[cfg(test)]
pub(crate) use line_scan::TEST_WINDOW;
pub use line_scan::{LineScan, Probe, SCAN_WINDOW, Scanned};

/// One line: its text without the line ending, and the line ending, if it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub eol: Option<Eol>,
}

/// A part of the decoded text of a line ([`Document::line_slice`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineSlice {
    /// The column of the first character of `text` in the line.
    pub start_col: usize,
    pub text: String,
}

/// The result of an edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edit {
    /// Where the edited range started (clamped, and the smaller of the two ends).
    pub start: Pos,
    /// Where the inserted text ends. For a deletion this is `start`.
    pub end: Pos,
}

/// A piece of the document for the saver: the original bytes as they are, or text added by
/// editing (UTF-8, to be encoded).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chunk<'a> {
    Original(Cow<'a, [u8]>),
    Added(String),
}

/// A line break found in the document.
#[derive(Clone, Copy, Debug)]
struct Break {
    start: usize,
    len: usize,
    kind: Eol,
}

impl Break {
    fn end(&self) -> usize {
        self.start + self.len
    }
}

/// A text document.
///
/// Cloning is cheap: it copies one pointer and shares everything else. An edit makes a new
/// version that shares the unchanged parts with the old one, so clones can be kept for undo or
/// read by another thread while this one goes on editing.
///
/// Text is never returned as one string; read it by lines or by range. Raw offsets (bytes of
/// the pieces, which count the original data in its own encoding) are internal; callers use
/// [`Pos`].
#[derive(Clone, Debug)]
pub struct Document {
    root: Tree,
    st: Arc<Storages>,
    /// Set on a document that shows only the scanned start of a file being scanned
    /// ([`Document::from_block_index`]): edits are refused until the scan is done and the
    /// complete document replaces this one (ADR-0020, chapter 2).
    read_only: bool,
    /// The document was made over a file read by ranges ([`Document::from_block_index`]).
    ranged: bool,
}

impl Default for Document {
    fn default() -> Self {
        Self::empty()
    }
}

/// The bytes of a very long line that a caller reads at a time when it walks the line in parts
/// ([`Document::line_all_chars`], [`Document::line_slice`]).
pub const LINE_PART: usize = 64 * 1024;

thread_local! {
    static LARGEST_DECODE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The largest range of raw bytes that one decode on this thread has covered since the last
/// [`reset_largest_decode`]. For tests that check a path does not decode a huge line.
#[doc(hidden)]
pub fn largest_decode() -> usize {
    LARGEST_DECODE.with(std::cell::Cell::get)
}

/// Sets [`largest_decode`] back to 0.
#[doc(hidden)]
pub fn reset_largest_decode() {
    LARGEST_DECODE.with(|n| n.set(0));
}

impl Document {
    /// An empty document.
    pub fn empty() -> Self {
        Self::from_utf8(Vec::new())
            .unwrap_or_else(|_| unreachable!("an empty source is never too large"))
    }

    /// A document over UTF-8 bytes (invalid bytes are shown as stand-ins and saved unchanged).
    pub fn from_utf8(bytes: impl Into<Arc<[u8]>>) -> Result<Self> {
        Self::from_utf8_with(bytes, false)
    }

    /// Like [`Document::from_utf8`], with the choice of [`Document::with_ext_eol`].
    pub fn from_utf8_with(bytes: impl Into<Arc<[u8]>>, ext_eol: bool) -> Result<Self> {
        Self::with_ext_eol(
            MemorySource::new(bytes),
            Arc::new(EncodingCodec(Encoding::Utf8)),
            ext_eol,
        )
    }

    /// A document over `source`, read through `codec`. There is no size limit, as in 64-bit
    /// Sakura (ADR-0012); memory is the bound. On a target whose `usize` is 32 bits, a source over
    /// 4 GiB is refused ([`BufferError::SourceTooLarge`]).
    ///
    /// NEL (U+0085), LS (U+2028) and PS (U+2029) are ordinary characters here, as in Sakura with
    /// its default setting; see [`Document::with_ext_eol`].
    pub fn new(source: impl Source + 'static, codec: Arc<dyn Codec>) -> Result<Self> {
        Self::open(source, codec, u64::MAX, false)
    }

    /// Like [`Document::new`], with the choice of whether NEL, LS and PS end a line
    /// (`m_bEnableExtEol`, 「改行コードNEL,PS,LSを有効にする」; `WCODE::IsLineDelimiter`). Off, they
    /// are characters of the line. The choice is made for the lines found now; see
    /// [`Document::set_ext_eol`] for the lines made later.
    pub fn with_ext_eol(
        source: impl Source + 'static,
        codec: Arc<dyn Codec>,
        ext_eol: bool,
    ) -> Result<Self> {
        Self::open(source, codec, u64::MAX, ext_eol)
    }

    /// The setting of NEL, LS and PS ([`Document::ext_eol`]) when it is the one that every line
    /// ending of the document was found with, the lines of the file and of the added texts, and
    /// `None` when they were found with both. Only then does a scan of the text as a file find the
    /// same lines.
    pub fn uniform_ext_eol(&self) -> Option<bool> {
        self.st.uniform_ext_eol()
    }

    /// Whether NEL, LS and PS end a line in text added from now on.
    pub fn ext_eol(&self) -> bool {
        self.st.ext_eol()
    }

    /// Changes whether NEL, LS and PS end a line in text added by later edits. The lines that exist
    /// keep their endings and are not split or joined again: Sakura reads the setting where it
    /// sets a line (`CDocLine::SetDocLineString`), so a change reaches the lines made after it and
    /// the files opened after it. It is shared by the clones of the document (undo keeps them).
    pub fn set_ext_eol(&self, ext_eol: bool) {
        self.st.set_ext_eol(ext_eol);
    }

    /// Like [`Document::new`], but refuses a source longer than `max` bytes. For callers and
    /// tests that want a limit; the address space is a limit too (see [`Document::new`]).
    pub fn with_limit(
        source: impl Source + 'static,
        codec: Arc<dyn Codec>,
        max: u64,
    ) -> Result<Self> {
        Self::open(source, codec, max, false)
    }

    fn open(
        source: impl Source + 'static,
        codec: Arc<dyn Codec>,
        max: u64,
        ext_eol: bool,
    ) -> Result<Self> {
        let len = source.len();
        let max = max.min(usize::MAX as u64);
        if len > max {
            return Err(BufferError::SourceTooLarge { len, max });
        }
        if !codec.is_stateless() {
            // The bytes cannot be decoded from the middle, so convert once and keep the text as
            // added text (it will be encoded again when saved).
            let mut text = String::new();
            codec.decode(&source.read(0, len)?, &mut text);
            let empty: Arc<dyn Source> = Arc::new(MemorySource::new(Vec::new()));
            let utf8: Arc<dyn Codec> = Arc::new(EncodingCodec(Encoding::Utf8));
            let index = FullIndex::new(LineIndex::default(), empty.clone(), utf8.clone());
            let mut doc = Self::build(empty, utf8, index, ext_eol);
            let (s, e) = doc.st.append_add(&text)?;
            if e > s {
                let piece = doc.st.piece(Store::Add, s, e)?;
                doc.root = Some(tree::join(None, piece, None));
            }
            // The original is empty now: no piece refers to the file's bytes.
            return Ok(doc);
        }
        let bytes = source.read(0, len)?;
        let mut index = LineIndex::default();
        index.scan(&*codec, &bytes, 0, ext_eol)?;
        index.shrink_to_fit();
        drop(bytes);
        // The index also answers for the places inside very long lines (#614).
        let source: Arc<dyn Source> = Arc::new(source);
        let index = FullIndex::new(index, source.clone(), codec.clone());
        let mut doc = Self::build(source, codec, index, ext_eol);
        if len > 0 {
            let piece = doc.st.piece(Store::Original, 0, len as usize)?;
            doc.root = Some(tree::join(None, piece, None));
        }
        Ok(doc)
    }

    /// A document over a file that was scanned into a block index (ADR-0020, chapter 2). The
    /// source and the codec are the ones the scan used ([`BlockIndex::source`]). Nothing is read
    /// from the source here beyond the ends of the scanned part.
    ///
    /// The document shows the scanned start of the file as one piece. When the index is complete
    /// that is the whole file and the document can be edited. While a scan is still running the
    /// index only covers the start; the document then is read-only
    /// ([`Document::is_read_only`]) and a new one is made when the scan has finished.
    pub fn from_block_index(index: BlockIndex) -> Result<Self> {
        let (source, codec) = (index.source().clone(), index.codec().clone());
        let ext_eol = index.ext_eol();
        if index.covered_len() > source.len() {
            return Err(BufferError::Corrupt);
        }
        let covered = usize::try_from(index.covered_len()).map_err(|_| BufferError::TooLarge)?;
        let read_only = !index.is_complete();
        let mut doc = Self::build(source, codec, index, ext_eol);
        doc.read_only = read_only;
        doc.ranged = true;
        if covered > 0 {
            let piece = doc.st.piece(Store::Original, 0, covered)?;
            doc.root = Some(tree::join(None, piece, None));
        }
        Ok(doc)
    }

    /// Whether the document is over a file that is read by ranges ([`Document::from_block_index`]).
    /// Its lines are cut at about [`DEFAULT_LONG_LINE`](super::DEFAULT_LONG_LINE) bytes, and a
    /// caller that reads many lines can skip the long ones ([`Document::line_raw_len`]).
    pub fn is_ranged(&self) -> bool {
        self.ranged
    }

    /// The length in bytes, as the file has them, of the text of line `i` (without its line
    /// ending), or `None` if there is no such line. It reads the index only, never the text.
    pub fn line_raw_len(&self, i: usize) -> Result<Option<usize>> {
        if i >= self.try_line_count()? {
            return Ok(None);
        }
        Ok(Some(self.line_text_end(i)? - self.line_start(i)?))
    }

    /// The text of line `i` from column `col` on, and the line ending of the line. For a very long
    /// line (see [`Document::is_long_line`]) the text is cut after about `max_bytes` bytes, so that
    /// a caller that looks at the characters near the caret does not decode the line. `None` if
    /// there is no such line. `col` should be at a character.
    #[cfg_attr(feature = "measure", track_caller)]
    pub fn rest_of_line(
        &self,
        i: usize,
        col: usize,
        max_bytes: usize,
    ) -> Result<Option<(String, Option<Eol>)>> {
        let _measure = crate::measure::span_at("core.rest_of_line");
        if self.is_long_line(i) {
            let Some(slice) = self.line_slice(i, col, col.saturating_add(max_bytes))? else {
                return Ok(None);
            };
            return Ok(Some((slice.text, self.line_eol(i)?)));
        }
        Ok(self
            .line(i)?
            .map(|l| (l.text.get(col..).unwrap_or("").to_owned(), l.eol)))
    }

    /// Whether every char of the text of line `i` is one that `keep` accepts (`None` if there is
    /// no such line). A very long line is read in parts of [`LINE_PART`] bytes, and the reading
    /// stops at the first char that is not accepted, so that a long line of white space is read
    /// to its end and any other long line only as far as its first char to refuse.
    pub fn line_all_chars(&self, i: usize, keep: impl Fn(char) -> bool) -> Result<Option<bool>> {
        if !self.is_long_line(i) {
            return Ok(self.line(i)?.map(|l| l.text.chars().all(keep)));
        }
        let Some(len) = self.line_len(i)? else {
            return Ok(None);
        };
        let mut col = 0;
        while col < len {
            let Some(part) = self.line_slice(i, col, col.saturating_add(LINE_PART))? else {
                return Ok(None);
            };
            if !part.text.chars().all(&keep) {
                return Ok(Some(false));
            }
            let next = part.start_col + part.text.len();
            if next <= col {
                break;
            }
            col = next;
        }
        Ok(Some(true))
    }

    /// The line ending of line `i`: `None` for the last line when it has none (and when there is
    /// no such line). It reads the index only.
    pub fn line_eol(&self, i: usize) -> Result<Option<Eol>> {
        if i >= self.try_line_count()? {
            return Ok(None);
        }
        Ok(self.brk(i)?.map(|b| b.kind))
    }

    /// Whether line `i` is a very long one (ADR-0020, 9.10): the document is read by ranges and
    /// the line has so many bytes that it is not decoded as a whole. Places in it are found from
    /// what the scan recorded; ask for a part of it with [`Document::line_slice`].
    pub fn is_long_line(&self, i: usize) -> bool {
        let Some(limit) = self.st.long_line_bytes() else {
            return false;
        };
        // A line is part of the text: a document with less text has no such line.
        if self.total() < limit {
            return false;
        }
        self.line_raw_len(i)
            .ok()
            .flatten()
            .is_some_and(|len| len >= limit)
    }

    /// The decoded text of line `i` from column `from_col` to column `to_col` (bytes of the
    /// decoded text, as in [`Pos`]), each cut back to the start of a character, or the end of the
    /// line. For a very long line this reads only that part. `None` if there is no such line.
    #[cfg_attr(feature = "measure", track_caller)]
    pub fn line_slice(
        &self,
        i: usize,
        from_col: usize,
        to_col: usize,
    ) -> Result<Option<LineSlice>> {
        let _measure = crate::measure::span_at("core.line_slice");
        if i >= self.try_line_count()? {
            return Ok(None);
        }
        let (start, end) = (self.line_start(i)?, self.line_text_end(i)?);
        let a = self.raw_for_col(start, end, from_col)?;
        let b = self.raw_for_col(start, end, to_col.max(from_col))?.max(a);
        Ok(Some(LineSlice {
            start_col: self.decoded_len(start, a)?,
            text: self.decode_range(a, b)?,
        }))
    }

    /// The same document with edits refused (a window on a file, [`ScanWindow`](super::ScanWindow)).
    pub(crate) fn into_read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// The offset in the text of the document, in bytes of the pieces, of `pos`. For a document
    /// that was not edited these are the bytes of the source it was made over.
    pub fn pos_to_offset(&self, pos: Pos) -> Result<usize> {
        self.pos_to_raw(pos)
    }

    /// The position at offset `offset` of the text of the document ([`Document::pos_to_offset`]);
    /// an offset past the end gives the end.
    pub fn offset_to_pos(&self, offset: usize) -> Result<Pos> {
        self.raw_to_pos(offset.min(self.total()))
    }

    /// Whether edits are refused: the document shows the scanned start of a file that is still
    /// being scanned ([`Document::from_block_index`]).
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// A document over `source` with a line index the caller made, without reading the source.
    /// For tests with sources too big to read (offsets above 4 GiB).
    #[cfg(test)]
    pub(super) fn with_prebuilt_index(
        source: impl Source + 'static,
        codec: Arc<dyn Codec>,
        index: LineIndex,
    ) -> Self {
        let len = source.len();
        let mut doc = Self::build(source, codec, index, true);
        if len > 0 {
            let piece = doc
                .st
                .piece(Store::Original, 0, len as usize)
                .expect("a prebuilt in-memory index does not fail");
            doc.root = Some(tree::join(None, piece, None));
        }
        doc
    }

    fn build(
        source: impl Source + 'static,
        codec: Arc<dyn Codec>,
        index: impl EolIndex + 'static,
        ext_eol: bool,
    ) -> Self {
        let original = Original {
            source: Box::new(source),
            codec,
            index: Box::new(index),
        };
        Self {
            root: None,
            st: Arc::new(Storages::new(original, ext_eol)),
            read_only: false,
            ranged: false,
        }
    }

    // ---- raw offsets ----

    fn total(&self) -> usize {
        tree::agg(&self.root).bytes
    }

    fn break_count(&self) -> usize {
        tree::agg(&self.root).breaks
    }

    /// The `k`-th line break, with a CRLF over two pieces joined.
    fn brk(&self, k: usize) -> Result<Option<Break>> {
        let Some(raw) = tree::nth_break(&self.root, k, &self.st)? else {
            return Ok(None);
        };
        let mut b = Break {
            start: raw.start,
            len: raw.len,
            kind: raw.kind,
        };
        if raw.open_cr
            && let Some((next, _)) = tree::piece_at(&self.root, b.end())
            && next.agg.first_lf > 0
        {
            b.kind = Eol::CrLf;
            b.len += usize::from(next.agg.first_lf);
        }
        Ok(Some(b))
    }

    /// Where line `i` starts (`i` may be the number of breaks: the text after the last break).
    fn line_start(&self, i: usize) -> Result<usize> {
        if i == 0 {
            Ok(0)
        } else {
            Ok(self.brk(i - 1)?.map_or(self.total(), |b| b.end()))
        }
    }

    /// Where the text of line `i` ends (before its line ending).
    fn line_text_end(&self, i: usize) -> Result<usize> {
        Ok(self.brk(i)?.map_or(self.total(), |b| b.start))
    }

    /// The number of lines. The empty text after the last line ending is not a line, and an empty
    /// document has no lines (Sakura: `sakura_core/doc/logic/CDocLineMgr.cpp`).
    ///
    /// Finding out whether text follows the last line ending may read the source. When that read
    /// fails (a file read by ranges that was changed outside), this returns the number of line
    /// endings, which misses the last line when it has no ending; a caller that must tell the
    /// failure uses [`Document::try_line_count`].
    pub fn line_count(&self) -> usize {
        self.try_line_count().unwrap_or_else(|_| self.break_count())
    }

    /// Like [`Document::line_count`], but reports a failure to read the source.
    pub fn try_line_count(&self) -> Result<usize> {
        let breaks = self.break_count();
        Ok(if self.has_tail()? { breaks + 1 } else { breaks })
    }

    /// The number of rows of the text: its line breaks plus one. Unlike [`line_count`](Self::line_count)
    /// it counts the empty row after a final line break (and is 1 for an empty document). It
    /// reads the index only, never the text.
    pub fn row_count(&self) -> usize {
        self.break_count() + 1
    }

    /// Whether there is text after the last line break.
    fn has_tail(&self) -> Result<bool> {
        let breaks = self.break_count();
        let end = if breaks == 0 {
            0
        } else {
            self.brk(breaks - 1)?.map_or(0, |b| b.end())
        };
        Ok(self.total() > end)
    }

    /// The end of the document: `(line_count, 0)` when it is empty or ends with a line ending,
    /// and the end of the last line otherwise.
    pub fn end_pos(&self) -> Result<Pos> {
        self.raw_to_pos(self.total())
    }

    fn raw_to_pos(&self, raw: usize) -> Result<Pos> {
        let breaks = self.break_count();
        // The last line start that is not after `raw`.
        let (mut lo, mut hi) = (0, breaks);
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if self.line_start(mid)? <= raw {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        let start = self.line_start(lo)?;
        // A raw offset inside a CRLF is at the end of the text of its line.
        let end = raw.min(self.line_text_end(lo)?);
        let col = self.decoded_len(start, end)?;
        Ok(Pos { line: lo, col })
    }

    fn pos_to_raw(&self, pos: Pos) -> Result<usize> {
        if pos.line >= self.try_line_count()? {
            return Ok(self.total());
        }
        let start = self.line_start(pos.line)?;
        if pos.col == 0 {
            return Ok(start);
        }
        let end = self.line_text_end(pos.line)?;
        self.raw_for_col(start, end, pos.col)
    }

    /// Walks the text `start..end` (document offsets) for `col` decoded bytes and returns the
    /// document offset there, rounded down to a character boundary.
    fn raw_for_col(&self, start: usize, end: usize, col: usize) -> Result<usize> {
        let mut measure = crate::measure::span("core.raw_for_col");
        let mut remaining = col;
        let mut found = None;
        let mut scratch = String::new();
        let st = &self.st;
        tree::visit(&self.root, start, end, &mut |piece,
                                                  s,
                                                  e,
                                                  raw|
         -> Result<()> {
            if found.is_some() {
                return Ok(());
            }
            match piece.store {
                Store::Add => {
                    if remaining < e - s {
                        found = Some(st.with_bytes(Store::Add, s, e, |bytes| {
                            let mut c = remaining;
                            while c > 0 && (bytes[c] & 0xC0) == 0x80 {
                                c -= 1;
                            }
                            raw + c
                        })?);
                    } else {
                        remaining -= e - s;
                    }
                }
                Store::Original => {
                    // A very long line is not decoded from its start (ADR-0020, 9.10).
                    if let Some(len) = st.original_decoded_len(s, e)? {
                        if remaining >= len {
                            remaining -= len;
                            return Ok(());
                        }
                        if let Some(at) = st.original_raw_at(s, e, remaining)? {
                            found = Some(raw + (at - s));
                            return Ok(());
                        }
                    }
                    // The place is the start of the piece (a column that ends where the piece
                    // before it ended): nothing to read.
                    if remaining == 0 && s < e {
                        found = Some(raw);
                        return Ok(());
                    }
                    // Read in parts, so that a place near the start of a huge piece does not read
                    // all of it. A part is read a few bytes long, to see a character at its end.
                    // The first parts are as long as the rest of the column needs (a decoded byte
                    // is at least about a byte of the original), up to `PART`.
                    const PART: usize = 256 * 1024;
                    let codec = &st.original.codec;
                    let (mut off, mut seen) = (0, 0);
                    while s + off < e {
                        let want = (remaining - seen).saturating_add(64).clamp(4096, PART);
                        let take = (e - (s + off)).min(want);
                        let look = (take + 8).min(e - (s + off));
                        let bytes = st.read_original(s + off, s + off + look)?;
                        let mut i = 0;
                        while i < take {
                            let n = codec.char_len(&bytes, i).clamp(1, bytes.len() - i);
                            scratch.clear();
                            codec.decode(&bytes[i..i + n], &mut scratch);
                            if seen + scratch.len() > remaining {
                                measure.bytes(i);
                                found = Some(raw + off + i);
                                return Ok(());
                            }
                            seen += scratch.len();
                            i += n;
                        }
                        measure.bytes(i);
                        off += i;
                    }
                    remaining -= seen;
                }
            }
            Ok(())
        })?;
        Ok(found.unwrap_or(end))
    }

    /// The length of the decoded text of the document bytes `start..end`.
    fn decoded_len(&self, start: usize, end: usize) -> Result<usize> {
        let mut measure = crate::measure::span("core.decoded_len");
        let mut total = 0;
        let mut scratch = String::new();
        tree::visit(&self.root, start, end, &mut |p, s, e, _| -> Result<()> {
            total += self.st.decoded_len(p.store, s, e, &mut scratch)?;
            Ok(())
        })?;
        measure.bytes(total);
        Ok(total)
    }

    fn decode_range(&self, start: usize, end: usize) -> Result<String> {
        let mut measure = crate::measure::span("core.decode_range");
        LARGEST_DECODE.with(|n| n.set(n.get().max(end.saturating_sub(start))));
        let mut out = String::new();
        tree::visit(&self.root, start, end, &mut |p, s, e, _| -> Result<()> {
            self.st.decode_into(p.store, s, e, &mut out)
        })?;
        measure.bytes(out.len());
        Ok(out)
    }

    // ---- reading ----

    /// Line `i` (0-based), or `None` if there is no such line.
    #[cfg_attr(feature = "measure", track_caller)]
    pub fn line(&self, i: usize) -> Result<Option<Line>> {
        let _measure = crate::measure::span_at("core.line");
        if i >= self.try_line_count()? {
            return Ok(None);
        }
        let start = self.line_start(i)?;
        let brk = self.brk(i)?;
        let end = brk.map_or(self.total(), |b| b.start);
        Ok(Some(Line {
            text: self.decode_range(start, end)?,
            eol: brk.map(|b| b.kind),
        }))
    }

    /// The UTF-16 column of byte column `col` in line `i`. A very long line is not decoded: its
    /// byte column stands for it (exact for narrow chars, near for others, as the status bar).
    pub fn utf16_col(&self, i: usize, col: usize) -> usize {
        if self.is_long_line(i) {
            return col;
        }
        self.line(i)
            .ok()
            .flatten()
            .map_or(col, |line| col_to_utf16(&line.text, col))
    }

    /// The byte column in line `i` of the UTF-16 column `units`, the inverse of
    /// [`Document::utf16_col`]. In a very long line it is `units` clamped to the line and cut back
    /// to a character, reading only a part around it.
    pub fn col_from_utf16_col(&self, i: usize, units: usize) -> usize {
        if self.is_long_line(i) {
            let len = self.line_len(i).ok().flatten().unwrap_or(0);
            let col = units.min(len);
            return self
                .line_slice(i, col, col)
                .ok()
                .flatten()
                .map_or(col, |s| s.start_col);
        }
        self.line(i)
            .ok()
            .flatten()
            .map_or(0, |line| col_from_utf16(&line.text, units))
    }

    /// The length in bytes of the text of line `i` (the largest `col` there), or `None`.
    #[cfg_attr(feature = "measure", track_caller)]
    pub fn line_len(&self, i: usize) -> Result<Option<usize>> {
        let _measure = crate::measure::span_at("core.line_len");
        if i >= self.try_line_count()? {
            return Ok(None);
        }
        self.decoded_len(self.line_start(i)?, self.line_text_end(i)?)
            .map(Some)
    }

    /// The lines in `range` (clamped to the document), one at a time.
    pub fn lines(&self, range: Range<usize>) -> Lines<'_> {
        let end = range.end.min(self.line_count());
        Lines {
            doc: self,
            next: range.start,
            end,
        }
    }

    /// The text between two positions, with the line endings as they are in the document.
    /// The positions may be given in either order and are clamped.
    #[cfg_attr(feature = "measure", track_caller)]
    pub fn text_between(&self, a: Pos, b: Pos) -> Result<String> {
        let _measure = crate::measure::span_at("core.text_between");
        let (a, b) = (self.pos_to_raw(a)?, self.pos_to_raw(b)?);
        self.decode_range(a.min(b), a.max(b))
    }

    /// The number of bytes of the document between two positions, as the document holds them
    /// (the original data in its own encoding, added text in UTF-8). The positions may be given
    /// in either order and are clamped. It reads the line index and, for a column, the start of
    /// the line it is in; never the text between the positions. A caller that is about to read
    /// the range uses it to refuse a range that is too big.
    pub fn raw_len_between(&self, a: Pos, b: Pos) -> Result<usize> {
        let (a, b) = (self.pos_to_raw(a)?, self.pos_to_raw(b)?);
        Ok(a.max(b) - a.min(b))
    }

    /// Clamps a position into the document: a line past the end becomes the end of the document, a
    /// column past the end of the line becomes the end of the text of the line, and a column inside
    /// a character moves back to the start of the character.
    pub fn clamp_pos(&self, pos: Pos) -> Result<Pos> {
        self.raw_to_pos(self.pos_to_raw(pos)?)
    }

    /// The pieces of the document in order, for the saver: the original bytes as they are, and the
    /// added text as UTF-8. Unedited parts can be copied to the new file unchanged. A piece is
    /// returned in several chunks of at most [`CHUNK_LEN`] bytes (cut at character boundaries), so
    /// a piece of any size is never read into one buffer.
    pub fn chunks(&self) -> Chunks<'_> {
        self.chunks_of(chunk_len())
    }

    /// Like [`Document::chunks`], for a saver that only copies the original bytes: the original
    /// is cut at `max_len` bytes without looking for a character boundary (finding it walks the
    /// characters of the whole chunk, which cost more than the copy itself). With `utf8_lead`
    /// the cut moves back to the start of a UTF-8 sequence, so that each chunk is valid UTF-8
    /// when the text is. Added text is cut as in [`Document::chunks`].
    pub fn chunks_raw(&self, utf8_lead: bool) -> Chunks<'_> {
        self.chunks_raw_of(chunk_len(), utf8_lead)
    }

    /// Like [`Document::chunks`] without the original pieces, which are not read: only the added
    /// text. For a check of what a save will encode.
    pub fn chunks_added(&self) -> Chunks<'_> {
        Chunks {
            added_only: true,
            ..self.chunks_of(chunk_len())
        }
    }

    /// Like [`Document::chunks_raw`] with chunks of at most `max_len` bytes. Small sizes are for
    /// tests.
    pub fn chunks_raw_of(&self, max_len: usize, utf8_lead: bool) -> Chunks<'_> {
        Chunks {
            cut: if utf8_lead { Cut::Utf8Lead } else { Cut::Bytes },
            ..self.chunks_of(max_len)
        }
    }

    /// Like [`Document::chunks`] with chunks of at most `max_len` bytes (a chunk always has at
    /// least one character). Small sizes are for tests.
    pub fn chunks_of(&self, max_len: usize) -> Chunks<'_> {
        Chunks {
            doc: self,
            pieces: tree::pieces(&self.root).into_iter(),
            rest: None,
            max_len: max_len.max(1),
            cut: Cut::Chars,
            added_only: false,
        }
    }

    /// Makes the original data come from `copy` when it is read from the file that `target` is open
    /// on ([`Source::divert_reads`]). Shared by every clone of the document (the undo history
    /// reads the old file too).
    ///
    /// # Errors
    ///
    /// The document reads the file and cannot be diverted, or it cannot be told whether it does.
    pub fn divert_original_reads(
        &self,
        target: &std::fs::File,
        copy: std::fs::File,
    ) -> std::io::Result<super::storage::Diversion> {
        self.st.original.source.divert_reads(target, copy)
    }

    /// The size of the document in bytes as it is held: the original data in its own encoding plus the
    /// added text in UTF-8. A measure of how big the document is, not the size of a saved file.
    pub fn raw_len(&self) -> usize {
        self.total()
    }

    /// The number of pieces (a measure of how fragmented the document is).
    pub fn piece_count(&self) -> usize {
        tree::pieces(&self.root).len()
    }

    /// The heap bytes of the line indexes, for reports.
    pub fn index_heap_bytes(&self) -> usize {
        self.st.index_heap_bytes()
    }

    /// The bytes of added text so far, including text that was edited away again. Clones share
    /// the add buffer, which only grows.
    pub fn added_bytes(&self) -> usize {
        self.st.add_len()
    }

    // ---- editing ----

    /// Inserts `text` at `pos`. Line endings in `text` (CR, LF, CRLF, and U+0085, U+2028, U+2029
    /// when [`Document::ext_eol`] is set) become line breaks as written.
    pub fn insert(&mut self, pos: Pos, text: &str) -> Result<Edit> {
        self.replace(pos, pos, text)
    }

    /// Deletes the text between two positions (in either order).
    pub fn delete(&mut self, from: Pos, to: Pos) -> Result<Edit> {
        self.replace(from, to, "")
    }

    /// Replaces the text between two positions with `text`.
    pub fn replace(&mut self, from: Pos, to: Pos, text: &str) -> Result<Edit> {
        let _measure = crate::measure::span("core.replace");
        if self.read_only {
            return Err(BufferError::ReadOnly);
        }
        let (a, b) = (self.pos_to_raw(from)?, self.pos_to_raw(to)?);
        let (a, b) = (a.min(b), a.max(b));
        if a == b && text.is_empty() {
            let start = self.raw_to_pos(a)?;
            return Ok(Edit { start, end: start });
        }
        // Appending first means a failure leaves the document as it was.
        let added = if text.is_empty() {
            None
        } else {
            Some(self.st.append_add(text)?)
        };
        let (left, right) = {
            let _measure = crate::measure::span("core.replace.split");
            let (left, rest) = tree::split(&self.root, a, &self.st)?;
            let (_, right) = tree::split(&rest, b - a, &self.st)?;
            (left, right)
        };
        let root = match added {
            None => tree::concat(left, right),
            Some((s, e)) => Some(match tree::last_piece(&left) {
                // Typing continues the piece that ends where this text starts.
                // (not across a change of the setting: a piece is scanned under one setting)
                Some(last)
                    if last.store == Store::Add
                        && last.end == s
                        && self.st.add_ext_eol_at(last.start) == self.st.ext_eol() =>
                {
                    let merged = self.st.piece(Store::Add, last.start, e)?;
                    let rest = tree::pop_last(&left).and_then(|(rest, _)| rest);
                    tree::join(rest, merged, right)
                }
                _ => tree::join(left, self.st.piece(Store::Add, s, e)?, right),
            }),
        };
        // Build the new version and read the positions from it before replacing this one, so
        // that a read error leaves the document as it was.
        let next = Self {
            root,
            st: Arc::clone(&self.st),
            read_only: false,
            ranged: self.ranged,
        };
        let _positions = crate::measure::span("core.replace.positions");
        let start = next.raw_to_pos(a)?;
        let end = if text.is_empty() {
            start
        } else {
            next.raw_to_pos(a + text.len())?
        };
        *self = next;
        Ok(Edit { start, end })
    }

    #[cfg(test)]
    pub(crate) fn check_invariants(&self) {
        tree::check_invariants(&self.root, &self.st);
    }
}

/// An iterator over a range of lines.
#[derive(Debug)]
pub struct Lines<'a> {
    doc: &'a Document,
    next: usize,
    end: usize,
}

impl Iterator for Lines<'_> {
    type Item = Result<Line>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next >= self.end {
            return None;
        }
        let i = self.next;
        self.next += 1;
        self.doc.line(i).transpose()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end.saturating_sub(self.next);
        (n, Some(n))
    }
}

/// The largest chunk [`Document::chunks`] returns, in bytes (the same as the saver's read size).
pub const CHUNK_LEN: usize = 1024 * 1024;

/// How far past the cut a chunk is read, so that the character at the cut is seen whole (the
/// longest character is 4 bytes, and a UTF-16 high surrogate looks 2 bytes further).
const CUT_MARGIN: usize = 8;

#[cfg(test)]
thread_local! {
    static TEST_CHUNK_LEN: std::cell::Cell<usize> = const { std::cell::Cell::new(CHUNK_LEN) };
}

/// The chunk size `Document::chunks` uses now.
fn chunk_len() -> usize {
    #[cfg(test)]
    return TEST_CHUNK_LEN.with(std::cell::Cell::get);
    #[cfg(not(test))]
    CHUNK_LEN
}

/// Runs `f` with `Document::chunks` returning chunks of at most `len` bytes on this thread.
#[cfg(test)]
pub(crate) fn with_chunk_len<R>(len: usize, f: impl FnOnce() -> R) -> R {
    struct Reset(usize);
    impl Drop for Reset {
        fn drop(&mut self) {
            TEST_CHUNK_LEN.with(|c| c.set(self.0));
        }
    }
    let _reset = Reset(TEST_CHUNK_LEN.with(|c| c.replace(len)));
    f()
}

/// An iterator over the pieces of a document. See [`Document::chunks`].
#[derive(Debug)]
pub struct Chunks<'a> {
    doc: &'a Document,
    pieces: std::vec::IntoIter<tree::Piece>,
    /// What is left of the piece being cut into chunks.
    rest: Option<tree::Piece>,
    max_len: usize,
    cut: Cut,
    /// Skip the original pieces without reading them.
    added_only: bool,
}

/// Where a chunk of the original ends when its piece is longer than the chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cut {
    /// At a character boundary of the original's encoding.
    Chars,
    /// At exactly the chunk length.
    Bytes,
    /// At the start of the UTF-8 sequence that holds the chunk length.
    Utf8Lead,
}

impl<'a> Chunks<'a> {
    /// The next chunk and whether NEL, LS and PS ended lines in it when its line endings were
    /// found (the setting at the time: the original's at load, added text's at the edit). A saver
    /// that finds the endings again must use it, not the setting now.
    pub(crate) fn next_with_ext_eol(&mut self) -> Option<Result<(Chunk<'a>, bool)>> {
        let p = match self.rest.take() {
            Some(p) => p,
            None => loop {
                let p = self.pieces.next()?;
                if !(self.added_only && p.store == Store::Original) {
                    break p;
                }
            },
        };
        let doc: &'a Document = self.doc;
        let st = &doc.st;
        let max = self.max_len;
        let whole = p.end - p.start <= max;
        // Read a few bytes past the cut so the character there is seen whole.
        let end = if whole {
            p.end
        } else {
            p.end
                .min(p.start.saturating_add(max).saturating_add(CUT_MARGIN))
        };
        let cut_kind = self.cut;
        // Where this chunk ends, as an offset from the start of the piece.
        let cut = std::cell::Cell::new(0usize);
        let result = match p.store {
            Store::Original => st.read_original(p.start, end).map(|bytes| {
                let n = if whole {
                    bytes.len()
                } else if cut_kind == Cut::Bytes {
                    max
                } else if cut_kind == Cut::Utf8Lead {
                    let is_tail = |i: usize| (bytes[i] & 0xC0) == 0x80;
                    let mut n = max;
                    while n > 0 && max - n < 3 && is_tail(n) {
                        n -= 1;
                    }
                    if n == 0 || is_tail(n) {
                        // A chunk shorter than a sequence: go on to the next sequence start.
                        n = max;
                        while n < bytes.len() && n - max < 3 && is_tail(n) {
                            n += 1;
                        }
                        // Nothing like a sequence start near the cut: it is not UTF-8 text.
                        // (The end of the bytes read is the end of the piece: a cut there is fine.)
                        if n < bytes.len() && is_tail(n) {
                            n = max;
                        }
                    }
                    n
                } else {
                    // A piece starts at a character boundary, so walking the characters from
                    // its start finds the boundary at or after `max` bytes.
                    let codec = &st.original.codec;
                    let mut i = 0;
                    while i < max {
                        i += codec.char_len(&bytes, i).clamp(1, bytes.len() - i);
                    }
                    i
                };
                cut.set(n);
                let bytes = match bytes {
                    Cow::Borrowed(b) => Cow::Borrowed(&b[..n]),
                    Cow::Owned(mut v) => {
                        v.truncate(n);
                        Cow::Owned(v)
                    }
                };
                (Chunk::Original(bytes), st.load_ext_eol())
            }),
            Store::Add => {
                // Read before `with_bytes`, which holds the lock of the add buffer.
                let ext_eol = st.add_ext_eol_at(p.start);
                st.with_bytes(Store::Add, p.start, end, |b| {
                    let mut n = if whole { b.len() } else { max };
                    // The add buffer is UTF-8: do not cut inside a character.
                    while n < b.len() && (b[n] & 0xC0) == 0x80 {
                        n += 1;
                    }
                    cut.set(n);
                    (
                        Chunk::Added(String::from_utf8_lossy(&b[..n]).into_owned()),
                        ext_eol,
                    )
                })
            }
        };
        if result.is_ok() && p.start + cut.get() < p.end {
            self.rest = Some(tree::Piece {
                start: p.start + cut.get(),
                ..p
            });
        }
        Some(result)
    }
}

impl<'a> Iterator for Chunks<'a> {
    type Item = Result<Chunk<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        Some(self.next_with_ext_eol()?.map(|(chunk, _)| chunk))
    }
}
