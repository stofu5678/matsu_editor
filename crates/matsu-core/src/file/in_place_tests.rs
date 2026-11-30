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
fn write_bytes_replaces_a_file_with_links_and_the_other_name_keeps_the_old_content() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\n");
    write_bytes(&a, b"short", Preserve::default()).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"short");
    assert_eq!(fs::read(&b).unwrap(), b"alpha\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_stream_replaces_a_file_with_links_and_says_the_other_names_keep_the_old_content() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\nbeta\n");
    let mut stream = StreamWrite::create(&a, 100, None).unwrap();
    assert!(stream.other_names_keep_old());
    stream.write_all(b"new content\n").unwrap();
    stream.commit(&mut || false).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"new content\n");
    assert_eq!(fs::read(&b).unwrap(), b"alpha\nbeta\n", "the other name");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_stream_for_a_file_with_one_name_says_nothing_about_other_names() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.txt");
    fs::write(&a, "alpha\n").unwrap();
    let stream = StreamWrite::create(&a, 100, None).unwrap();
    assert!(!stream.other_names_keep_old());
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

// ---- a file read by ranges ----

fn ranged_options() -> OpenOptions {
    OpenOptions {
        huge_file_len: Some(10),
        huge_scan: ScanOptions {
            block_size: 16,
            window_blocks: 2,
            ..ScanOptions::default()
        },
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

#[test]
fn a_huge_file_with_links_is_replaced_and_the_other_name_keeps_the_old_content() {
    let text = ranged_text();
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), &text);
    let mut file = open_ranged_done(&a);
    file.document
        .insert(Pos::new(0, 0), &"X".repeat(300))
        .unwrap();
    let options = SaveOptions::keep(&file);
    let report = file.save(&options, &mut no_progress).unwrap();
    assert!(report.other_names_keep_old);
    assert!(report.rebased, "the replace path, as for every huge file");
    assert!(fs::read(&a).unwrap().starts_with(&[b'X'; 300]));
    assert_eq!(fs::read(&b).unwrap(), text.as_bytes());
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[test]
fn a_huge_file_with_one_name_gives_no_notice() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.txt");
    fs::write(&a, ranged_text()).unwrap();
    let mut file = open_ranged_done(&a);
    file.document.insert(Pos::new(0, 0), "X").unwrap();
    let options = SaveOptions::keep(&file);
    assert!(
        !file
            .save(&options, &mut no_progress)
            .unwrap()
            .other_names_keep_old
    );
}

#[test]
fn a_document_read_whole_gives_no_notice_when_it_is_written_into_a_file_with_links() {
    let dir = tempfile::tempdir().unwrap();
    let (a, _b) = linked(dir.path(), "alpha\n");
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    let report = file.save(&options, &mut no_progress).unwrap();
    assert!(
        !report.other_names_keep_old,
        "every name has the new content"
    );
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
fn a_stream_in_a_read_only_folder_is_refused() {
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", "alpha\nbeta\n") else {
        return;
    };
    let error = StreamWrite::create(&path, 100, None).unwrap_err();
    assert!(matches!(error, FileError::NeedsTempFile), "{error}");
    assert_eq!(fs::read(&path).unwrap(), b"alpha\nbeta\n");
    assert_eq!(names(folder.dir.path()), ["a.txt"]);
}

#[cfg(unix)]
#[test]
fn a_huge_file_in_a_read_only_folder_is_refused_and_left_as_it_is() {
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", &ranged_text()) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut file = open_ranged_done(&path);
    file.document.insert(Pos::new(0, 0), "X").unwrap();
    let options = SaveOptions::keep(&file);
    let error = probe::with_scratch_dir(scratch.path().to_path_buf(), || {
        file.save(&options, &mut no_progress).unwrap_err()
    });
    assert!(matches!(error, FileError::NeedsTempFile), "{error}");
    assert_eq!(fs::read(&path).unwrap(), ranged_text().as_bytes());
    assert_eq!(names(folder.dir.path()), ["a.txt"]);
    assert!(names(scratch.path()).is_empty(), "no copy was made");
}

#[cfg(unix)]
#[test]
fn write_bytes_in_a_read_only_folder_is_refused_and_leaves_no_copy() {
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", "alpha\n") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let error = probe::with_scratch_dir(scratch.path().to_path_buf(), || {
        write_bytes(&path, b"beta\n", Preserve::default()).unwrap_err()
    });
    assert!(matches!(error, FileError::NeedsTempFile), "{error}");
    assert_eq!(fs::read(&path).unwrap(), b"alpha\n");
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

// ---- the free space ----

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

// ---- a save that never writes into the file (Grep 置換) ----

