//! Known entries of the tables where Windows and `encoding_rs` differ: the pages 28597 and 28599.
//! Every value is what Windows answered (`MultiByteToWideChar` and `WideCharToMultiByte`,
//! Windows 10.0.26300).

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
    assert_eq!(decode(encoding, b"a\x80b\r\n"), "a\u{80}b\r\n");
}

#[test]
fn iso_8859_9_writes_what_windows_writes_and_reports_the_characters_it_changes() {
    let encoding = cp(28599);
    // Windows writes the characters that windows-1254 puts at 0x80..=0x9F as the nearest ASCII
    // letter. They do not read back as themselves: each is reported (Sakura's read-back check).
    let (bytes, offsets) = encode(encoding, "\u{152}\u{153}a\u{160}");
    assert_eq!(bytes, b"OoaS");
    assert_eq!(offsets, [0, 2, 5]);
    let (bytes, offsets) = encode(
        encoding,
        "\u{2013}\u{2014}\u{2018}\u{2019}\u{201A}\u{201C}\u{201D}\u{201E}\u{2022}\u{2026}\u{2039}\u{203A}\u{2122}",
    );
    assert_eq!(bytes, b"--'',\"\"\"..<>T");
    assert_eq!(offsets.len(), 13);
    // The euro sign, the dagger and the per mille sign: Windows cannot write them.
    let (bytes, offsets) = encode(encoding, "\u{20AC}\u{2020}\u{2021}\u{2030}");
    assert_eq!(bytes, b"????");
    assert_eq!(offsets, [0, 3, 6, 9]);
    // The table of encoding_rs alone is still what it was.
    let (bytes, offsets) = encode_exact(encoding, "\u{152}");
    assert_eq!(bytes, [0x8C]);
    assert!(offsets.is_empty());
}

#[test]
fn iso_8859_9_does_not_report_the_c1_controls_it_writes_as_they_are() {
    let (bytes, offsets) = encode(cp(28599), "\u{80}\u{82}\u{86}\u{9F}");
    assert_eq!(bytes, b"\x80\x82\x86\x9F");
    assert!(offsets.is_empty(), "{offsets:?}");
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
    // The quotation marks are the ASCII apostrophe when Windows writes them, and it is reported.
    let (bytes, offsets) = encode(encoding, "\u{2018}\u{2019}");
    assert_eq!(bytes, b"''");
    assert_eq!(offsets, [0, 3]);
    // The modifier letters are written as the bytes that read back as them: no report.
    let (bytes, offsets) = encode(encoding, "\u{2BD}\u{2BC}");
    assert_eq!(bytes, b"\xA1\xA2");
    assert!(offsets.is_empty(), "{offsets:?}");
    let (bytes, offsets) = round_trip(28597, b"\xA1\xA2");
    assert_eq!(bytes, b"\xA1\xA2");
    assert!(offsets.is_empty());
}

#[test]
fn what_only_matsu_maps_is_read_and_written_as_before() {
    // Windows 28597 does not read 0xA4, 0xA5 and 0xAA: the characters are still read and written.
    let encoding = cp(28597);
    assert_eq!(decode(encoding, b"\xA4\xA5\xAA"), "\u{20AC}\u{20AF}\u{37A}");
    let (bytes, offsets) = encode(encoding, "\u{20AC}\u{20AF}\u{37A}");
    assert_eq!(bytes, b"\xA4\xA5\xAA");
    assert!(offsets.is_empty());
}

#[test]
fn the_other_code_pages_are_read_and_written_as_before() {
    // The measurement found differences in these too, which are not applied.
    assert_eq!(decode(cp(950), b"\x80"), "\u{10FF80}");
    assert_eq!(decode(cp(949), b"\x80"), "\u{10FF80}");
    assert_eq!(decode(cp(936), b"\xA2\xE3"), "\u{20AC}");
    assert_eq!(decode(cp(10007), b"\xA2"), "\u{490}");
    assert_eq!(decode(cp(28598), b"\xAF"), "\u{AF}");
    assert_eq!(decode(cp(51949), b"\x80\x81A"), "\u{10FF80}\u{AC02}");
    assert_eq!(decode(cp(54936), b"\x81\x35\xF4\x37"), "\u{E7C7}");
    let (bytes, offsets) = encode(cp(936), "\u{1E3F}");
    assert_eq!(bytes, b"\xA8\xBC");
    assert!(offsets.is_empty());
    let (bytes, offsets) = encode(cp(54936), "\u{1E3F}");
    assert_eq!(bytes, b"\xA8\xBC");
    assert!(offsets.is_empty());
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
