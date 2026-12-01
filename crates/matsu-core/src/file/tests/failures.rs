//! Failure paths of a save, the save in two steps, and its speed.

use super::*;

// ---- failure paths ----

#[test]
fn a_new_document_needs_a_path() {
    let dir = TempDir::new();
    let mut file = TextFile::new_untitled(Encoding::Utf8, false, Eol::Lf);
    file.document.insert(Pos::new(0, 0), "new\n").unwrap();
    let err = file
        .save(&SaveOptions::keep(&file), &mut no_progress)
        .unwrap_err();
    assert!(matches!(err, FileError::NoPath));
    let path = dir.path("n.txt");
    let keep = SaveOptions::keep(&file);
    save_as(&mut file, &path, &keep);
    assert_eq!(fs::read(&path).unwrap(), b"new\n");
    // Now a plain save works.
    file.document.insert(Pos::new(1, 0), "x").unwrap();
    save_keep(&mut file);
    assert_eq!(fs::read(&path).unwrap(), b"new\nx");
}

#[test]
fn a_cancelled_save_leaves_the_file_and_the_folder_as_they_were() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"original\n");
    let mut file = open_as(&path, Encoding::Utf8);
    file.document.insert(Pos::new(0, 0), "edit ").unwrap();
    let err = file
        .save(
            &SaveOptions::keep(&file),
            &mut |_, _| ControlFlow::Break(()),
        )
        .unwrap_err();
    assert!(matches!(err, FileError::Cancelled));
    assert_eq!(fs::read(&path).unwrap(), b"original\n");
    assert_eq!(dir.names(), ["a.txt"], "the temporary file is removed");

    // The same on the path that converts line by line.
    let err = file
        .save(
            &SaveOptions::for_encoding(Encoding::Utf16Le),
            &mut |_, _| ControlFlow::Break(()),
        )
        .unwrap_err();
    assert!(matches!(err, FileError::Cancelled));
    assert_eq!(fs::read(&path).unwrap(), b"original\n");
    assert_eq!(dir.names(), ["a.txt"]);
    assert_eq!(file.encoding, Encoding::Utf8, "the document did not change");
}

#[test]
fn a_short_document_can_be_cancelled_too() {
    // Nothing but a little added text: no progress is reported while writing, but the cancel
    // is still honored before the target is replaced.
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"old");
    let mut file = TextFile::new_untitled(Encoding::Utf8, false, Eol::Lf);
    file.document.insert(Pos::new(0, 0), "new").unwrap();
    let err = file
        .save_as(&path, &SaveOptions::keep(&file), &mut |_, _| {
            ControlFlow::Break(())
        })
        .unwrap_err();
    assert!(matches!(err, FileError::Cancelled));
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert_eq!(dir.names(), ["a.txt"]);
    assert_eq!(file.path, None);
}

