//! A [`Source`] that reads a file by ranges (ADR-0020, section 1, plan B).
//!
//! [`RangedFile`] keeps the file open and reads only the blocks a range touches, through a cache of
//! fixed-size blocks (LRU). Nothing reads the whole file, and nothing is memory-mapped: a file that
//! shrinks while it is open makes a read fail with an error ([`ChangedOutside`]) instead of
//! crashing the process with SIGBUS.
//!
//! # When the file changes outside MATSU
//!
//! The length and the modification time are remembered at open (ADR-0020, "ファイルが外から変わった
//! とき"). When a block is read from the disk:
//!
//! * a short read, a length smaller than at open, or the same length with another modification
//!   time fails with [`ChangedOutside`], and every later read fails the same way (the bytes the
//!   document refers to may be gone);
//! * a longer file is an append: the bytes up to the length at open stay readable.
//!
//! Blocks that are already cached are not checked again (no system call on a cache hit); the
//! caller's file watcher finds a changed modification time and can call [`RangedFile::check`].
//! The error is a plain [`io::Error`] (the `Source` trait returns one); [`is_changed_outside`]
//! tells it from other errors.
//!
//! # When a save writes into the file
//!
//! A save that writes into the file itself (ADR-0005, the addendum of 2026-11-29) first copies it,
//! and then [diverts](crate::buffer::Source::divert_reads) the reads to the copy: the unedited
//! ranges are read from the copy while the file is overwritten, and the file is no longer
//! checked (its length and time change on purpose). The diversion is never undone: whatever the
//! save does to the file, the document that holds this source goes on reading the old bytes from
//! the copy (which the save has unlinked, so it goes away with the last reader).

mod os;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use crate::buffer::{Diversion, Source};

/// The size of a cached block, 256 KiB (ADR-0020, section 1).
pub const DEFAULT_BLOCK_SIZE: usize = 256 * 1024;
/// The number of cached blocks. With the default block size the cache is 64 MiB.
pub const DEFAULT_CACHE_BLOCKS: usize = 256;

/// Sizes of a [`RangedFile`]. Small values make tests cross block edges with small files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RangedOptions {
    /// Bytes per block. Must not be 0.
    pub block_size: usize,
    /// Blocks the cache keeps. Must not be 0.
    pub cache_blocks: usize,
}

impl Default for RangedOptions {
    fn default() -> Self {
        Self {
            block_size: DEFAULT_BLOCK_SIZE,
            cache_blocks: DEFAULT_CACHE_BLOCKS,
        }
    }
}

/// The error of a read when the file was changed by another program after it was opened.
///
/// It is the payload of the [`io::Error`] that [`Source::read`] returns; use
/// [`is_changed_outside`] to look for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangedOutside;

impl fmt::Display for ChangedOutside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the file was changed outside MATSU")
    }
}

impl std::error::Error for ChangedOutside {}

/// Whether `error` is the [`ChangedOutside`] error of a [`RangedFile`].
pub fn is_changed_outside(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|inner| inner.is::<ChangedOutside>())
}

fn changed_outside() -> io::Error {
    io::Error::other(ChangedOutside)
}

/// How often the cache answered, for measuring.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    /// Blocks found in the cache.
    pub hits: u64,
    /// Blocks read from the file.
    pub misses: u64,
}

#[expect(
    clippy::rc_buffer,
    reason = "the `Vec` that `read_from_disk` filled is moved into the `Arc`, which copies nothing and keeps the fallible allocation; an `Arc<[u8]>` copies the whole block on every miss"
)]
#[derive(Debug)]
struct Cache {
    /// Block number -> (bytes, time of the last use).
    blocks: HashMap<u64, (Arc<Vec<u8>>, u64)>,
    tick: u64,
}

