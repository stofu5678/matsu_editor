//! Where `encoding_rs` and Windows map a code page differently, measured on Windows.
//!
//! MATSU Editor reads and writes the code pages of [`super::CodePage`] with the WHATWG tables of
//! `encoding_rs`. Sakura converts them with `MultiByteToWideChar` and `WideCharToMultiByte`
//! (`CCodePage::CPToUni` and `CCodePage::UniToCP`), and the two sets of tables are not the same.
//! `cargo xtask bestfit` (Windows only, `xtask/src/bestfit/`) asks Windows for every character
//! and every byte sequence of every code page, and keeps what differs. These are MATSU Editor's
//! own measurements; no table of Microsoft, Unicode, ICU or .NET was read or copied (the same
//! rule as [`super::bestfit`]).
//!
//! # Writing: `winmap/write/<page>.txt`
//!
//! The characters that both `encoding_rs` and Windows can write, to different bytes. The file has
//! the format of the best-fit tables (see [`super::bestfit`]), and an entry comes before the
//! `encoding_rs` table: [`write_table`]. A character that `encoding_rs` cannot write is not here;
//! it is in the best-fit table if Windows writes something for it.
//!
//! # Reading: `winmap/read/<page>.txt`
//!
//! The byte sequences that Windows reads as a character (`MultiByteToWideChar` with the flags
//! Sakura passes, 0: `nToWideCharFlags`, `CCodePage.cpp` line 23, used by `CPToUni` at line 82;
//! checked as valid with `MB_ERR_INVALID_CHARS`) and that `encoding_rs` reads as another text or
//! does not read at all (MATSU keeps such bytes as stand-ins). A sequence that `encoding_rs`
//! reads and Windows rejects is not here: MATSU keeps reading it, so that the bytes are not lost.
//! [`read_table`].
//!
//! Lines that start with `#` are comments, except `# codepage: <number>`, which is required. An
//! entry is `<bytes> <code points>`: 1, 2 or 4 bytes in hexadecimal, and 1 to 4 code points in
//! hexadecimal joined by `+`. The entries are sorted by length and then by bytes, each once.
//!
//! ```text
//! 8C 0152
//! 81308130 0080
//! ```
//!
//! # Which pages
//!
//! Every page that has a file is in the lists below; a test of `xtask` (Windows only, CI runs it
//! on windows-x64 and windows-arm64) measures again and compares the files and the lists.

use super::bestfit;

/// The longest byte sequence of an entry.
const MAX_SEQUENCE: usize = 4;
/// The most code points of an entry.
const MAX_CHARS: usize = 4;

/// The parsed reading overrides of one code page.
#[derive(Debug, Default)]
pub struct ReadTable {
    /// Sorted by (length, bytes).
    entries: Vec<(Sequence, String)>,
    /// Which byte starts some entry (empty for an empty table).
    first: Vec<bool>,
    /// Bit `n` is set when some entry is `n` bytes long.
    lengths: u8,
}

/// The bytes of one entry, ordered by length and then by the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Sequence {
    len: u8,
    bytes: [u8; MAX_SEQUENCE],
}

impl Sequence {
    fn new(bytes: &[u8]) -> Option<Sequence> {
        if bytes.is_empty() || bytes.len() > MAX_SEQUENCE {
            return None;
        }
        let mut stored = [0; MAX_SEQUENCE];
        stored[..bytes.len()].copy_from_slice(bytes);
        Some(Sequence {
            len: bytes.len() as u8,
            bytes: stored,
        })
    }

    fn as_slice(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }
}

impl ReadTable {
    /// The length in bytes and the text of the longest entry that starts at `bytes[at]`.
    pub fn match_at(&self, bytes: &[u8], at: usize) -> Option<(usize, &str)> {
        if !*self.first.get(usize::from(*bytes.get(at)?))? {
            return None;
        }
        for len in [4, 2, 1] {
            if self.lengths & (1 << len) == 0 {
                continue;
            }
            let Some(sequence) = bytes.get(at..at + len).and_then(Sequence::new) else {
                continue;
            };
            if let Ok(index) = self
                .entries
                .binary_search_by_key(&sequence, |(key, _)| *key)
            {
                return Some((len, &self.entries[index].1));
            }
        }
        None
    }

