//! Reading the lines of a document one after another, and skipping the lines that cannot have a
//! given text (ADR-0020, chapter 5).
//!
//! [`Document::line`] finds a line from nothing: two lookups of a line break, a read of the
//! source for its bytes (an allocation, a lock and a copy for a file read by ranges) and a new
//! `String`. A search reads every line, so a [`LineScan`] keeps what the next line needs: where
//! it starts (the end of the line before), the piece that holds it and a window of the original
//! bytes (read in pieces of [`SCAN_WINDOW`], so a line is decoded from the window and not from a read
//! of its own), and it decodes into a `String` of the caller that is used again. The lines are
//! those of `Document::line`: the same text and the same ending.
//!
//! [`LineScan::probe`] looks for a [`ByteNeedle`] in the original bytes from the line it is at,
//! and moves to the first line that holds it. The lines before are not read or decoded. A line
//! that is made of added text, or of more than one piece, is always a candidate: only the
//! bytes of one piece of the original are known to be the text.

use std::borrow::Cow;
use std::io;
use std::ops::Range;

use super::{Document, Eol, Result, Store, tree};
use crate::encoding::ByteNeedle;

/// How many bytes of the original one read of the source asks for.
pub const SCAN_WINDOW: usize = 1 << 20;

#[cfg(test)]
thread_local! {
    /// A smaller window for the tests of this thread, so that the edges of the windows are
    /// where the text of a short test is.
    pub(crate) static TEST_WINDOW: std::cell::Cell<usize> = const { std::cell::Cell::new(SCAN_WINDOW) };
}

fn window_size() -> usize {
    #[cfg(test)]
    {
        TEST_WINDOW.with(std::cell::Cell::get)
    }
    #[cfg(not(test))]
    {
        SCAN_WINDOW
    }
}

/// What [`LineScan::probe`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// The scan is now at a line that may have the text: [`LineScan::line`] is its number. The
    /// lines between the place before and it do not have it.
    Hit,
    /// No line before line `lines_before` has the text (the lines that end before the bytes that
    /// were looked at). The scan has not moved: call [`LineScan::probe`] again to go on.
    Clear { lines_before: usize },
    /// No line from the current one on has the text.
    End,
}

/// What [`LineScan::read_limited`] read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scanned {
    /// A line, with its line ending (`None` for the last line when it has none).
    Line(Option<Eol>),
    /// A line of more than the limit: `bytes` is its length in the file (without its ending).
    TooLong { bytes: usize, eol: Option<Eol> },
}

/// The piece that holds a place, in the terms of the document and of its storage.
#[derive(Clone, Copy, Debug)]
struct Span {
    doc_start: usize,
    doc_end: usize,
    orig_start: usize,
    store: Store,
}

/// A reader of the lines of a document, from a line on. See the module documentation.
pub struct LineScan<'d> {
    doc: &'d Document,
    /// The number of lines of the document when the scan was made.
    count: usize,
    /// The line [`read`](Self::read) gives next.
    next: usize,
    /// Where line `next` starts, in the bytes of the document.
    start: usize,
    /// Where [`probe`](Self::probe) goes on, in the bytes of the document: `start` or after it.
    probe_pos: usize,
    span: Option<Span>,
    /// The offset in the original of `window[0]`.
    win_start: usize,
    window: Cow<'d, [u8]>,
    /// How many bytes a read of the window asks for.
    window_len: usize,
}

impl<'d> LineScan<'d> {
    fn new(doc: &'d Document, first: usize) -> Result<Self> {
        let count = doc.try_line_count()?;
        let start = if first < count {
            doc.line_start(first)?
        } else {
            doc.total()
        };
        Ok(Self {
            doc,
            count,
            next: first,
            start,
            probe_pos: start,
            span: None,
            win_start: 0,
            window: Cow::Borrowed(&[]),
            window_len: window_size(),
        })
    }

    /// The number of the line that [`read`](Self::read) gives next (the number of lines when
    /// there are no more).
    pub fn line(&self) -> usize {
        self.next.min(self.count)
    }

