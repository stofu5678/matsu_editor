//! Tests of the write into the file itself (`in_place.rs`, ADR-0005 addendum of 2026-11-29).
//!
//! Which of them touch paths: all of them use real files in a private temporary folder. The ones
//! that need a folder that does not take new files (`a_read_only_folder_...`, `a_stream_...in_a_read_only_folder`)
//! set the permissions of a folder and run on Unix only (there it takes an ACL, which the
//! Sandbox steps of the PR cover). The rest use `std::fs::hard_link` and run everywhere.

use std::fs;
use std::io::Write;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use super::in_place::{self, probe};
use super::*;
use crate::buffer::Pos;

/// The names of the files in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// A file of about 3 MiB (three reads of the save), with lines of both kinds of ending.
fn big_text() -> String {
    "alpha\r\nbeta あ\r\ngamma\r\n".repeat(3 * 1024 * 1024 / 22)
}

/// A file with `link` as a second name.
fn linked(dir: &Path, text: &str) -> (PathBuf, PathBuf) {
    let a = dir.join("a.txt");
    fs::write(&a, text).unwrap();
    let b = dir.join("b.txt");
    fs::hard_link(&a, &b).unwrap();
    (a, b)
}

fn edited(path: &Path) -> TextFile {
    let mut file = open_file(path, &OpenOptions::default()).unwrap();
    file.document.insert(Pos::new(0, 0), "X").unwrap();
    file
}

#[test]
fn a_file_with_hard_links_is_written_in_place_and_every_name_shows_the_new_content() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\nbeta\n");
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"Xalpha\nbeta\n");
    assert_eq!(fs::read(&b).unwrap(), b"Xalpha\nbeta\n");
    // The copy is gone, and nothing else is left in the folder.
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_shorter_new_content_cuts_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\nbeta\ngamma\n");
    let mut file = open_file(&a, &OpenOptions::default()).unwrap();
    file.document
        .delete(Pos::new(0, 0), Pos::new(2, 0))
        .unwrap();
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"gamma\n");
    assert_eq!(fs::read(&b).unwrap(), b"gamma\n");
}

#[cfg(unix)]
#[test]
fn a_file_with_one_name_is_still_replaced() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.txt");
    fs::write(&a, "alpha\n").unwrap();
    let before = fs::metadata(&a).unwrap().ino();
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"Xalpha\n");
    assert_ne!(
        fs::metadata(&a).unwrap().ino(),
        before,
        "a plain file takes the way of ADR-0005: a new file that replaces it"
    );
}