#[test]
fn a_failure_while_creating_the_file_changes_nothing() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"original");
    let mut file = open_as(&path, Encoding::Utf8);
    // The folder does not exist.
    let err = file
        .save_as(
            dir.path("missing").join("b.txt"),
            &SaveOptions::keep(&file),
            &mut no_progress,
        )
        .unwrap_err();
    assert!(matches!(err, FileError::Io(_)), "{err}");
    assert_eq!(file.path.as_deref(), Some(path.as_path()));
    // The target is a folder.
    let sub = dir.path("sub");
    fs::create_dir(&sub).unwrap();
    let err = file
        .save_as(&sub, &SaveOptions::keep(&file), &mut no_progress)
        .unwrap_err();
    assert!(matches!(err, FileError::Io(_)), "{err}");
    assert_eq!(dir.names(), ["a.txt", "sub"]);
    assert_eq!(fs::read_dir(&sub).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn a_pipe_is_not_replaced() {
    let dir = TempDir::new();
    let fifo = dir.path("pipe");
    let status = std::process::Command::new("mkfifo").arg(&fifo).status();
    if !matches!(status, Ok(s) if s.success()) {
        return; // no mkfifo on this machine
    }
    let mut file = TextFile::new_untitled(Encoding::Utf8, false, Eol::Lf);
    let keep = SaveOptions::keep(&file);
    let err = file.save_as(&fifo, &keep, &mut no_progress).unwrap_err();
    assert!(matches!(err, FileError::Io(_)), "{err}");
    // Opening it must not block either.
    assert!(matches!(
        open_file(&fifo, &OpenOptions::default()),
        Err(FileError::Io(_))
    ));
    assert_eq!(dir.names(), ["pipe"]);
    assert!(!fs::metadata(&fifo).unwrap().is_file());
}

#[test]
fn many_unmappable_characters_in_one_line_are_counted() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", "\u{1F600}".repeat(50_000).as_bytes());
    let file = open_as(&path, Encoding::Utf8);
    let report = file
        .check_save(
            &SaveOptions::for_encoding(Encoding::ShiftJis),
            &mut no_progress,
        )
        .unwrap();
    assert_eq!(report.total, 50_000);
    assert_eq!(report.first.len(), MAX_REPORTED);
    assert_eq!(report.first[1].col_utf16, 2);
}

#[test]
fn a_read_only_file_is_not_replaced() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"original");
    let mut file = open_as(&path, Encoding::Utf8);
    file.document.insert(Pos::new(0, 0), "x").unwrap();
    let mut perms = fs::metadata(&path).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&path, perms.clone()).unwrap();
    let result = file.save(&SaveOptions::keep(&file), &mut no_progress);
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "the test gives the file back its write permission to delete it; the mode bits of the whole file do not matter here"
    )]
    perms.set_readonly(false);
    fs::set_permissions(&path, perms).unwrap();
    assert!(matches!(result, Err(FileError::ReadOnly)));
    assert_eq!(fs::read(&path).unwrap(), b"original");
    assert_eq!(dir.names(), ["a.txt"]);
}

#[cfg(unix)]
#[test]
fn permissions_are_kept_and_symlinks_are_followed() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let dir = TempDir::new();
    let real = dir.write("real.txt", b"one");
    fs::set_permissions(&real, fs::Permissions::from_mode(0o640)).unwrap();
    let link = dir.path("link.txt");
    symlink(&real, &link).unwrap();

    let mut file = open_as(&link, Encoding::Utf8);
    file.document.insert(Pos::new(0, 3), "two").unwrap();
    save_keep(&mut file);

    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link is still a link"
    );
    assert_eq!(fs::read(&real).unwrap(), b"onetwo");
    assert_eq!(
        fs::metadata(&real).unwrap().permissions().mode() & 0o777,
        0o640
    );
    assert_eq!(dir.names(), ["link.txt", "real.txt"]);
}

#[test]
fn write_bytes_writes_a_new_file_and_replaces_an_old_one() {
    let dir = TempDir::new();
    let new = dir.path("new.bin");
    write_bytes(&new, b"\x00\xFFabc", Preserve::default()).unwrap();
    assert_eq!(fs::read(&new).unwrap(), b"\x00\xFFabc");
    let old = dir.write("old.bin", b"much longer old contents");
    write_bytes(&old, b"x", Preserve::default()).unwrap();
    assert_eq!(fs::read(&old).unwrap(), b"x");
    assert_eq!(
        dir.names(),
        ["new.bin", "old.bin"],
        "no temporary file is left"
    );
}

#[test]
fn write_bytes_refuses_a_folder_and_a_read_only_file() {
    let dir = TempDir::new();
    let sub = dir.path("sub");
    fs::create_dir(&sub).unwrap();
    assert!(write_bytes(&sub, b"x", Preserve::default()).is_err());
    let file = dir.write("ro.bin", b"keep");
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions).unwrap();
    assert!(matches!(
        write_bytes(&file, b"x", Preserve::default()),
        Err(FileError::ReadOnly)
    ));
    assert_eq!(fs::read(&file).unwrap(), b"keep");
    // Let the folder be removed on every OS.
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "the test gives the file back its write permission to delete it; the mode bits of the whole file do not matter here"
    )]
    permissions.set_readonly(false);
    fs::set_permissions(&file, permissions).unwrap();
}

