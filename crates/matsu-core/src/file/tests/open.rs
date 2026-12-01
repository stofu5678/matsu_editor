//! Opening files: the size limit, MIME headers, NEL, LS and PS.

use super::*;

// ---- opening ----

#[test]
fn every_encoding_opens_edits_and_saves() {
    for encoding in Encoding::ALL {
        let dir = TempDir::new();
        let text_in = sample(encoding);
        let mut bytes = if encoding.bom_default_on() {
            encoding.bom().to_vec()
        } else {
            Vec::new()
        };
        bytes.extend(encode(encoding, text_in));
        let path = dir.write("a.txt", &bytes);

        let mut file = open_as(&path, encoding);
        assert_eq!(file.encoding, encoding);
        assert_eq!(file.bom, encoding.bom_default_on(), "{encoding:?}");
        assert_eq!(text(&file), text_in, "{encoding:?}");
        assert_eq!(file.new_line, Eol::CrLf);

        // Saving without a change gives the same bytes.
        save_keep(&mut file);
        assert_eq!(fs::read(&path).unwrap(), bytes, "{encoding:?} unchanged");

        // Append one char; the original part is copied and the new part is encoded.
        let end = file.document.end_pos().unwrap();
        file.document.insert(end, "!").unwrap();
        save_keep(&mut file);
        let mut expected = if file.bom {
            encoding.bom().to_vec()
        } else {
            Vec::new()
        };
        expected.extend(encode(encoding, &format!("{text_in}!")));
        assert_eq!(fs::read(&path).unwrap(), expected, "{encoding:?} edited");

        let again = open_as(&path, encoding);
        assert_eq!(text(&again), format!("{text_in}!"), "{encoding:?} reopened");
        assert_eq!(dir.names(), ["a.txt"], "no temporary file is left");
    }
}

#[test]
fn unedited_bytes_survive_byte_for_byte() {
    // Bytes that are invalid in their encoding, and line endings of every kind mixed.
    let cases: [(Encoding, &[u8]); 3] = [
        (Encoding::Utf8, b"ab\xff\xfe\r\nc\xe3\x81\nd\rend\n"),
        (Encoding::ShiftJis, b"abc\xff\x80\r\n\xed\x40x\n\rend"),
        (Encoding::Utf16Le, b"a\0\x00\xd8b\0\r\0\n\0c\0\x01"),
    ];
    for (encoding, bytes) in cases {
        let dir = TempDir::new();
        let path = dir.write("a.txt", bytes);
        let mut file = open_as(&path, encoding);
        assert!(!file.bom);

        save_keep(&mut file);
        assert_eq!(fs::read(&path).unwrap(), bytes, "{encoding:?} unchanged");

        // An edit at the start leaves every other byte alone.
        file.document.insert(Pos::new(0, 0), "Z").unwrap();
        save_keep(&mut file);
        let mut expected = encode(encoding, "Z");
        expected.extend_from_slice(bytes);
        assert_eq!(fs::read(&path).unwrap(), expected, "{encoding:?} edited");
    }
}

#[test]
fn a_bom_is_removed_from_the_text_and_remembered() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"\xEF\xBB\xBFhello\n");
    let mut file = open_file(&path, &OpenOptions::default()).unwrap();
    assert_eq!(file.encoding, Encoding::Utf8);
    assert!(file.bom);
    assert_eq!(text(&file), "hello\n");
    assert_eq!(
        file.detection.as_ref().map(|d| d.certainty),
        Some(Certainty::Bom)
    );

    // The BOM is written again by a plain save.
    save_keep(&mut file);
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFhello\n");

    // It can be dropped.
    let mut options = SaveOptions::keep(&file);
    options.bom = false;
    save(&mut file, &options);
    assert_eq!(fs::read(&path).unwrap(), b"hello\n");
    assert!(!file.bom, "the document remembers the choice");

    // And added.
    options.bom = true;
    save(&mut file, &options);
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFhello\n");
}

#[test]
fn a_bom_is_not_written_for_an_encoding_without_one() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"abc");
    let mut file = open_as(&path, Encoding::ShiftJis);
    let mut options = SaveOptions::keep(&file);
    options.bom = true;
    save(&mut file, &options);
    assert_eq!(fs::read(&path).unwrap(), b"abc");
}

#[test]
fn a_bom_in_a_file_read_as_another_encoding_is_text() {
    // Forced as Shift_JIS, a UTF-8 BOM is three characters of text, not a BOM.
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"\xEF\xBB\xBFabc");
    let mut file = open_as(&path, Encoding::ShiftJis);
    assert!(!file.bom);
    save_keep(&mut file);
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFabc");
}

