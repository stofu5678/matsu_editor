//! Line endings, characters that cannot be written, other encodings, best-fit characters.

use super::*;

// ---- line endings ----

#[test]
fn line_endings_are_kept_or_converted() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"a\r\nb\nc\rd");
    let mut file = open_file(&path, &OpenOptions::default()).unwrap();
    assert!(file.has_mixed_line_endings().unwrap());

    // A plain save keeps them.
    save_keep(&mut file);
    assert_eq!(fs::read(&path).unwrap(), b"a\r\nb\nc\rd");

    // Conversion changes every ending but does not add one at the end.
    let mut options = SaveOptions::keep(&file);
    options.eol = Some(Eol::Lf);
    save(&mut file, &options);
    assert_eq!(fs::read(&path).unwrap(), b"a\nb\nc\nd");
    assert_eq!(file.new_line, Eol::Lf);
    // The document itself was not changed.
    assert_eq!(text(&file), "a\r\nb\nc\rd");

    // A later plain save does not bring the old endings back.
    save_keep(&mut file);
    assert_eq!(fs::read(&path).unwrap(), b"a\nb\nc\nd");
    // A save that chose not to convert is what the next plain save repeats.
    let mut no_conversion = SaveOptions::keep(&file);
    no_conversion.eol = None;
    save(&mut file, &no_conversion);
    assert_eq!(fs::read(&path).unwrap(), b"a\r\nb\nc\rd");
    save_keep(&mut file);
    assert_eq!(fs::read(&path).unwrap(), b"a\r\nb\nc\rd");
    options.eol = Some(Eol::CrLf);
    save(&mut file, &options);
    assert_eq!(fs::read(&path).unwrap(), b"a\r\nb\r\nc\r\nd");
    options.eol = Some(Eol::Cr);
    save(&mut file, &options);
    assert_eq!(fs::read(&path).unwrap(), b"a\rb\rc\rd");

    let same = TempDir::new();
    let path = same.write("b.txt", b"a\nb\nc\n");
    let file = open_file(&path, &OpenOptions::default()).unwrap();
    assert!(!file.has_mixed_line_endings().unwrap());
}

#[test]
fn line_endings_are_converted_in_the_files_encoding() {
    let dir = TempDir::new();
    let mut bytes = Encoding::Utf16Le.bom().to_vec();
    bytes.extend(encode(Encoding::Utf16Le, "a\r\nb\n"));
    let path = dir.write("a.txt", &bytes);
    let mut file = open_as(&path, Encoding::Utf16Le);
    let mut options = SaveOptions::keep(&file);
    options.eol = Some(Eol::Lf);
    save(&mut file, &options);
    let mut expected = Encoding::Utf16Le.bom().to_vec();
    expected.extend(encode(Encoding::Utf16Le, "a\nb\n"));
    assert_eq!(fs::read(&path).unwrap(), expected);
}

#[test]
fn a_file_with_one_kind_of_ending_round_trips() {
    for (name, bytes) in [
        ("crlf", &b"a\r\nb\r\nc"[..]),
        ("lf", b"a\nb\nc\n"),
        ("cr", b"a\rb\rc\r"),
    ] {
        let dir = TempDir::new();
        let path = dir.write(name, bytes);
        let mut file = open_file(&path, &OpenOptions::default()).unwrap();
        assert!(!file.has_mixed_line_endings().unwrap());
        file.document.insert(Pos::new(0, 1), "!").unwrap();
        save_keep(&mut file);
        let got = fs::read(&path).unwrap();
        assert_eq!(got.len(), bytes.len() + 1, "{name}");
        assert_eq!(&got[..2], b"a!", "{name}");
        assert_eq!(&got[2..], &bytes[1..], "{name}");
    }
}

// ---- characters that cannot be written ----

