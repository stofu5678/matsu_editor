//! The one view of `matsu.ini` per session (`matsu_config::ini_store`) as the windows use it:
//! the history and `write_settings` with writing off, and what writing on does when the file is
//! missing or cannot be read. The store itself is tested in `matsu_config::ini_store`; the
//! writers of the search, command and print settings are tested beside them.

use gpui::TestAppContext;
use matsu_config::history::{FileEntry, HistoryStore};
use matsu_config::{Profile, ProfileError};

use super::UserSettings;
use super::off_check::Frozen;
use crate::history::{self, HistoryOptions, HistoryState};

fn set_key(cx: &gpui::App, section: &'static str, key: &'static str, value: &'static str) {
    history::write_settings(cx, move |profile: &mut Profile| {
        profile.set(section, key, value)?;
        Ok::<bool, ProfileError>(true)
    });
}

#[gpui::test]
fn with_writing_off_the_history_and_the_settings_stay_in_the_session(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let frozen = Frozen::new(dir.path(), "[Common]\r\nnMRUArrNum_MAX=5\r\n");
    cx.update(|cx| {
        let session = frozen.store();
        super::install_store(cx, Some(session.clone()));
        cx.set_global(HistoryState::on_disk(
            HistoryStore::over(session, false),
            HistoryOptions::default(),
        ));
        history::update(cx, |h| h.add_file(FileEntry::new("/a/b.txt")));
        set_key(cx, "Common", "bDispTabWnd", "1");
        // read back through the normal readers: the history's snapshot, and the dialogs' start
        assert_eq!(history::current(cx).unwrap().file_paths(), ["/a/b.txt"]);
        let profile = crate::type_settings::current_profile(cx);
        assert_eq!(profile.get("Common", "bDispTabWnd"), Some("1"));
        assert_eq!(profile.get("Common", "nMRUArrNum_MAX"), Some("5"));
        // the history and the settings are in the same copy
        assert!(profile.entries("MRU").count() > 0);
        assert!(super::ini_store(cx).is_some());
    });
    cx.run_until_parked();
    frozen.assert_untouched();
}

#[gpui::test]
fn with_writing_on_the_first_run_saves_to_a_file_that_is_not_there_yet(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new").join("matsu.ini");
    cx.update(|cx| {
        crate::history::set_on_disk(cx, &path, false, HistoryOptions::default());
        set_key(cx, "Common", "bDispTabWnd", "1");
        history::update(cx, |h| h.add_file(FileEntry::new("/a/b.txt")));
    });
    cx.run_until_parked();
    let saved = Profile::load(&path).unwrap();
    assert_eq!(saved.get("Common", "bDispTabWnd"), Some("1"));
    assert!(saved.entries("MRU").count() > 0);
}

#[gpui::test]
fn with_writing_on_a_failed_read_is_as_it_was_before_the_store(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    // A folder where the file should be: it cannot be read, and nothing can be written to it.
    let path = dir.path().join("matsu.ini");
    std::fs::create_dir(&path).unwrap();
    let mut known = Profile::new();
    known.set("Common", "bDispTabWnd", "1").unwrap();
    cx.update(|cx| {
        crate::history::set_on_disk(cx, &path, false, HistoryOptions::default());
        cx.set_global(UserSettings::from_profile(known, None));
        // the history is empty, not an error
        assert!(history::current(cx).unwrap().files.is_empty());
        // the dialogs start from what the application read
        let profile = crate::type_settings::current_profile(cx);
        assert_eq!(profile.get("Common", "bDispTabWnd"), Some("1"));
    });
}

/// Opens the store as `launch` does and installs the owners of the settings that a window has.
fn start_session(cx: &mut gpui::App, path: &std::path::Path) -> matsu_config::ini_store::IniStore {
    let session = super::open_store_at(path.to_owned());
    super::install_store(cx, Some(session.clone()));
    cx.set_global(HistoryState::on_disk(
        HistoryStore::over(session.clone(), false),
        HistoryOptions::default(),
    ));
    crate::search::history::install(
        cx,
        crate::search::history::SearchHistory::load(Some(session.clone())),
    );
    crate::exec::install(cx, crate::exec::ExecPrefs::load(Some(session.clone())));
    crate::print_setting::prefs::install(
        cx,
        crate::print_setting::prefs::PrintPrefs::load(Some(session.clone())),
    );
    session
}

/// The changes of every kind of writer.
fn change_everything(cx: &mut gpui::App) {
    history::update(cx, |h| h.add_file(FileEntry::new("/a/b.txt")));
    set_key(cx, "Common", "bDispTabWnd", "1");
    crate::search::history::edit_keys_with(cx, false, |keys| {
        keys.add_search("kept");
    });
    crate::exec::edit_history_with(cx, false, |h| {
        h.add_command("echo kept");
    });
    crate::print_setting::prefs::remember_printer(
        cx,
        0,
        matsu_print::Printer {
            driver: "winspool".into(),
            device: "PDF".into(),
            output: "PORTPROMPT:".into(),
        },
    );
}

/// `bIniReadOnly=1` through the start-up path (`open_store_at`, which `launch` calls): the changes of
/// the history, the search and command history, the print settings and `write_settings` are seen by
/// their readers, and the file, its time and its folder are as they were.
#[gpui::test]
fn with_the_key_set_nothing_is_written_and_the_readers_see_the_changes(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let frozen = Frozen::new(
        dir.path(),
        "[Other]\r\nbIniReadOnly=1\r\n[Common]\r\nnMRUArrNum_MAX=5\r\n",
    );
    cx.update(|cx| {
        let session = start_session(cx, frozen.path());
        assert_eq!(session.writing(), matsu_config::ini_store::Writing::Off);
        change_everything(cx);
        assert_eq!(history::current(cx).unwrap().file_paths(), ["/a/b.txt"]);
        let profile = crate::type_settings::current_profile(cx);
        assert_eq!(profile.get("Common", "bDispTabWnd"), Some("1"));
        assert_eq!(profile.get("Common", "nMRUArrNum_MAX"), Some("5"));
        // a second reader of the session (another window) starts from the same copy
        let again = crate::search::history::SearchHistory::load(Some(session.clone()));
        assert_eq!(again.keys().search.items(), ["kept"]);
        crate::print_setting::prefs::install(
            cx,
            crate::print_setting::prefs::PrintPrefs::load(Some(session)),
        );
        let print = crate::print_setting::prefs::settings(cx);
        let device = print.get(0).printer.as_ref().map(|p| p.device.as_str());
        assert_eq!(device, Some("PDF"));
    });
    cx.run_until_parked();
    frozen.assert_untouched();
}

/// With the key set to `0`, the same changes are written, as before.
#[gpui::test]
fn without_the_key_the_same_changes_are_written(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let frozen = Frozen::new(dir.path(), "[Other]\r\nbIniReadOnly=0\r\n");
    cx.update(|cx| {
        let session = start_session(cx, frozen.path());
        assert_eq!(session.writing(), matsu_config::ini_store::Writing::On);
        change_everything(cx);
    });
    cx.run_until_parked();
    let saved = Profile::load(frozen.path()).unwrap();
    assert_eq!(saved.get("Common", "bDispTabWnd"), Some("1"));
    assert!(saved.entries("MRU").count() > 0);
    assert!(saved.entries("Keys").any(|(_, v)| v == "kept"));
    assert!(saved.entries("Cmd").any(|(_, v)| v == "echo kept"));
    assert_eq!(saved.get("Other", "bIniReadOnly"), Some("0"));
    // no lock or temporary file is left
    let left: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(left, ["matsu.ini"]);
}
