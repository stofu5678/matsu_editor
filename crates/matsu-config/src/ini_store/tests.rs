use std::time::SystemTime;

use super::*;

fn dir(name: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(&format!("matsu-ini-store-{name}-"))
        .tempdir()
        .unwrap()
}

/// Every entry of `folder`, by name: what a store may not create.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn set(section: &str, key: &str, value: &str) -> impl FnOnce(&mut Profile) -> io::Result<bool> {
    let (section, key, value) = (section.to_owned(), key.to_owned(), value.to_owned());
    move |profile| {
        profile
            .set(&section, &key, &value)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        Ok(true)
    }
}

fn modified(path: &Path) -> SystemTime {
    std::fs::metadata(path).unwrap().modified().unwrap()
}

#[test]
fn a_busy_error_is_tried_again_only_where_windows_makes_it() {
    let mut calls = 0;
    let result = retry(LOCK_TIMEOUT, || {
        calls += 1;
        if calls < 3 {
            Err(io::Error::from(io::ErrorKind::PermissionDenied))
        } else {
            Ok(calls)
        }
    });
    if cfg!(windows) {
        assert_eq!(result.unwrap(), 3);
    } else {
        // A real permission error is returned at once.
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(calls, 1);
    }
    assert!(is_busy(&io::Error::from_raw_os_error(32)) == cfg!(windows));
    assert!(!is_busy(&io::Error::from(io::ErrorKind::NotFound)));
}

#[test]
fn other_errors_are_not_retried() {
    let mut calls = 0;
    let result: io::Result<()> = retry(LOCK_TIMEOUT, || {
        calls += 1;
        Err(io::Error::from(io::ErrorKind::InvalidData))
    });
    assert!(result.is_err());
    assert_eq!(calls, 1);
}

#[test]
fn writing_on_saves_to_a_file_that_does_not_exist_yet() {
    let folder = dir("first-run");
    let path = folder.path().join("sub").join("matsu.ini");
    let store = IniStore::open(&path, Writing::On);
    assert_eq!(store.writing(), Writing::On);
    assert_eq!(
        store.read().unwrap_err().kind(),
        io::ErrorKind::NotFound,
        "a missing file is an error for the readers, as before"
    );
    store.update(set("Common", "a", "1")).unwrap();
    assert_eq!(Profile::load(&path).unwrap().get("Common", "a"), Some("1"));
    assert_eq!(store.read().unwrap().get("Common", "a"), Some("1"));
}

#[test]
fn writing_on_merges_the_sections_of_two_writers_and_keeps_no_copy() {
    let folder = dir("merge");
    let path = folder.path().join("matsu.ini");
    let store = IniStore::open(&path, Writing::On);
    let other = store.clone();
    store.update(set("A", "x", "1")).unwrap();
    // Another process writes the file behind the store's back: the next update starts from the file.
    std::fs::write(&path, "[A]\r\nx=1\r\n[B]\r\ny=2\r\n").unwrap();
    other.update(set("C", "z", "3")).unwrap();
    let now = store.read().unwrap();
    assert_eq!(now.get("A", "x"), Some("1"));
    assert_eq!(now.get("B", "y"), Some("2"));
    assert_eq!(now.get("C", "z"), Some("3"));
    assert!(!lock_path(&path).exists());
}

#[test]
fn writing_on_reads_the_file_again_and_does_not_change_on_false_or_error() {
    let folder = dir("on-false");
    let path = folder.path().join("matsu.ini");
    std::fs::write(&path, "[A]\r\nx=1\r\n").unwrap();
    let store = IniStore::open(&path, Writing::On);
    store
        .update(|p| {
            p.set("A", "x", "9").unwrap();
            Ok(false)
        })
        .unwrap();
    assert!(
        store
            .update(|p| {
                p.set("A", "x", "9").unwrap();
                Err(io::Error::other("no"))
            })
            .is_err()
    );
    assert_eq!(store.read().unwrap().get("A", "x"), Some("1"));
}