#[cfg(unix)]
#[test]
fn write_bytes_keeps_the_mode_and_follows_a_symlink() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let dir = TempDir::new();
    let real = dir.write("real.bin", b"one");
    fs::set_permissions(&real, fs::Permissions::from_mode(0o640)).unwrap();
    let link = dir.path("link.bin");
    symlink(&real, &link).unwrap();
    write_bytes(&link, b"two", Preserve::default()).unwrap();
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read(&real).unwrap(), b"two");
    assert_eq!(
        fs::metadata(&real).unwrap().permissions().mode() & 0o777,
        0o640
    );
    assert_eq!(dir.names(), ["link.bin", "real.bin"]);
}

#[cfg(unix)]
#[test]
fn a_dangling_symlink_is_followed_not_replaced() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new();
    let link = dir.path("link.txt");
    symlink("real.txt", &link).unwrap(); // relative, and real.txt does not exist
    let mut file = TextFile::new_untitled(Encoding::Utf8, false, Eol::Lf);
    file.document.insert(Pos::new(0, 0), "data").unwrap();
    let keep = SaveOptions::keep(&file);
    file.save_as(&link, &keep, &mut no_progress).unwrap();
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read(dir.path("real.txt")).unwrap(), b"data");
}

#[cfg(unix)]
#[test]
fn a_private_file_stays_private() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new();
    let path = dir.write("secret.txt", b"x");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let mut file = open_as(&path, Encoding::Utf8);
    file.document.insert(Pos::new(0, 1), "y").unwrap();
    save_keep(&mut file);
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    // The temporary file is created with that mode from the start.
    let (_file, temp) =
        super::save::create_temp_for_test(&dir.0, Some(&fs::Permissions::from_mode(0o600)));
    assert_eq!(
        fs::metadata(&temp).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn a_new_file_is_created_and_an_old_one_replaced() {
    let dir = TempDir::new();
    let mut file = TextFile::new_untitled(Encoding::ShiftJis, false, Eol::CrLf);
    file.document.insert(Pos::new(0, 0), "\u{65e5}").unwrap();
    let path = dir.path("new.txt");
    let keep = SaveOptions::keep(&file);
    save_as(&mut file, &path, &keep);
    assert_eq!(
        fs::read(&path).unwrap(),
        encode(Encoding::ShiftJis, "\u{65e5}")
    );
    // Saving over an existing, different file replaces its content completely.
    fs::write(&path, vec![b'x'; 1000]).unwrap();
    save_keep(&mut file);
    assert_eq!(
        fs::read(&path).unwrap(),
        encode(Encoding::ShiftJis, "\u{65e5}")
    );
    assert_eq!(dir.names(), ["new.txt"]);
}

#[test]
fn progress_is_reported_while_saving() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", &vec![b'a'; 2 * READ_CHUNK + 1]);
    let mut file = open_as(&path, Encoding::Utf8);
    let mut seen = Vec::new();
    file.save(&SaveOptions::keep(&file), &mut |done, total| {
        seen.push((done, total));
        ControlFlow::Continue(())
    })
    .unwrap();
    let total = (2 * READ_CHUNK + 1) as u64;
    assert_eq!(
        seen,
        [
            (READ_CHUNK as u64, total),
            (2 * READ_CHUNK as u64, total),
            (total, total),
            // A chance to cancel, before the temporary file is flushed to the disk.
            (total, total),
            // And the last one, right before the target is replaced.
            (total, total)
        ]
    );
}