#[test]
fn the_two_ways_write_the_same_bytes() {
    // The same edits, in a file with one name and in a file with two, in every encoding that
    // copies the original and in one that converts everything.
    for (encoding, eol) in [
        (None, None),
        (Some(Encoding::ShiftJis), None),
        (None, Some(Eol::Lf)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let text = big_text();
        let plain = dir.path().join("plain.txt");
        fs::write(&plain, &text).unwrap();
        let (a, _b) = linked(dir.path(), &text);
        let mut outputs = Vec::new();
        for path in [&plain, &a] {
            let mut file = edited(path);
            file.document.insert(Pos::new(10, 3), "あい").unwrap();
            let mut options = SaveOptions::keep(&file);
            if let Some(encoding) = encoding {
                options = SaveOptions::for_encoding(encoding);
            }
            options.eol = eol;
            file.save(&options, &mut no_progress).unwrap();
            outputs.push(fs::read(path).unwrap());
        }
        assert_eq!(outputs[0], outputs[1], "{encoding:?} {eol:?}");
    }
}

#[test]
fn a_write_that_fails_in_the_middle_puts_the_old_content_back() {
    let dir = tempfile::tempdir().unwrap();
    let text = big_text();
    let (a, b) = linked(dir.path(), &text);
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    // The first megabyte goes in, then the disk "is full".
    let error = probe::with_write_failure(1024 * 1024 + 1, || {
        file.save(&options, &mut no_progress).unwrap_err()
    });
    assert!(
        matches!(
            &error,
            FileError::InPlace {
                restore: Restore::Done,
                ..
            }
        ),
        "{error}"
    );
    assert!(error.to_string().contains("put back"), "{error}");
    assert_eq!(fs::read(&a).unwrap(), text.as_bytes());
    assert_eq!(fs::read(&b).unwrap(), text.as_bytes());
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"], "no copy is left");
    // The document did not change: it can be saved again.
    file.save(&options, &mut no_progress).unwrap();
    assert!(fs::read(&a).unwrap().starts_with(b"Xalpha"));
}

#[test]
fn a_stop_in_the_middle_puts_the_old_content_back() {
    let dir = tempfile::tempdir().unwrap();
    let text = big_text();
    let (a, b) = linked(dir.path(), &text);
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    // Stop two megabytes into the write. The copy reports `(done, done)`, the write `(done,
    // total)` with a total that is more.
    let error = file
        .save(&options, &mut |done, total| {
            if done >= 2 * 1024 * 1024 && total > done {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap_err();
    assert!(matches!(error, FileError::Cancelled), "{error}");
    assert_eq!(fs::read(&a).unwrap(), text.as_bytes());
    assert_eq!(fs::read(&b).unwrap(), text.as_bytes());
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_stop_while_the_copy_is_made_leaves_the_file_alone() {
    let dir = tempfile::tempdir().unwrap();
    let text = big_text();
    let (a, _b) = linked(dir.path(), &text);
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    let error = file
        .save(&options, &mut |_, _| ControlFlow::Break(()))
        .unwrap_err();
    assert!(matches!(error, FileError::Cancelled), "{error}");
    assert_eq!(fs::read(&a).unwrap(), text.as_bytes());
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn when_the_copy_cannot_be_written_back_it_is_kept_and_its_path_told() {
    let dir = tempfile::tempdir().unwrap();
    let text = big_text();
    let (a, _b) = linked(dir.path(), &text);
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    let error = probe::with_restore_failure(|| {
        probe::with_write_failure(1024 * 1024 + 1, || {
            file.save(&options, &mut no_progress).unwrap_err()
        })
    });
    let FileError::InPlace {
        restore: Restore::Failed { copy, .. },
        ..
    } = &error
    else {
        panic!("{error}");
    };
    assert_eq!(fs::read(copy).unwrap(), text.as_bytes(), "the old content");
    assert!(error.to_string().contains(&copy.display().to_string()));
    assert_eq!(names(dir.path()).len(), 3, "the copy is in the folder");
}

#[test]
fn a_file_that_changed_since_it_was_read_is_not_written_into() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\n");
    let mut file = edited(&a);
    let stamp = FileStamp::of(&a).unwrap();
    fs::write(&a, "someone else wrote this\n").unwrap();
    let mut options = SaveOptions::keep(&file);
    options.unchanged_since = Some(stamp);
    let error = file.save(&options, &mut no_progress).unwrap_err();
    assert!(matches!(error, FileError::Changed), "{error}");
    assert_eq!(fs::read(&b).unwrap(), b"someone else wrote this\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_copy_that_does_not_fit_refuses_the_save() {
    let dir = tempfile::tempdir().unwrap();
    let text = big_text();
    let (a, b) = linked(dir.path(), &text);
    let mut file = edited(&a);
    let mut options = SaveOptions::keep(&file);
    options.free_space = Some(FreeSpaceProbe(|_| Ok(1000)));
    let error = file.save(&options, &mut no_progress).unwrap_err();
    assert!(matches!(error, FileError::NoSpace { .. }), "{error}");
    assert_eq!(fs::read(&a).unwrap(), text.as_bytes());
    assert_eq!(fs::read(&b).unwrap(), text.as_bytes());
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn write_bytes_writes_into_a_file_with_links_and_puts_it_back_on_failure() {
    let dir = tempfile::tempdir().unwrap();
    let text = big_text();
    let (a, b) = linked(dir.path(), &text);
    let new = vec![b'z'; 3 * 1024 * 1024];
    let error = probe::with_write_failure(10, || {
        write_bytes(&a, &new, Preserve::default()).unwrap_err()
    });
    assert!(matches!(error, FileError::InPlace { .. }), "{error}");
    assert_eq!(fs::read(&b).unwrap(), text.as_bytes());
    write_bytes(&a, b"short", Preserve::default()).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"short");
    assert_eq!(fs::read(&b).unwrap(), b"short");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_stream_is_written_into_a_file_with_links_when_it_is_committed() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\nbeta\n");
    let mut stream = StreamWrite::create(&a, 100, None).unwrap();
    stream.write_all(b"new ").unwrap();
    stream.write_all(b"content\n").unwrap();
    // The target is not touched before the commit.
    assert_eq!(fs::read(&b).unwrap(), b"alpha\nbeta\n");
    stream.commit(&mut || false).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"new content\n");
    assert_eq!(fs::read(&b).unwrap(), b"new content\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_stopped_stream_leaves_a_file_with_links_alone() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\nbeta\n");
    let mut stream = StreamWrite::create(&a, 100, None).unwrap();
    stream.write_all(b"new content\n").unwrap();
    let error = stream.commit(&mut || true).unwrap_err();
    assert!(matches!(error, FileError::Cancelled), "{error}");
    assert_eq!(fs::read(&a).unwrap(), b"alpha\nbeta\n");
    assert_eq!(fs::read(&b).unwrap(), b"alpha\nbeta\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_stream_that_fails_while_it_is_put_in_place_puts_the_old_content_back() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\nbeta\n");
    let mut stream = StreamWrite::create(&a, 100, None).unwrap();
    stream.write_all(b"new content\n").unwrap();
    let error = probe::with_write_failure(3, || stream.commit(&mut || false).unwrap_err());
    assert!(
        matches!(
            error,
            FileError::InPlace {
                restore: Restore::Done,
                ..
            }
        ),
        "{error}"
    );
    assert_eq!(fs::read(&a).unwrap(), b"alpha\nbeta\n");
    assert_eq!(fs::read(&b).unwrap(), b"alpha\nbeta\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

// ---- a file read by ranges ----

fn ranged_options() -> OpenOptions {
    OpenOptions {
        huge_file_len: Some(10),
        huge_scan: ScanOptions {
            block_size: 16,
            window_blocks: 2,
            ..ScanOptions::default()
        },
        // A cache of one small block: nearly every read goes to the file (or to the copy).
        huge_blocks: Some(HugeBlocks {
            block_size: 16,
            cache_blocks: 1,
        }),
        ..OpenOptions::default()
    }
}

fn open_ranged_done(path: &Path) -> TextFile {
    let mut file = open_file(path, &ranged_options()).unwrap();
    if let Some(scan) = file.take_scan() {
        file.document = scan.finish().unwrap();
    }
    assert!(file.is_ranged() && !file.document.is_read_only());
    file
}

fn ranged_text() -> String {
    "alpha\r\nbeta あ\r\ngamma\r\n".repeat(40)
}

fn lines(doc: &crate::buffer::Document) -> Vec<String> {
    doc.lines(0..doc.line_count())
        .map(|l| l.unwrap().text)
        .collect()
}

#[test]
fn a_document_of_a_huge_file_reads_the_unedited_ranges_from_the_copy() {
    let text = ranged_text();
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, &text).unwrap();
    let (a, b) = linked(dir.path(), &text);
    let mut outputs = Vec::new();
    let mut old_documents = Vec::new();
    for path in [&plain, &a] {
        let mut file = open_ranged_done(path);
        old_documents.push(file.document.clone());
        // An insertion at the start moves everything after it ahead of where it was: written over
        // the file as it goes, the ranges that are not read yet would be gone.
        file.document
            .insert(Pos::new(0, 0), &"X".repeat(300))
            .unwrap();
        file.document.insert(Pos::new(30, 2), "mid").unwrap();
        let edited = file.document.clone();
        let options = SaveOptions::keep(&file);
        let report = file.save(&options, &mut no_progress).unwrap();
        // A replace gives the document the new file; a write into the file does not (no source
        // reads the target after it).
        assert_eq!(report.rebased, path == &plain);
        assert!(!report.reloaded);
        outputs.push(fs::read(path).unwrap());
        // The document has the lines of the edited one, read from the new file or from the copy.
        assert_eq!(lines(&file.document), lines(&edited));
    }
    assert_eq!(outputs[0], outputs[1]);
    assert_eq!(fs::read(&b).unwrap(), outputs[1]);
    assert!(outputs[1].starts_with(&[b'X'; 300]));
    // The document before the save goes on reading the old text, from the copy that is
    // unlinked (the file it read has the new content).
    let expected: Vec<String> = text
        .split_inclusive("\r\n")
        .map(|l| l.trim_end().to_owned())
        .collect();
    assert_eq!(&lines(&old_documents[1])[..expected.len()], &expected[..]);
    assert_eq!(names(dir.path()), ["a.txt", "b.txt", "plain.txt"]);
}

#[test]
fn a_huge_file_whose_write_fails_goes_on_reading_and_is_put_back() {
    let text = ranged_text();
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), &text);
    let mut file = open_ranged_done(&a);
    file.document
        .insert(Pos::new(0, 0), &"X".repeat(300))
        .unwrap();
    let options = SaveOptions::keep(&file);
    let error =
        probe::with_write_failure(500, || file.save(&options, &mut no_progress).unwrap_err());
    assert!(
        matches!(
            error,
            FileError::InPlace {
                restore: Restore::Done,
                ..
            }
        ),
        "{error}"
    );
    assert_eq!(fs::read(&a).unwrap(), text.as_bytes());
    assert_eq!(fs::read(&b).unwrap(), text.as_bytes());
    // The document still reads its (diverted) source: a second save works.
    file.save(&options, &mut no_progress).unwrap();
    assert!(fs::read(&b).unwrap().starts_with(&[b'X'; 300]));
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

// ---- a folder that does not take new files (Unix) ----

/// A read-only folder with a writable file in it. Gives the permissions back when dropped.
#[cfg(unix)]
struct ReadOnlyFolder {
    dir: tempfile::TempDir,
}

#[cfg(unix)]
impl ReadOnlyFolder {
    /// `None` when the folder takes new files all the same (root).
    fn new(name: &str, text: &str) -> Option<(Self, PathBuf)> {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        fs::write(&path, text).unwrap();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();
        let this = Self { dir };
        let probe = this.dir.path().join("probe");
        if fs::write(&probe, "").is_ok() {
            fs::remove_file(&probe).unwrap();
            return None;
        }
        Some((this, path))
    }
}

#[cfg(unix)]
impl Drop for ReadOnlyFolder {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(self.dir.path(), fs::Permissions::from_mode(0o755));
    }
}

#[cfg(unix)]
#[test]
fn a_writable_file_in_a_read_only_folder_is_saved_and_the_copy_goes_to_the_scratch_folder() {
    use std::os::unix::fs::MetadataExt;
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", "alpha\nbeta\n") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let before = fs::metadata(&path).unwrap().ino();
    let mut file = edited(&path);
    let options = SaveOptions::keep(&file);
    probe::with_scratch_dir(scratch.path().to_path_buf(), || {
        file.save(&options, &mut no_progress).unwrap();
    });
    assert_eq!(fs::read(&path).unwrap(), b"Xalpha\nbeta\n");
    assert_eq!(fs::metadata(&path).unwrap().ino(), before, "the same file");
    assert_eq!(names(folder.dir.path()), ["a.txt"]);
    assert!(names(scratch.path()).is_empty(), "the copy is removed");
}

#[cfg(unix)]
#[test]
fn a_failed_write_in_a_read_only_folder_is_put_back_from_the_scratch_folder() {
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", &big_text()) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut file = edited(&path);
    let options = SaveOptions::keep(&file);
    let error = probe::with_scratch_dir(scratch.path().to_path_buf(), || {
        probe::with_write_failure(1024 * 1024 + 1, || {
            file.save(&options, &mut no_progress).unwrap_err()
        })
    });
    assert!(matches!(error, FileError::InPlace { .. }), "{error}");
    assert_eq!(fs::read(&path).unwrap(), big_text().as_bytes());
    assert_eq!(names(folder.dir.path()), ["a.txt"]);
    assert!(names(scratch.path()).is_empty());
}

#[cfg(unix)]
#[test]
fn the_copy_of_a_read_only_folder_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let Some((_folder, path)) = ReadOnlyFolder::new("a.txt", &big_text()) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut file = edited(&path);
    let options = SaveOptions::keep(&file);
    // The restore fails, so the copy stays and can be looked at.
    let error = probe::with_scratch_dir(scratch.path().to_path_buf(), || {
        probe::with_restore_failure(|| {
            probe::with_write_failure(1024 * 1024 + 1, || {
                file.save(&options, &mut no_progress).unwrap_err()
            })
        })
    });
    let FileError::InPlace {
        restore: Restore::Failed { copy, .. },
        ..
    } = &error
    else {
        panic!("{error}");
    };
    assert!(copy.starts_with(scratch.path()));
    assert_eq!(
        fs::metadata(copy).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[cfg(unix)]
#[test]
fn a_stream_in_a_read_only_folder_waits_in_the_scratch_folder_and_is_written_at_the_commit() {
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", "alpha\nbeta\n") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    probe::with_scratch_dir(scratch.path().to_path_buf(), || {
        let mut stream = StreamWrite::create(&path, 100, None).unwrap();
        stream.write_all(b"new content\n").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"alpha\nbeta\n");
        assert_eq!(names(scratch.path()).len(), 1, "the new content waits");
        stream.commit(&mut || false).unwrap();
    });
    assert_eq!(fs::read(&path).unwrap(), b"new content\n");
    assert_eq!(names(folder.dir.path()), ["a.txt"]);
    assert!(names(scratch.path()).is_empty());
}

#[cfg(unix)]
#[test]
fn write_bytes_writes_a_file_in_a_read_only_folder() {
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", "alpha\n") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    probe::with_scratch_dir(scratch.path().to_path_buf(), || {
        write_bytes(&path, b"beta\n", Preserve::default()).unwrap();
    });
    assert_eq!(fs::read(&path).unwrap(), b"beta\n");
    assert_eq!(names(folder.dir.path()), ["a.txt"]);
    assert!(names(scratch.path()).is_empty());
}

