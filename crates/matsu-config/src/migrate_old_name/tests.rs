use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// A new empty folder for one test, removed at the end.
struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "matsu-config-migrate-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(&dir).unwrap();
        Sandbox(dir)
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.0.join(relative)
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).unwrap()
    }

    fn env(&self) -> Environment {
        Environment {
            exe_dir: Some(self.path("app")),
            home: Some(self.path("home")),
            app_data: Some(self.path("appdata")),
            xdg_config_home: None,
            profile_name: None,
            profile_dir: None,
            ..Environment::default()
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn windows_copies_the_appdata_folder_and_renames_the_ini() {
    let sb = Sandbox::new();
    sb.write("appdata/ume-editor/ume.ini", "[Common]\nx=1\n");
    sb.write("appdata/ume-editor/extra/notes.txt", "keep");
    sb.write("appdata/ume-editor/work/ume.ini", "[Common]\nx=2\n");
    let outcome = migrate(Os::Windows, &sb.env());
    assert_eq!(
        outcome,
        Outcome::Migrated {
            from: sb.path("appdata/ume-editor"),
            to: sb.path("appdata/matsu-editor"),
            skipped: 0,
        }
    );
    assert_eq!(sb.read("appdata/matsu-editor/matsu.ini"), "[Common]\nx=1\n");
    assert_eq!(
        sb.read("appdata/matsu-editor/work/matsu.ini"),
        "[Common]\nx=2\n"
    );
    assert_eq!(sb.read("appdata/matsu-editor/extra/notes.txt"), "keep");
    assert!(!sb.path("appdata/matsu-editor/ume.ini").exists());
    // The old files are as they were.
    assert_eq!(sb.read("appdata/ume-editor/ume.ini"), "[Common]\nx=1\n");
    assert_eq!(
        sb.read("appdata/ume-editor/work/ume.ini"),
        "[Common]\nx=2\n"
    );
    assert_eq!(sb.read("appdata/ume-editor/extra/notes.txt"), "keep");
    assert!(outcome.notice().unwrap().contains("引き継ぎました"));
}

#[test]
fn windows_portable_ini_next_to_the_exe_is_copied_alone() {
    let sb = Sandbox::new();
    sb.write("app/ume.ini", "portable");
    sb.write("app/matsu.exe", "program");
    sb.write("appdata/ume-editor/ume.ini", "roaming");
    let outcome = migrate(Os::Windows, &sb.env());
    assert_eq!(
        outcome,
        Outcome::Migrated {
            from: sb.path("app"),
            to: sb.path("app"),
            skipped: 0,
        }
    );
    assert_eq!(sb.read("app/matsu.ini"), "portable");
    assert_eq!(sb.read("app/ume.ini"), "portable");
    // The folder of the program is not copied, and the roaming folder is left for later.
    assert!(!sb.path("appdata/matsu-editor").exists());
    assert!(!sb.path("app/matsu.ini.migrating").exists());
    // The next start finds matsu.ini.
    assert_eq!(migrate(Os::Windows, &sb.env()), Outcome::NotNeeded);
}

#[test]
fn windows_portable_ini_of_a_profile_goes_to_the_same_sub_folder() {
    let sb = Sandbox::new();
    sb.write("app/work/ume.ini", "work");
    let mut env = sb.env();
    env.profile_name = Some("work".to_owned());
    migrate(Os::Windows, &env);
    assert_eq!(sb.read("app/work/matsu.ini"), "work");
}

#[test]
fn macos_copies_the_application_support_folder() {
    let sb = Sandbox::new();
    sb.write("home/Library/Application Support/ume-editor/ume.ini", "mac");
    let outcome = migrate(Os::MacOs, &sb.env());
    assert!(matches!(outcome, Outcome::Migrated { .. }));
    assert_eq!(
        sb.read("home/Library/Application Support/matsu-editor/matsu.ini"),
        "mac"
    );
    assert_eq!(
        sb.read("home/Library/Application Support/ume-editor/ume.ini"),
        "mac"
    );
}

#[test]
fn linux_copies_the_xdg_folder_or_dot_config() {
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", "dot");
    assert!(matches!(
        migrate(Os::Linux, &sb.env()),
        Outcome::Migrated { .. }
    ));
    assert_eq!(sb.read("home/.config/matsu-editor/matsu.ini"), "dot");

    let sb = Sandbox::new();
    sb.write("xdg/ume-editor/ume.ini", "xdg");
    let mut env = sb.env();
    env.xdg_config_home = Some(sb.path("xdg"));
    assert!(matches!(migrate(Os::Linux, &env), Outcome::Migrated { .. }));
    assert_eq!(sb.read("xdg/matsu-editor/matsu.ini"), "xdg");
    assert_eq!(sb.read("xdg/ume-editor/ume.ini"), "xdg");
}

#[test]
fn an_existing_matsu_ini_means_no_copy() {
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", "old");
    sb.write("home/.config/matsu-editor/matsu.ini", "new");
    assert_eq!(migrate(Os::Linux, &sb.env()), Outcome::NotNeeded);
    assert_eq!(sb.read("home/.config/matsu-editor/matsu.ini"), "new");
    assert!(!sb.path("home/.config/matsu-editor/ume.ini").exists());
}

#[test]
fn a_matsu_ini_in_any_place_counts_on_windows() {
    let sb = Sandbox::new();
    sb.write("app/matsu.ini", "portable new");
    sb.write("appdata/ume-editor/ume.ini", "old");
    assert_eq!(migrate(Os::Windows, &sb.env()), Outcome::NotNeeded);
    assert!(!sb.path("appdata/matsu-editor").exists());
}

#[test]
fn nothing_old_means_nothing_happens() {
    let sb = Sandbox::new();
    assert_eq!(migrate(Os::Linux, &sb.env()), Outcome::NothingToMigrate);
    assert!(!sb.path("home/.config/matsu-editor").exists());
    // An old folder without ume.ini is not a settings folder.
    sb.write("home/.config/ume-editor/other.txt", "x");
    assert_eq!(migrate(Os::Linux, &sb.env()), Outcome::NothingToMigrate);
    assert!(!sb.path("home/.config/matsu-editor").exists());
    assert_eq!(Outcome::NothingToMigrate.notice(), None);
    assert_eq!(Outcome::NotNeeded.notice(), None);
    // No places at all.
    assert_eq!(
        migrate(Os::Linux, &Environment::default()),
        Outcome::NotNeeded
    );
}

#[test]
fn a_failed_copy_leaves_the_old_files_alone_and_writes_no_matsu_ini() {
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", "old");
    sb.write("home/.config/ume-editor/sub/data.txt", "data");
    // The new folder cannot be made: a file is in its way.
    sb.write("home/.config/matsu-editor", "a file, not a folder");
    let outcome = migrate(Os::Linux, &sb.env());
    let Outcome::Failed { from, .. } = &outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(*from, sb.path("home/.config/ume-editor"));
    assert!(outcome.notice().unwrap().contains("引き継げませんでした"));
    assert_eq!(sb.read("home/.config/ume-editor/ume.ini"), "old");
    assert_eq!(sb.read("home/.config/ume-editor/sub/data.txt"), "data");
    assert_eq!(sb.read("home/.config/matsu-editor"), "a file, not a folder");
}

#[test]
fn a_copy_that_stopped_half_way_is_tried_again_and_files_there_stay() {
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", "old");
    sb.write("home/.config/ume-editor/a.txt", "from old");
    sb.write("home/.config/ume-editor/b.txt", "from old");
    // A leftover of an earlier try: the data file is there, matsu.ini is not.
    sb.write("home/.config/matsu-editor/a.txt", "already new");
    let outcome = migrate(Os::Linux, &sb.env());
    assert!(matches!(outcome, Outcome::Migrated { .. }));
    assert_eq!(sb.read("home/.config/matsu-editor/a.txt"), "already new");
    assert_eq!(sb.read("home/.config/matsu-editor/b.txt"), "from old");
    assert_eq!(sb.read("home/.config/matsu-editor/matsu.ini"), "old");
}

#[test]
fn the_migration_happens_once() {
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", "old");
    assert!(matches!(
        migrate(Os::Linux, &sb.env()),
        Outcome::Migrated { .. }
    ));
    // The user changes the new file; the next start does not copy over it.
    sb.write("home/.config/matsu-editor/matsu.ini", "changed");
    assert_eq!(migrate(Os::Linux, &sb.env()), Outcome::NotNeeded);
    assert_eq!(sb.read("home/.config/matsu-editor/matsu.ini"), "changed");
    assert_eq!(sb.read("home/.config/ume-editor/ume.ini"), "old");
}

#[cfg(unix)]
#[test]
fn symbolic_links_in_the_old_folder_are_not_followed() {
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", "old");
    sb.write("outside/secret.txt", "secret");
    std::os::unix::fs::symlink(
        sb.path("outside/secret.txt"),
        sb.path("home/.config/ume-editor/link.txt"),
    )
    .unwrap();
    std::os::unix::fs::symlink(
        sb.path("outside"),
        sb.path("home/.config/ume-editor/linkdir"),
    )
    .unwrap();
    assert!(matches!(
        migrate(Os::Linux, &sb.env()),
        Outcome::Migrated { .. }
    ));
    assert!(!sb.path("home/.config/matsu-editor/link.txt").exists());
    assert!(!sb.path("home/.config/matsu-editor/linkdir").exists());
}

#[test]
fn the_own_section_is_renamed_and_nothing_else_changes() {
    let text =
        "\u{feff}[Common]\r\nx=[UME]\r\n[UME]\r\nnMacKeyLayout=1\r\n [UME]\r\n[UMEX]\r\n[UME]";
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", text);
    migrate(Os::Linux, &sb.env());
    assert_eq!(
        sb.read("home/.config/matsu-editor/matsu.ini"),
        "\u{feff}[Common]\r\nx=[UME]\r\n[MATSU]\r\nnMacKeyLayout=1\r\n [UME]\r\n[UMEX]\r\n[MATSU]"
    );
    assert_eq!(sb.read("home/.config/ume-editor/ume.ini"), text);
    // Shift_JIS bytes pass through.
    assert_eq!(
        rename_own_section(b"[UME]\n\x93\xfa\x96\x7b=1\n"),
        b"[MATSU]\n\x93\xfa\x96\x7b=1\n"
    );
}

#[test]
fn the_own_section_is_found_in_a_file_with_cr_only_lines() {
    assert_eq!(
        rename_own_section(b"[Common]\rx=1\r[UME]\ry=2\r"),
        b"[Common]\rx=1\r[MATSU]\ry=2\r"
    );
}

#[test]
fn a_file_that_cannot_be_copied_is_skipped_and_counted() {
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", "old");
    sb.write("home/.config/ume-editor/sub/data.txt", "data");
    sb.write("home/.config/ume-editor/ok.txt", "ok");
    // A file is in the way of the folder `sub`.
    sb.write("home/.config/matsu-editor/sub", "a file");
    let outcome = migrate(Os::Linux, &sb.env());
    let Outcome::Migrated { skipped, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(skipped, 1);
    assert_eq!(sb.read("home/.config/matsu-editor/matsu.ini"), "old");
    assert_eq!(sb.read("home/.config/matsu-editor/ok.txt"), "ok");
    assert!(
        outcome
            .notice()
            .unwrap()
            .contains("1 個はコピーできませんでした")
    );
}

#[test]
fn two_migrations_at_the_same_time_leave_one_whole_matsu_ini() {
    for round in 0..20 {
        let sb = Sandbox::new();
        let big = format!("[Common]\n{}", "x=1\n".repeat(200_000));
        sb.write("home/.config/ume-editor/ume.ini", &big);
        sb.write("home/.config/ume-editor/more.txt", &big);
        let env = sb.env();
        let outcomes: Vec<Outcome> = std::thread::scope(|scope| {
            // Collect first: every thread must be running before the first join.
            #[expect(
                clippy::needless_collect,
                reason = "all threads must start before any is joined"
            )]
            let handles: Vec<_> = (0..4)
                .map(|_| scope.spawn(|| migrate(Os::Linux, &env)))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for outcome in &outcomes {
            assert!(
                matches!(
                    outcome,
                    Outcome::Migrated { skipped: 0, .. } | Outcome::NotNeeded
                ),
                "round {round}: {outcome:?}"
            );
        }
        assert_eq!(sb.read("home/.config/matsu-editor/matsu.ini"), big);
        assert_eq!(sb.read("home/.config/matsu-editor/more.txt"), big);
        let left: Vec<_> = fs::read_dir(sb.path("home/.config/matsu-editor"))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left.len(), 2, "round {round}: {left:?}");
    }
}

#[cfg(unix)]
#[test]
fn an_unreadable_sub_folder_is_skipped_and_the_settings_still_come_over() {
    use std::os::unix::fs::PermissionsExt;
    let sb = Sandbox::new();
    sb.write("home/.config/ume-editor/ume.ini", "old");
    sb.write("home/.config/ume-editor/locked/data.txt", "data");
    sb.write("home/.config/ume-editor/ok.txt", "ok");
    let locked = sb.path("home/.config/ume-editor/locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    // Running as root, nothing is unreadable: the test has nothing to show.
    let readable = fs::read_dir(&locked).is_ok();
    let outcome = migrate(Os::Linux, &sb.env());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    if readable {
        return;
    }
    let Outcome::Migrated { skipped, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(skipped, 1);
    assert_eq!(sb.read("home/.config/matsu-editor/matsu.ini"), "old");
    assert_eq!(sb.read("home/.config/matsu-editor/ok.txt"), "ok");
}

#[test]
fn the_header_comment_names_the_new_file_and_keeps_its_other_bytes() {
    // UTF-8 with a BOM.
    let text =
        "\u{feff}; ume.ini \u{30c6}\u{30ad}\u{30b9}\u{30c8}\r\n[Common]\r\n; ume.ini later\r\n";
    let want =
        "\u{feff}; matsu.ini \u{30c6}\u{30ad}\u{30b9}\u{30c8}\r\n[Common]\r\n; ume.ini later\r\n";
    assert_eq!(rename_own_section(text.as_bytes()), want.as_bytes());
    // Shift_JIS: the bytes after the name pass through.
    assert_eq!(
        rename_own_section(b"; ume.ini \x83\x65\r\n[A]\r\n"),
        b"; matsu.ini \x83\x65\r\n[A]\r\n"
    );
}

/// The places that `matsu.exe.ini` (and its names) gives: the program's folder, or a folder it chose, may hold
/// other things, so only the settings file is copied (never a scan of the folder).
fn with_exe_ini(mut env: Environment, text: &str) -> Environment {
    env.exe_ini = std::sync::Arc::new(crate::location::ExeIni::from_bytes(text.as_bytes()));
    env
}

#[test]
fn next_to_the_program_only_the_settings_file_is_copied_on_every_os() {
    for os in [Os::Windows, Os::Linux, Os::MacOs] {
        let sb = Sandbox::new();
        sb.write("apps/ume.ini", "[Common]\nx=1\n");
        // other things in the folder, among them an unrelated program's `ume.ini`
        sb.write("apps/other/ume.ini", "[Common]\nx=2\n");
        sb.write("apps/other/notes.txt", "keep");
        sb.write("apps/readme.txt", "keep");
        let mut env = with_exe_ini(sb.env(), "[Settings]\nMultiUser=0\n");
        env.program_dir = Some(sb.path("apps"));
        // macOS: the program is inside the bundle, which is in the folder `apps`
        env.exe_dir = Some(if os == Os::MacOs {
            sb.path("apps").join("MATSU Editor.app").join("MacOS")
        } else {
            sb.path("apps")
        });
        let outcome = migrate(os, &env);
        assert!(
            matches!(outcome, Outcome::Migrated { skipped: 0, .. }),
            "{os:?} {outcome:?}"
        );
        assert_eq!(sb.read("apps/matsu.ini"), "[Common]\nx=1\n", "{os:?}");
        // nothing else was copied or made
        assert!(!sb.path("apps/other/matsu.ini").exists(), "{os:?}");
        assert!(!sb.path("apps/other/notes.txt.bak").exists());
        let mut names: Vec<_> = fs::read_dir(sb.path("apps"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(
            names,
            ["matsu.ini", "other", "readme.txt", "ume.ini"],
            "{os:?}"
        );
        // the old file is as it was
        assert_eq!(sb.read("apps/ume.ini"), "[Common]\nx=1\n");
    }
}

#[test]
fn in_a_folder_that_matsu_exe_ini_chose_only_the_settings_file_is_copied() {
    for os in [Os::Windows, Os::Linux, Os::MacOs] {
        let sb = Sandbox::new();
        // the user's folder (`UserRootFolder=1`), with the old folder and other things in it
        sb.write("home/ume-editor/ume.ini", "[Common]\nx=1\n");
        sb.write("home/ume-editor/extra/notes.txt", "keep");
        sb.write("home/ume-editor/work/ume.ini", "[Common]\nx=2\n");
        let env = with_exe_ini(sb.env(), "[Settings]\nMultiUser=1\nUserRootFolder=1\n");
        let outcome = migrate(os, &env);
        assert!(
            matches!(outcome, Outcome::Migrated { skipped: 0, .. }),
            "{os:?} {outcome:?}"
        );
        assert_eq!(
            sb.read("home/matsu-editor/matsu.ini"),
            "[Common]\nx=1\n",
            "{os:?}"
        );
        // the sub folders and the other files were not copied
        assert!(!sb.path("home/matsu-editor/extra").exists(), "{os:?}");
        assert!(!sb.path("home/matsu-editor/work").exists(), "{os:?}");
    }
}

#[test]
fn a_program_folder_named_like_the_old_folder_is_not_copied_whole() {
    // a portable UME unpacked into `ume-editor`, with `ume.ini` next to the program and no `matsu.exe.ini`
    let sb = Sandbox::new();
    sb.write("tools/ume-editor/ume.ini", "[Common]\nx=1\n");
    sb.write("tools/ume-editor/ume.exe", "program");
    sb.write("tools/ume-editor/plugins/ume.ini", "[Common]\nx=2\n");
    let mut env = sb.env();
    env.exe_dir = Some(sb.path("tools/ume-editor"));
    let outcome = migrate(Os::Windows, &env);
    assert!(
        matches!(outcome, Outcome::Migrated { skipped: 0, .. }),
        "{outcome:?}"
    );
    assert_eq!(sb.read("tools/ume-editor/matsu.ini"), "[Common]\nx=1\n");
    assert!(!sb.path("tools/ume-editor/plugins/matsu.ini").exists());
    // nothing was made elsewhere
    assert!(!sb.path("appdata/matsu-editor").exists());
}

#[test]
fn the_folder_that_holds_a_bundle_named_like_the_old_folder_is_not_copied_whole() {
    let sb = Sandbox::new();
    sb.write("ume-editor/ume.ini", "[Common]\nx=1\n");
    sb.write("ume-editor/other/ume.ini", "[Common]\nx=2\n");
    sb.write("ume-editor/notes.txt", "keep");
    let mut env = with_exe_ini(sb.env(), "[Settings]\nMultiUser=0\n");
    env.program_dir = Some(sb.path("ume-editor"));
    env.exe_dir = Some(sb.path("ume-editor").join("MATSU Editor.app").join("MacOS"));
    let outcome = migrate(Os::MacOs, &env);
    assert!(
        matches!(outcome, Outcome::Migrated { skipped: 0, .. }),
        "{outcome:?}"
    );
    assert_eq!(sb.read("ume-editor/matsu.ini"), "[Common]\nx=1\n");
    assert!(!sb.path("ume-editor/other/matsu.ini").exists());
    assert!(!sb.path("home").exists());
}

#[test]
fn the_real_old_folder_is_still_copied_whole_on_every_os() {
    for (os, old, new) in [
        (Os::Windows, "appdata/ume-editor", "appdata/matsu-editor"),
        (
            Os::Linux,
            "home/.config/ume-editor",
            "home/.config/matsu-editor",
        ),
        (
            Os::MacOs,
            "home/Library/Application Support/ume-editor",
            "home/Library/Application Support/matsu-editor",
        ),
    ] {
        let sb = Sandbox::new();
        sb.write(&format!("{old}/ume.ini"), "[Common]\nx=1\n");
        sb.write(&format!("{old}/extra/notes.txt"), "keep");
        // the program's folder is named like the old folder too: it is not the one that is copied
        let mut env = sb.env();
        env.exe_dir = Some(sb.path("tools/ume-editor"));
        let outcome = migrate(os, &env);
        assert!(
            matches!(outcome, Outcome::Migrated { skipped: 0, .. }),
            "{os:?} {outcome:?}"
        );
        assert_eq!(
            sb.read(&format!("{new}/matsu.ini")),
            "[Common]\nx=1\n",
            "{os:?}"
        );
        assert_eq!(sb.read(&format!("{new}/extra/notes.txt")), "keep", "{os:?}");
    }
}
