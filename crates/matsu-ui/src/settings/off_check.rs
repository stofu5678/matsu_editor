//! For the tests of a store with writing off (`matsu_config::ini_store::Writing::Off`): a settings
//! file that is remembered as it was, so that a test can say that the session left it alone.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use matsu_config::ini_store::{IniStore, Writing};

/// A settings file as it was made: its bytes, its modification time (set to an hour ago, so that
/// any write shows) and the names in its folder.
pub(crate) struct Frozen {
    file: PathBuf,
    bytes: Vec<u8>,
    modified: SystemTime,
    names: Vec<String>,
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

impl Frozen {
    /// `matsu.ini` with `text` in `folder`, which holds nothing else.
    pub(crate) fn new(folder: &Path, text: &str) -> Self {
        let file = folder.join("matsu.ini");
        std::fs::write(&file, text).unwrap();
        let modified = SystemTime::now() - Duration::from_secs(3600);
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(modified)
            .unwrap();
        Self {
            bytes: std::fs::read(&file).unwrap(),
            names: names_in(folder),
            modified,
            file,
        }
    }

    /// The settings file.
    pub(crate) fn path(&self) -> &Path {
        &self.file
    }

    /// The store of the file with writing off.
    pub(crate) fn store(&self) -> IniStore {
        IniStore::open(&self.file, Writing::Off)
    }

    /// The file has its bytes and its time, and the folder has no new file (no lock file, no
    /// temporary file).
    pub(crate) fn assert_untouched(&self) {
        assert_eq!(std::fs::read(&self.file).unwrap(), self.bytes, "the bytes");
        let modified = std::fs::metadata(&self.file).unwrap().modified().unwrap();
        assert_eq!(modified, self.modified, "the modification time");
        assert_eq!(
            names_in(self.file.parent().unwrap()),
            self.names,
            "the files in the folder"
        );
    }
}