#[cfg(unix)]
#[test]
fn a_new_file_in_a_read_only_folder_is_still_an_error() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let path = dir.path().join("new.txt");
    let result = write_bytes(&path, b"x", Preserve::default());
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
    if path.exists() {
        return; // root
    }
    assert!(matches!(result, Err(FileError::Io(_))));
}

// ---- a document that is diverted once, and what later saves do to the file ----

/// The text of a file read by ranges whose original has an invalid byte: a save cannot make a new
/// generation of the document (`SaveReport::rebased` is false), so the document goes on reading
/// the offsets of the old file.
fn invalid_text() -> Vec<u8> {
    let mut bytes = ranged_text().into_bytes();
    bytes.splice(40..40, [0xFF]);
    bytes
}

fn open_invalid(path: &Path) -> TextFile {
    let options = OpenOptions {
        encoding: Some(Encoding::Utf8),
        ..ranged_options()
    };
    let mut file = open_file(path, &options).unwrap();
    if let Some(scan) = file.take_scan() {
        file.document = scan.finish().unwrap();
    }
    assert!(file.is_ranged());
    file
}

/// Two edits and two saves of a document read from `path`; the bytes after each save.
fn two_saves(path: &Path) -> (Vec<u8>, Vec<u8>) {
    let mut file = open_invalid(path);
    file.document
        .insert(Pos::new(0, 0), &"X".repeat(300))
        .unwrap();
    let options = SaveOptions::keep(&file);
    let report = file.save(&options, &mut no_progress).unwrap();
    assert!(!report.rebased, "this document gets no new generation");
    let first = fs::read(path).unwrap();
    let last = file.document.line_count() - 1;
    file.document.insert(Pos::new(last, 0), "tail").unwrap();
    file.document.insert(Pos::new(5, 1), "mid").unwrap();
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    (first, fs::read(path).unwrap())
}

