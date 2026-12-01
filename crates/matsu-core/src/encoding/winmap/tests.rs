//! Tests of the tables where Windows and `encoding_rs` differ: the file format, the embedded
//! files, and what the codecs do with them. The known entries are what Windows answered when
//! `cargo xtask bestfit` measured it (and the oracle cases `codepage-exact-*`).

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

#[test]
fn parse_read_reads_sequences_of_each_length() {
    let text = "# a comment\n# codepage: 54936\n\n8C 0152\n8140 3000\n81308130 0080+0041\n";
    let table = parse_read(54936, text).expect("valid");
    assert_eq!(table.len(), 3);
    assert_eq!(table.get(&[0x8C]), Some("\u{152}"));
    assert_eq!(table.get(&[0x81, 0x40]), Some("\u{3000}"));
    assert_eq!(table.get(&[0x81, 0x30, 0x81, 0x30]), Some("\u{80}A"));
    assert_eq!(table.get(&[0x8D]), None);
    assert_eq!(table.get(&[0x81, 0x30]), None);
}

#[test]
fn parse_read_counts_up_a_range() {
    let table = parse_read(950, "# codepage: 950\nFE-FF 0100\n8140-8142 EEB8\n").expect("valid");
    assert_eq!(table.len(), 5);
    assert_eq!(table.get(&[0x81, 0x40]), Some("\u{EEB8}"));
    assert_eq!(table.get(&[0x81, 0x41]), Some("\u{EEB9}"));
    assert_eq!(table.get(&[0x81, 0x42]), Some("\u{EEBA}"));
    assert_eq!(table.get(&[0xFE]), Some("\u{100}"));
    assert_eq!(table.get(&[0xFF]), Some("\u{101}"));
    // The bytes are one number: the trail byte runs over into the lead byte.
    let table = parse_read(950, "# codepage: 950\n81FE-8200 0041\n").expect("valid");
    assert_eq!(table.get(&[0x81, 0xFF]), Some("B"));
    assert_eq!(table.get(&[0x82, 0x00]), Some("C"));
}

#[test]
fn parse_read_rejects_bad_ranges() {
    let bad = [
        ("# codepage: 1\n8142-8140 41\n", "backwards"),
        ("# codepage: 1\n81-8140 41\n", "two widths"),
        ("# codepage: 1\n80-82 41+42\n", "two code points"),
        ("# codepage: 1\n80-82 D7FE\n", "across the surrogates"),
        ("# codepage: 1\n80-82 41\n81 42\n", "overlap"),
        ("# codepage: 1\n818181-818183 41\n", "three bytes"),
    ];
    for (text, why) in bad {
        assert!(parse_read(1, text).is_err(), "{why}: {text:?}");
    }
}

#[test]
fn match_at_takes_the_longest_entry_that_starts_there() {
    let table = parse_read(1, "# codepage: 1\n81 0001\n8140 0002\n81308130 0003\n").expect("valid");
    assert_eq!(
        table.match_at(&[0x81, 0x30, 0x81, 0x30], 0),
        Some((4, "\u{3}"))
    );
    assert_eq!(table.match_at(&[0x81, 0x40, 0x41], 0), Some((2, "\u{2}")));
    assert_eq!(table.match_at(&[0x41, 0x81, 0x41], 1), Some((1, "\u{1}")));
    assert_eq!(table.match_at(&[0x81], 0), Some((1, "\u{1}")));
    assert_eq!(table.match_at(&[0x82], 0), None);
    assert_eq!(table.match_at(&[0x41], 5), None);
    // A four-byte entry that is cut short does not match, and the shorter ones are tried.
    assert_eq!(table.match_at(&[0x81, 0x30, 0x81], 0), Some((1, "\u{1}")));
}

#[test]
fn an_empty_table_matches_nothing() {
    let table = parse_read(1, "# codepage: 1\n").expect("valid");
    assert!(table.is_empty());
    assert_eq!(table.match_at(&[0x81, 0x40], 0), None);
}

#[test]
fn parse_read_rejects_bad_files() {
    let bad = [
        ("8C 0152\n", "no codepage line"),
        ("# codepage: 2\n8C 0152\n", "another page"),
        ("# codepage: 1\n8C\n", "no text"),
        ("# codepage: 1\nXY 0152\n", "not hexadecimal"),
        ("# codepage: 1\n8C0 0152\n", "odd digits"),
        ("# codepage: 1\n818181 0152\n", "three bytes"),
        ("# codepage: 1\n8181818181 0152\n", "five bytes"),
        ("# codepage: 1\n8C ZZ\n", "text is not hexadecimal"),
        ("# codepage: 1\n8C D800\n", "a surrogate"),
        ("# codepage: 1\n8C 110000\n", "beyond Unicode"),
        ("# codepage: 1\n8C 41+42+43+44+45\n", "five code points"),
        ("# codepage: 1\n8D 41\n8C 41\n", "not ascending"),
        ("# codepage: 1\n8C 41\n8C 42\n", "twice"),
        (
            "# codepage: 1\n8140 41\n8C 42\n",
            "a shorter one after a longer one",
        ),
    ];
    for (text, why) in bad {
        assert!(parse_read(1, text).is_err(), "{why}: {text:?}");
    }
}