    /// The next line: its text is put in `text` (which is emptied first) and its line ending is
    /// returned. `None` after the last line.
    ///
    /// # Errors
    ///
    /// When the source cannot be read.
    pub fn read(&mut self, text: &mut String) -> Result<Option<Option<Eol>>> {
        Ok(match self.read_limited(text, usize::MAX)? {
            Some(Scanned::Line(eol)) => Some(eol),
            // No limit, no line that is too long.
            Some(Scanned::TooLong { eol, .. }) => Some(eol),
            None => None,
        })
    }

    /// Like [`read`](Self::read), but a line of more than `max_bytes` bytes of the file (its text
    /// without the ending) is not decoded: `text` is empty and the length is given.
    ///
    /// # Errors
    ///
    /// When the source cannot be read.
    pub fn read_limited(&mut self, text: &mut String, max_bytes: usize) -> Result<Option<Scanned>> {
        text.clear();
        if self.next >= self.count {
            return Ok(None);
        }
        let total = self.doc.total();
        let brk = self.doc.brk(self.next)?;
        let end = brk.map_or(total, |b| b.start);
        let eol = brk.map(|b| b.kind);
        let bytes = end - self.start;
        let read = if bytes > max_bytes {
            Scanned::TooLong { bytes, eol }
        } else {
            self.decode(self.start, end, text)?;
            Scanned::Line(eol)
        };
        self.next += 1;
        self.start = brk.map_or(total, |b| b.end());
        self.probe_pos = self.start;
        Ok(Some(read))
    }

    /// Moves to line `line` (not before the current one) without reading the lines between.
    ///
    /// # Errors
    ///
    /// When the source cannot be read.
    pub fn seek(&mut self, line: usize) -> Result<()> {
        if line > self.next {
            self.start = if line < self.count {
                self.doc.line_start(line)?
            } else {
                self.doc.total()
            };
            self.next = line;
            self.probe_pos = self.start;
        }
        Ok(())
    }

    /// Looks for `needle` in the bytes from the current line on, a window at a time. See
    /// [`Probe`]. A caller that can be stopped calls this again after a [`Probe::Clear`], and asks
    /// whether to stop between the calls.
    ///
    /// # Errors
    ///
    /// When the source cannot be read.
    pub fn probe(&mut self, needle: &ByteNeedle) -> Result<Probe> {
        let total = self.doc.total();
        if self.next >= self.count || self.probe_pos >= total {
            return Ok(Probe::End);
        }
        let pos = self.probe_pos;
        let span = self.span_for(pos);
        if span.store == Store::Add {
            return self.hit(pos);
        }
        let piece_end = span.orig_start + (span.doc_end - span.doc_start);
        let o = span.orig_start + (pos - span.doc_start);
        let have = self.window_range();
        let enough = have.contains(&o) && (have.end - o >= needle.len() || have.end >= piece_end);
        if !enough {
            // A needle longer than the window needs a window of its own size.
            let want = self.window_len.max(needle.len().saturating_mul(2));
            self.fill(o, (o + want).min(piece_end))?;
        }
        let have = self.window_range();
        let end = have.end.min(piece_end);
        let bytes = &self.window[o - have.start..end - have.start];
        if let Some(at) = needle.find(bytes) {
            return self.hit(pos + at);
        }
        if end >= piece_end {
            // The needle may be across this piece and the next one: the line at the edge is a
            // candidate, and so is every line of an added piece.
            return if span.doc_end >= total {
                Ok(Probe::End)
            } else {
                self.hit(span.doc_end)
            };
        }
        // A needle that begins before the last `len - 1` bytes would end inside the bytes, and
        // is not there. One that begins in them is looked for again from there.
        self.probe_pos = pos + (bytes.len() + 1 - needle.len()).max(1);
        Ok(Probe::Clear {
            lines_before: self.line_at(self.probe_pos)?,
        })
    }

    /// Moves to the line of the place `raw` in the document, which is a candidate.
    fn hit(&mut self, raw: usize) -> Result<Probe> {
        let line = self.line_at(raw)?;
        if line >= self.count {
            return Ok(Probe::End);
        }
        self.seek(line)?;
        Ok(Probe::Hit)
    }

