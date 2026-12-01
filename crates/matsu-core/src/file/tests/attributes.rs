//! What a save that replaces the file keeps of it.

use super::*;

// ---- what a save that replaces the file keeps of it (extended attributes; on Windows the
// creation time, the named streams and the ACL) ----

/// Unix: the extended attributes of the old file reach the new one, in each save that replaces.
#[cfg(unix)]
mod carried_attributes {
    use super::*;
    #[cfg(target_os = "linux")]
    use crate::file::xattr::tests::get_raw;
    use crate::file::xattr::tests::{get_user, set_user};
    use std::io::Write;

    const NAME: &str = "matsu.test";

    /// A file `a.txt` with the attribute set; `None` (the test skips) when the file system of the
    /// temporary folder has no extended attributes.
    fn with_attribute(dir: &TempDir, value: &[u8]) -> Option<PathBuf> {
        let path = dir.write("a.txt", b"one");
        if set_user(&path, NAME, value).unwrap() {
            Some(path)
        } else {
            eprintln!("skipped: no extended attributes on this file system");
            None
        }
    }

    fn kept(path: &Path) -> Option<Vec<u8>> {
        get_user(path, NAME)
    }

    #[test]
    fn a_plain_save_keeps_them_and_asking_not_to_drops_them() {
        for keep in [true, false] {
            let dir = TempDir::new();
            let Some(path) = with_attribute(&dir, b"kept") else {
                return;
            };
            let mut file = open_as(&path, Encoding::Utf8);
            file.document.insert(Pos::new(0, 3), "two").unwrap();
            let mut options = SaveOptions::keep(&file);
            options.preserve = Preserve::default().with_extended_attributes(keep);
            save(&mut file, &options);
            assert_eq!(fs::read(&path).unwrap(), b"onetwo");
            let expected: Option<&[u8]> = keep.then_some(b"kept");
            assert_eq!(kept(&path).as_deref(), expected, "keep {keep}");
            assert_eq!(dir.names(), ["a.txt"]);
        }
    }

    #[test]
    fn a_save_of_a_file_read_by_ranges_keeps_them() {
        let dir = TempDir::new();
        let path = dir.write("g.txt", ranged_text().as_bytes());
        if !set_user(&path, NAME, b"ranged").unwrap() {
            return;
        }
        let mut file = open_ranged_done(&path);
        file.document.insert(Pos::new(1, 0), "X").unwrap();
        let options = SaveOptions::keep(&file);
        let report = file.save(&options, &mut no_progress).unwrap();
        assert!(report.rebased);
        assert!(fs::read_to_string(&path).unwrap().contains("Xbeta"));
        assert_eq!(kept(&path).as_deref(), Some(&b"ranged"[..]));
    }