#[test]
fn parse_read_takes_crlf_lines() {
    let table = parse_read(1, "# codepage: 1\r\n8C 0152\r\n").expect("valid");
    assert_eq!(table.len(), 1);
}

#[test]
fn format_read_and_parse_read_agree() {
    let entries = vec![
        (vec![0x8C], "\u{152}".to_string()),
        (vec![0x81, 0x40], "\u{3000}".to_string()),
        (vec![0x81, 0x41], "\u{3001}".to_string()),
        (vec![0x81, 0x42], "\u{3002}".to_string()),
        (vec![0x81, 0x43], "\u{3004}".to_string()),
        (vec![0x81, 0x44], "\u{3005}".to_string()),
        (vec![0x81, 0x30, 0x81, 0x30], "\u{80}A".to_string()),
        (vec![0x81, 0x30, 0x81, 0x31], "\u{81}".to_string()),
    ];
    let header = vec!["# one".to_string()];
    let text = format_read(54936, &header, &entries);
    assert_eq!(
        text,
        "# one\n# codepage: 54936\n8C 152\n8140-8142 3000\n8143-8144 3004\n81308130 80+41\n81308131 81\n"
    );
    let table = parse_read(54936, &text).expect("valid");
    let back: Vec<(Vec<u8>, String)> = table
        .iter()
        .map(|(bytes, text)| (bytes.to_vec(), text.to_string()))
        .collect();
    assert_eq!(back, entries);
}

#[test]
fn every_embedded_file_parses_and_names_its_page() {
    for &page in write_pages() {
        assert!(
            write_table(page).is_some_and(|table| !table.is_empty()),
            "write {page}"
        );
    }
    for &page in read_pages() {
        assert!(
            read_table(page).is_some_and(|table| !table.is_empty()),
            "read {page}"
        );
    }
    assert!(write_table(0).is_none());
    assert!(read_table(437).is_none());
}

#[test]
fn only_code_pages_of_matsu_have_files() {
    for &page in write_pages().iter().chain(read_pages()) {
        assert!(
            crate::encoding::code_page_shape(page).is_some(),
            "page {page} has a file but is not a code page of MATSU Editor"
        );
    }
}

#[test]
fn a_reading_entry_starts_with_a_byte_above_ascii() {
    for &page in read_pages() {
        for (bytes, _) in read_table(page).expect("embedded").iter() {
            assert!(bytes[0] >= 0x80, "page {page}: {bytes:02X?}");
        }
    }
}

#[test]
fn a_writing_entry_is_a_character_that_encoding_rs_writes_to_other_bytes() {
    for &page in write_pages() {
        let encoding = cp(page);
        for (c, bytes) in write_table(page).expect("embedded").iter() {
            let text = c.to_string();
            let (exact, exact_offsets) = encode_exact(encoding, &text);
            assert!(exact_offsets.is_empty(), "page {page}: U+{:X}", c as u32);
            assert_ne!(exact, bytes.as_slice(), "page {page}: U+{:X}", c as u32);
            let (written, offsets) = encode(encoding, &text);
            assert_eq!(written, bytes.as_slice(), "page {page}: U+{:X}", c as u32);
            // Windows' default character is a character that it cannot write: a loss.
            let lost = if bytes.as_slice() == b"?" {
                vec![0]
            } else {
                vec![]
            };
            assert_eq!(offsets, lost, "page {page}: U+{:X}", c as u32);
        }
    }
}

#[test]
fn a_reading_entry_is_read_as_windows_reads_it() {
    for &page in read_pages() {
        let encoding = cp(page);
        for (bytes, text) in read_table(page).expect("embedded").iter() {
            assert_eq!(decode(encoding, bytes), text, "page {page}: {bytes:02X?}");
            let codec = encoding.codec();
            assert_eq!(
                codec.char_len(bytes, 0),
                bytes.len(),
                "page {page}: {bytes:02X?}"
            );
            // Between other text, the bytes are found at the same boundaries.
            let mut around = b"a".to_vec();
            around.extend_from_slice(bytes);
            around.extend_from_slice(b"\n");
            assert_eq!(
                decode(encoding, &around),
                format!("a{text}\n"),
                "page {page}: {bytes:02X?}"
            );
        }
    }
}

#[test]
fn decode_exact_does_not_use_the_reading_table() {
    for &page in read_pages() {
        let encoding = cp(page);
        for (bytes, text) in read_table(page).expect("embedded").iter() {
            assert_ne!(
                encoding.codec().decode_exact(bytes).as_deref(),
                Some(text),
                "page {page}: {bytes:02X?}"
            );
        }
    }
}

#[test]
fn writing_a_character_that_the_page_writes_exactly_is_unchanged_by_the_tables() {
    // Text without any entry gives the same bytes with and without the tables.
    for &page in write_pages() {
        let encoding = cp(page);
        let (with, offsets) = encode(encoding, "Hello, world\n");
        assert_eq!(with, b"Hello, world\n");
        assert!(offsets.is_empty());
    }
}

#[test]
fn the_files_are_the_applied_pages() {
    assert_eq!(write_pages(), APPLIED_PAGES);
    assert_eq!(read_pages(), APPLIED_PAGES);
}