#[test]
fn a_second_save_of_a_document_without_a_new_generation_reads_the_first_copy() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, invalid_text()).unwrap();
    let linked_a = dir.path().join("a.txt");
    fs::write(&linked_a, invalid_text()).unwrap();
    fs::hard_link(&linked_a, dir.path().join("b.txt")).unwrap();
    let replaced = two_saves(&plain);
    let in_place = two_saves(&linked_a);
    assert_eq!(replaced, in_place);
    assert_eq!(fs::read(dir.path().join("b.txt")).unwrap(), in_place.1);
    assert_eq!(names(dir.path()), ["a.txt", "b.txt", "plain.txt"]);
}

#[test]
fn a_retry_after_a_failed_put_back_reads_the_first_copy() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, invalid_text()).unwrap();
    let (a, _b) = linked(dir.path(), "");
    fs::write(&a, invalid_text()).unwrap();
    let mut outputs = Vec::new();
    for (path, fails) in [(&plain, false), (&a, true)] {
        let mut file = open_invalid(path);
        file.document
            .insert(Pos::new(0, 0), &"X".repeat(300))
            .unwrap();
        let options = SaveOptions::keep(&file);
        if fails {
            let error = probe::with_restore_failure(|| {
                probe::with_write_failure(100, || {
                    file.save(&options, &mut no_progress).unwrap_err()
                })
            });
            assert!(
                matches!(
                    error,
                    FileError::InPlace {
                        restore: Restore::Failed { .. },
                        ..
                    }
                ),
                "{error}"
            );
        }
        // The retry: the target is half written now, and the first copy is the good one.
        file.save(&options, &mut no_progress).unwrap();
        outputs.push(fs::read(path).unwrap());
    }
    assert_eq!(outputs[0], outputs[1]);
}

