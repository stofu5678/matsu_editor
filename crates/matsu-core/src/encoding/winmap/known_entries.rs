//! Known entries of the tables where Windows and `encoding_rs` differ: the pages 28597, 28599,
//! 51949 and 54936 (the ones the numbers of `cargo xtask bestfit` first showed), and a few of the
//! other pages that the measurement found. Every value is what Windows answered
//! (`MultiByteToWideChar` and `WideCharToMultiByte`, Windows 10.0.26300).

use super::tests::{cp, decode, encode, encode_exact};

/// Decodes `bytes` and encodes the text again: the bytes that come back, and the offsets that the
/// encoder reports.
fn round_trip(page: u16, bytes: &[u8]) -> (Vec<u8>, Vec<usize>) {
    encode(cp(page), &decode(cp(page), bytes))
}

#[test]
fn iso_8859_9_reads_the_c1_controls_and_not_windows_1254() {
    let encoding = cp(28599);
    assert_eq!(
        decode(encoding, b"\x80\x82\x8C\x91\x9C\x9F"),
        "\u{80}\u{82}\u{8C}\u{91}\u{9C}\u{9F}"
    );
    // The letters of the code page are the same in both.
    assert_eq!(
        decode(encoding, b"\xD0\xDD\xDE\xF0\xFD\xFE"),
        "\u{11E}\u{130}\u{15E}\u{11F}\u{131}\u{15F}"
    );
    // Whole text and ASCII around the override.
    assert_eq!(decode(encoding, b"a\x80b\r\n"), "a\u{80}b\r\n");
}

#[test]
fn iso_8859_9_writes_what_windows_writes_for_the_windows_1254_characters() {
    let encoding = cp(28599);
    let (bytes, offsets) = encode(
        encoding,
        "\u{152}\u{153}\u{160}\u{161}\u{178}\u{192}\u{2C6}\u{2DC}",
    );
    assert_eq!(bytes, b"OoSsYf^~");
    assert!(offsets.is_empty(), "{offsets:?}");
    let (bytes, offsets) = encode(
        encoding,
        "\u{2013}\u{2014}\u{2018}\u{2019}\u{201A}\u{201C}\u{201D}\u{201E}\u{2022}\u{2026}\u{2039}\u{203A}\u{2122}",
    );
    assert_eq!(bytes, b"--'',\"\"\"..<>T");
    assert!(offsets.is_empty(), "{offsets:?}");
    // The euro sign, the dagger and the per mille sign are not in ISO-8859-9. windows-1254 has them
    // at 0x80, 0x86, 0x87 and 0x89, which are C1 controls here: Windows writes `?`, and the save
    // check reports them.
    let (bytes, offsets) = encode(encoding, "\u{20AC}\u{2020}\u{2021}\u{2030}");
    assert_eq!(bytes, b"????");
    assert_eq!(offsets, [0, 3, 6, 9]);
    // The table of encoding_rs alone is still what it was.
    let (bytes, offsets) = encode_exact(encoding, "\u{152}");
    assert_eq!(bytes, [0x8C]);
    assert!(offsets.is_empty());
}

#[test]
fn iso_8859_9_round_trips_every_byte() {
    for byte in 0..=0xFFu8 {
        let (bytes, offsets) = round_trip(28599, &[byte]);
        assert_eq!(bytes, [byte], "byte {byte:#04X}");
        assert!(offsets.is_empty(), "byte {byte:#04X}: {offsets:?}");
    }
}

