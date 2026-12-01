//! Saving with small chunks, and the copy of the original bytes.

use super::*;

// ---- saving with small chunks (ADR-0020 section 4) ----

/// Everything a save writes for one file, as bytes and reports: the plain save, the save after
/// edits, saves in other encodings and with converted line endings, and the check before saving.
fn saved_outputs(encoding: Encoding, original: &[u8]) -> Vec<String> {
    let dir = TempDir::new();
    let path = dir.write("a.txt", original);
    let mut file = open_as(&path, encoding);
    let mut out = Vec::new();
    let mut record = |label: &str, file: &mut TextFile, options: &SaveOptions, name: &str| {
        let check = file.check_save(options, &mut no_progress).unwrap();
        let target = dir.path(name);
        let report = save_as(file, &target, options);
        out.push(format!(
            "{label}: {check:?} {report:?} {:?}",
            fs::read(&target).unwrap()
        ));
    };

    let keep = SaveOptions::keep(&file);
    record("plain", &mut file, &keep, "plain.txt");
    for (label, target) in [
        ("utf8", Encoding::Utf8),
        ("utf16", Encoding::Utf16Le),
        ("sjis", Encoding::ShiftJis),
        ("latin1", Encoding::Latin1),
    ] {
        let mut options = SaveOptions::for_encoding(target);
        options.allow_unmappable = true;
        record(label, &mut file, &options, &format!("{label}.txt"));
    }

    // Edits in the middle of the first original piece, at its start and at its end.
    file.document.insert(Pos::new(1, 1), "\u{e9}").unwrap();
    file.document.insert(Pos::new(0, 0), "\u{e9}\r\n").unwrap();
    file.document
        .delete(Pos::new(2, 0), Pos::new(2, 1))
        .unwrap();
    let end = file.document.end_pos().unwrap();
    file.document.insert(end, "\u{e9}\r\n!").unwrap();
    let mut keep = SaveOptions::keep(&file);
    keep.allow_unmappable = true;
    record("edited", &mut file, &keep, "edited.txt");
    for (label, eol) in [("lf", Eol::Lf), ("crlf", Eol::CrLf), ("cr", Eol::Cr)] {
        let mut options = keep.clone();
        options.eol = Some(eol);
        record(label, &mut file, &options, &format!("{label}.txt"));
    }
    for (label, target) in [("e-utf8", Encoding::Utf8), ("e-utf16be", Encoding::Utf16Be)] {
        let mut options = SaveOptions::for_encoding(target);
        options.eol = Some(Eol::CrLf);
        record(label, &mut file, &options, &format!("{label}.txt"));
    }
    out
}

#[test]
fn saving_with_tiny_chunks_gives_the_same_bytes() {
    use crate::encoding::CodePage;
    // CRLF, a lone CR, a lone LF, a surrogate pair, double-byte characters and a last line
    // without an ending, so that a cut at any byte falls inside something.
    let text = "ab\r\n\u{65e5}\u{672c}\u{8a9e}\u{1f600}\rx\u{e9}\n\r\n\u{3053}\u{3093}\r\nlast";
    let mut encodings: Vec<Encoding> = Encoding::ALL.to_vec();
    encodings.extend([Encoding::Utf32Le, Encoding::Utf32Be]);
    encodings.extend(
        [936u16, 950, 949, 1251]
            .into_iter()
            .map(|n| Encoding::CodePage(CodePage::new(n).unwrap())),
    );
    for encoding in encodings {
        let mut original = encoding.bom().to_vec();
        // Characters that the encoding cannot write become `?`; the file is read back anyway.
        let _ = encoding.codec().encode(text, &mut original);
        let normal = saved_outputs(encoding, &original);
        for len in [1, 2, 3, 4, 5, 7, 8, 13] {
            let tiny = crate::buffer::with_chunk_len(len, || saved_outputs(encoding, &original));
            assert_eq!(tiny.len(), normal.len());
            for (a, b) in tiny.iter().zip(&normal) {
                assert_eq!(a, b, "{encoding:?} with chunks of {len} bytes");
            }
        }
    }
}