#[test]
fn unmappable_characters_are_reported_before_anything_is_written() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", "a\u{65e5}\u{1F600}\nb\u{1F600}".as_bytes());
    let mut file = open_as(&path, Encoding::Utf8);

    let options = SaveOptions::for_encoding(Encoding::ShiftJis);
    let report = file.check_save(&options, &mut no_progress).unwrap();
    assert_eq!(report.total, 2);
    assert_eq!(
        report.first,
        [
            UnmappableChar {
                pos: Pos::new(0, 4),
                col_utf16: 2,
                ch: '\u{1F600}',
            },
            UnmappableChar {
                pos: Pos::new(1, 1),
                col_utf16: 1,
                ch: '\u{1F600}',
            },
        ]
    );

    // Saving to the same path is refused, and neither the file nor the folder changes.
    let before = fs::read(&path).unwrap();
    let err = file.save(&options, &mut no_progress).unwrap_err();
    assert!(
        matches!(&err, FileError::Unmappable(r) if r.total == 2),
        "{err}"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(dir.names(), ["a.txt"]);
    assert_eq!(file.encoding, Encoding::Utf8, "the document did not change");

    // "Save anyway" writes a question mark for each (Sakura: CCodeBase, `?`).
    let target = dir.path("b.txt");
    let mut anyway = options.clone();
    anyway.allow_unmappable = true;
    let saved = file.save_as(&target, &anyway, &mut no_progress).unwrap();
    assert_eq!(saved.substituted, 2);
    let mut expected = encode(Encoding::ShiftJis, "a\u{65e5}");
    expected.extend_from_slice(b"?\nb?");
    assert_eq!(fs::read(&target).unwrap(), expected);
    assert_eq!(saved.bytes_written, expected.len() as u64);
    assert_eq!(file.encoding, Encoding::ShiftJis);
    assert_eq!(file.path.as_deref(), Some(target.as_path()));
}

#[test]
fn added_text_that_the_encoding_cannot_write_is_found() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", &encode(Encoding::ShiftJis, "\u{65e5}\u{672c}\n"));
    let mut file = open_as(&path, Encoding::ShiftJis);
    let options = SaveOptions::keep(&file);
    assert_eq!(
        file.check_save(&options, &mut no_progress).unwrap().total,
        0
    );
    file.document.insert(Pos::new(0, 3), "\u{1F600}").unwrap();
    let report = file.check_save(&options, &mut no_progress).unwrap();
    assert_eq!(report.total, 1);
    assert_eq!(report.first[0].pos, Pos::new(0, 3));
    assert!(matches!(
        file.save(&options, &mut no_progress),
        Err(FileError::Unmappable(_))
    ));
}

#[test]
fn a_line_ending_the_encoding_cannot_write_is_reported() {
    // U+0085 is a line ending in UTF-8 (with the setting on) but has no Shift_JIS form.
    let dir = TempDir::new();
    let path = dir.write("a.txt", "ab\u{85}cd".as_bytes());
    let file = open_ext(&path, Encoding::Utf8, true);
    assert_eq!(file.document.line_count(), 2);
    let report = file
        .check_save(
            &SaveOptions::for_encoding(Encoding::ShiftJis),
            &mut no_progress,
        )
        .unwrap();
    assert_eq!(report.total, 1);
    assert_eq!(report.first[0].pos, Pos::new(0, 2));
    assert_eq!(report.first[0].ch, '\u{85}');
    // Converting every ending to CR LF makes it writable.
    let mut options = SaveOptions::for_encoding(Encoding::ShiftJis);
    options.eol = Some(Eol::CrLf);
    assert_eq!(
        file.check_save(&options, &mut no_progress).unwrap().total,
        0
    );
}

#[test]
fn the_report_lists_only_the_first_hundred() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", "\u{1F600}\n".repeat(150).as_bytes());
    let file = open_as(&path, Encoding::Utf8);
    let report = file
        .check_save(
            &SaveOptions::for_encoding(Encoding::ShiftJis),
            &mut no_progress,
        )
        .unwrap();
    assert_eq!(report.total, 150);
    assert_eq!(report.first.len(), MAX_REPORTED);
    assert_eq!(report.first[99].pos, Pos::new(99, 0));
}

// ---- saving in another encoding ----

