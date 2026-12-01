//! Tests of the best-fit tables: the file format, the embedded files, and what the encoders do with
//! them. The known entries are what Windows answered (the oracle case `saveloss-jp-to-latin1`:
//! `ＡＢＣ　１２３` is `ABC 123` in 1252; `saveloss-jp-to-cp1251`: `ＡＢＣ` is `ABC` and U+3000 is
//! `?` in 1251).

use super::*;
use crate::encoding::{CodePage, Encoding};

fn cp(number: u16) -> Encoding {
    Encoding::CodePage(CodePage::new(number).expect("supported code page"))
}

fn encode(encoding: Encoding, text: &str) -> (Vec<u8>, Vec<usize>) {
    let mut out = Vec::new();
    let offsets = match encoding.codec().encode(text, &mut out) {
        Ok(()) => Vec::new(),
        Err(e) => e.offsets,
    };
    (out, offsets)
}

fn encode_exact(encoding: Encoding, text: &str) -> (Vec<u8>, Vec<usize>) {
    let mut out = Vec::new();
    let offsets = match encoding.codec().encode_exact(text, &mut out) {
        Ok(()) => Vec::new(),
        Err(e) => e.offsets,
    };
    (out, offsets)
}

fn entry(code: char, bytes: &[u8]) -> (char, Vec<u8>) {
    (code, bytes.to_vec())
}

#[test]
fn parse_reads_single_entries_and_ranges() {
    let text = "# a comment\n# codepage: 1252\n\n3000 20\nFF21-FF23 41\nFF41-FF42 8140\n";
    let table = parse(1252, text).expect("valid");
    assert_eq!(table.len(), 6);
    assert_eq!(table.get('\u{3000}').unwrap().as_slice(), [0x20]);
    assert_eq!(table.get('\u{FF21}').unwrap().as_slice(), [0x41]);
    assert_eq!(table.get('\u{FF22}').unwrap().as_slice(), [0x42]);
    assert_eq!(table.get('\u{FF23}').unwrap().as_slice(), [0x43]);
    assert_eq!(table.get('\u{FF41}').unwrap().as_slice(), [0x81, 0x40]);
    assert_eq!(table.get('\u{FF42}').unwrap().as_slice(), [0x81, 0x41]);
    assert_eq!(table.get('\u{FF24}'), None);
}

#[test]
fn parse_counts_a_range_across_a_byte_boundary() {
    let table = parse(936, "# codepage: 936\n2000-2002 81FE\n").expect("valid");
    assert_eq!(table.get('\u{2000}').unwrap().as_slice(), [0x81, 0xFE]);
    assert_eq!(table.get('\u{2001}').unwrap().as_slice(), [0x81, 0xFF]);
    assert_eq!(table.get('\u{2002}').unwrap().as_slice(), [0x82, 0x00]);
}

#[test]
fn parse_reads_a_supplementary_code_point_and_four_bytes() {
    let table = parse(54936, "# codepage: 54936\n1F600 81308130\n").expect("valid");
    assert_eq!(
        table.get('\u{1F600}').unwrap().as_slice(),
        [0x81, 0x30, 0x81, 0x30]
    );
}

#[test]
fn parse_rejects_bad_files() {
    let bad = [
        ("3000 20\n", "no codepage line"),
        ("# codepage: 1251\n3000 20\n", "another page"),
        ("# codepage: 1252\n3000\n", "no bytes"),
        ("# codepage: 1252\nXYZ 20\n", "not hexadecimal"),
        ("# codepage: 1252\n3000 2\n", "odd digits"),
        ("# codepage: 1252\n3000 \n", "empty bytes"),
        ("# codepage: 1252\n3000 2020202020\n", "five bytes"),
        ("# codepage: 1252\nD800 20\n", "a surrogate"),
        ("# codepage: 1252\n110000 20\n", "beyond Unicode"),
        ("# codepage: 1252\n3001 20\n3000 20\n", "not ascending"),
        ("# codepage: 1252\n3000 20\n3000 21\n", "twice"),
        ("# codepage: 1252\n3000-3003 20\n3002 20\n", "overlap"),
        ("# codepage: 1252\n3002-3000 20\n", "backwards range"),
        (
            "# codepage: 1252\nD7FF-E000 00000000\n",
            "a range across the surrogates",
        ),
        (
            "# codepage: 1252\n3000-3002 FF\n",
            "bytes run past the width",
        ),
    ];
    for (text, why) in bad {
        assert!(parse(1252, text).is_err(), "{why}: {text:?}");
    }
}

#[test]
fn parse_takes_crlf_lines() {
    let table = parse(1252, "# codepage: 1252\r\n3000 20\r\n").expect("valid");
    assert_eq!(table.len(), 1);
}