#[test]
fn two_copies_saved_to_its_own_file_with_links_are_the_same() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, ranged_text()).unwrap();
    let (a, b) = linked(dir.path(), &ranged_text());
    let mut outputs = Vec::new();
    for path in [&plain, &a] {
        let mut file = open_ranged_done(path);
        file.document
            .insert(Pos::new(0, 0), &"X".repeat(300))
            .unwrap();
        let options = SaveOptions::keep(&file);
        // `save_copy` leaves the document as it is: it reads the file that it overwrites.
        file.save_copy(path, &options, &mut no_progress).unwrap();
        let first = fs::read(path).unwrap();
        file.save_copy(path, &options, &mut no_progress).unwrap();
        assert_eq!(fs::read(path).unwrap(), first);
        outputs.push(first);
    }
    assert_eq!(outputs[0], outputs[1]);
    assert_eq!(fs::read(&b).unwrap(), outputs[1]);
}

#[test]
fn saving_after_an_undo_into_an_earlier_generation_reads_the_first_copy() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, ranged_text()).unwrap();
    let (a, _b) = linked(dir.path(), &ranged_text());
    let mut outputs = Vec::new();
    for path in [&plain, &a] {
        let mut file = open_ranged_done(path);
        let generation0 = file.document.clone();
        file.document
            .insert(Pos::new(0, 0), &"X".repeat(300))
            .unwrap();
        let options = SaveOptions::keep(&file);
        assert_eq!(
            file.save(&options, &mut no_progress).unwrap().rebased,
            path == &plain
        );
        // Back to the document of the old file, edited another way.
        file.document = generation0;
        file.document.insert(Pos::new(3, 0), "Y").unwrap();
        let options = SaveOptions::keep(&file);
        file.save(&options, &mut no_progress).unwrap();
        outputs.push(fs::read(path).unwrap());
    }
    assert_eq!(outputs[0], outputs[1]);
    assert_eq!(outputs[1].len(), ranged_text().len() + 1);
}