#[test]
fn the_encoding_can_be_forced_or_detected() {
    let dir = TempDir::new();
    let bytes = encode(
        Encoding::ShiftJis,
        &"\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{6587}\u{7ae0}\r\n".repeat(20),
    );
    let path = dir.write("a.txt", &bytes);
    let detected = open_file(&path, &OpenOptions::default()).unwrap();
    assert_eq!(detected.encoding, Encoding::ShiftJis);
    assert!(detected.detection.is_some());
    assert_eq!(detected.source_encoding(), Encoding::ShiftJis);

    let forced = open_as(&path, Encoding::Latin1);
    assert_eq!(forced.encoding, Encoding::Latin1);
    assert!(forced.detection.is_none());
    assert_ne!(text(&forced), text(&detected));
    // Whatever it is read as, the bytes come back.
    let mut forced = forced;
    save_keep(&mut forced);
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[test]
fn the_line_ending_for_new_lines() {
    let dir = TempDir::new();
    let open = |bytes: &[u8], options: &OpenOptions| {
        open_file(dir.write("a.txt", bytes), options)
            .unwrap()
            .new_line
    };
    let lf_default = OpenOptions {
        default_eol: Eol::Lf,
        ..OpenOptions::default()
    };
    // The first line's ending wins.
    assert_eq!(open(b"a\nb\r\n", &lf_default), Eol::Lf);
    assert_eq!(open(b"a\r\nb\n", &lf_default), Eol::CrLf);
    assert_eq!(open(b"a\rb\n", &lf_default), Eol::Cr);
    // No ending: the default applies to the default encoding (UTF-8), the line ending of the OS to any other.
    assert_eq!(open(b"abc", &lf_default), Eol::Lf);
    assert_eq!(open(b"", &lf_default), Eol::Lf);
    let sjis = OpenOptions {
        encoding: Some(Encoding::ShiftJis),
        ..lf_default
    };
    assert_eq!(open(b"abc", &sjis), Eol::platform_default());
}

#[test]
fn a_file_without_a_line_ending_follows_the_os_by_default() {
    let dir = TempDir::new();
    let file = open_file(dir.write("a.txt", b"abc"), &OpenOptions::default()).unwrap();
    let expected = if cfg!(windows) { Eol::CrLf } else { Eol::Lf };
    assert_eq!(file.new_line, expected);
    assert_eq!(OpenOptions::default().default_eol, expected);
}

#[test]
fn an_empty_file_opens_and_saves() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"");
    let mut file = open_file(&path, &OpenOptions::default()).unwrap();
    assert_eq!(file.document.line_count(), 0);
    save_keep(&mut file);
    assert_eq!(fs::read(&path).unwrap(), b"");
}

#[test]
fn a_directory_is_not_a_file() {
    let dir = TempDir::new();
    assert!(matches!(
        open_file(&dir.0, &OpenOptions::default()),
        Err(FileError::Io(_))
    ));
    assert!(matches!(
        open_file(dir.path("missing"), &OpenOptions::default()),
        Err(FileError::Io(_))
    ));
}

// ---- the size limit ----

#[test]
fn a_file_over_the_limit_is_refused_without_being_read() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"0123456789");
    let mut options = OpenOptions {
        max_len: Some(5),
        ..OpenOptions::default()
    };
    let mut calls = 0;
    let err = open_file_with(&path, &options, &mut |_, _| {
        calls += 1;
        ControlFlow::Continue(())
    })
    .unwrap_err();
    assert!(
        matches!(err, FileError::TooLarge { len: 10, max: 5 }),
        "{err}"
    );
    assert!(err.to_string().contains("too large"));
    assert_eq!(calls, 0, "nothing was read");
    // Exactly at the limit is fine.
    options.max_len = Some(10);
    assert!(open_file(&path, &options).is_ok());
}

#[test]
fn there_is_no_size_limit_by_default() {
    // ADR-0012: no limit, as 64-bit Sakura.
    assert_eq!(OpenOptions::default().max_len, None);
}

#[cfg(unix)]
#[test]
fn a_sparse_file_over_an_explicit_limit_is_refused_without_being_read() {
    // `set_len` makes a sparse file on Unix file systems, so this does not write 5 GiB. If the
    // size check did not come first, the open would try to read 5 GiB.
    let dir = TempDir::new();
    let path = dir.path("big.txt");
    let file = fs::File::create(&path).unwrap();
    file.set_len(5 * 1024 * 1024 * 1024).unwrap();
    drop(file);
    let options = OpenOptions {
        max_len: Some(4 * 1024 * 1024 * 1024),
        ..OpenOptions::default()
    };
    let err = open_file(&path, &options).unwrap_err();
    assert!(
        matches!(err, FileError::TooLarge { len, max } if len == 5 << 30 && max == 4 << 30),
        "{err}"
    );
}