#[test]
fn format_joins_runs_and_parse_reads_them_back() {
    let entries = vec![
        entry('\u{3000}', &[0x20]),
        entry('\u{FF21}', &[0x41]),
        entry('\u{FF22}', &[0x42]),
        entry('\u{FF23}', &[0x43]),
        entry('\u{FF25}', &[0x45]),
        entry('\u{FF26}', &[0x41, 0xFF]),
        entry('\u{FF27}', &[0x42, 0x00]),
        entry('\u{FF28}', &[0x55]),
        entry('\u{1F600}', &[0x3F]),
    ];
    let header = vec!["# one".to_string(), "# two".to_string()];
    let text = format(1252, &header, &entries);
    assert_eq!(
        text,
        "# one\n# two\n# codepage: 1252\n3000 20\nFF21-FF23 41\nFF25 45\nFF26-FF27 41FF\nFF28 55\n1F600 3F\n"
    );
    let table = parse(1252, &text).expect("valid");
    let back: Vec<(char, Vec<u8>)> = table
        .iter()
        .map(|(c, bytes)| (c, bytes.as_slice().to_vec()))
        .collect();
    assert_eq!(back, entries);
}

#[test]
fn format_does_not_join_across_a_byte_overflow_of_one_byte() {
    // 0xFF + 1 does not fit in one byte, so the next entry stays its own line.
    let entries = vec![entry('\u{2000}', &[0xFF]), entry('\u{2001}', &[0x00])];
    let text = format(1252, &[], &entries);
    assert_eq!(text, "# codepage: 1252\n2000 FF\n2001 00\n");
}

#[test]
fn every_embedded_file_parses_and_names_its_page() {
    for &page in embedded_pages() {
        let table = table(page).unwrap_or_else(|| panic!("page {page} has no table"));
        // Every entry is a character that the exact encoder of the page refuses.
        for (c, bytes) in table.iter() {
            assert!(
                !bytes.as_slice().is_empty(),
                "page {page}: U+{:X}",
                c as u32
            );
        }
    }
    assert!(table(0).is_none());
    assert!(table(437).is_none());
}

#[test]
fn every_measured_page_with_a_file_is_embedded() {
    for &page in embedded_pages() {
        assert!(
            crate::encoding::best_fit_measured_pages().contains(&page),
            "page {page} is embedded but not measured"
        );
    }
}

#[test]
fn the_tables_only_hold_characters_the_exact_encoder_refuses() {
    for &page in embedded_pages() {
        let encoding = Encoding::from_sakura_code(i32::from(page)).expect("a known code page");
        for (c, _) in table(page).expect("embedded").iter() {
            let (_, offsets) = encode_exact(encoding, &c.to_string());
            assert!(
                !offsets.is_empty(),
                "page {page}: U+{:X} is in the table but the exact encoder writes it",
                c as u32
            );
        }
    }
}

#[test]
fn latin1_writes_what_windows_writes_and_does_not_report_it() {
    let (bytes, offsets) = encode(Encoding::Latin1, "ＡＢＣ　１２３");
    assert_eq!(bytes, b"ABC 123");
    assert!(offsets.is_empty());
    // Without the table it is `?` and reported.
    let (bytes, offsets) = encode_exact(Encoding::Latin1, "ＡＢＣ");
    assert_eq!(bytes, b"???");
    assert_eq!(offsets, [0, 3, 6]);
}

#[test]
fn code_page_1251_writes_the_approximation_and_reports_it() {
    let (bytes, offsets) = encode(cp(1251), "ＡＢＣ　１");
    // Full-width letters and digits are approximated; U+3000 is not.
    assert_eq!(bytes, b"ABC?1");
    // The report lists what Sakura's save check finds when it compares the text read back:
    // every character that is not written as it is, the approximated ones too.
    assert_eq!(offsets, [0, 3, 6, 9, 12]);
}

#[test]
fn code_page_1252_through_the_table_has_the_ideographic_space() {
    assert_eq!(
        table(1252)
            .expect("embedded")
            .get('\u{3000}')
            .unwrap()
            .as_slice(),
        [0x20]
    );
    assert_eq!(
        table(1252)
            .expect("embedded")
            .get('\u{FF21}')
            .unwrap()
            .as_slice(),
        [0x41]
    );
    let table_1251 = table(1251).expect("embedded");
    assert_eq!(table_1251.get('\u{FF21}').unwrap().as_slice(), [0x41]);
    assert_eq!(table_1251.get('\u{3000}'), None);
}

