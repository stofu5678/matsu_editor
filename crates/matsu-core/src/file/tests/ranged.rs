//! Files opened by ranges, and the new generation after a save.

use super::*;

// ---- opening by ranges (ADR-0020) ----

pub(super) fn huge_options(from: u64) -> OpenOptions {
    OpenOptions {
        huge_file_len: Some(from),
        huge_scan: ScanOptions {
            block_size: 16,
            window_blocks: 2,
            ..ScanOptions::default()
        },
        ..OpenOptions::default()
    }
}

pub(super) fn all_lines(doc: &Document) -> Vec<String> {
    doc.lines(0..doc.line_count())
        .map(|l| l.unwrap().text)
        .collect()
}

/// Waits until the scan of `file` is done and returns the complete document.
fn finish_scan(file: &mut TextFile) -> Document {
    file.take_scan()
        .expect("the scan is running")
        .finish()
        .unwrap()
}

#[test]
fn a_file_over_the_threshold_opens_by_ranges_and_reads_like_a_whole_one() {
    let dir = TempDir::new();
    let text = "first line\r\nsecond あいう\r\nthird\r\n".repeat(30);
    let path = dir.write("big.txt", text.as_bytes());
    let whole = open_file(&path, &OpenOptions::default()).unwrap();
    let mut options = huge_options(100);
    options.huge_scan.step_delay = Some(std::time::Duration::from_millis(20));
    let mut ranged = open_file(&path, &options).unwrap();
    assert_eq!(ranged.encoding, whole.encoding);
    assert_eq!(ranged.new_line, whole.new_line);
    assert!(ranged.document.is_read_only(), "the scan is still running");
    assert!(ranged.document.line_count() < whole.document.line_count());
    assert_eq!(ranged.document.line(0).unwrap().unwrap().text, "first line");
    let done = finish_scan(&mut ranged);
    assert!(!done.is_read_only());
    assert_eq!(all_lines(&done), all_lines(&whole.document));
}

#[test]
fn a_file_under_the_threshold_is_read_whole() {
    let dir = TempDir::new();
    let path = dir.write("small.txt", b"a\nb\n");
    let mut file = open_file(&path, &huge_options(1000)).unwrap();
    assert!(file.take_scan().is_none());
    assert!(!file.document.is_read_only());
    assert_eq!(file.document.line_count(), 2);
}

#[test]
fn a_small_file_scanned_at_once_comes_back_complete() {
    let dir = TempDir::new();
    let path = dir.write("quick.txt", b"a\nb\nc");
    let mut options = huge_options(1);
    options.huge_scan = ScanOptions::default();
    let mut file = open_file(&path, &options).unwrap();
    // The scan of 5 bytes is done when the open returns, or soon after; either way the text is
    // there.
    if let Some(job) = file.take_scan() {
        file.document = job.finish().unwrap();
    }
    assert!(!file.document.is_read_only());
    assert_eq!(all_lines(&file.document), ["a", "b", "c"]);
}

#[test]
fn the_bom_is_not_part_of_the_text_of_a_file_opened_by_ranges() {
    let dir = TempDir::new();
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice("héllo\nwörld\n".repeat(20).as_bytes());
    let path = dir.write("bom.txt", &bytes);
    let mut options = huge_options(10);
    options.huge_scan.step_delay = Some(std::time::Duration::from_millis(10));
    let mut file = open_file(&path, &options).unwrap();
    assert!(file.bom && file.encoding == Encoding::Utf8);
    assert_eq!(file.document.line(0).unwrap().unwrap().text, "héllo");
    let done = finish_scan(&mut file);
    assert_eq!(done.line_count(), 40);
    assert_eq!(done.line(1).unwrap().unwrap().text, "wörld");
    // UTF-16 with a BOM.
    let mut utf16 = vec![0xFF, 0xFE];
    for unit in "ab\r\ncd\r\n".repeat(40).encode_utf16() {
        utf16.extend_from_slice(&unit.to_le_bytes());
    }
    let path = dir.write("bom16.txt", &utf16);
    let file = open_file(&path, &huge_options(10)).unwrap();
    assert_eq!(file.encoding, Encoding::Utf16Le);
    assert_eq!(file.new_line, Eol::CrLf);
}