/// A cancel at any of the looks of a write (the check that comes first, the start of the write, the
/// end of the body, right before the rename) keeps the original and leaves no temporary file.
#[test]
fn a_cancel_at_every_look_of_a_write_leaves_no_temporary_file() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", &vec![b'a'; 2 * READ_CHUNK + 1]);
    let mut file = open_as(&path, Encoding::Utf8);
    file.document.insert(Pos::new(0, 0), "x").unwrap();
    // the check before the write runs too: the text is not allowed to be unmappable unasked
    let options = SaveOptions::keep(&file);
    let snapshot = file.save_snapshot().unwrap();
    let mut calls = 0;
    snapshot
        .write(&path, &options, &mut |_, _| {
            calls += 1;
            ControlFlow::Continue(())
        })
        .unwrap();
    assert!(calls >= 4, "{calls}");
    let mut file = open_as(&path, Encoding::Utf8);
    file.document.insert(Pos::new(0, 0), "y").unwrap();
    let snapshot = file.save_snapshot().unwrap();
    let before = fs::read(&path).unwrap();
    for stop_at in 1..=calls {
        let mut seen = 0;
        let error = snapshot
            .write(&path, &options, &mut |_, _| {
                seen += 1;
                if seen == stop_at {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            })
            .unwrap_err();
        assert!(matches!(error, FileError::Cancelled), "{stop_at}: {error}");
        assert_eq!(fs::read(&path).unwrap(), before, "{stop_at}");
        assert_eq!(
            dir.names(),
            ["a.txt"],
            "no temporary file at look {stop_at}"
        );
    }
}

#[test]
fn a_cancel_right_before_the_rename_keeps_the_original() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", &vec![b'a'; 2 * READ_CHUNK + 1]);
    let mut file = open_as(&path, Encoding::Utf8);
    file.document.insert(Pos::new(0, 0), "x").unwrap();
    let options = SaveOptions::keep(&file);
    let mut calls = 0;
    file.save_as(&path, &options, &mut |_, _| {
        calls += 1;
        ControlFlow::Continue(())
    })
    .unwrap();
    // the same save again, stopped at its last look
    file.document.insert(Pos::new(0, 0), "y").unwrap();
    let before = fs::read(&path).unwrap();
    let mut seen = 0;
    let error = file
        .save_as(&path, &options, &mut |_, _| {
            seen += 1;
            if seen == calls {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap_err();
    assert!(matches!(error, FileError::Cancelled), "{error}");
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "the original is as it was"
    );
    assert_eq!(dir.names(), ["a.txt"], "no temporary file");
}

// ---- a save in two steps (the write can run on another thread) ----

#[test]
fn a_snapshot_writes_on_another_thread_and_the_file_takes_the_result() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"abc\r\ndef\r\n");
    let mut file = open_file(&path, &OpenOptions::default()).unwrap();
    file.document.insert(Pos::new(0, 0), "x").unwrap();
    let options = SaveOptions::keep(&file);
    let snapshot = file.save_snapshot().unwrap();
    let target = path.clone();
    let for_thread = options.clone();
    let written = std::thread::spawn(move || {
        assert_eq!(
            snapshot
                .check_save(&for_thread, &mut no_progress)
                .unwrap()
                .total,
            0
        );
        snapshot.write(&target, &for_thread, &mut no_progress)
    })
    .join()
    .unwrap()
    .unwrap();
    let report = file.finish_save_as(path.clone(), &options, written);
    assert!(report.bytes_written > 0);
    assert_eq!(fs::read(&path).unwrap(), b"xabc\r\ndef\r\n");
    assert_eq!(file.path.as_deref(), Some(path.as_path()));
}