#[test]
fn mixed_text_keeps_the_offsets_of_the_characters_that_are_reported() {
    // A, an exact Cyrillic letter, a full-width B (best fit), a hiragana (lost), a Latin letter.
    let text = "AЖＢあz";
    let (bytes, offsets) = encode(cp(1251), text);
    assert_eq!(bytes, [b'A', 0xC6, b'B', b'?', b'z']);
    assert_eq!(offsets, [3, 6]);
    // The same text without the table: one `?` more.
    let (bytes, offsets) = encode_exact(cp(1251), text);
    assert_eq!(bytes, [b'A', 0xC6, b'?', b'?', b'z']);
    assert_eq!(offsets, [3, 6]);
}

#[test]
fn a_stand_in_between_approximated_characters_is_still_its_byte() {
    let stand_in = char::from_u32(crate::encoding::INVALID_BYTE_BASE + 0x81).unwrap();
    let text = format!("Ａ{stand_in}Ｂ");
    let (bytes, offsets) = encode(cp(1251), &text);
    assert_eq!(bytes, [b'A', 0x81, b'B']);
    assert_eq!(offsets, [0, 3 + 4]);
}

#[test]
fn shift_jis_writes_an_approximation_without_reporting_it() {
    // U+3099 (a combining mark) is not in the CP932 table; Windows writes 0x814A, the voiced-sound
    // mark, for it (`MyWideCharToMultiByte_JP`, no `blost`; the table of code page 932).
    let (bytes, offsets) = encode(Encoding::ShiftJis, "a\u{3099}b");
    assert_eq!(bytes, [b'a', 0x81, 0x4A, b'b']);
    assert!(offsets.is_empty());
    let (bytes, offsets) = encode_exact(Encoding::ShiftJis, "a\u{3099}b");
    assert_eq!(bytes, *b"a?b");
    assert_eq!(offsets, [1]);
    // A single byte that Windows answers is written as it is (U+0080 is 0x80), but EUC and
    // ISO-2022-JP take only ASCII and half-width katakana there.
    let (bytes, offsets) = encode(Encoding::ShiftJis, "\u{0080}");
    assert_eq!(bytes, [0x80]);
    assert!(offsets.is_empty());
    let (bytes, offsets) = encode(Encoding::EucJp, "\u{0080}");
    assert_eq!(bytes, *b"?");
    assert_eq!(offsets, [0]);
}

#[test]
fn shift_jis_still_rejects_what_sakura_rejects_before_asking_windows() {
    // `IsWctombcNonroundtrip`: U+3094 and the Latin-1 letters stay `?` whatever Windows says.
    for c in ['\u{3094}', '\u{00E9}', '\u{00C0}', '\u{00A5}'] {
        let (bytes, offsets) = encode(Encoding::ShiftJis, &c.to_string());
        assert_eq!(bytes, b"?", "U+{:X}", c as u32);
        assert_eq!(offsets, [0], "U+{:X}", c as u32);
    }
}

#[test]
fn supplementary_characters_use_a_table_only_where_sakura_asks_windows() {
    assert!(!passes_pairs_to_windows(1252));
    assert!(!passes_pairs_to_windows(932));
    assert!(passes_pairs_to_windows(1251));
    // Latin1 writes `?` for a pair without asking Windows, even if a table had one.
    let (bytes, offsets) = encode(Encoding::Latin1, "\u{1F600}");
    assert_eq!(bytes, b"?");
    assert_eq!(offsets, [0]);
}

#[test]
fn the_embedded_list_is_the_files_of_the_folder() {
    // A file that nobody lists is never used, and a listed file that is missing does not build;
    // this catches the first kind on every OS.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/encoding/bestfit");
    let mut files: Vec<u16> = std::fs::read_dir(&dir)
        .expect("the folder of the tables")
        .filter_map(|entry| {
            let name = entry.expect("an entry").file_name().into_string().ok()?;
            name.strip_suffix(".txt")?.parse().ok()
        })
        .collect();
    files.sort_unstable();
    let mut listed = embedded_pages().to_vec();
    listed.sort_unstable();
    assert_eq!(files, listed);
}

/// A save skips the count of silent best-fit characters for an encoding that says it has no table:
/// for those, the exact encoding must be the encoding itself.
#[test]
fn an_encoding_without_best_fit_encodes_exactly_as_it_encodes() {
    let text: String = ('\u{80}'..='\u{3200}')
        .chain('\u{ff00}'..='\u{ff5f}')
        .filter(|c| !(0xd800..0xe000).contains(&u32::from(*c)))
        .collect();
    for encoding in Encoding::choices() {
        if !encoding.codec().has_best_fit() {
            assert_eq!(
                encode(encoding, &text),
                encode_exact(encoding, &text),
                "{encoding:?} says it has no best-fit table"
            );
        }
    }
    assert!(!Encoding::Utf8.codec().has_best_fit());
    assert!(Encoding::Latin1.codec().has_best_fit());
    assert!(Encoding::ShiftJis.codec().has_best_fit());
}