#[test]
fn iso_2022_jp_over_the_threshold_is_read_whole() {
    let dir = TempDir::new();
    let path = dir.write("jis.txt", b"\x1b$B$\"$$\x1b(B\nabc\n");
    let mut options = huge_options(1);
    options.encoding = Some(Encoding::Jis);
    let mut file = open_file(&path, &options).unwrap();
    assert!(file.take_scan().is_none());
    assert!(!file.document.is_read_only());
    assert_eq!(file.document.line(0).unwrap().unwrap().text, "あい");
    let mut options = huge_options(1);
    options.encoding = Some(Encoding::Utf7);
    let mut file = open_file(&path, &options).unwrap();
    assert!(file.take_scan().is_none());
}

#[test]
fn an_empty_file_is_never_opened_by_ranges() {
    let dir = TempDir::new();
    let path = dir.write("empty.txt", b"");
    let mut file = open_file(&path, &huge_options(0)).unwrap();
    assert!(file.take_scan().is_none());
    assert_eq!(file.document.line_count(), 0);
}

#[test]
fn a_file_opened_by_ranges_saves_like_a_whole_one() {
    let dir = TempDir::new();
    let text = "alpha\r\nbeta あ\r\ngamma\r\n".repeat(20);
    let path = dir.write("save.txt", text.as_bytes());
    let mut options = huge_options(10);
    options.huge_scan.step_delay = Some(std::time::Duration::from_millis(5));
    let mut file = open_file(&path, &options).unwrap();
    file.document = finish_scan(&mut file);
    file.document.insert(Pos::new(1, 0), "X").unwrap();
    let out = dir.path("out.txt");
    let save = SaveOptions::keep(&file);
    file.save_as(&out, &save, &mut no_progress).unwrap();
    let expected = text.replacen("beta", "Xbeta", 1);
    assert_eq!(fs::read(&out).unwrap(), expected.as_bytes());
}

#[test]
fn a_document_that_shows_only_the_scanned_start_is_never_saved() {
    let dir = TempDir::new();
    let text = "alpha\r\nbeta\r\n".repeat(200);
    let path = dir.write("partial.txt", text.as_bytes());
    let mut options = huge_options(10);
    options.huge_scan.step_delay = Some(std::time::Duration::from_millis(50));
    let mut file = open_file(&path, &options).unwrap();
    assert!(file.document.is_read_only());
    let save = SaveOptions::keep(&file);
    let out = dir.path("out.txt");
    let error = file.save_as(&out, &save, &mut no_progress).unwrap_err();
    assert!(
        matches!(error, FileError::Buffer(BufferError::ReadOnly)),
        "{error}"
    );
    assert!(file.check_save(&save, &mut no_progress).is_err());
    assert!(!out.exists());
    drop(file.take_scan());
}

/// `MATSU_OPEN_FILE=<path> cargo test --release -p matsu-core --lib measure_open_by_ranges --
/// --ignored --nocapture`: the time of `open_file` for a big file read whole and by ranges (the
/// first lines the view draws, the scan to the end). `MATSU_OPEN_WHOLE=1` also reads it whole.
#[test]
#[ignore = "measures the file named by MATSU_OPEN_FILE"]
fn measure_open_by_ranges() {
    let Ok(path) = std::env::var("MATSU_OPEN_FILE") else {
        return;
    };
    let path = PathBuf::from(path);
    let status = |key: &str| {
        fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| s.lines().find(|l| l.starts_with(key)).map(str::to_owned))
            .unwrap_or_default()
    };
    if std::env::var("MATSU_OPEN_WHOLE").is_ok() {
        let t = Instant::now();
        let whole = open_file(&path, &OpenOptions::default()).unwrap();
        println!(
            "whole read: open_file {:?}, {}",
            t.elapsed(),
            status("VmHWM")
        );
        drop(whole);
    }
    let options = OpenOptions {
        huge_file_len: Some(1),
        ..OpenOptions::default()
    };
    let t = Instant::now();
    let mut file = open_file(&path, &options).unwrap();
    println!("by ranges: open_file {:?}", t.elapsed());
    let t = Instant::now();
    let mut lines = 0;
    for line in file.document.lines(0..60) {
        line.unwrap();
        lines += 1;
    }
    println!("the first {} lines (a screen): {:?}", lines, t.elapsed());
    let job = file.take_scan();
    let t = Instant::now();
    if let Some(job) = job {
        let doc = job.finish().unwrap();
        println!(
            "scan to the end: {:?}, {} lines, {}",
            t.elapsed(),
            doc.line_count(),
            status("VmHWM")
        );
        let t = Instant::now();
        let n = doc.line_count();
        let _ = doc.line(n / 2).unwrap().map(|l| l.text.len());
        println!("the middle line: {:?}", t.elapsed());
    }
}

