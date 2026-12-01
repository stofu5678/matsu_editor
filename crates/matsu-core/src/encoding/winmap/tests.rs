//! Tests of the tables where Windows and `encoding_rs` differ: the files, and what the codecs do
//! with them. The known entries are in `known_entries.rs`.

use super::*;
use crate::encoding::{CodePage, Encoding};

pub(super) fn cp(number: u16) -> Encoding {
    Encoding::CodePage(CodePage::new(number).expect("supported code page"))
}

pub(super) fn decode(encoding: Encoding, bytes: &[u8]) -> String {
    let mut out = String::new();
    encoding.codec().decode(bytes, &mut out);
    out
}

pub(super) fn encode(encoding: Encoding, text: &str) -> (Vec<u8>, Vec<usize>) {
    let mut out = Vec::new();
    let offsets = match encoding.codec().encode(text, &mut out) {
        Ok(()) => Vec::new(),
        Err(e) => e.offsets,
    };
    (out, offsets)
}

pub(super) fn encode_exact(encoding: Encoding, text: &str) -> (Vec<u8>, Vec<usize>) {
    let mut out = Vec::new();
    let offsets = match encoding.codec().encode_exact(text, &mut out) {
        Ok(()) => Vec::new(),
        Err(e) => e.offsets,
    };
    (out, offsets)
}

/// The page numbers of the files of a directory of `winmap`, sorted.
fn pages_of_directory(name: &str) -> Vec<u16> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/encoding/winmap")
        .join(name);
    let mut pages: Vec<u16> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| {
            let name = entry.expect("a directory entry").file_name();
            let name = name.to_string_lossy().into_owned();
            name.strip_suffix(".txt")
                .and_then(|stem| stem.parse().ok())
                .unwrap_or_else(|| panic!("{name} is not <page>.txt"))
        })
        .collect();
    pages.sort_unstable();
    pages
}

#[test]
fn the_files_are_the_applied_pages() {
    let mut applied = APPLIED_PAGES.to_vec();
    applied.sort_unstable();
    assert_eq!(pages_of_directory("write"), applied);
    assert_eq!(pages_of_directory("read"), applied);
}

#[test]
fn only_single_byte_code_pages_of_matsu_are_applied() {
    for &page in APPLIED_PAGES {
        assert_eq!(
            crate::encoding::code_page_shape(page),
            Some(crate::encoding::CodePageShape::Single),
            "page {page}"
        );
        assert!(write_table(page).is_some_and(|table| !table.is_empty()));
        assert!(read_table(page).is_some_and(|table| table.iter().next().is_some()));
    }
    assert!(write_table(0).is_none());
    assert!(read_table(437).is_none());
}

#[test]
fn a_reading_entry_is_a_byte_that_encoding_rs_reads_otherwise() {
    for &page in APPLIED_PAGES {
        let encoding = cp(page);
        for (byte, c) in read_table(page).expect("applied").iter() {
            assert!(byte >= 0x80, "page {page}: {byte:#04X}");
            assert_eq!(decode(encoding, &[byte]), c.to_string(), "page {page}");
            assert_ne!(
                encoding.codec().decode_exact(&[byte]).as_deref(),
                Some(c.to_string().as_str()),
                "page {page}: {byte:#04X}"
            );
            // Between other text, the byte is read the same.
            let around = [b'a', byte, b'\n'];
            assert_eq!(
                decode(encoding, &around),
                format!("a{c}\n"),
                "page {page}: {byte:#04X}"
            );
        }
    }
}

#[test]
fn the_map_of_every_byte_agrees_with_decoding_each_byte_alone() {
    for &page in APPLIED_PAGES {
        let map = read_table(page).expect("applied").chars_of_bytes();
        for byte in 0..=255u8 {
            let alone = decode(cp(page), &[byte]);
            assert_eq!(
                alone,
                map[usize::from(byte)].to_string(),
                "page {page}: {byte:#04X}"
            );
        }
    }
}

#[test]
fn a_writing_entry_is_a_character_that_encoding_rs_writes_to_other_bytes() {
    for &page in APPLIED_PAGES {
        let encoding = cp(page);
        for (c, bytes) in write_table(page).expect("applied").iter() {
            let text = c.to_string();
            let (exact, exact_offsets) = encode_exact(encoding, &text);
            assert!(exact_offsets.is_empty(), "page {page}: U+{:X}", c as u32);
            assert_ne!(exact, bytes.as_slice(), "page {page}: U+{:X}", c as u32);
            let (written, offsets) = encode(encoding, &text);
            assert_eq!(written, bytes.as_slice(), "page {page}: U+{:X}", c as u32);
            // A character that is not read back as itself is a loss, as Sakura's check finds.
            let lost = if decode(encoding, bytes.as_slice()) == text {
                vec![]
            } else {
                vec![0]
            };
            assert_eq!(offsets, lost, "page {page}: U+{:X}", c as u32);
        }
    }
}

#[test]
fn a_range_is_read_the_same_whole_and_byte_by_byte() {
    for &page in APPLIED_PAGES {
        let encoding = cp(page);
        let bytes: Vec<u8> = (0..=255u8).collect();
        let whole = decode(encoding, &bytes);
        let mut single = String::new();
        for byte in &bytes {
            single.push_str(&decode(encoding, &[*byte]));
        }
        assert_eq!(whole, single, "page {page}");
        for i in 0..bytes.len() {
            assert_eq!(encoding.codec().char_len(&bytes, i), 1);
        }
    }
}