#[test]
fn saving_with_tiny_chunks_keeps_invalid_bytes() {
    let cases: [(Encoding, &[u8]); 3] = [
        (
            Encoding::Utf8,
            b"ab\xff\xfe\r\nc\xe3\x81\nd\rend\xf0\x9f\x98\x80\n",
        ),
        (
            Encoding::ShiftJis,
            b"abc\xff\x80\r\n\xed\x40x\n\rend\x82\xa0",
        ),
        (
            Encoding::Utf16Le,
            b"a\0\x00\xd8b\0\r\0\n\0c\0\x3d\xd8\x00\xde\x01",
        ),
    ];
    for (encoding, bytes) in cases {
        let normal = saved_outputs(encoding, bytes);
        for len in 1..=9 {
            let tiny = crate::buffer::with_chunk_len(len, || saved_outputs(encoding, bytes));
            assert_eq!(tiny, normal, "{encoding:?} with chunks of {len} bytes");
        }
    }
}

// ---- the copy of the original bytes is cut without a walk over the characters ----

/// What a ranged save of `original` leaves: the file, the report, whether the document went on the
/// new file, and its lines. `edits` is a seed: 0 saves without changes, others make that many edits
/// at places taken from the seed (the start and the end of lines).
fn ranged_save_result(
    encoding: Encoding,
    original: &[u8],
    edits: u32,
    chunk: usize,
    reference: bool,
) -> (Vec<u8>, String, bool, Vec<String>) {
    let dir = TempDir::new();
    let path = dir.write("r.txt", original);
    let mut options = huge_options(1);
    options.encoding = Some(encoding);
    let mut file = open_file(&path, &options).unwrap();
    if let Some(scan) = file.take_scan() {
        file.document = scan.finish().unwrap();
    }
    let mut seed = u64::from(edits) * 2_654_435_761 + 12345;
    let mut next = |n: usize| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((seed >> 33) as usize) % n.max(1)
    };
    for i in 0..edits {
        let lines = file.document.line_count();
        let line = next(lines);
        let end = file
            .document
            .line(line)
            .unwrap()
            .map_or(0, |l| l.text.len());
        let col = [0, end][next(2)];
        if i % 3 == 2 && line > 0 {
            let _ = file
                .document
                .delete(Pos::new(line - 1, 0), Pos::new(line, col));
        } else {
            file.document.insert(Pos::new(line, col), "X").unwrap();
        }
    }
    let mut keep = SaveOptions::keep(&file);
    keep.allow_unmappable = true;
    save::REFERENCE_CHUNKS.with(|c| c.set(reference));
    let report = crate::buffer::with_chunk_len(chunk, || file.save(&keep, &mut no_progress));
    save::REFERENCE_CHUNKS.with(|c| c.set(false));
    let report = format!("{:?}", report.unwrap());
    let rebased = file.take_rebased().is_some();
    (
        fs::read(&path).unwrap(),
        report,
        rebased,
        all_lines(&file.document),
    )
}

#[test]
fn a_save_that_copies_writes_the_bytes_it_always_wrote() {
    let line = |i: usize| format!("ln{i} \u{65e5}\u{672c}\u{8a9e} \u{1f600}\r\n");
    let mut cases: Vec<(Encoding, Vec<u8>)> = Vec::new();
    for encoding in [
        Encoding::Utf8,
        Encoding::ShiftJis,
        Encoding::Utf16Le,
        Encoding::Utf16Be,
        Encoding::EucJp,
    ] {
        let text: String = (0..12).map(line).collect::<String>() + "last";
        let mut bytes = Vec::new();
        let _ = encoding.codec().encode(&text, &mut bytes);
        cases.push((encoding, bytes));
    }
    // Invalid UTF-8 (a lone lead, lone continuations, truncated sequences) and invalid Shift_JIS.
    cases.push((
        Encoding::Utf8,
        b"ln0 \xe3\x81\xff\r\nln1 \x80\x80\r\nln2 \xe3\x81\r\nln3 \xf0\x9f\x98\r\nlast".to_vec(),
    ));
    cases.push((
        Encoding::ShiftJis,
        b"ln0 \x81\r\nln1\xff\r\nln2\r\n".to_vec(),
    ));
    for (encoding, original) in &cases {
        for edits in [0, 1, 2, 5, 9] {
            for chunk in [1, 2, 3, 5, 8, 16, 1000] {
                let new = ranged_save_result(*encoding, original, edits, chunk, false);
                let old = ranged_save_result(*encoding, original, edits, chunk, true);
                assert!(
                    new == old,
                    "{encoding:?} {edits} edits, chunks of {chunk}: {:?} / {:?}",
                    (&new.1, new.2),
                    (&old.1, old.2)
                );
            }
        }
    }
}