#[test]
fn a_cancel_while_opening_by_ranges_is_honored() {
    let dir = TempDir::new();
    let path = dir.write("cancel.txt", "line\n".repeat(100).as_bytes());
    let error =
        open_file_with(&path, &huge_options(10), &mut |_, _| ControlFlow::Break(())).unwrap_err();
    assert!(matches!(error, FileError::Cancelled), "{error}");
}

#[test]
fn a_document_that_can_be_edited_never_comes_with_a_running_scan() {
    // The scan of a small file ends about when the open looks at it: whichever way it falls, a
    // complete document is not kept with a job that would put the same text over an edit.
    let dir = TempDir::new();
    let path = dir.write("race.txt", "line\n".repeat(40).as_bytes());
    let mut options = huge_options(1);
    options.huge_scan.block_size = 8;
    options.huge_scan.window_blocks = 1;
    for _ in 0..300 {
        let mut file = open_file(&path, &options).unwrap();
        let scan = file.take_scan();
        assert!(
            file.document.is_read_only() || scan.is_none(),
            "a document that can be edited came with a scan"
        );
    }
}

#[test]
fn a_crlf_at_the_edge_of_the_probe_for_the_first_line_ending_is_seen_whole() {
    let dir = TempDir::new();
    // The first line is 1 MiB - 1 bytes: its CR is the last byte of the probe.
    let mut bytes = vec![b'a'; 1024 * 1024 - 1];
    bytes.extend_from_slice(b"\r\nnext\r\n");
    let path = dir.write("edge.txt", &bytes);
    let mut options = huge_options(1);
    options.huge_scan = ScanOptions::default();
    let mut file = open_file(&path, &options).unwrap();
    assert_eq!(file.new_line, Eol::CrLf);
    drop(file.take_scan());
}

#[test]
fn a_huge_file_that_has_to_be_read_whole_can_be_asked_about_first() {
    let dir = TempDir::new();
    let path = dir.write("jis.txt", b"\x1b$B$\"$$\x1b(B\nabc\n");
    let mut options = huge_options(1);
    options.encoding = Some(Encoding::Jis);
    options.ask_before_whole_read = true;
    let error = open_file(&path, &options).unwrap_err();
    assert!(
        matches!(
            error,
            FileError::WholeReadNeeded {
                encoding: Encoding::Jis,
                ..
            }
        ),
        "{error}"
    );
    // Under the size, or for a file that can be read by ranges, there is nothing to ask.
    let mut small = options;
    small.huge_file_len = Some(1000);
    assert!(open_file(&path, &small).is_ok());
    let utf8 = dir.write("utf8.txt", b"abc\n");
    let mut options = huge_options(1);
    options.ask_before_whole_read = true;
    assert!(open_file(&utf8, &options).is_ok());
}

// ---- the new generation of a file read by ranges, and the free space (ADR-0020, chapter 4) ----

/// A file opened by ranges, with the scan done.
pub(super) fn open_ranged_done(path: &Path) -> TextFile {
    let mut file = open_file(path, &huge_options(10)).unwrap();
    if let Some(scan) = file.take_scan() {
        file.document = scan.finish().unwrap();
    }
    assert!(file.is_ranged() && !file.document.is_read_only());
    file
}

