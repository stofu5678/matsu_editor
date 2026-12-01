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
        cx.set_global(HistoryState::on_disk(
            HistoryStore::over(frozen.store(), false),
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
        assert!(history::ini_store(cx).is_some());
    });
    cx.run_until_parked();
    frozen.assert_untouched();
}

#[gpui::test]
fn with_writing_on_the_first_run_saves_to_a_file_that_is_not_there_yet(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new").join("matsu.ini");
    cx.update(|cx| {
        cx.set_global(HistoryState::on_disk(
            HistoryStore::new(&path, false),
            HistoryOptions::default(),
        ));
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
        cx.set_global(HistoryState::on_disk(
            HistoryStore::new(&path, false),
            HistoryOptions::default(),
        ));
        cx.set_global(UserSettings::from_profile(known, None));
        // the history is empty, not an error
        assert!(history::current(cx).unwrap().files.is_empty());
        // the dialogs start from what the application read
        let profile = crate::type_settings::current_profile(cx);
        assert_eq!(profile.get("Common", "bDispTabWnd"), Some("1"));
    });
}