    /// The text of exactly `bytes`.
    pub fn get(&self, bytes: &[u8]) -> Option<&str> {
        let sequence = Sequence::new(bytes)?;
        self.entries
            .binary_search_by_key(&sequence, |(key, _)| *key)
            .ok()
            .map(|index| self.entries[index].1.as_str())
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every entry, in file order.
    pub fn iter(&self) -> impl Iterator<Item = (&[u8], &str)> {
        self.entries
            .iter()
            .map(|(sequence, text)| (sequence.as_slice(), text.as_str()))
    }
}

/// Parses the text of the reading file of `page`. The error says what is wrong and on which line.
pub fn parse_read(page: u16, text: &str) -> Result<ReadTable, String> {
    let mut declared = None;
    let mut entries: Vec<(Sequence, String)> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(comment) = line.strip_prefix('#') {
            if let Some(value) = comment.trim().strip_prefix("codepage:") {
                declared = Some(
                    value
                        .trim()
                        .parse::<u16>()
                        .map_err(|_| format!("line {number}: bad code page number"))?,
                );
            }
            continue;
        }
        let (bytes, codes) = line
            .split_once(' ')
            .ok_or_else(|| format!("line {number}: expected `<bytes> <code points>`"))?;
        let bytes = bestfit::hex_bytes(bytes, number)?;
        if !matches!(bytes.len(), 1 | 2 | 4) {
            return Err(format!("line {number}: a sequence is 1, 2 or 4 bytes"));
        }
        let sequence = Sequence::new(&bytes).expect("1, 2 or 4 bytes");
        if entries.last().is_some_and(|(last, _)| *last >= sequence) {
            return Err(format!("line {number}: not in ascending order"));
        }
        let mut text = String::new();
        for (count, code) in codes.trim().split('+').enumerate() {
            if count == MAX_CHARS {
                return Err(format!("line {number}: more than {MAX_CHARS} code points"));
            }
            text.push(bestfit::hex_char(code, number)?);
        }
        entries.push((sequence, text));
    }
    match declared {
        Some(declared) if declared == page => {}
        Some(declared) => return Err(format!("the file says code page {declared}, not {page}")),
        None => return Err("no `# codepage:` line".to_string()),
    }
    let mut first = vec![false; 256];
    let mut lengths = 0u8;
    for (sequence, _) in &entries {
        first[usize::from(sequence.bytes[0])] = true;
        lengths |= 1 << sequence.len;
    }
    Ok(ReadTable {
        entries,
        first,
        lengths,
    })
}

/// The text of a reading file: the comment lines `header` (written as they are),
/// `# codepage: <page>`, and the entries, which must be sorted by length and bytes.
pub fn format_read(page: u16, header: &[String], entries: &[(Vec<u8>, String)]) -> String {
    let mut out = String::new();
    for line in header {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&format!("# codepage: {page}\n"));
    for (bytes, text) in entries {
        let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
        let codes: Vec<String> = text.chars().map(|c| format!("{:X}", c as u32)).collect();
        out.push_str(&format!("{hex} {}\n", codes.join("+")));
    }
    out
}

macro_rules! embedded {
    (write: [$($write:literal)*], read: [$($read:literal)*]) => {
        /// The code pages that have a writing file.
        const WRITE_PAGES: &[u16] = &[$($write),*];
        /// The code pages that have a reading file.
        const READ_PAGES: &[u16] = &[$($read),*];

        /// The characters of `page` that Windows writes to other bytes than `encoding_rs` does;
        /// None when the page has no file.
        pub fn write_table(page: u16) -> Option<&'static bestfit::Table> {
            match page {
                $($write => {
                    static TABLE: std::sync::OnceLock<bestfit::Table> = std::sync::OnceLock::new();
                    Some(TABLE.get_or_init(|| {
                        bestfit::parse(
                            $write,
                            include_str!(concat!("winmap/write/", $write, ".txt")),
                        )
                        .unwrap_or_else(|e| panic!("winmap/write/{}.txt: {e}", $write))
                    }))
                })*
                _ => None,
            }
        }

        /// The byte sequences of `page` that Windows reads as other text than `encoding_rs`
        /// does; None when the page has no file.
        pub fn read_table(page: u16) -> Option<&'static ReadTable> {
            match page {
                $($read => {
                    static TABLE: std::sync::OnceLock<ReadTable> = std::sync::OnceLock::new();
                    Some(TABLE.get_or_init(|| {
                        parse_read(
                            $read,
                            include_str!(concat!("winmap/read/", $read, ".txt")),
                        )
                        .unwrap_or_else(|e| panic!("winmap/read/{}.txt: {e}", $read))
                    }))
                })*
                _ => None,
            }
        }
    };
}

embedded! {
    write: [],
    read: []
}

/// The code pages that have a writing file.
pub fn write_pages() -> &'static [u16] {
    WRITE_PAGES
}

/// The code pages that have a reading file.
pub fn read_pages() -> &'static [u16] {
    READ_PAGES
}

#[cfg(test)]
mod tests;