#[test]
fn opening_can_be_cancelled() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", &vec![b'a'; 3 * READ_CHUNK + 5]);
    let mut seen = Vec::new();
    let err = open_file_with(&path, &OpenOptions::default(), &mut |done, total| {
        seen.push((done, total));
        if seen.len() == 2 {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    })
    .unwrap_err();
    assert!(matches!(err, FileError::Cancelled));
    let total = (3 * READ_CHUNK + 5) as u64;
    assert_eq!(
        seen,
        [(READ_CHUNK as u64, total), (2 * READ_CHUNK as u64, total)]
    );
}

// ---- MIME headers (bAutoMIMEdecode) ----

/// "日本語" as a Base64 encoded word of ISO-2022-JP.
const MIME_WORD: &[u8] = b"Subject: =?ISO-2022-JP?B?GyRCRnxLXDhsGyhC?=\r\n";

fn open_mime(path: &Path, encoding: Encoding, mime_decode: bool) -> TextFile {
    let options = OpenOptions {
        encoding: Some(encoding),
        mime_decode,
        ..OpenOptions::default()
    };
    open_file(path, &options).unwrap()
}

#[test]
fn a_jis_file_has_its_mime_words_decoded_when_the_option_is_on() {
    let dir = TempDir::new();
    let path = dir.write("mail.txt", MIME_WORD);
    assert_eq!(
        text(&open_mime(&path, Encoding::Jis, true)),
        "Subject: 日本語\r\n"
    );
}

#[test]
fn mime_decoding_is_off_by_default() {
    assert!(!OpenOptions::default().mime_decode);
    let dir = TempDir::new();
    let path = dir.write("mail.txt", MIME_WORD);
    assert_eq!(
        text(&open_mime(&path, Encoding::Jis, false)),
        "Subject: =?ISO-2022-JP?B?GyRCRnxLXDhsGyhC?=\r\n"
    );
}

#[test]
fn only_jis_files_are_mime_decoded() {
    let dir = TempDir::new();
    let path = dir.write("mail.txt", MIME_WORD);
    assert_eq!(
        text(&open_mime(&path, Encoding::Utf8, true)),
        String::from_utf8_lossy(MIME_WORD)
    );
}

#[test]
fn a_detected_jis_file_is_mime_decoded_too() {
    let dir = TempDir::new();
    let mut bytes = b"\x1B$BF|K\\8l\x1B(B\r\n".to_vec();
    bytes.extend_from_slice(MIME_WORD);
    let path = dir.write("mail.txt", &bytes);
    let options = OpenOptions {
        mime_decode: true,
        ..OpenOptions::default()
    };
    let file = open_file(&path, &options).unwrap();
    assert_eq!(file.encoding, Encoding::Jis);
    assert_eq!(text(&file), "日本語\r\nSubject: 日本語\r\n");
}

// ---- NEL, LS and PS (`m_bEnableExtEol`) ----

const EXT_TEXT: &str = "a\u{85}b\u{2028}c\u{2029}d\r\ne";

#[test]
fn a_file_with_nel_ls_and_ps_is_split_only_when_the_setting_is_on() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", EXT_TEXT.as_bytes());
    let off = open_ext(&path, Encoding::Utf8, false);
    assert_eq!(off.document.line_count(), 2);
    assert_eq!(text(&off), EXT_TEXT);
    // The first line ending is the CR LF, not the NEL (`CDocEditor::OnAfterLoad`).
    assert_eq!(off.new_line, Eol::CrLf);
    let on = open_ext(&path, Encoding::Utf8, true);
    assert_eq!(on.document.line_count(), 5);
    assert_eq!(on.new_line, Eol::Nel);
    assert!(on.document.ext_eol());
    assert!(!off.document.ext_eol());
}

#[test]
fn utf16_follows_the_setting_too() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", &encode(Encoding::Utf16Le, EXT_TEXT));
    let off = open_ext(&path, Encoding::Utf16Le, false);
    assert_eq!(off.document.line_count(), 2);
    assert_eq!(off.new_line, Eol::CrLf);
    assert_eq!(text(&off), EXT_TEXT);
    let on = open_ext(&path, Encoding::Utf16Le, true);
    assert_eq!(on.document.line_count(), 5);
    assert_eq!(on.new_line, Eol::Nel);
}