#[expect(
    clippy::rc_buffer,
    reason = "the `Vec` that `read_from_disk` filled is moved into the `Arc`, which copies nothing and keeps the fallible allocation; an `Arc<[u8]>` copies the whole block on every miss"
)]
impl Cache {
    fn get(&mut self, number: u64) -> Option<Arc<Vec<u8>>> {
        self.tick += 1;
        let tick = self.tick;
        let (bytes, used) = self.blocks.get_mut(&number)?;
        *used = tick;
        Some(bytes.clone())
    }

    fn insert(&mut self, number: u64, bytes: Arc<Vec<u8>>, capacity: usize) {
        self.tick += 1;
        while self.blocks.len() >= capacity && !self.blocks.contains_key(&number) {
            // At most `cache_blocks` (256 by default) entries: a scan is cheap next to the read
            // that got us here.
            let Some(oldest) = self
                .blocks
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(number, _)| *number)
            else {
                break;
            };
            self.blocks.remove(&oldest);
        }
        self.blocks.insert(number, (bytes, self.tick));
    }
}

/// A file read by ranges through a block cache. See the module documentation.
#[derive(Debug)]
pub struct RangedFile {
    file: File,
    /// The copy that is read instead of `file` once a save has diverted the reads to it.
    diverted: OnceLock<Arc<File>>,
    /// The length at open: the length of this source, whatever the file grows to.
    len: u64,
    modified: Option<SystemTime>,
    block_size: u64,
    capacity: usize,
    cache: Mutex<Cache>,
    changed: AtomicBool,
    hits: AtomicU64,
    misses: AtomicU64,
}

impl RangedFile {
    /// Opens `path` with the default sizes.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::open_with(path, RangedOptions::default())
    }

    /// Opens `path`. Only the metadata is read.
    ///
    /// # Panics
    ///
    /// When a size in `options` is 0.
    pub fn open_with(path: impl AsRef<Path>, options: RangedOptions) -> io::Result<Self> {
        Self::from_file(File::open(path)?, options)
    }

    /// Wraps a file that is already open.
    ///
    /// # Panics
    ///
    /// When a size in `options` is 0.
    #[expect(
        clippy::panic_in_result_fn,
        reason = "a zero size is a caller bug that the `# Panics` section documents, not an input error"
    )]
    pub fn from_file(file: File, options: RangedOptions) -> io::Result<Self> {
        assert!(options.block_size > 0 && options.cache_blocks > 0);
        let meta = file.metadata()?;
        Ok(Self {
            len: meta.len(),
            modified: meta.modified().ok(),
            block_size: options.block_size as u64,
            capacity: options.cache_blocks,
            cache: Mutex::new(Cache {
                blocks: HashMap::new(),
                tick: 0,
            }),
            changed: AtomicBool::new(false),
            diverted: OnceLock::new(),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
            file,
        })
    }

    /// Looks at the file's metadata and fails with [`ChangedOutside`] when the file has become
    /// shorter, or has another modification time at the same length. A longer file is fine.
    ///
    /// Reads from the disk do this themselves; this is for a caller that wants to ask (for
    /// example when its file watcher saw a new modification time). Once it fails, it keeps
    /// failing, as the reads do.
    pub fn check(&self) -> io::Result<()> {
        if self.changed.load(Ordering::Acquire) {
            return Err(changed_outside());
        }
        if self.diverted().is_some() {
            return Ok(());
        }
        let meta = self.file.metadata()?;
        let unchanged = meta.len() > self.len
            || (meta.len() == self.len && meta.modified().ok() == self.modified);
        if unchanged {
            Ok(())
        } else {
            self.changed.store(true, Ordering::Release);
            Err(changed_outside())
        }
    }

    /// The cache's hits and misses since open.
    pub fn cache_stats(&self) -> CacheStats {
        CacheStats {
            hits: self.hits.load(Ordering::Relaxed),
            misses: self.misses.load(Ordering::Relaxed),
        }
    }

    /// The bytes the cache holds right now.
    pub fn cached_bytes(&self) -> usize {
        let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        cache.blocks.values().map(|(bytes, _)| bytes.len()).sum()
    }

    fn diverted(&self) -> Option<&Arc<File>> {
        self.diverted.get()
    }

    /// Reads exactly `len` bytes at `start` from the file (or from the copy it was diverted to). A
    /// file that ends early has changed.
    fn read_from_disk(&self, start: u64, len: usize) -> io::Result<Vec<u8>> {
        let file = self.diverted().map_or(&self.file, |copy| &**copy);
        let mut buf = Vec::new();
        buf.try_reserve_exact(len)
            .map_err(|_| io::Error::from(io::ErrorKind::OutOfMemory))?;
        buf.resize(len, 0);
        let mut filled = 0;
        while filled < len {
            match os::read_at(file, &mut buf[filled..], start + filled as u64)? {
                0 => {
                    self.changed.store(true, Ordering::Release);
                    return Err(changed_outside());
                }
                n => filled += n,
            }
        }
        Ok(buf)
    }

    #[expect(
        clippy::rc_buffer,
        reason = "the `Vec` that `read_from_disk` filled is moved into the `Arc`, which copies nothing and keeps the fallible allocation; an `Arc<[u8]>` copies the whole block on every miss"
    )]
    fn block(&self, number: u64) -> io::Result<Arc<Vec<u8>>> {
        {
            let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(bytes) = cache.get(number) {
                self.hits.fetch_add(1, Ordering::Relaxed);
                return Ok(bytes);
            }
        }
        // Read outside the lock so that a slow disk does not block readers of cached blocks. Two
        // threads may read the same block; the second insert just replaces the first.
        self.misses.fetch_add(1, Ordering::Relaxed);
        self.check()?;
        let start = number * self.block_size;
        let size = self.block_size.min(self.len - start);
        let buf = self.read_from_disk(start, size as usize)?;
        let bytes = Arc::new(buf);
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        cache.insert(number, bytes.clone(), self.capacity);
        Ok(bytes)
    }
}