    #[test]
    fn grep_replace_keeps_them() {
        let dir = TempDir::new();
        let Some(path) = with_attribute(&dir, b"grep") else {
            return;
        };
        let mut file = open_as(&path, Encoding::Utf8);
        file.document.insert(Pos::new(0, 3), "two").unwrap();
        let options = SaveOptions::keep(&file);
        file.save_as_replacing(&path, &options, &mut no_progress)
            .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"onetwo");
        assert_eq!(kept(&path).as_deref(), Some(&b"grep"[..]));
    }

    #[test]
    fn a_copy_onto_an_existing_file_keeps_the_attributes_of_the_target() {
        let dir = TempDir::new();
        let source = dir.write("src.txt", b"new text");
        let Some(target) = with_attribute(&dir, b"target") else {
            return;
        };
        let mut file = open_as(&source, Encoding::Utf8);
        let options = SaveOptions::keep(&file);
        file.save_copy(&target, &options, &mut no_progress).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"new text");
        assert_eq!(kept(&target).as_deref(), Some(&b"target"[..]));
        // The source did not have it, and gets nothing.
        assert_eq!(kept(&source), None);
    }

    #[test]
    fn write_bytes_keeps_them() {
        let dir = TempDir::new();
        let Some(path) = with_attribute(&dir, &[0, 1, 2, 255]) else {
            return;
        };
        write_bytes(&path, b"bytes", Preserve::default()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"bytes");
        assert_eq!(kept(&path).as_deref(), Some(&[0u8, 1, 2, 255][..]));
        write_bytes(
            &path,
            b"again",
            Preserve::default().with_extended_attributes(false),
        )
        .unwrap();
        assert_eq!(kept(&path), None);
    }

    #[test]
    fn a_stream_write_keeps_them() {
        let dir = TempDir::new();
        let Some(path) = with_attribute(&dir, b"stream") else {
            return;
        };
        let mut out = StreamWrite::create(&path, 10, None).unwrap();
        out.write_all(b"new").unwrap();
        out.commit(&mut || false).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(kept(&path).as_deref(), Some(&b"stream"[..]));
        assert_eq!(dir.names(), ["a.txt"]);
    }

    #[test]
    fn a_first_save_of_a_new_file_works_and_has_none() {
        let dir = TempDir::new();
        let path = dir.path("new.txt");
        let mut file = open_as(&dir.write("src.txt", b"text"), Encoding::Utf8);
        let options = SaveOptions::keep(&file);
        file.save_as(&path, &options, &mut no_progress).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"text");
        assert_eq!(kept(&path), None);
    }

    #[test]
    fn an_empty_value_and_a_larger_one_are_carried() {
        // The cap and the skipping of a name that cannot be read or set are tested in xattr.rs.
        let dir = TempDir::new();
        let path = dir.write("a.txt", b"one");
        if !set_user(&path, "matsu.empty", b"").unwrap() {
            return;
        }
        let big = vec![9u8; 4096];
        let _ = set_user(&path, "matsu.big", &big);
        let mut file = open_as(&path, Encoding::Utf8);
        file.document.insert(Pos::new(0, 3), "two").unwrap();
        save_keep(&mut file);
        assert_eq!(fs::read(&path).unwrap(), b"onetwo");
        assert_eq!(get_user(&path, "matsu.empty").as_deref(), Some(&b""[..]));
        if get_user(&path, "matsu.big").is_some() {
            assert_eq!(get_user(&path, "matsu.big").unwrap(), big);
        }
    }

    /// A mode without the owner's write bit: the file is synced again after the attributes, and
    /// that must not need to open it for writing.
    #[test]
    fn a_mode_without_the_owner_write_bit_still_saves_and_keeps_them() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new();
        let Some(path) = with_attribute(&dir, b"mode") else {
            return;
        };
        fs::set_permissions(&path, fs::Permissions::from_mode(0o464)).unwrap();
        let mut file = open_as(&path, Encoding::Utf8);
        file.document.insert(Pos::new(0, 3), "two").unwrap();
        save_keep(&mut file);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o464
        );
        // The file cannot be read by its owner for a check as root would; read it by mode.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"onetwo");
        assert_eq!(kept(&path).as_deref(), Some(&b"mode"[..]));
    }

    /// A POSIX ACL is the attribute `system.posix_acl_access`, copied as it is; the mode of the
    /// file stays what it was.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_posix_acl_survives_when_setfacl_exists() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new();
        let path = dir.write("a.txt", b"one");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        let set = std::process::Command::new("setfacl")
            .args(["-m", "u:1:r"])
            .arg(&path)
            .stdin(std::process::Stdio::null())
            .output();
        match set {
            Ok(out) if out.status.success() => {}
            _ => {
                eprintln!("skipped: no setfacl, or the file system takes no ACL");
                return;
            }
        }
        let Some(acl) = get_raw(&path, "system.posix_acl_access") else {
            eprintln!("skipped: the ACL is not an attribute here");
            return;
        };
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o7777;
        let mut file = open_as(&path, Encoding::Utf8);
        file.document.insert(Pos::new(0, 3), "two").unwrap();
        save_keep(&mut file);
        assert_eq!(fs::read(&path).unwrap(), b"onetwo");
        assert_eq!(get_raw(&path, "system.posix_acl_access"), Some(acl));
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o7777,
            mode
        );
    }
}

/// Windows: `ReplaceFileW` keeps the creation time, the named streams and the explicit ACL entries.
/// The tests that need the Windows host (CI runs them on the Windows jobs).
#[cfg(windows)]
mod kept_by_replace {
    use super::*;
    use std::io::Write;
    use std::os::windows::fs::{FileTimesExt, OpenOptionsExt};
    use std::time::{Duration, SystemTime};