#[test]
fn a_replacing_save_replaces_a_file_with_links_and_the_other_name_keeps_the_old_content() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\nbeta\n");
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    let report = file
        .save_as_replacing(&a, &options, &mut no_progress)
        .unwrap();
    assert!(report.other_names_keep_old);
    assert_eq!(fs::read(&a).unwrap(), b"Xalpha\nbeta\n");
    assert_eq!(fs::read(&b).unwrap(), b"alpha\nbeta\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[cfg(unix)]
#[test]
fn a_replacing_save_in_a_read_only_folder_is_refused_and_leaves_no_copy() {
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", "alpha\n") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut file = edited(&path);
    let options = SaveOptions::keep(&file);
    let error = probe::with_scratch_dir(scratch.path().to_path_buf(), || {
        file.save_as_replacing(&path, &options, &mut no_progress)
            .unwrap_err()
    });
    assert!(matches!(error, FileError::NeedsTempFile), "{error}");
    assert_eq!(fs::read(&path).unwrap(), b"alpha\n");
    assert_eq!(names(folder.dir.path()), ["a.txt"]);
    assert!(names(scratch.path()).is_empty());
}

// ---- the permissions after a write into the file (Unix) ----

/// A file with the setuid and setgid bits (and two names), if this system lets the test set
/// them; `None` otherwise.
#[cfg(unix)]
fn special_mode_file(dir: &Path, text: &str) -> Option<(PathBuf, PathBuf)> {
    use std::os::unix::fs::PermissionsExt;
    let (a, b) = linked(dir, text);
    fs::set_permissions(&a, fs::Permissions::from_mode(0o6755)).ok()?;
    let mode = fs::metadata(&a).ok()?.permissions().mode() & 0o7777;
    (mode == 0o6755).then_some((a, b))
}

#[cfg(unix)]
#[test]
fn the_setuid_and_setgid_bits_are_set_again_after_a_write_into_the_file() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let Some((a, _b)) = special_mode_file(dir.path(), "alpha\n") else {
        return;
    };
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    file.save(&options, &mut no_progress).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"Xalpha\n");
    let mode = fs::metadata(&a).unwrap().permissions().mode() & 0o7777;
    assert_eq!(mode, 0o6755, "{mode:o}");
}

#[cfg(unix)]
#[test]
fn the_setuid_and_setgid_bits_are_set_again_after_a_put_back() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let text = big_text();
    let Some((a, _b)) = special_mode_file(dir.path(), &text) else {
        return;
    };
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    let error = probe::with_write_failure(1024 * 1024 + 1, || {
        file.save(&options, &mut no_progress).unwrap_err()
    });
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
    let mode = fs::metadata(&a).unwrap().permissions().mode() & 0o7777;
    assert_eq!(mode, 0o6755, "{mode:o}");
}

#[test]
fn a_copy_saved_to_a_file_with_links_replaces_it_and_the_other_name_is_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\nbeta\n");
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    // `F_PUTFILE` of the whole document: the path can be any file.
    let report = file.save_copy(&a, &options, &mut no_progress).unwrap();
    assert!(report.other_names_keep_old);
    assert_eq!(fs::read(&a).unwrap(), b"Xalpha\nbeta\n");
    assert_eq!(fs::read(&b).unwrap(), b"alpha\nbeta\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}

#[cfg(unix)]
#[test]
fn a_copy_saved_in_a_read_only_folder_is_refused() {
    let Some((folder, path)) = ReadOnlyFolder::new("a.txt", "alpha\n") else {
        return;
    };
    let mut file = edited(&path);
    let options = SaveOptions::keep(&file);
    let error = file
        .save_copy(&path, &options, &mut no_progress)
        .unwrap_err();
    assert!(matches!(error, FileError::NeedsTempFile), "{error}");
    assert_eq!(fs::read(&path).unwrap(), b"alpha\n");
    assert_eq!(names(folder.dir.path()), ["a.txt"]);
}

#[cfg(unix)]
#[test]
fn a_mode_that_cannot_be_set_again_does_not_decide_whether_the_save_worked() {
    // A user can write a file that someone else owns but cannot change its mode: the seam makes
    // the setting of the mode fail.
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\n");
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    probe::with_chmod_failure(|| file.save(&options, &mut no_progress).unwrap());
    assert_eq!(fs::read(&b).unwrap(), b"Xalpha\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"], "no copy is kept");

    // And a put back that works is a put back that worked.
    let text = big_text();
    let (c, d) = (dir.path().join("c.txt"), dir.path().join("d.txt"));
    fs::write(&c, &text).unwrap();
    fs::hard_link(&c, &d).unwrap();
    let mut file = edited(&c);
    let options = SaveOptions::keep(&file);
    let error = probe::with_chmod_failure(|| {
        probe::with_write_failure(1024 * 1024 + 1, || {
            file.save(&options, &mut no_progress).unwrap_err()
        })
    });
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
    assert_eq!(fs::read(&d).unwrap(), text.as_bytes());
    assert_eq!(
        names(dir.path()),
        ["a.txt", "b.txt", "c.txt", "d.txt"],
        "no copy is kept"
    );
}

// ---- a file that another program replaced while the copy was made (Unix: a rename over it) ----

#[cfg(unix)]
#[test]
fn a_file_replaced_by_a_rename_before_the_write_is_not_written_into() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\n");
    let replacement = dir.path().join("new.txt");
    fs::write(&replacement, "omega\n").unwrap();
    let mut file = edited(&a);
    // No `unchanged_since`, as in the editor's save: the length is the same, so only the identity
    // of the file tells.
    let options = SaveOptions::keep(&file);
    let target = a.clone();
    let error = probe::with_before_write(
        move || fs::rename(&replacement, &target).unwrap(),
        || file.save(&options, &mut no_progress).unwrap_err(),
    );
    assert!(matches!(error, FileError::Changed), "{error}");
    // The new file at the name, and the detached file (the other name), as they were.
    assert_eq!(fs::read(&a).unwrap(), b"omega\n");
    assert_eq!(fs::read(&b).unwrap(), b"alpha\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"], "no copy is left");
}

#[test]
fn the_normal_case_still_saves_in_place_after_the_look() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = linked(dir.path(), "alpha\n");
    let mut file = edited(&a);
    let options = SaveOptions::keep(&file);
    // A hook that does nothing to the file.
    probe::with_before_write(|| {}, || file.save(&options, &mut no_progress).unwrap());
    assert_eq!(fs::read(&b).unwrap(), b"Xalpha\n");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt"]);
}