    /// The line that holds the byte `raw` of the document (a line ending belongs to its line).
    fn line_at(&self, raw: usize) -> Result<usize> {
        // A document that is one piece of the original from its first byte (a file that is not
        // edited): the index counts the line endings before a place, in the time of a lookup
        // and not of a search over the lines.
        if let Some(piece) = tree::only_piece(&self.doc.root)
            && piece.store == Store::Original
            && piece.start == 0
        {
            return self
                .doc
                .st
                .with_index(Store::Original, |idx| -> io::Result<usize> {
                    let before = idx.count_before(raw)?;
                    // An ending that the place is inside of belongs to its own line.
                    if before > 0 {
                        let prev = idx.entry(before - 1)?;
                        if prev.start + prev.len > raw {
                            return Ok(before - 1);
                        }
                    }
                    Ok(before)
                })
                .map_err(Into::into);
        }
        let (mut lo, mut hi) = (self.next, self.doc.break_count());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if self.doc.line_start(mid)? <= raw {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        Ok(lo)
    }

    fn window_range(&self) -> Range<usize> {
        self.win_start..self.win_start + self.window.len()
    }

    fn span_for(&mut self, pos: usize) -> Span {
        if let Some(span) = self.span
            && (span.doc_start..span.doc_end).contains(&pos)
        {
            return span;
        }
        // `pos` is inside the document, so there is a piece; the empty piece is never used.
        let (piece, doc_start) = tree::piece_at(&self.doc.root, pos)
            .map_or_else(|| (None, 0), |(piece, doc_start)| (Some(piece), doc_start));
        let span = piece.map_or(
            Span {
                doc_start: pos,
                doc_end: pos,
                orig_start: 0,
                store: Store::Add,
            },
            |piece| Span {
                doc_start,
                doc_end: doc_start + (piece.end - piece.start),
                orig_start: piece.start,
                store: piece.store,
            },
        );
        self.span = Some(span);
        span
    }

    /// Makes the window the original bytes `from..to`.
    fn fill(&mut self, from: usize, to: usize) -> Result<()> {
        let st: &'d _ = &self.doc.st;
        self.window = st.read_original(from, to)?;
        self.win_start = from;
        Ok(())
    }

    /// Decodes the bytes `start..end` of the document and appends the text to `text`.
    fn decode(&mut self, start: usize, end: usize, text: &mut String) -> Result<()> {
        if start == end {
            return Ok(());
        }
        if end - start <= self.window_len {
            let span = self.span_for(start);
            if span.store == Store::Original && end <= span.doc_end {
                let piece_end = span.orig_start + (span.doc_end - span.doc_start);
                let o = span.orig_start + (start - span.doc_start);
                let oe = o + (end - start);
                let have = self.window_range();
                if !(have.start <= o && oe <= have.end) {
                    self.fill(o, (o + self.window_len).min(piece_end))?;
                }
                let bytes = &self.window[o - self.win_start..oe - self.win_start];
                self.doc.st.original.codec.decode(bytes, text);
                return Ok(());
            }
        }
        // Added text, a line over more than one piece, or a very long line: the way of
        // `Document::line`.
        text.push_str(&self.doc.decode_range(start, end)?);
        Ok(())
    }
}

impl std::fmt::Debug for LineScan<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LineScan")
            .field("next", &self.next)
            .field("start", &self.start)
            .finish_non_exhaustive()
    }
}

impl Document {
    /// A reader of the lines from line `first` on. See [`LineScan`].
    ///
    /// # Errors
    ///
    /// When the source cannot be read.
    pub fn line_scan(&self, first: usize) -> Result<LineScan<'_>> {
        LineScan::new(self, first)
    }

    /// The bytes that `text` has in the original data, for [`LineScan::probe`], or `None` when
    /// they cannot be told ([`Encoding::byte_needle`](crate::encoding::Encoding::byte_needle)).
    pub fn byte_needle(&self, text: &str, fold_ascii_case: bool) -> Option<ByteNeedle> {
        self.st.original.codec.byte_needle(text, fold_ascii_case)
    }
}
