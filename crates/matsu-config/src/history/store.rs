//! The history in the settings file, read and written so that several windows can use it at once.
//!
//! Sakura keeps the history in shared memory that every window of the editor maps, and writes
//! `sakura.ini` when the last window closes. MATSU Editor windows are not tied to one process, and
//! the file is also where the user's settings are, so the history is written like this:
//!
//! * [`HistoryStore::update`] goes through the [`IniStore`] of the session (`crate::ini_store`):
//!   with writing on it takes the lock of the file, reads the file again, applies the change to
//!   what is in the file now, writes the section `[MRU]` and everything else as it was, and
//!   releases the lock. Two windows that add a file at the same moment both end up in the history;
//!   neither overwrites the other with an old copy. With writing off the session's copy is changed
//!   instead and nothing is written.

use std::io;
use std::path::Path;
use std::time::Duration;

use super::History;
use crate::ini_store::{IniStore, LOCK_TIMEOUT};

/// The history in a settings file.
#[derive(Clone, Debug)]
pub struct HistoryStore {
    ini: IniStore,
    case_insensitive: bool,
}

impl HistoryStore {
    /// The history in `path`, with a store of its own. A session has one store for the file
    /// (`IniStore::open`), and its history is made with [`over`](Self::over); this is for tests.
    /// `case_insensitive` says whether two paths that differ in case are the same file (Windows and
    /// macOS: yes).
    #[cfg(test)]
    pub fn new(path: impl Into<std::path::PathBuf>, case_insensitive: bool) -> Self {
        Self::over(
            IniStore::open(path, crate::ini_store::Writing::On),
            case_insensitive,
        )
    }

    /// The history in the settings file of `ini`, the store of the session.
    pub fn over(ini: IniStore, case_insensitive: bool) -> Self {
        Self {
            ini,
            case_insensitive,
        }
    }

    pub fn path(&self) -> &Path {
        self.ini.path()
    }

    /// The store of the settings file this history is in.
    pub fn ini(&self) -> &IniStore {
        &self.ini
    }

    #[cfg(test)]
    pub(super) fn lock_path(&self) -> std::path::PathBuf {
        crate::ini_store::lock_path(self.ini.path())
    }

    /// The history as the settings are now (with writing on, the file read again). A file that is
    /// missing or cannot be read is an empty history.
    pub fn load(&self) -> History {
        let profile = self.ini.read_or_new(LOCK_TIMEOUT).unwrap_or_default();
        History::from_profile(&profile, self.case_insensitive)
    }

    /// Applies `change` to the history in the file and writes it back. Nothing is written when the
    /// history does not change. Returns the history as it is after the change.
    pub fn update(&self, change: impl FnOnce(&mut History)) -> io::Result<History> {
        self.update_within(LOCK_TIMEOUT, change)
    }

    /// [`update`](Self::update) with its own time to wait for the lock. The tests that make many
    /// writers fight for the lock give a long one, so that a slow machine cannot fail them.
    pub(crate) fn update_within(
        &self,
        timeout: Duration,
        change: impl FnOnce(&mut History),
    ) -> io::Result<History> {
        let mut result = None;
        self.ini.update_within(timeout, |profile| {
            let before = History::from_profile(profile, self.case_insensitive);
            let mut history = before.clone();
            change(&mut history);
            let changed = history != before;
            if changed {
                history
                    .write_to(profile)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
            }
            result = Some(history);
            Ok(changed)
        })?;
        result.ok_or_else(|| io::Error::other("the change was not applied"))
    }
}
