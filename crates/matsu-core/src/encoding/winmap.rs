//! Where `encoding_rs` and Windows map a single-byte code page differently, measured on Windows.
//!
//! MATSU Editor reads and writes the code pages of [`super::CodePage`] with the WHATWG tables of
//! `encoding_rs`. Sakura converts them with `MultiByteToWideChar` and `WideCharToMultiByte`
//! (`CCodePage::CPToUni` and `CCodePage::UniToCP`), and the two sets of tables are not the same.
//! `cargo xtask bestfit` (Windows only, `xtask/src/bestfit/`) asks Windows about every character
//! and every byte sequence of every code page and keeps what differs. The differences are applied
//! for the pages of [`APPLIED_PAGES`] only (28597 and 28599, which have one byte per character);
//! the generator reports the others. These are MATSU Editor's own measurements; no table of
//! Microsoft, Unicode, ICU or .NET was read or copied (the same rule as [`super::bestfit`]).
//!
//! # Writing: `winmap/write/<page>.txt`
//!
//! The characters that both `encoding_rs` and Windows can write, to different bytes. The file has
//! the format of the best-fit tables (see [`super::bestfit`]), and an entry comes before the
//! `encoding_rs` table: [`write_table`]. A character that `encoding_rs` cannot write is not here;
//! it is in the best-fit table if Windows writes something for it. An entry whose bytes are `?`
//! is a character that Windows cannot write while `encoding_rs` writes bytes that Windows reads as
//! another character (the euro sign at 0x80 of 28599).
//!
//! # Reading: `winmap/read/<page>.txt`
//!
//! The bytes that Windows reads (`MultiByteToWideChar` with the flags Sakura passes, 0:
//! `nToWideCharFlags`, `CCodePage.cpp` line 23, used by `CPToUni` at line 82; checked as valid
//! with `MB_ERR_INVALID_CHARS`) as another character than `encoding_rs` does, or that
//! `encoding_rs` does not read. A byte that `encoding_rs` reads and Windows does not is not here:
//! MATSU keeps reading it, so that the bytes are not lost (and keeps writing its character).
//!
//! The file has the same format and is in the same order as a best-fit table, so it is one line
//! per character: `<code point> <byte>` means that the byte is read as that character
//! (`2BD A1`: 0xA1 is U+02BD).
//!
//! # Which pages
//!
//! [`APPLIED_PAGES`] is the one list: both directories have a file for each of its pages (a test
//! compares the lists with the directories), and a test of `xtask` (Windows only, CI runs it on
//! windows-x64 and windows-arm64) measures again and compares the files.

use super::bestfit::{self, embedded};

embedded! {
    "winmap/write/", write_table, WRITE_PAGES,
    28597 28599
}

embedded! {
    "winmap/read/", read_inverse, READ_PAGES,
    28597 28599
}

/// The code pages whose measured differences are applied (the user's rules were decided for these
/// pages only). Each has a file in `winmap/write/` and in `winmap/read/`.
pub const APPLIED_PAGES: &[u16] = WRITE_PAGES;

/// The bytes of a single-byte code page that Windows reads as another character than
/// `encoding_rs` does.
#[derive(Debug)]
pub struct ReadTable {
    chars: [Option<char>; 256],
    /// The character of every byte: Windows' where the table has one, else what `encoding_rs`
    /// reads, else the stand-in of the byte. Built with the table, from the decoder of its page.
    all: [char; 256],
}

impl ReadTable {
    /// The character that Windows reads `byte` as, if `encoding_rs` reads it otherwise.
    pub fn get(&self, byte: u8) -> Option<char> {
        self.chars[usize::from(byte)]
    }

    /// The character of every byte: this table's, else what `encoding_rs` reads, else the
    /// stand-in of the byte.
    pub fn chars_of_bytes(&self) -> &[char; 256] {
        &self.all
    }

    /// Whether `byte` is in the table.
    pub fn contains(&self, byte: u8) -> bool {
        self.chars[usize::from(byte)].is_some()
    }

    /// Every entry, in byte order.
    pub fn iter(&self) -> impl Iterator<Item = (u8, char)> + '_ {
        (0..=255u8).filter_map(|byte| self.get(byte).map(|c| (byte, c)))
    }
}

/// The reading table of `page`, or None when the page has no file.
pub fn read_table(page: u16) -> Option<&'static ReadTable> {
    static TABLES: [std::sync::OnceLock<ReadTable>; READ_PAGES.len()] =
        [const { std::sync::OnceLock::new() }; READ_PAGES.len()];
    let index = READ_PAGES.iter().position(|&p| p == page)?;
    Some(TABLES[index].get_or_init(|| {
        invert(
            page,
            read_inverse(page).expect("a page of the list has a file"),
        )
        .unwrap_or_else(|e| panic!("winmap/read/{page}.txt: {e}"))
    }))
}

/// The table of bytes for the lines of a file (character, byte) of `page`.
fn invert(page: u16, inverse: &bestfit::Table) -> Result<ReadTable, String> {
    let mut chars = [None; 256];
    for (c, bytes) in inverse.iter() {
        let &[byte] = bytes.as_slice() else {
            return Err(format!("U+{:X}: a single byte is expected", c as u32));
        };
        if byte < 0x80 || chars[usize::from(byte)].replace(c).is_some() {
            return Err(format!("byte {byte:#04X}: not above ASCII, or twice"));
        }
    }
    let info = super::codepage::CodePageInfo::find(page)
        .ok_or_else(|| format!("page {page} is not supported"))?;
    let all = std::array::from_fn(|index| {
        let byte = index as u8;
        chars[index].unwrap_or_else(|| info.raw_byte_char(byte))
    });
    Ok(ReadTable { chars, all })
}

#[cfg(test)]
mod known_entries;
#[cfg(test)]
mod tests;