#[test]
fn saving_in_another_encoding_converts_everything() {
    let dir = TempDir::new();
    let path = dir.write(
        "a.txt",
        &encode(Encoding::ShiftJis, "\u{65e5}\u{672c}\r\nabc"),
    );
    let mut file = open_as(&path, Encoding::ShiftJis);
    let target = dir.path("b.txt");
    save_as(
        &mut file,
        &target,
        &SaveOptions::for_encoding(Encoding::Utf8),
    );
    assert_eq!(
        fs::read(&target).unwrap(),
        "\u{65e5}\u{672c}\r\nabc".as_bytes()
    );
    assert_eq!(file.encoding, Encoding::Utf8);
    // The original of the document is still Shift_JIS: a later plain save in UTF-8 converts again.
    assert_eq!(file.source_encoding(), Encoding::ShiftJis);
    file.document.insert(Pos::new(1, 3), "!").unwrap();
    save_keep(&mut file);
    assert_eq!(
        fs::read(&target).unwrap(),
        "\u{65e5}\u{672c}\r\nabc!".as_bytes()
    );
    // The first file is as it was.
    assert_eq!(
        fs::read(&path).unwrap(),
        encode(Encoding::ShiftJis, "\u{65e5}\u{672c}\r\nabc")
    );

    // With a BOM by default for UTF-16.
    save_as(
        &mut file,
        &dir.path("c.txt"),
        &SaveOptions::for_encoding(Encoding::Utf16Le),
    );
    let mut expected = b"\xFF\xFE".to_vec();
    expected.extend(encode(Encoding::Utf16Le, "\u{65e5}\u{672c}\r\nabc!"));
    assert_eq!(fs::read(dir.path("c.txt")).unwrap(), expected);
}

pub(super) fn save_as(file: &mut TextFile, path: &Path, options: &SaveOptions) -> SaveReport {
    file.save_as(path, options, &mut no_progress).unwrap()
}

#[test]
fn invalid_bytes_are_written_as_their_byte_in_another_encoding() {
    // Find a byte that Shift_JIS cannot decode.
    let codec = Encoding::ShiftJis.codec();
    let bad = (0x80u8..=0xFF)
        .find(|&b| {
            let mut s = String::new();
            codec.decode(&[b'x', b], &mut s);
            s.chars()
                .any(|c| c as u32 >= crate::encoding::INVALID_BYTE_BASE)
        })
        .expect("Shift_JIS has invalid bytes");
    let dir = TempDir::new();
    let path = dir.write("a.txt", &[b'a', bad, b'b']);
    let mut file = open_as(&path, Encoding::ShiftJis);
    let target = dir.path("b.txt");
    let report = save_as(
        &mut file,
        &target,
        &SaveOptions::for_encoding(Encoding::Utf8),
    );
    // The raw byte is written (as Sakura does); it is not an unmappable character.
    assert_eq!(report.substituted, 0);
    assert_eq!(fs::read(&target).unwrap(), [b'a', bad, b'b']);
}

#[test]
fn a_large_amount_of_added_text_is_written_in_pieces() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"head\nTAIL");
    let mut file = open_as(&path, Encoding::Utf8);
    let big = "\u{3042}".repeat(READ_CHUNK); // 3 MiB of UTF-8
    file.document.insert(Pos::new(0, 4), &big).unwrap();
    save_keep(&mut file);
    let got = fs::read(&path).unwrap();
    assert_eq!(got.len(), 9 + 3 * READ_CHUNK);
    assert!(got.starts_with(b"head"));
    assert!(got.ends_with(b"\nTAIL"));
    // The same through another encoding.
    save_as(
        &mut file,
        &dir.path("b.txt"),
        &SaveOptions::for_encoding(Encoding::Utf16Le),
    );
    assert_eq!(
        fs::read(dir.path("b.txt")).unwrap().len(),
        2 + 2 * (9 + READ_CHUNK)
    );
}

// ---- best-fit characters that are written without a warning ----