#[test]
fn a_failed_read_with_writing_on_is_an_error_and_the_file_is_not_touched() {
    let folder = dir("on-unreadable");
    let path = folder.path().join("matsu.ini");
    // A folder where the file should be: it cannot be read.
    std::fs::create_dir(&path).unwrap();
    let store = IniStore::open(&path, Writing::On);
    assert!(store.read().is_err());
    assert!(store.update(set("A", "x", "1")).is_err());
    assert!(path.is_dir());
    assert!(!lock_path(&path).exists());
}

#[test]
fn writing_off_starts_from_the_file_and_changes_only_the_copy() {
    let folder = dir("off");
    let path = folder.path().join("matsu.ini");
    let bytes = "[A]\r\nx=1\r\n";
    std::fs::write(&path, bytes).unwrap();
    let before = modified(&path);
    let store = IniStore::open(&path, Writing::Off);
    assert_eq!(store.writing(), Writing::Off);
    assert_eq!(store.read().unwrap().get("A", "x"), Some("1"));
    store.update(set("A", "x", "2")).unwrap();
    store.update(set("B", "y", "3")).unwrap();
    let now = store.read().unwrap();
    assert_eq!(now.get("A", "x"), Some("2"));
    assert_eq!(now.get("B", "y"), Some("3"));
    assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
    assert_eq!(modified(&path), before);
    assert_eq!(names(folder.path()), ["matsu.ini"]);
}

#[test]
fn writing_off_with_no_file_makes_none_and_keeps_the_session() {
    let folder = dir("off-missing");
    let path = folder.path().join("matsu.ini");
    let store = IniStore::open(&path, Writing::Off);
    assert!(store.read().unwrap().section_names().next().is_none());
    store.update(set("A", "x", "1")).unwrap();
    assert_eq!(store.read().unwrap().get("A", "x"), Some("1"));
    assert!(names(folder.path()).is_empty());
}

#[test]
fn writing_off_drops_a_change_that_says_false_or_fails() {
    let folder = dir("off-discard");
    let path = folder.path().join("matsu.ini");
    let store = IniStore::open(&path, Writing::Off);
    store.update(set("A", "x", "1")).unwrap();
    // A change that edited the copy and then gave up (callers turn their failures into `false`).
    store
        .update(|p| {
            p.set("A", "x", "2").unwrap();
            p.remove_section("A");
            Ok(false)
        })
        .unwrap();
    assert_eq!(store.read().unwrap().get("A", "x"), Some("1"));
    let err = store.update(|p| {
        p.set("A", "x", "3").unwrap();
        Err(io::Error::other("no"))
    });
    assert!(err.is_err());
    assert_eq!(store.read().unwrap().get("A", "x"), Some("1"));
}

#[test]
fn writing_off_keeps_the_copy_when_a_change_panics() {
    let folder = dir("off-poison");
    let store = IniStore::open(folder.path().join("matsu.ini"), Writing::Off);
    store.update(set("A", "x", "1")).unwrap();
    let panicking = store.clone();
    let result = std::thread::spawn(move || {
        let _ = panicking.update(|p| {
            p.set("A", "x", "2").unwrap();
            panic!("a change that panics");
        });
    })
    .join();
    assert!(result.is_err());
    // The mutex is poisoned, and is used as it is: the copy is the one before the change.
    assert_eq!(store.read().unwrap().get("A", "x"), Some("1"));
    store.update(set("B", "y", "1")).unwrap();
    assert_eq!(store.read().unwrap().get("B", "y"), Some("1"));
}