impl Source for RangedFile {
    fn len(&self) -> u64 {
        self.len
    }

    fn divert_reads(&self, target: &File, copy: File) -> io::Result<Diversion> {
        // Not knowing is not "another file": the save would write into a file this reads.
        if !super::identity::compare(&self.file, target)? {
            return Ok(Diversion::DoesNotRead);
        }
        // Once only. The file is the file this source was opened on, and a save that wrote into
        // it before has left other bytes in it than the offsets of this source mean: the first
        // copy is the one that has them (the second would be a copy of the new file).
        if self.diverted.get().is_some() {
            return Ok(Diversion::Reads);
        }
        // A file that changed outside is not what the copy has.
        self.check()?;
        let _ = self.diverted.set(Arc::new(copy));
        Ok(Diversion::Reads)
    }

    fn read(&self, start: u64, end: u64) -> io::Result<Cow<'_, [u8]>> {
        if start > end || end > self.len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "range out of bounds",
            ));
        }
        if self.changed.load(Ordering::Acquire) {
            return Err(changed_outside());
        }
        if start == end {
            return Ok(Cow::Borrowed(&[]));
        }
        // A range that cannot be one buffer (more than 4 GiB where `usize` is 32 bits) is an
        // allocation failure, not a wrapped length.
        let Ok(len) = usize::try_from(end - start) else {
            return Err(io::Error::from(io::ErrorKind::OutOfMemory));
        };
        if end - start >= 2 * self.block_size {
            // A long range (a scan reading in big pieces) is read straight into its buffer: the
            // blocks would be copied twice and would push out the blocks that the view uses.
            self.check()?;
            return self.read_from_disk(start, len).map(Cow::Owned);
        }
        let mut out = Vec::new();
        out.try_reserve_exact(len)
            .map_err(|_| io::Error::from(io::ErrorKind::OutOfMemory))?;
        let mut pos = start;
        while pos < end {
            let number = pos / self.block_size;
            let block = self.block(number)?;
            let from = (pos - number * self.block_size) as usize;
            let to = block.len().min(from + (end - pos) as usize);
            out.extend_from_slice(&block[from..to]);
            pos += (to - from) as u64;
        }
        Ok(Cow::Owned(out))
    }
}