/// A file opened by ranges in `encoding`, with `text` in it.
fn open_ranged_in(dir: &TempDir, encoding: Encoding, text: &str) -> (PathBuf, TextFile) {
    let path = dir.write("fit.txt", &encode(encoding, text));
    let mut options = huge_options(10);
    options.encoding = Some(encoding);
    let mut file = open_file(&path, &options).unwrap();
    if let Some(scan) = file.take_scan() {
        file.document = scan.finish().unwrap();
    }
    assert!(file.is_ranged());
    (path, file)
}

fn best_fit_save_reloads(encoding: Encoding, typed: &str, written: &[u8]) {
    let dir = TempDir::new();
    let text = "alpha\r\nbeta\r\ngamma\r\n".repeat(20);
    let (path, mut file) = open_ranged_in(&dir, encoding, &text);
    file.document.insert(Pos::new(1, 0), typed).unwrap();
    let options = SaveOptions::keep(&file);
    // No warning: the check before the save finds nothing, and nothing was written as `?`.
    assert_eq!(
        file.check_save(&options, &mut no_progress).unwrap().total,
        0
    );
    let report = file.save(&options, &mut no_progress).unwrap();
    assert_eq!(report.substituted, 0);
    assert_eq!(report.approximated, typed.chars().count());
    assert!(report.rebased && report.reloaded);
    let bytes = fs::read(&path).unwrap();
    assert!(bytes.windows(written.len()).any(|w| w == written));
    // The document is the file's text now: the typed character is its best fit.
    assert_eq!(all_lines(&file.document), whole_lines_in(&path, encoding));
    assert!(!all_lines(&file.document)[1].starts_with(typed));
}

fn whole_lines_in(path: &Path, encoding: Encoding) -> Vec<String> {
    let options = OpenOptions {
        encoding: Some(encoding),
        ..OpenOptions::default()
    };
    all_lines(&open_file(path, &options).unwrap().document)
}

#[test]
fn a_best_fit_character_in_a_huge_latin1_file_reloads_without_a_warning() {
    best_fit_save_reloads(Encoding::Latin1, "\u{FF21}", b"Abeta");
}

#[test]
fn a_best_fit_character_in_a_huge_shift_jis_file_reloads_without_a_warning() {
    // U+3099 is one of the seven entries of code page 932: 0x814A.
    best_fit_save_reloads(Encoding::ShiftJis, "\u{3099}", b"\x81\x4Abeta");
}

#[test]
fn a_best_fit_character_in_a_file_read_whole_stays_as_typed() {
    let dir = TempDir::new();
    let path = dir.write("w.txt", &encode(Encoding::Latin1, "a\nb\n"));
    let options = OpenOptions {
        encoding: Some(Encoding::Latin1),
        ..OpenOptions::default()
    };
    let mut file = open_file(&path, &options).unwrap();
    file.document.insert(Pos::new(0, 0), "\u{FF21}").unwrap();
    let save_options = SaveOptions::keep(&file);
    let report = file.save(&save_options, &mut no_progress).unwrap();
    assert_eq!((report.substituted, report.approximated), (0, 0));
    assert!(!report.reloaded);
    assert_eq!(fs::read(&path).unwrap(), b"Aa\nb\n");
    assert!(all_lines(&file.document)[0].starts_with('\u{FF21}'));
}

/// The count of silent best-fit characters runs only for a document read by ranges, and only for an
/// encoding that has a best-fit table (it would encode every piece twice for nothing otherwise).
#[test]
fn the_best_fit_count_is_skipped_without_a_table_or_a_ranged_document() {
    use crate::file::save::counts_best_fit;
    for encoding in [
        Encoding::Utf8,
        Encoding::Utf16Le,
        Encoding::Utf7,
        Encoding::Cesu8,
    ] {
        assert!(!counts_best_fit(true, encoding.codec()), "{encoding:?}");
    }
    for encoding in [
        Encoding::Latin1,
        Encoding::ShiftJis,
        Encoding::Jis,
        Encoding::EucJp,
    ] {
        assert!(counts_best_fit(true, encoding.codec()), "{encoding:?}");
        assert!(!counts_best_fit(false, encoding.codec()), "{encoding:?}");
    }
}