pub(super) fn ranged_text() -> String {
    "alpha\r\nbeta あ\r\ngamma\r\n".repeat(20)
}

fn whole_lines(path: &Path) -> Vec<String> {
    all_lines(&open_file(path, &OpenOptions::default()).unwrap().document)
}

#[test]
fn a_save_makes_the_new_file_the_document_and_undo_goes_back_through_the_generations() {
    let dir = TempDir::new();
    let text = ranged_text();
    let path = dir.write("g.txt", text.as_bytes());
    let mut file = open_ranged_done(&path);
    let gen0 = file.document.clone();

    file.document.insert(Pos::new(1, 0), "X").unwrap();
    let gen0_edited = file.document.clone();
    let options = SaveOptions::keep(&file);
    let report = file.save(&options, &mut no_progress).unwrap();
    assert!(report.rebased && !report.reloaded);
    let text1 = text.replacen("beta", "Xbeta", 1);
    assert_eq!(fs::read(&path).unwrap(), text1.as_bytes());
    assert!(file.take_rebased().is_some());
    // The index of the new file was counted while it was written, and gives the same lines.
    let gen1 = file.document.clone();
    assert!(!gen1.is_read_only() && gen1.is_ranged());
    assert_eq!(gen1.line_count(), gen0_edited.line_count());
    assert_eq!(all_lines(&gen1), all_lines(&gen0_edited));
    assert_eq!(all_lines(&gen1), whole_lines(&path));

    // Edit and save again.
    file.document.insert(Pos::new(2, 0), "Y").unwrap();
    let gen1_edited = file.document.clone();
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    let text2 = text1.replacen("gamma", "Ygamma", 1);
    assert_eq!(fs::read(&path).unwrap(), text2.as_bytes());
    let gen2 = file.document.clone();
    assert_eq!(all_lines(&gen2), all_lines(&gen1_edited));
    assert_eq!(all_lines(&gen2), whole_lines(&path));

    // The versions before the saves still read what they had, from the files that were replaced.
    let original = dir.write("o.txt", text.as_bytes());
    assert_eq!(all_lines(&gen0), whole_lines(&original));
    assert!(all_lines(&gen0_edited)[1].starts_with("Xbeta"));
    assert!(all_lines(&gen1)[1].starts_with("Xbeta"));
    assert!(all_lines(&gen1)[2].starts_with("gamma"));
    assert!(all_lines(&gen1_edited)[2].starts_with("Ygamma"));
}

#[test]
fn a_save_in_another_encoding_reads_the_new_file_and_says_to_drop_the_history() {
    let dir = TempDir::new();
    let text = ranged_text();
    let path = dir.write("e.txt", text.as_bytes());
    let mut file = open_ranged_done(&path);
    let before = all_lines(&file.document);
    let options = SaveOptions::for_encoding(Encoding::ShiftJis);
    let report = file.save(&options, &mut no_progress).unwrap();
    assert!(report.rebased && report.reloaded);
    assert_eq!(file.source_encoding(), Encoding::ShiftJis);
    assert_eq!(all_lines(&file.document), before);
    // The document reads the Shift_JIS file now: editing and saving again copy its bytes.
    file.document.insert(Pos::new(0, 0), "あ").unwrap();
    let again = SaveOptions::keep(&file);
    file.save(&again, &mut no_progress).unwrap();
    let mut expected = encode(Encoding::ShiftJis, "あ");
    expected.extend(encode(Encoding::ShiftJis, &text));
    assert_eq!(fs::read(&path).unwrap(), expected);
}

#[test]
fn a_save_that_converts_the_line_endings_reloads() {
    let dir = TempDir::new();
    let path = dir.write("l.txt", ranged_text().as_bytes());
    let mut file = open_ranged_done(&path);
    let mut options = SaveOptions::keep(&file);
    options.eol = Some(Eol::Lf);
    let report = file.save(&options, &mut no_progress).unwrap();
    assert!(report.reloaded);
    assert_eq!(file.eol_on_save, None);
    let expected = ranged_text().replace("\r\n", "\n");
    assert_eq!(fs::read(&path).unwrap(), expected.as_bytes());
    assert_eq!(all_lines(&file.document), whole_lines(&path));
}