#[test]
fn iso_8859_7_reads_the_two_modifier_letters_where_the_quotes_are() {
    let encoding = cp(28597);
    assert_eq!(decode(encoding, b"\xA1\xA2"), "\u{2BD}\u{2BC}");
    // Both of the quotation marks are the ASCII apostrophe in Windows when it writes them.
    let (bytes, offsets) = encode(encoding, "\u{2018}\u{2019}");
    assert_eq!(bytes, b"''");
    assert!(offsets.is_empty());
    // The modifier letters themselves are written as the bytes that read back as them.
    let (bytes, offsets) = encode(encoding, "\u{2BD}\u{2BC}");
    assert_eq!(bytes, b"\xA1\xA2");
    assert!(
        offsets.is_empty(),
        "they read back as themselves: {offsets:?}"
    );
    let (bytes, offsets) = round_trip(28597, b"\xA1\xA2");
    assert_eq!(bytes, b"\xA1\xA2");
    assert!(offsets.is_empty());
    // Bytes that only encoding_rs reads (the 2003 additions) are still read.
    assert_eq!(decode(encoding, b"\xA4\xA5\xAA"), "\u{20AC}\u{20AF}\u{37A}");
}

#[test]
fn euc_kr_51949_reads_and_writes_as_windows_does() {
    let encoding = cp(51949);
    assert_eq!(decode(encoding, b"\xB4\xD3"), "\u{B2D6}");
    let (bytes, offsets) = encode(encoding, "\u{B2D6}");
    assert_eq!(bytes, b"\xB4\xD3");
    assert!(offsets.is_empty());
    let (bytes, offsets) = round_trip(51949, b"\xB4\xD3");
    assert_eq!(bytes, b"\xB4\xD3");
    assert!(offsets.is_empty());
    // The bytes 0x80..=0x9F are single characters for Windows.
    assert_eq!(decode(encoding, b"a\x80\x9F\n"), "a\u{80}\u{9F}\n");
    // The table of encoding_rs alone wrote this character as a UHC extension.
    let (exact, _) = encode_exact(encoding, "\u{B2D6}");
    assert_ne!(exact, b"\xB4\xD3");
    // A character that the exact table writes the same way is unchanged.
    let (bytes, _) = encode(encoding, "\u{AC00}");
    assert_eq!(bytes, b"\xB0\xA1");
}

#[test]
fn gb18030_writes_the_characters_that_windows_writes_differently() {
    let encoding = cp(54936);
    let cases: [(&str, &[u8]); 5] = [
        ("\u{1E3F}", b"\x81\x35\xF4\x37"),
        ("\u{9FB4}", b"\x82\x35\x90\x37"),
        ("\u{9FBB}", b"\x82\x35\x91\x34"),
        ("\u{E7C7}", b"\xA8\xBC"),
        ("\u{FE10}", b"\x84\x31\x82\x36"),
    ];
    for (text, expected) in cases {
        let (bytes, offsets) = encode(encoding, text);
        assert_eq!(bytes, expected, "{text:?}");
        assert!(offsets.is_empty(), "{text:?}: {offsets:?}");
    }
    // The table of encoding_rs alone: A8BC is U+1E3F there.
    let (exact, _) = encode_exact(encoding, "\u{1E3F}");
    assert_eq!(exact, b"\xA8\xBC");
    // Text around the characters keeps its bytes.
    let (bytes, _) = encode(encoding, "a\u{1E3F}\u{4E2D}b\u{1F600}");
    assert_eq!(bytes, b"a\x81\x35\xF4\x37\xD6\xD0b\x94\x39\xFC\x36");
}

#[test]
fn gb18030_reads_the_four_byte_sequence_that_windows_reads_differently() {
    let encoding = cp(54936);
    assert_eq!(decode(encoding, b"\x81\x35\xF4\x37"), "\u{1E3F}");
    let (bytes, offsets) = round_trip(54936, b"\x81\x35\xF4\x37");
    assert_eq!(bytes, b"\x81\x35\xF4\x37");
    assert!(offsets.is_empty());
    // Around other text, and before another four-byte sequence.
    assert_eq!(
        decode(encoding, b"a\x81\x35\xF4\x37\xD6\xD0\x81\x30\x81\x30z"),
        "a\u{1E3F}\u{4E2D}\u{80}z"
    );
    // A sequence that Windows does not read is still read (the euro sign at 0x80).
    assert_eq!(decode(encoding, b"\x80"), "\u{20AC}");
}

