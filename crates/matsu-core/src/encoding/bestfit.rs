//! The best-fit tables: what Windows writes for a character that a code page does not have.
//!
//! `WideCharToMultiByte` without `WC_NO_BEST_FIT_CHARS` does not stop at a character that the
//! code page lacks: it writes a similar one (full-width `Ａ` as `A`, U+3000 as a space in 1252).
//! Sakura calls it that way, so what it saves in a code page depends on those approximations.
//! These tables are what Windows answered when `cargo xtask bestfit` asked it for every
//! character, one file per code page (`bestfit/<number>.txt`). They are MATSU Editor's own
//! measurement; no table of Microsoft, Unicode or ICU was read or copied.
//!
//! # How the tables are made and checked
//!
//! `cargo xtask bestfit` (Windows only, `xtask/src/bestfit/`) calls `WideCharToMultiByte` with the
//! flags Sakura uses for each code page on every character from U+0000 to U+10FEFF, and keeps the
//! characters that [`Codec::encode_exact`](super::Codec::encode_exact) cannot write and for which
//! Windows did not write its default character. A test of `xtask` (`cargo test -p xtask bestfit`,
//! Windows only; CI runs it on windows-x64 and windows-arm64) measures again and compares the
//! entries with the committed files, and a test of this module checks on every OS that the files
//! in `bestfit/` and the `embedded!` list below are the same set.
//!
//! # Licence
//!
//! The tables are MATSU Editor's own measurement of the Windows API. No table of Microsoft
//! (`WindowsBestFit`), Unicode, ICU or .NET was downloaded, read or copied, so nothing is added to
//! `THIRD_PARTY_NOTICES.txt`.
//!
//! # What a table holds
//!
//! Only the characters that the code page cannot write exactly (that is, that MATSU Editor's
//! exact encoder refuses) and for which Windows did not write its default character. A table
//! never overrides an exact mapping. A page without such characters has no file.
//!
//! # The file format
//!
//! Lines that start with `#` are comments, except that the line `# codepage: <number>` is
//! required and must name the page of the file. The header also holds the generator command and
//! the Windows version (major, minor, build). Every other line is an entry, sorted by code point:
//!
//! ```text
//! 3000 20
//! FF21-FF3A 41
//! ```
//!
//! The first field is a code point in hexadecimal (`FF21`), or a range of them (`FF21-FF3A`).
//! The second is the bytes Windows wrote, in hexadecimal, 1 to 4 bytes. In a range, the bytes
//! are those of the first code point, and each next code point has the bytes counted up by one
//! (as a big-endian number of the same width), so `FF21-FF3A 41` is `Ａ` to `A` ... `Ｚ` to `Z`.
//! Code points above U+FFFF are a surrogate pair for Windows (the code pages that Sakura hands
//! whole strings to, `CCodePage`).
//!
//! # Who uses a table
//!
//! `CCodePage::UniToCP` (sakura_core/charset/CCodePage.cpp line 128) passes the text to
//! `WideCharToMultiByte` with `WC_SEPCHARS` (line 24), and so do `CLatin1::_UniToLatin1_char`
//! (code page 1252, `CLatin1.h` line 61) and `MyWideCharToMultiByte_JP` (code page 932,
//! `codeutil.h` line 156, for Shift_JIS, EUC and ISO-2022-JP). The tables are parsed on first
//! use, one code page at a time.

/// How many bytes one entry holds at most.
const MAX_BYTES: usize = 4;

/// The bytes Windows wrote for one character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bytes {
    len: u8,
    bytes: [u8; MAX_BYTES],
}

impl Bytes {
    /// The bytes, or None when `bytes` is empty or longer than 4.
    pub fn new(bytes: &[u8]) -> Option<Bytes> {
        if bytes.is_empty() || bytes.len() > MAX_BYTES {
            return None;
        }
        let mut stored = [0; MAX_BYTES];
        stored[..bytes.len()].copy_from_slice(bytes);
        Some(Bytes {
            len: bytes.len() as u8,
            bytes: stored,
        })
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }
}

/// The parsed table of one code page: entries sorted by code point.
#[derive(Debug, Default)]
pub struct Table {
    entries: Vec<(u32, Bytes)>,
}

impl Table {
    /// The bytes for `c`, if Windows approximated it.
    pub fn get(&self, c: char) -> Option<Bytes> {
        let key = c as u32;
        self.entries
            .binary_search_by_key(&key, |&(code, _)| code)
            .ok()
            .map(|index| self.entries[index].1)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every entry, in code point order.
    pub fn iter(&self) -> impl Iterator<Item = (char, Bytes)> + '_ {
        self.entries.iter().map(|&(code, bytes)| {
            (
                char::from_u32(code).expect("parse keeps scalar values"),
                bytes,
            )
        })
    }
}