#[test]
fn a_stream_write_leaves_a_target_that_changed_since_it_was_stamped() {
    use std::io::Write;
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"old");
    let stamp = FileStamp::of(&path).unwrap();
    let mut out = StreamWrite::create(&path, 10, None)
        .unwrap()
        .expect_unchanged(stamp);
    out.write_all(b"new").unwrap();
    // another program appends meanwhile (the length differs, so the stamp sees it)
    fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(b"+log")
        .unwrap();
    let error = out.commit(&mut || false).unwrap_err();
    assert!(matches!(error, FileError::Changed), "{error:?}");
    assert_eq!(fs::read(&path).unwrap(), b"old+log");
    assert_eq!(dir.names(), ["a.txt"], "no temporary file");
}

#[test]
fn a_stream_write_replaces_a_target_that_is_as_it_was_stamped() {
    use std::io::Write;
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"old");
    let stamp = FileStamp::of(&path).unwrap();
    let mut out = StreamWrite::create(&path, 10, None)
        .unwrap()
        .expect_unchanged(stamp);
    out.write_all(b"new").unwrap();
    out.commit(&mut || false).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"new");
    assert_eq!(dir.names(), ["a.txt"]);
}

#[test]
fn a_target_that_is_gone_is_a_change() {
    use std::io::Write;
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"old");
    let stamp = FileStamp::of(&path).unwrap();
    let mut out = StreamWrite::create(&path, 10, None)
        .unwrap()
        .expect_unchanged(stamp);
    out.write_all(b"new").unwrap();
    fs::remove_file(&path).unwrap();
    let error = out.commit(&mut || false).unwrap_err();
    assert!(matches!(error, FileError::Changed), "{error:?}");
    assert!(!path.exists(), "nothing is put in the place of a gone file");
    assert!(dir.names().is_empty(), "no temporary file");
}

#[test]
fn a_save_leaves_a_target_that_changed_since_it_was_stamped() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"one");
    let mut file = open_as(&path, Encoding::Utf8);
    file.document.insert(Pos::new(0, 3), "two").unwrap();
    let mut options = SaveOptions::keep(&file);
    options.unchanged_since = Some(FileStamp::of(&path).unwrap());
    fs::write(&path, b"one, and more").unwrap();
    let error = file
        .save_as(&path, &options, &mut |_, _| {
            std::ops::ControlFlow::Continue(())
        })
        .unwrap_err();
    assert!(matches!(error, FileError::Changed), "{error:?}");
    assert_eq!(fs::read(&path).unwrap(), b"one, and more");
    assert_eq!(dir.names(), ["a.txt"], "no temporary file");
    // without the stamp the save replaces what is there, as the editor's save does
    options.unchanged_since = None;
    save(&mut file, &options);
    assert_eq!(fs::read(&path).unwrap(), b"onetwo");
}

/// A group of the user other than `not`, if there is one.
#[cfg(unix)]
fn other_group_of_the_user(not: u32) -> Option<u32> {
    let out = std::process::Command::new("id")
        .arg("-G")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .filter_map(|g| g.parse::<u32>().ok())
        .find(|&g| g != not)
}

#[cfg(unix)]
#[test]
fn a_stream_write_keeps_the_group_when_asked() {
    use std::io::Write;
    use std::os::unix::fs::{MetadataExt, chown};
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"old");
    let own = fs::metadata(&path).unwrap().gid();
    let Some(other) = other_group_of_the_user(own) else {
        eprintln!("skipped: the user has no second group");
        return;
    };
    chown(&path, None, Some(other)).unwrap();
    for keep in [false, true] {
        let mut out = StreamWrite::create(&path, 10, None)
            .unwrap()
            .with_preserve(Preserve::default().with_owner_and_group(keep));
        out.write_all(b"new").unwrap();
        out.commit(&mut || false).unwrap();
        let gid = fs::metadata(&path).unwrap().gid();
        assert_eq!(gid, if keep { other } else { own }, "keep {keep}");
        chown(&path, None, Some(other)).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn a_plain_save_keeps_the_group_by_default() {
    use std::os::unix::fs::{MetadataExt, chown};
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"one");
    let own = fs::metadata(&path).unwrap().gid();
    let Some(other) = other_group_of_the_user(own) else {
        eprintln!("skipped: the user has no second group");
        return;
    };
    chown(&path, None, Some(other)).unwrap();
    let mut file = open_as(&path, Encoding::Utf8);
    file.document.insert(Pos::new(0, 3), "two").unwrap();
    save_keep(&mut file);
    assert_eq!(fs::read(&path).unwrap(), b"onetwo");
    assert_eq!(fs::metadata(&path).unwrap().gid(), other);
}