#[test]
fn the_other_code_pages_are_read_and_written_as_before() {
    // The measurement found differences in these too, which are not applied (the user decides).
    assert_eq!(decode(cp(950), b"\x80"), "\u{10FF80}");
    assert_eq!(decode(cp(949), b"\x80"), "\u{10FF80}");
    assert_eq!(decode(cp(936), b"\xA2\xE3"), "\u{20AC}");
    assert_eq!(decode(cp(10007), b"\xA2"), "\u{490}");
    assert_eq!(decode(cp(28598), b"\xAF"), "\u{AF}");
    let (bytes, offsets) = encode(cp(936), "\u{1E3F}");
    assert_eq!(bytes, b"\xA8\xBC");
    assert!(offsets.is_empty());
}

#[test]
fn the_characters_that_only_matsu_reads_are_still_read_and_written() {
    // 28597: Windows does not read 0xA4, 0xA5 and 0xAA; the characters are written as before.
    let (bytes, offsets) = encode(cp(28597), "\u{20AC}\u{20AF}\u{37A}");
    assert_eq!(bytes, b"\xA4\xA5\xAA");
    assert!(offsets.is_empty());
    // 51949: a UHC extension character that Windows 51949 does not have.
    let (bytes, offsets) = encode(cp(51949), "\u{AC02}");
    assert_ne!(bytes, b"?");
    assert!(offsets.is_empty());
    assert_eq!(decode(cp(51949), &bytes), "\u{AC02}");
    // 54936: the euro sign at 0x80.
    assert_eq!(decode(cp(54936), b"\x80"), "\u{20AC}");
}

#[test]
fn code_pages_without_a_difference_are_the_same_as_before() {
    assert_eq!(decode(cp(1251), b"\x80\xC0"), "\u{402}\u{410}");
    assert_eq!(decode(cp(28592), b"\xA1"), "\u{104}");
    assert_eq!(decode(cp(1254), b"\x80\x8C"), "\u{20AC}\u{152}");
    let (bytes, offsets) = encode(cp(1254), "\u{152}\u{20AC}");
    assert_eq!(bytes, b"\x8C\x80");
    assert!(offsets.is_empty());
}

/// Decoding a whole text gives what decoding it one character at a time gives (the contract of
/// `codepage.rs`), with the tables of `winmap` in the way.
#[test]
fn decoding_the_whole_text_is_decoding_it_character_by_character() {
    let samples: [(u16, &[u8]); 3] = [
        (
            54936,
            b"ab\x81\x35\xF4\x37\xD6\xD0\x81\x30\x81\x30\x95\x32\x82\r\n\xFFz",
        ),
        (28599, b"abc\x80\x9F\xD0\r\n"),
        (51949, b"\xB4\xD3\x80\xC9\xB0\xA1"),
    ];
    for (page, bytes) in samples {
        let encoding = cp(page);
        let codec = encoding.codec();
        let mut whole = String::new();
        codec.decode(bytes, &mut whole);
        let mut pieces = String::new();
        let mut at = 0;
        while at < bytes.len() {
            let len = codec.char_len(bytes, at);
            assert!(len >= 1, "page {page}, byte {at}");
            codec.decode(&bytes[at..at + len], &mut pieces);
            at += len;
        }
        assert_eq!(whole, pieces, "page {page}");
    }
}

#[test]
fn a_four_byte_entry_that_windows_writes_reads_back_as_the_character() {
    // Windows writes these characters as four bytes, and reads the four bytes as them.
    for (c, bytes) in super::write_table(54936).expect("embedded").iter() {
        if bytes.as_slice().len() == 4 {
            assert_eq!(
                decode(cp(54936), bytes.as_slice()),
                c.to_string(),
                "U+{:X}",
                c as u32
            );
        }
    }
}