#[test]
fn a_document_that_reads_the_file_but_cannot_be_diverted_stops_the_save() {
    let dir = tempfile::tempdir().unwrap();
    let text = ranged_text();
    let (a, b) = linked(dir.path(), &text);
    let mut file = open_ranged_done(&a);
    file.document.insert(Pos::new(0, 0), "X").unwrap();
    // Another program writes the same number of bytes: only the time tells.
    let other = "z".repeat(text.len());
    fs::write(&a, &other).unwrap();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
    fs::OpenOptions::new()
        .write(true)
        .open(&a)
        .unwrap()
        .set_modified(later)
        .unwrap();
    let options = SaveOptions::keep(&file);
    let error = file.save(&options, &mut no_progress).unwrap_err();
    assert!(matches!(error, FileError::Changed), "{error}");
    assert_eq!(fs::read(&b).unwrap(), other.as_bytes(), "not written into");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"], "the copy is removed");
}

#[test]
fn the_free_space_of_one_volume_is_shared_by_its_folders() {
    let dir = tempfile::tempdir().unwrap();
    let (one, two) = (dir.path().join("one"), dir.path().join("two"));
    fs::create_dir(&one).unwrap();
    fs::create_dir(&two).unwrap();
    // 3 MB free: 1 MB and the margin for one folder passes, 2 MB and the margin does not.
    let probe = Some(FreeSpaceProbe(|_| Ok(3_000_000)));
    let uses: &[(&Path, u64)] = &[(&one, 1_000_000), (&two, 1_000_000)];
    let error = in_place::ensure_room(uses, probe).unwrap_err();
    assert!(matches!(error, FileError::NoSpace { .. }), "{error}");
    in_place::ensure_room(&uses[..1], probe).unwrap();
}