    /// 2020-01-02 00:00:00 UTC.
    fn year_2020() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_577_923_200)
    }

    fn stream(path: &Path, name: &str) -> PathBuf {
        PathBuf::from(format!("{}:{name}", path.display()))
    }

    fn icacls(path: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("icacls")
            .arg(path)
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert!(out.status.success(), "icacls {args:?}");
        // The name of the file is the first thing of the output and differs by the name; leave
        // it out.
        String::from_utf8_lossy(&out.stdout).replace(&path.display().to_string(), "")
    }

    /// A file with a creation time in 2020, two named streams and an explicit ACL entry.
    fn marked(dir: &TempDir) -> PathBuf {
        let path = dir.write("a.txt", b"one");
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_times(fs::FileTimes::new().set_created(year_2020()))
            .unwrap();
        drop(file);
        fs::write(
            stream(&path, "Zone.Identifier"),
            b"[ZoneTransfer]\r\nZoneId=3\r\n",
        )
        .unwrap();
        fs::write(stream(&path, "matsu.test"), b"stream").unwrap();
        icacls(&path, &["/grant", "*S-1-1-0:(R)"]);
        path
    }

    fn assert_marked(path: &Path, acl: &str) {
        let created = fs::metadata(path).unwrap().created().unwrap();
        assert_eq!(created, year_2020(), "the creation time");
        assert_eq!(
            fs::read(stream(path, "Zone.Identifier")).unwrap(),
            b"[ZoneTransfer]\r\nZoneId=3\r\n"
        );
        assert_eq!(fs::read(stream(path, "matsu.test")).unwrap(), b"stream");
        assert_eq!(icacls(path, &[]), acl, "the ACL");
    }

    #[test]
    fn a_plain_save_keeps_the_creation_time_the_streams_and_the_acl() {
        let dir = TempDir::new();
        let path = marked(&dir);
        let acl = icacls(&path, &[]);
        assert!(acl.contains(":(R)"), "the entry was set: {acl}");
        let mut file = open_as(&path, Encoding::Utf8);
        file.document.insert(Pos::new(0, 3), "two").unwrap();
        let report = save_keep(&mut file);
        assert_eq!(fs::read(&path).unwrap(), b"onetwo");
        assert_marked(&path, &acl);
        assert_eq!(report.replace, ReplaceReport::default());
        assert_eq!(dir.names(), ["a.txt"]);
    }

    /// The limit of a file read by ranges (type D, replace.rs): the document holds the old file
    /// open, so the save is the plain rename, which loses the streams and the ACL (the creation
    /// time may be kept by NTFS tunneling, so it is not asserted). The content is saved, nothing is
    /// left in the folder, and the report does not call it a loss (the help says it).
    #[test]
    fn a_save_of_a_file_read_by_ranges_is_the_plain_rename() {
        let dir = TempDir::new();
        let path = marked(&dir);
        fs::write(&path, ranged_text().as_bytes()).unwrap();
        let mut file = open_ranged_done(&path);
        file.document.insert(Pos::new(1, 0), "X").unwrap();
        let options = SaveOptions::keep(&file);
        let report = file.save(&options, &mut no_progress).unwrap();
        assert!(report.rebased);
        assert_eq!(report.replace, ReplaceReport::default());
        assert!(fs::read_to_string(&path).unwrap().contains("Xbeta"));
        assert_eq!(dir.names(), ["a.txt"]);
    }

    /// A folder nested beyond MAX_PATH (260): `ReplaceFileW` gets extended-length paths, so it
    /// still works and keeps the creation time and the stream.
    #[test]
    fn a_save_beyond_max_path_keeps_them() {
        let dir = TempDir::new();
        let mut folder = dir.path("long");
        for n in 0..10 {
            folder = folder.join(format!("{n}-{}", "d".repeat(30)));
        }
        fs::create_dir_all(&folder).unwrap();
        assert!(folder.to_string_lossy().len() > 300);
        let path = folder.join("a.txt");
        fs::write(&path, b"one").unwrap();
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_times(fs::FileTimes::new().set_created(year_2020()))
            .unwrap();
        drop(file);
        fs::write(stream(&path, "matsu.test"), b"stream").unwrap();
        let mut file = open_as(&path, Encoding::Utf8);
        file.document.insert(Pos::new(0, 3), "two").unwrap();
        let report = save_keep(&mut file);
        assert_eq!(fs::read(&path).unwrap(), b"onetwo");
        assert_eq!(fs::metadata(&path).unwrap().created().unwrap(), year_2020());
        assert_eq!(fs::read(stream(&path, "matsu.test")).unwrap(), b"stream");
        assert_eq!(report.replace, ReplaceReport::default());
    }

    #[test]
    fn write_bytes_and_a_stream_write_keep_them() {
        let dir = TempDir::new();
        let path = marked(&dir);
        let acl = icacls(&path, &[]);
        write_bytes(&path, b"bytes", Preserve::default()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"bytes");
        assert_marked(&path, &acl);
        let mut out = StreamWrite::create(&path, 10, None).unwrap();
        out.write_all(b"new").unwrap();
        out.commit(&mut || false).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_marked(&path, &acl);
        assert_eq!(dir.names(), ["a.txt"]);
    }

    #[test]
    fn a_first_save_of_a_new_file_works() {
        let dir = TempDir::new();
        let path = dir.path("new.txt");
        let mut file = open_as(&dir.write("src.txt", b"text"), Encoding::Utf8);
        let options = SaveOptions::keep(&file);
        file.save_as(&path, &options, &mut no_progress).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"text");
        assert_eq!(dir.names(), ["new.txt", "src.txt"]);
    }

    /// The target is held open without delete sharing: neither `ReplaceFileW` nor the rename that
    /// follows it can take the name. The save fails, the target is as it was and no file is left.
    #[test]
    fn a_target_held_without_delete_sharing_fails_cleanly() {
        let dir = TempDir::new();
        let path = dir.write("a.txt", b"one");
        let mut file = open_as(&path, Encoding::Utf8);
        file.document.insert(Pos::new(0, 3), "two").unwrap();
        let options = SaveOptions::keep(&file);
        let held = fs::File::options()
            .read(true)
            .share_mode(3) // FILE_SHARE_READ | FILE_SHARE_WRITE
            .open(&path)
            .unwrap();
        let result = file.save(&options, &mut no_progress);
        assert!(result.is_err(), "the replace is refused");
        assert_eq!(fs::read(&path).unwrap(), b"one");
        assert_eq!(dir.names(), ["a.txt"]);
        drop(held);
        save(&mut file, &options);
        assert_eq!(fs::read(&path).unwrap(), b"onetwo");
        assert_eq!(dir.names(), ["a.txt"]);
    }
}