#[test]
fn writing_off_keeps_the_changes_of_threads_that_write_different_sections() {
    let folder = dir("off-threads");
    let store = IniStore::open(folder.path().join("matsu.ini"), Writing::Off);
    let threads: Vec<_> = ["A", "B", "C", "D"]
        .into_iter()
        .map(|section| {
            let store = store.clone();
            std::thread::spawn(move || {
                for n in 0..50 {
                    store.update(set(section, &format!("k{n}"), "v")).unwrap();
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let now = store.read().unwrap();
    for section in ["A", "B", "C", "D"] {
        assert_eq!(now.entries(section).count(), 50, "{section}");
    }
    assert!(names(folder.path()).is_empty());
}

fn ini_with(folder: &Path, text: &[u8]) -> PathBuf {
    let path = folder.join("matsu.ini");
    std::fs::write(&path, text).unwrap();
    path
}

/// `bIniReadOnly` as Sakura reads it (`TryParse<bool>`, `CDataProfile.h`): the number at the start of
/// the value, true when it is not zero; anything else leaves the default, false.
#[test]
fn the_key_is_read_as_sakura_reads_a_bool() {
    for (value, expected) in [
        ("1", true),
        ("2", true),
        ("-1", true),
        ("+1", true),
        (" 1", true),
        ("1abc", true),
        ("99999999999", true),
        ("0", false),
        ("-0", false),
        ("00", false),
        ("0x1", false),
        ("", false),
        ("abc", false),
        ("true", false),
        ("yes", false),
    ] {
        let mut profile = Profile::new();
        profile.set("Other", "bIniReadOnly", value).unwrap();
        assert_eq!(ini_read_only(&profile), expected, "value {value:?}");
    }
    // not set, or in another section
    assert!(!ini_read_only(&Profile::new()));
    let mut elsewhere = Profile::new();
    elsewhere.set("Common", "bIniReadOnly", "1").unwrap();
    assert!(!ini_read_only(&elsewhere));
}

#[test]
fn the_file_decides_the_mode_when_the_store_is_opened() {
    let dir = dir("mode");
    for (text, expected) in [
        ("[Other]\r\nbIniReadOnly=1\r\n", Writing::Off),
        ("[Other]\r\nbIniReadOnly=0\r\n", Writing::On),
        ("[Other]\r\nnExecFlgOpt=1\r\n", Writing::On),
        ("[Common]\r\nbIniReadOnly=1\r\n", Writing::On),
        ("", Writing::On),
    ] {
        let path = ini_with(dir.path(), text.as_bytes());
        assert_eq!(
            IniStore::open_as_file_says(&path).writing(),
            expected,
            "{text:?}"
        );
    }
    // a file that is missing or cannot be read (here a folder): writing on, as before
    let missing = dir.path().join("none").join("matsu.ini");
    assert_eq!(IniStore::open_as_file_says(missing).writing(), Writing::On);
    let folder = dir.path().join("folder.ini");
    std::fs::create_dir(&folder).unwrap();
    assert_eq!(IniStore::open_as_file_says(folder).writing(), Writing::On);
}

/// The one read that decides is the session's copy: what the session changes is not written.
#[test]
fn with_the_key_set_the_copy_is_the_one_read_of_the_start() {
    let dir = dir("copy");
    let path = ini_with(
        dir.path(),
        b"[Other]\r\nbIniReadOnly=1\r\n[Common]\r\nnA=1\r\n",
    );
    let past = SystemTime::now() - Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(past)
        .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let before = names(dir.path());
    let store = IniStore::open_as_file_says(&path);
    assert_eq!(store.writing(), Writing::Off);
    store.update(set("Common", "nB", "2")).unwrap();
    let seen = store.read().unwrap();
    assert_eq!(seen.get("Common", "nA"), Some("1"));
    assert_eq!(seen.get("Common", "nB"), Some("2"));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(modified(&path), past);
    assert_eq!(names(dir.path()), before);
}

#[test]
fn without_the_key_everything_is_written() {
    let dir = dir("on");
    let path = ini_with(dir.path(), b"[Other]\r\nbIniReadOnly=0\r\n");
    let store = IniStore::open_as_file_says(&path);
    assert_eq!(store.writing(), Writing::On);
    store.update(set("Common", "nB", "2")).unwrap();
    assert_eq!(Profile::load(&path).unwrap().get("Common", "nB"), Some("2"));
}