#[test]
fn a_file_read_whole_keeps_its_document_when_it_is_saved() {
    let dir = TempDir::new();
    let path = dir.write("w.txt", b"a\nb\n");
    let mut file = open_file(&path, &OpenOptions::default()).unwrap();
    file.document.insert(Pos::new(0, 0), "x").unwrap();
    let options = SaveOptions::keep(&file);
    let report = file.save(&options, &mut no_progress).unwrap();
    assert!(!report.rebased && !report.reloaded);
    assert!(file.take_rebased().is_none());
}

#[test]
fn a_copy_leaves_the_document_on_the_file_it_read() {
    let dir = TempDir::new();
    let path = dir.write("c.txt", ranged_text().as_bytes());
    let mut file = open_ranged_done(&path);
    let options = SaveOptions::keep(&file);
    let copy = dir.path("copy.txt");
    let report = file.save_copy(&copy, &options, &mut no_progress).unwrap();
    assert!(!report.rebased);
    assert_eq!(file.path.as_deref(), Some(path.as_path()));
    assert!(file.take_rebased().is_none());
    assert_eq!(fs::read(&copy).unwrap(), ranged_text().as_bytes());
}

#[cfg(target_os = "linux")]
fn open_deleted_files(dir: &TempDir) -> usize {
    let name = dir.0.file_name().unwrap().to_string_lossy().into_owned();
    fs::read_dir("/proc/self/fd")
        .unwrap()
        .filter_map(|e| fs::read_link(e.unwrap().path()).ok())
        .filter(|target| {
            let t = target.to_string_lossy();
            t.contains(&name) && t.ends_with("(deleted)")
        })
        .count()
}

#[cfg(target_os = "linux")]
#[test]
fn the_old_file_is_closed_when_the_history_lets_go_of_it() {
    let dir = TempDir::new();
    let path = dir.write("h.txt", ranged_text().as_bytes());
    let mut file = open_ranged_done(&path);
    let history = file.document.clone();
    file.document.insert(Pos::new(0, 0), "X").unwrap();
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    // The history still reads the file that was replaced.
    assert_eq!(open_deleted_files(&dir), 1);
    assert!(history.line(0).unwrap().is_some());
    drop(history);
    assert_eq!(open_deleted_files(&dir), 0);
}

#[test]
fn a_save_is_refused_before_it_writes_when_the_disk_is_too_full() {
    fn nearly_full(_: &Path) -> std::io::Result<u64> {
        Ok(10)
    }
    fn plenty(_: &Path) -> std::io::Result<u64> {
        Ok(u64::MAX)
    }
    fn unknown(_: &Path) -> std::io::Result<u64> {
        Err(std::io::Error::other("no answer"))
    }
    for converting in [false, true] {
        let dir = TempDir::new();
        let path = dir.write("f.txt", ranged_text().as_bytes());
        let mut file = open_ranged_done(&path);
        file.document.insert(Pos::new(0, 0), "X").unwrap();
        let mut options = SaveOptions::keep(&file);
        if converting {
            options.eol = Some(Eol::Lf);
        }
        options.free_space = Some(FreeSpaceProbe(nearly_full));
        let error = file.save(&options, &mut no_progress).unwrap_err();
        assert!(
            matches!(error, FileError::NoSpace { available: 10, needed } if needed > 10),
            "{error}"
        );
        // Nothing was created, and the file is as it was.
        assert_eq!(dir.names(), ["f.txt"]);
        assert_eq!(fs::read(&path).unwrap(), ranged_text().as_bytes());
        assert!(file.take_rebased().is_none());
        // A probe that has room, or that cannot tell, lets the save go on.
        for probe in [plenty, unknown] {
            options.free_space = Some(FreeSpaceProbe(probe));
            file.save(&options, &mut no_progress).unwrap();
        }
    }
}