#[test]
fn a_write_that_is_stopped_leaves_the_target_and_the_folder_as_they_were() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"abc\n");
    let mut file = open_file(&path, &OpenOptions::default()).unwrap();
    file.document.insert(Pos::new(0, 0), "x").unwrap();
    let options = SaveOptions::keep(&file);
    let snapshot = file.save_snapshot().unwrap();
    let error = snapshot
        .write(&path, &options, &mut |_, _| ControlFlow::Break(()))
        .unwrap_err();
    assert!(matches!(error, FileError::Cancelled), "{error}");
    assert_eq!(fs::read(&path).unwrap(), b"abc\n");
    assert_eq!(dir.names(), ["a.txt"], "no temporary file");
}

#[test]
fn the_scan_for_mixed_line_endings_can_be_stopped() {
    let dir = TempDir::new();
    let path = dir.write("a.txt", b"a\r\nb\nc\r\n");
    let file = open_file(&path, &OpenOptions::default()).unwrap();
    let snapshot = file.save_snapshot().unwrap();
    assert!(snapshot.has_mixed_line_endings(&mut no_progress).unwrap());
    let error = snapshot
        .has_mixed_line_endings(&mut |_, _| ControlFlow::Break(()))
        .unwrap_err();
    assert!(matches!(error, FileError::Cancelled), "{error}");
}

// ---- speed ----

/// Run with `cargo test -p matsu-core --release -- --ignored --nocapture file::tests::large`.
#[test]
#[ignore = "slow in debug builds; run with --release --ignored --nocapture to see the numbers"]
fn large_file_open_and_save_times() {
    // `MATSU_SAVE_MIB` sets the size (500 by default); 100 is the size of the ledger's question
    // whether a save keeps the window waiting.
    let mib = std::env::var("MATSU_SAVE_MIB")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(500);
    for (encoding, line) in [
        (
            Encoding::Utf8,
            "The quick brown fox \u{65e5}\u{672c}\u{8a9e} jumps over the lazy dog\r\n",
        ),
        (
            Encoding::ShiftJis,
            "The quick brown fox \u{65e5}\u{672c}\u{8a9e} jumps over the lazy dog\r\n",
        ),
    ] {
        let dir = TempDir::new();
        let unit = encode(encoding, line);
        let count = (mib * 1024 * 1024) / unit.len();
        let mut bytes = Vec::with_capacity(count * unit.len());
        for _ in 0..count {
            bytes.extend_from_slice(&unit);
        }
        let path = dir.write("big.txt", &bytes);
        let size_mib = bytes.len() / (1024 * 1024);
        drop(bytes);

        let t = Instant::now();
        let mut file = open_file(&path, &OpenOptions::default()).unwrap();
        println!(
            "{encoding:?} {size_mib} MiB: open {:?}, {} lines",
            t.elapsed(),
            file.document.line_count()
        );
        assert_eq!(file.encoding, encoding);

        let t = Instant::now();
        let options = SaveOptions::keep(&file);
        file.check_save(&options, &mut no_progress).unwrap();
        println!("{encoding:?}: check before saving {:?}", t.elapsed());

        let t = Instant::now();
        file.save(&options, &mut no_progress).unwrap();
        println!("{encoding:?}: unedited save {:?}", t.elapsed());

        file.document.insert(Pos::new(1000, 0), "edit").unwrap();
        let t = Instant::now();
        file.save(&options, &mut no_progress).unwrap();
        println!("{encoding:?}: edited save {:?}", t.elapsed());

        let t = Instant::now();
        let mut options = SaveOptions::keep(&file);
        options.eol = Some(Eol::Lf);
        file.save(&options, &mut no_progress).unwrap();
        println!(
            "{encoding:?}: save with line ending conversion {:?}",
            t.elapsed()
        );
    }
}

#[test]
fn the_check_can_be_cancelled_too() {
    let mut file = TextFile::new_untitled(Encoding::Utf8, false, Eol::Lf);
    file.document.insert(Pos::new(0, 0), "added text").unwrap();
    let keep = SaveOptions::keep(&file);
    let err = file
        .check_save(&keep, &mut |_, _| ControlFlow::Break(()))
        .unwrap_err();
    assert!(matches!(err, FileError::Cancelled));
}