#[test]
fn shift_jis_has_no_nel_so_the_setting_changes_nothing_there() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", &encode(Encoding::ShiftJis, "\u{65e5}\r\n\u{672c}"));
    for ext in [false, true] {
        let file = open_ext(&path, Encoding::ShiftJis, ext);
        assert_eq!(file.document.line_count(), 2);
    }
    // A NEL typed into a Shift_JIS document is a character with no Shift_JIS form when the
    // setting is off, and a line ending (which cannot be written either) when it is on: both are
    // reported.
    for ext in [false, true] {
        let mut file = open_ext(&path, Encoding::ShiftJis, ext);
        file.document.insert(Pos::new(0, 0), "\u{85}").unwrap();
        let report = file
            .check_save(&SaveOptions::keep(&file), &mut no_progress)
            .unwrap();
        assert_eq!(report.total, 1, "ext {ext}");
        assert_eq!(report.first[0].ch, '\u{85}');
    }
}

#[test]
fn converting_the_line_endings_leaves_the_characters_alone_when_the_setting_is_off() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", EXT_TEXT.as_bytes());
    let mut options = SaveOptions::for_encoding(Encoding::Utf8);
    options.eol = Some(Eol::Lf);
    let mut off = open_ext(&path, Encoding::Utf8, false);
    let target = dir.0.join("off.txt");
    off.save_as(&target, &options, &mut no_progress).unwrap();
    assert_eq!(
        fs::read(&target).unwrap(),
        "a\u{85}b\u{2028}c\u{2029}d\ne".as_bytes()
    );
    let mut on = open_ext(&path, Encoding::Utf8, true);
    let target = dir.0.join("on.txt");
    on.save_as(&target, &options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"a\nb\nc\nd\ne");
}

#[test]
fn added_text_follows_the_setting_when_it_is_saved() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"x");
    let mut options = SaveOptions::for_encoding(Encoding::Utf8);
    options.eol = Some(Eol::CrLf);
    for (ext, want) in [(false, "x\u{85}y\r\nz"), (true, "x\r\ny\r\nz")] {
        let mut file = open_ext(&path, Encoding::Utf8, ext);
        file.document.insert(Pos::new(0, 1), "\u{85}y\nz").unwrap();
        let target = dir.0.join(format!("added-{ext}.txt"));
        file.save_as(&target, &options, &mut no_progress).unwrap();
        assert_eq!(fs::read(&target).unwrap(), want.as_bytes(), "ext {ext}");
    }
}

#[test]
fn the_original_keeps_its_endings_when_the_setting_changes_before_a_save() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", "a\u{85}b\r\nc".as_bytes());
    let mut options = SaveOptions::for_encoding(Encoding::Utf8);
    options.eol = Some(Eol::Lf);
    // Read with the setting off, then turned on: the NEL is still a character.
    let mut file = open_ext(&path, Encoding::Utf8, false);
    file.document.set_ext_eol(true);
    let target = dir.0.join("off-then-on.txt");
    file.save_as(&target, &options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&target).unwrap(), "a\u{85}b\nc".as_bytes());
    // Read with it on, then turned off: the NEL is still a line ending.
    let mut file = open_ext(&path, Encoding::Utf8, true);
    file.document.set_ext_eol(false);
    let target = dir.0.join("on-then-off.txt");
    file.save_as(&target, &options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"a\nb\nc");
}

#[test]
fn added_text_keeps_its_endings_when_the_setting_changes_before_a_save() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"");
    let mut options = SaveOptions::for_encoding(Encoding::Utf8);
    options.eol = Some(Eol::Lf);
    // Typed with the setting off, then it is turned on: the NEL stays a character. The text
    // typed next to it after the change is scanned under the new setting.
    let mut file = open_ext(&path, Encoding::Utf8, false);
    file.document.insert(Pos::new(0, 0), "a\u{85}b").unwrap();
    file.document.set_ext_eol(true);
    file.document.insert(Pos::new(0, 4), "c\u{85}d").unwrap();
    assert_eq!(file.document.line_count(), 2);
    let target = dir.0.join("off-then-on.txt");
    file.save_as(&target, &options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&target).unwrap(), "a\u{85}bc\nd".as_bytes());
    // The other way round: the NEL typed with the setting on is still a line ending.
    let mut file = open_ext(&path, Encoding::Utf8, true);
    file.document.insert(Pos::new(0, 0), "a\u{85}b").unwrap();
    file.document.set_ext_eol(false);
    file.document.insert(Pos::new(1, 1), "c\u{85}d").unwrap();
    assert_eq!(file.document.line_count(), 2);
    let target = dir.0.join("on-then-off.txt");
    file.save_as(&target, &options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&target).unwrap(), "a\nbc\u{85}d".as_bytes());
}