#[test]
fn a_save_in_an_encoding_where_pieces_can_join_reads_the_file_again() {
    let dir = TempDir::new();
    // Shift_JIS text whose last byte is a lead byte: the added text after it joins into a character.
    let mut bytes = encode(Encoding::ShiftJis, &"alpha\r\nbeta あ\r\n".repeat(20));
    bytes.push(0x81);
    let path = dir.write("j.txt", &bytes);
    let mut options = huge_options(10);
    options.encoding = Some(Encoding::ShiftJis);
    let mut file = open_file(&path, &options).unwrap();
    if let Some(scan) = file.take_scan() {
        file.document = scan.finish().unwrap();
    }
    let end = file.document.end_pos().unwrap();
    file.document.insert(end, "@").unwrap();
    let keep = SaveOptions::keep(&file);
    let report = file.save(&keep, &mut no_progress).unwrap();
    assert!(report.rebased && report.reloaded);
}

#[test]
fn invalid_utf8_bytes_that_would_join_keep_the_document_on_the_old_file() {
    let dir = TempDir::new();
    let mut bytes = "alpha\r\n".repeat(20).into_bytes();
    bytes.extend_from_slice(b"\xC2x\xA2\r\n");
    let path = dir.write("u.txt", &bytes);
    let mut options = huge_options(10);
    options.encoding = Some(Encoding::Utf8);
    let mut file = open_file(&path, &options).unwrap();
    if let Some(scan) = file.take_scan() {
        file.document = scan.finish().unwrap();
    }
    let before = all_lines(&file.document);
    // Delete the `x` between the two invalid bytes.
    // (the stand-in of an invalid byte is 4 bytes of UTF-8 in the line)
    let (from, to) = (Pos::new(20, 4), Pos::new(20, 5));
    file.document.delete(from, to).unwrap();
    let edited = all_lines(&file.document);
    let keep = SaveOptions::keep(&file);
    let report = file.save(&keep, &mut no_progress).unwrap();
    // The file has `C2 A2` now (one character), which the document does not: it is not put on it.
    assert!(!report.rebased && !report.reloaded);
    assert!(file.take_rebased().is_none());
    assert_eq!(all_lines(&file.document), edited);
    assert_ne!(before, edited);
}

#[test]
fn a_line_ending_the_setting_does_not_know_is_not_read_again() {
    let dir = TempDir::new();
    let path = dir.write("n.txt", "a\nb\nc\n".repeat(20).as_bytes());
    let mut file = open_ranged_done(&path);
    let mut options = SaveOptions::keep(&file);
    options.eol = Some(Eol::Nel);
    let lines = file.document.line_count();
    let report = file.save(&options, &mut no_progress).unwrap();
    // With NEL not ending lines, reading the file again would join the lines.
    assert!(!report.rebased && !report.reloaded);
    assert_eq!(file.document.line_count(), lines);
}

#[test]
fn pasted_stand_ins_that_would_join_keep_the_document_on_the_old_file() {
    let dir = TempDir::new();
    let path = dir.write("s.txt", ranged_text().as_bytes());
    let mut file = open_ranged_done(&path);
    let stand_in = |byte: u32| char::from_u32(crate::buffer::INVALID_BYTE_BASE + byte).unwrap();
    let pasted = format!("{}{}", stand_in(0xC2), stand_in(0xA2));
    file.document.insert(Pos::new(0, 0), &pasted).unwrap();
    let keep = SaveOptions::keep(&file);
    let report = file.save(&keep, &mut no_progress).unwrap();
    // The file has `C2 A2` (one character `¢`) where the document has two stand-ins.
    assert!(!report.rebased && !report.reloaded);
    assert!(file.take_rebased().is_none());
}

#[cfg(target_os = "linux")]
#[test]
fn deleting_everything_and_saving_lets_go_of_the_old_file() {
    let dir = TempDir::new();
    let path = dir.write("z.txt", ranged_text().as_bytes());
    let mut file = open_ranged_done(&path);
    let end = file.document.end_pos().unwrap();
    file.document.delete(Pos::new(0, 0), end).unwrap();
    let keep = SaveOptions::keep(&file);
    let report = file.save(&keep, &mut no_progress).unwrap();
    assert!(report.rebased && !report.reloaded);
    assert_eq!(fs::read(&path).unwrap(), b"");
    assert_eq!(file.document.line_count(), Document::empty().line_count());
    assert!(file.document.is_ranged());
    // Nothing but the document of the empty file is left: no handle of the replaced file.
    assert_eq!(open_deleted_files(&dir), 0);
    file.document.insert(Pos::new(0, 0), "new").unwrap();
    let again = SaveOptions::keep(&file);
    file.save(&again, &mut no_progress).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"new");
}

