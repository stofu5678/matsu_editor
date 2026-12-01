//! Very long lines.

use super::*;

// ---- very long lines ----

#[test]
fn a_line_of_several_chunks_is_converted_piece_by_piece() {
    let dir = TempDir::new();
    let line = "abc\u{65e5}".repeat(READ_CHUNK); // about 6 MiB of UTF-8 in one line
    let path = dir.write("a.txt", line.as_bytes());
    let mut file = open_as(&path, Encoding::Utf8);
    assert_eq!(file.document.line_count(), 1);
    let target = dir.path("b.txt");
    save_as(
        &mut file,
        &target,
        &SaveOptions::for_encoding(Encoding::Utf16Le),
    );
    let mut expected = b"\xFF\xFE".to_vec();
    expected.extend(encode(Encoding::Utf16Le, &line));
    assert_eq!(fs::read(&target).unwrap(), expected);

    // Shift_JIS source with multibyte characters cut into pieces.
    let sjis = encode(Encoding::ShiftJis, &"\u{65e5}\u{672c}".repeat(READ_CHUNK));
    let path = dir.write("c.txt", &sjis);
    let mut file = open_as(&path, Encoding::ShiftJis);
    let target = dir.path("d.txt");
    let mut options = SaveOptions::for_encoding(Encoding::Utf8);
    options.eol = Some(Eol::Lf);
    save_as(&mut file, &target, &options);
    assert_eq!(
        fs::read(&target).unwrap(),
        "\u{65e5}\u{672c}".repeat(READ_CHUNK).as_bytes()
    );
}

#[test]
fn line_endings_at_the_edge_of_a_piece_are_converted_once() {
    // A CR LF whose CR is the last byte of the first 1 MiB piece.
    let mut bytes = vec![b'a'; READ_CHUNK - 1];
    bytes.extend_from_slice(b"\r\nb\r\nc");
    let dir = TempDir::new();
    let path = dir.write("a.txt", &bytes);
    let mut file = open_as(&path, Encoding::Utf8);
    assert!(!file.has_mixed_line_endings().unwrap());
    let mut options = SaveOptions::keep(&file);
    options.eol = Some(Eol::Lf);
    save(&mut file, &options);
    let mut expected = vec![b'a'; READ_CHUNK - 1];
    expected.extend_from_slice(b"\nb\nc");
    assert_eq!(fs::read(&path).unwrap(), expected);
}

#[test]
fn cancelling_works_inside_one_long_line() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", &vec![b'a'; 4 * READ_CHUNK]);
    let mut file = open_as(&path, Encoding::Utf8);
    let mut calls = 0;
    let err = file
        .save(
            &SaveOptions::for_encoding(Encoding::Utf16Le),
            &mut |_, _| {
                calls += 1;
                if calls == 2 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            },
        )
        .unwrap_err();
    assert!(matches!(err, FileError::Cancelled));
    // It stopped in the pre-save check, long before the end of the line.
    assert_eq!(calls, 2);
    assert_eq!(fs::read(&path).unwrap(), vec![b'a'; 4 * READ_CHUNK]);
    assert_eq!(dir.names(), ["a.txt"]);

    // And while writing (the check is skipped when the caller allows the loss).
    let mut options = SaveOptions::for_encoding(Encoding::Utf16Le);
    options.allow_unmappable = true;
    let mut calls = 0;
    let err = file
        .save(&options, &mut |_, _| {
            calls += 1;
            if calls == 2 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap_err();
    assert!(matches!(err, FileError::Cancelled));
    assert_eq!(calls, 2);
    assert_eq!(dir.names(), ["a.txt"]);
}

#[test]
fn an_unmappable_character_in_a_later_piece_has_the_right_columns() {
    let dir = TempDir::new();
    // 600,000 chars of 3 bytes: the emoji is in the second 1 MiB piece.
    let n = 600_000;
    let mut text = "\u{65e5}".repeat(n);
    text.push('\u{1F600}');
    text.push_str("\r\n\u{1F600}");
    let path = dir.write("a.txt", text.as_bytes());
    let file = open_as(&path, Encoding::Utf8);
    let report = file
        .check_save(
            &SaveOptions::for_encoding(Encoding::ShiftJis),
            &mut no_progress,
        )
        .unwrap();
    assert_eq!(report.total, 2);
    assert_eq!(
        report.first[0],
        UnmappableChar {
            pos: Pos::new(0, 3 * n),
            col_utf16: n,
            ch: '\u{1F600}',
        }
    );
    assert_eq!(report.first[1].pos, Pos::new(1, 0));
}

#[test]
fn code_pages_open_edit_and_save_with_invalid_bytes() {
    use crate::encoding::CodePage;
    // Bytes made with Python's codecs: text, an invalid byte, CR LF, text.
    let cases: [(u16, &[u8], &str); 4] = [
        (936, b"\xbc\xf2\xcc\xe5\xff\r\n\xd6\xd0\xce\xc4", "\u{4e2d}"),
        (950, b"\xc1\x63\xff\r\n\xa4\xa4\xa4\xe5", "\u{4e2d}"),
        (949, b"\xc7\xd1\xff\r\n\xb1\xb9\xbe\xee", "\u{d55c}"),
        (1251, b"\xcf\xf0\xe8\x98\r\n\xe2\xe5\xf2", "\u{43f}"),
    ];
    for (number, bytes, added) in cases {
        let encoding = Encoding::CodePage(CodePage::new(number).unwrap());
        let dir = TempDir::new();
        let path = dir.write("a.txt", bytes);
        let mut file = open_as(&path, encoding);
        assert_eq!(file.encoding, encoding);
        assert!(!file.bom);
        assert_eq!(file.new_line, Eol::CrLf);
        save_keep(&mut file);
        assert_eq!(fs::read(&path).unwrap(), bytes, "CP{number} unchanged");

        let end = file.document.end_pos().unwrap();
        file.document.insert(end, added).unwrap();
        save_keep(&mut file);
        let mut expected = bytes.to_vec();
        expected.extend(encode(encoding, added));
        assert_eq!(fs::read(&path).unwrap(), expected, "CP{number} edited");
    }
}

#[test]
fn preserve_defaults_to_permissions_and_owner_and_group() {
    assert!(Preserve::default().owner_and_group);
    assert!(
        !Preserve::default()
            .with_owner_and_group(false)
            .owner_and_group
    );
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"x");
    let file = open_as(&path, Encoding::Utf8);
    assert_eq!(SaveOptions::keep(&file).preserve, Preserve::default());
    assert_eq!(
        SaveOptions::for_encoding(Encoding::Utf8).preserve,
        Preserve::default()
    );
}

#[cfg(unix)]
#[test]
fn owner_and_group_can_be_kept_and_the_mode_still_is() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    for keep_owner in [false, true] {
        let dir = TempDir::new();
        let path = dir.write("a.txt", b"one");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        let before = fs::metadata(&path).unwrap();
        let mut file = open_as(&path, Encoding::Utf8);
        file.document.insert(Pos::new(0, 3), "two").unwrap();
        let mut options = SaveOptions::keep(&file);
        options.preserve = Preserve::default().with_owner_and_group(keep_owner);
        save(&mut file, &options);

        let after = fs::metadata(&path).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"onetwo");
        assert_eq!(after.permissions().mode() & 0o777, 0o640);
        // The test creates the file itself, so the owner and group are the same either way; this
        // checks that asking for them does not break the save. Changing them needs root.
        assert_eq!((after.uid(), after.gid()), (before.uid(), before.gid()));
        assert_eq!(dir.names(), ["a.txt"]);
    }
}