/// Parses the text of the file of `page`. The error says what is wrong and on which line.
pub fn parse(page: u16, text: &str) -> Result<Table, String> {
    let mut declared = None;
    let mut entries: Vec<(u32, Bytes)> = Vec::new();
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
        let (codes, bytes) = line
            .split_once(' ')
            .ok_or_else(|| format!("line {number}: expected `<code point> <bytes>`"))?;
        let (first, last) = match codes.split_once('-') {
            Some((first, last)) => (hex_code(first, number)?, hex_code(last, number)?),
            None => {
                let code = hex_code(codes, number)?;
                (code, code)
            }
        };
        if last < first {
            return Err(format!("line {number}: the range ends before it starts"));
        }
        if entries.last().is_some_and(|&(code, _)| code >= first) {
            return Err(format!("line {number}: not in ascending order"));
        }
        let base = hex_bytes(bytes.trim(), number)?;
        let width = base.len();
        // The bytes as a number, counted up by one for each code point of the range.
        let start = base.iter().fold(0u64, |acc, &b| (acc << 8) | u64::from(b));
        let count = u64::from(last - first);
        if start + count >= 1 << (8 * width) {
            return Err(format!("line {number}: the bytes run past their width"));
        }
        for step in 0..=count {
            let value = start + step;
            let mut written = [0u8; MAX_BYTES];
            for (place, slot) in written[..width].iter_mut().enumerate() {
                *slot = (value >> (8 * (width - 1 - place))) as u8;
            }
            let code = first + step as u32;
            if char::from_u32(code).is_none() {
                return Err(format!("line {number}: the range holds a surrogate"));
            }
            let bytes = Bytes::new(&written[..width]).expect("width is 1 to 4");
            entries.push((code, bytes));
        }
    }
    match declared {
        Some(declared) if declared == page => Ok(Table { entries }),
        Some(declared) => Err(format!("the file says code page {declared}, not {page}")),
        None => Err("no `# codepage:` line".to_string()),
    }
}

fn hex_code(text: &str, line: usize) -> Result<u32, String> {
    let code = u32::from_str_radix(text, 16)
        .map_err(|_| format!("line {line}: `{text}` is not a hexadecimal code point"))?;
    if char::from_u32(code).is_none() {
        return Err(format!("line {line}: U+{code:X} is not a scalar value"));
    }
    Ok(code)
}

fn hex_bytes(text: &str, line: usize) -> Result<Vec<u8>, String> {
    if text.is_empty()
        || !text.len().is_multiple_of(2)
        || text.len() > 2 * MAX_BYTES
        || !text.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(format!(
            "line {line}: `{text}` is not 1 to 4 bytes in hexadecimal"
        ));
    }
    Ok((0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("checked hexadecimal"))
        .collect())
}

/// The text of a table file: the comment lines `header` (each one starts with `# `, they are
/// written as they are), `# codepage: <page>`, and the entries (sorted by code point, each once)
/// with the runs joined into ranges. [`parse`] reads it back.
pub fn format(page: u16, header: &[String], entries: &[(char, Vec<u8>)]) -> String {
    let mut out = String::new();
    for line in header {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&format!("# codepage: {page}\n"));
    let mut index = 0;
    while index < entries.len() {
        let (first, ref bytes) = entries[index];
        let mut end = index;
        while end + 1 < entries.len()
            && entries[end + 1].0 as u32 == entries[end].0 as u32 + 1
            && next_bytes(&entries[end].1).as_ref() == Some(&entries[end + 1].1)
        {
            end += 1;
        }
        let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
        if end == index {
            out.push_str(&format!("{:X} {hex}\n", first as u32));
        } else {
            out.push_str(&format!(
                "{:X}-{:X} {hex}\n",
                first as u32, entries[end].0 as u32
            ));
        }
        index = end + 1;
    }
    out
}

/// `bytes` counted up by one as a big-endian number of the same width; None if it would overflow.
fn next_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut next = bytes.to_vec();
    for byte in next.iter_mut().rev() {
        let (value, carry) = byte.overflowing_add(1);
        *byte = value;
        if !carry {
            return Some(next);
        }
    }
    None
}

/// Makes `$list` (the pages that have a file in `$dir`, one `<page>.txt` each) and `$table`, which
/// parses the file of a page on first use. `winmap` uses it for its two directories too.
macro_rules! embedded {
    ($dir:literal, $table:ident, $list:ident, $($page:literal)*) => {
        /// The code pages that have a table file.
        const $list: &[u16] = &[$($page),*];

        /// The table of `page`, parsed on first use; None when the page has no file.
        pub fn $table(page: u16) -> Option<&'static $crate::encoding::bestfit::Table> {
            match page {
                $($page => {
                    static TABLE: std::sync::OnceLock<$crate::encoding::bestfit::Table> = std::sync::OnceLock::new();
                    Some(TABLE.get_or_init(|| {
                        $crate::encoding::bestfit::parse(
                            $page,
                            include_str!(concat!($dir, $page, ".txt")),
                        )
                        .unwrap_or_else(|e| panic!("{}{}.txt: {e}", $dir, $page))
                    }))
                })*
                _ => None,
            }
        }
    };
}
pub(super) use embedded;

embedded! {
    "bestfit/", table, EMBEDDED,
    866 874 932 936 949 950 1250 1251 1252 1253 1254 1255 1256 1257 1258 10000 10007 10017
    20866 21866 28592 28593 28594 28595 28596 28597 28598 28599 28603 28605 38598 51949
    54936
}

/// The code pages that have a table file.
pub fn embedded_pages() -> &'static [u16] {
    EMBEDDED
}

/// Whether Sakura passes characters above U+FFFF to Windows for `page`, as a whole string, so that
/// Windows sees the surrogate pair. It does for `CCodePage`. `CLatin1` (1252) and `CShiftJis` and
/// `CEuc` (932) write `?` for them without asking (`_UniToLatin1_char`, `_UniToSjis_char` and
/// `_UniToEucjp_char`: `CHARSET_UNI_SURROG`).
pub fn passes_pairs_to_windows(page: u16) -> bool {
    page != 1252 && page != 932
}

/// The bytes Windows writes for `c` in `page`, if the table has it. A character above U+FFFF
/// only counts for the pages that [`passes_pairs_to_windows`].
pub fn lookup(page: u16, c: char) -> Option<Bytes> {
    if c.len_utf16() == 2 && !passes_pairs_to_windows(page) {
        return None;
    }
    table(page)?.get(c)
}

#[cfg(test)]
mod tests;