#[test]
fn huge_blocks_set_both_block_sizes_and_the_default_changes_nothing() {
    let plain = OpenOptions {
        ext_eol: true,
        ..OpenOptions::default()
    };
    assert_eq!(plain.ranged_options(), RangedOptions::default());
    let scan = plain.scan_options();
    assert_eq!(scan.block_size, ScanOptions::default().block_size);
    assert!(scan.ext_eol);

    let sized = OpenOptions {
        huge_blocks: Some(HugeBlocks {
            block_size: 16,
            cache_blocks: 3,
        }),
        ..OpenOptions::default()
    };
    assert_eq!(
        sized.ranged_options(),
        RangedOptions {
            block_size: 16,
            cache_blocks: 3
        }
    );
    assert_eq!(sized.scan_options().block_size, 16);
}

#[test]
fn a_stream_write_replaces_the_target_only_when_it_is_committed() {
    use std::io::Write;
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"old");
    let mut out = StreamWrite::create(&path, 10, None).unwrap();
    out.write_all(b"new ").unwrap();
    out.write_all(b"content").unwrap();
    assert_eq!(out.written(), 11);
    assert_eq!(
        fs::read(&path).unwrap(),
        b"old",
        "nothing changes before the commit"
    );
    assert_eq!(out.commit(&mut || false).unwrap(), 11);
    assert_eq!(fs::read(&path).unwrap(), b"new content");
    assert_eq!(dir.names(), ["a.txt"], "the temporary file is gone");
}

#[test]
fn a_stream_write_that_is_dropped_leaves_the_target_and_no_file() {
    use std::io::Write;
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"old");
    let mut out = StreamWrite::create(&path, 10, None).unwrap();
    out.write_all(b"half").unwrap();
    drop(out);
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert_eq!(dir.names(), ["a.txt"]);
}

#[test]
fn a_stream_write_is_refused_for_a_read_only_target_and_for_a_full_disk() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"old");
    fn little(_: &Path) -> std::io::Result<u64> {
        Ok(1024)
    }
    let error =
        StreamWrite::create(&path, 10 * 1024 * 1024, Some(FreeSpaceProbe(little))).unwrap_err();
    assert!(
        matches!(
            error,
            FileError::NoSpace {
                available: 1024,
                ..
            }
        ),
        "{error:?}"
    );
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions.clone()).unwrap();
    let error = StreamWrite::create(&path, 10, None).unwrap_err();
    assert!(matches!(error, FileError::ReadOnly), "{error:?}");
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "the test gives the file back its write permission to delete it; the mode bits of the whole file do not matter here"
    )]
    permissions.set_readonly(false);
    fs::set_permissions(&path, permissions).unwrap();
    assert_eq!(dir.names(), ["a.txt"]);
}

#[test]
fn a_stop_that_comes_during_the_commit_of_a_stream_write_keeps_the_target() {
    use std::io::Write;
    // the stop is asked after the flush, after the permissions and before the rename: it comes at
    // each of them in turn
    for asked_at in 1..=2 {
        let dir = TempDir::new();
        let path = dir.write("a.txt", b"old");
        let mut out = StreamWrite::create(&path, 10, None).unwrap();
        out.write_all(b"new").unwrap();
        let mut asked = 0;
        let error = out
            .commit(&mut || {
                asked += 1;
                asked == asked_at
            })
            .unwrap_err();
        assert!(matches!(error, FileError::Cancelled), "{error:?}");
        assert_eq!(fs::read(&path).unwrap(), b"old", "asked {asked_at}");
        assert_eq!(dir.names(), ["a.txt"], "no temporary file");
    }
}