/// The lines of a document and of the file that a save wrote, after each step of a history that
/// is saved three times (the second and third after an undo and a redo).
fn history_run(path: &Path) -> Vec<(Vec<String>, Vec<u8>)> {
    let mut steps = Vec::new();
    let mut file = open_ranged_done(path);
    let generation0 = file.document.clone();
    file.document
        .insert(Pos::new(0, 0), &"X".repeat(300))
        .unwrap();
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    let generation1 = file.document.clone();
    steps.push((lines(&generation1), fs::read(path).unwrap()));
    // More edits on top, then undo into the document of the old file, edit and save there.
    file.document.insert(Pos::new(2, 0), "Z").unwrap();
    let generation2 = file.document.clone();
    file.document = generation0.clone();
    file.document.insert(Pos::new(3, 0), "Y").unwrap();
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    steps.push((lines(&file.document), fs::read(path).unwrap()));
    // Redo into the newer documents: every one reads what it has, and saves it.
    for document in [generation1, generation2] {
        file.document = document;
        steps.push((lines(&file.document), Vec::new()));
        let options = SaveOptions::keep(&file);
        file.save(&options, &mut no_progress).unwrap();
        steps.push((lines(&file.document), fs::read(path).unwrap()));
    }
    // And the first one again, after all the saves.
    steps.push((lines(&generation0), Vec::new()));
    steps
}

#[test]
fn the_history_of_documents_reads_the_right_text_after_saves_into_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, ranged_text()).unwrap();
    let (a, b) = linked(dir.path(), &ranged_text());
    let replaced = history_run(&plain);
    let in_place = history_run(&a);
    assert_eq!(replaced, in_place);
    assert_eq!(fs::read(&b).unwrap(), in_place[in_place.len() - 2].1);
    assert_eq!(names(dir.path()), ["a.txt", "b.txt", "plain.txt"]);
}

#[test]
fn a_document_that_may_read_the_file_is_not_written_into_when_its_identity_is_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let text = ranged_text();
    let (a, b) = linked(dir.path(), &text);
    let mut file = open_ranged_done(&a);
    file.document.insert(Pos::new(0, 0), "X").unwrap();
    let options = SaveOptions::keep(&file);
    let error =
        super::identity::probe::with_unknown(|| file.save(&options, &mut no_progress).unwrap_err());
    assert!(matches!(error, FileError::Io(_)), "{error}");
    assert_eq!(fs::read(&a).unwrap(), text.as_bytes());
    assert_eq!(fs::read(&b).unwrap(), text.as_bytes());
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}
