//! Takes the settings of UME Editor (the old name of MATSU Editor, ADR-0021) over to the new places.
//!
//! TEMPORARY: keep this module until version 1.0, then delete it (ADR-0021, "利用者のデータの引き継ぎ").
//!
//! When `matsu.ini` is in none of its places and the old `ume.ini` is in one of UME Editor's places, the files of
//! the old folder are copied to the new folder, and `ume.ini` becomes `matsu.ini`:
//!
//! - Windows: `ume.ini` next to the executable (a portable copy) is copied to `matsu.ini` next to it; or the
//!   folder `%APPDATA%\ume-editor\` is copied to `%APPDATA%\matsu-editor\`.
//! - macOS: `~/Library/Application Support/ume-editor/` to `.../matsu-editor/`.
//! - Linux: `$XDG_CONFIG_HOME/ume-editor/` (or `~/.config/ume-editor/`) to `.../matsu-editor/`.
//!
//! The old files are never deleted or changed, so the user can go back. A file that is in the new folder already
//! is not overwritten. The `matsu.ini` files are written last, so a copy that stops half way leaves no
//! `matsu.ini` and is tried again at the next start. A file other than the settings file that cannot be copied is
//! skipped (and counted in the message), so that it does not keep the settings from coming over.
//!
//! The own section of the old name in the settings file (`[UME]`) is renamed `[MATSU]` in the copy, so that its
//! items (the macOS key layout, the save options) keep working, and the file name in the first comment line
//! (`; ume.ini ...`) becomes `matsu.ini`. Nothing else in the file is touched.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use matsu_i18n::tr;

use crate::location::{self, Environment, Os};

/// The folder name UME Editor used for its settings.
const OLD_APP_DIR: &str = "ume-editor";

/// The name of UME Editor's settings file.
const OLD_FILE_NAME: &str = "ume.ini";

/// The start of the header comment of UME Editor's file (`; ume.ini ...`), and of MATSU Editor's.
const OLD_HEADER_START: &[u8] = b"; ume.ini";
const NEW_HEADER_START: &[u8] = b"; matsu.ini";

/// The places of the old settings file for the same profile, in the order of [`location::candidate_paths`]
/// (the one at an index is the old file of the new place at that index). The only place that spells out the
/// old names and places. Delete with the module (version 1.0).
pub(crate) fn legacy_candidate_paths(os: Os, env: &Environment) -> Vec<PathBuf> {
    location::candidate_paths_named(os, env, OLD_APP_DIR, OLD_FILE_NAME)
}

/// The old settings file in `dir`, for the tests of this crate that make one.
#[cfg(test)]
pub(crate) fn legacy_settings_file(dir: &Path) -> PathBuf {
    dir.join(OLD_FILE_NAME)
}

/// For the tests of other crates: writes `contents` as the old settings file of the profile in `env`
/// (`env.profile_name`), in the last of the old places (the user's own folder), where [`migrate`] looks for
/// it. Not for the program; it goes with this module at version 1.0.
#[doc(hidden)]
pub fn plant_legacy_settings(os: Os, env: &Environment, contents: &str) -> io::Result<()> {
    let Some(file) = legacy_candidate_paths(os, env).pop() else {
        return Err(io::Error::other("the OS has no place for the settings"));
    };
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, contents)
}

/// Whether settings of the old name have to come over, by the one rule that [`migrate`] and the profile
/// manager's choice of the folder of a profile ([`settings_file`]) both follow: the current settings win.
/// Only when no current `matsu.ini` is in any of its places is an old file looked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Need {
    /// A current file is in one of its places (or the OS has no place): nothing to do.
    NotNeeded,
    /// No current file and no old file.
    NothingToMigrate,
    /// No current file; the old file is at this index of [`legacy_candidate_paths`].
    From(usize),
}

pub(crate) fn need(os: Os, env: &Environment) -> Need {
    let new = location::candidate_paths(os, env);
    if new.is_empty() || location::find_existing(&new).is_some() {
        return Need::NotNeeded;
    }
    legacy_candidate_paths(os, env)
        .iter()
        .position(|old| old.is_file())
        .map_or(Need::NothingToMigrate, Need::From)
}

/// The settings file of the profile in `env`, by the rule of [`need`]: the place of the old file when only
/// an old file exists (where [`migrate`] will write `matsu.ini`); otherwise [`location::settings_file`]
/// (the current file where there is one, else the place a new one is written). The one entry point for
/// where the settings of a profile are, also before the migration has run: the folders of the profile
/// manager (`profile_manager::base_dir`, `profile_dir`) are settled from it.
pub(crate) fn settings_file(os: Os, env: &Environment) -> Option<PathBuf> {
    match need(os, env) {
        Need::From(index) => location::candidate_paths(os, env).get(index).cloned(),
        _ => location::settings_file(os, env),
    }
}

/// The name of the program before ADR-0021, for the messages.
const OLD_NAME: &str = "UME Editor";

/// What [`migrate`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// `matsu.ini` is in one of its places already (or the OS has no place): nothing to do.
    NotNeeded,
    /// There is no `ume.ini` in any of the old places.
    NothingToMigrate,
    /// The old files were copied from `from` to `to` (folders; for a portable `ume.ini`, the folder of the
    /// executable). `skipped` files other than the settings could not be copied.
    Migrated {
        from: PathBuf,
        to: PathBuf,
        skipped: usize,
    },
    /// The copy failed. The old files are as they were; `matsu.ini` was not written.
    Failed { from: PathBuf, error: String },
}

impl Outcome {
    /// The one-time message for the status bar, if the user should hear about it.
    pub fn notice(&self) -> Option<String> {
        match self {
            Outcome::NotNeeded | Outcome::NothingToMigrate => None,
            Outcome::Migrated {
                from,
                to,
                skipped: 0,
            } => Some(tr!(
                "system-settings-migrated",
                old = OLD_NAME,
                from = from.display().to_string(),
                to = to.display().to_string(),
            )),
            Outcome::Migrated { from, to, skipped } => Some(tr!(
                "system-settings-migrated-partly",
                old = OLD_NAME,
                from = from.display().to_string(),
                to = to.display().to_string(),
                count = *skipped,
            )),
            Outcome::Failed { from, error } => Some(tr!(
                "system-settings-not-migrated",
                old = OLD_NAME,
                from = from.display().to_string(),
                reason = error.as_str(),
            )),
        }
    }
}

/// Copies UME Editor's settings to MATSU Editor's places when they are needed (see the module).
pub fn migrate(os: Os, env: &Environment) -> Outcome {
    let index = match need(os, env) {
        Need::NotNeeded => return Outcome::NotNeeded,
        Need::NothingToMigrate => return Outcome::NothingToMigrate,
        Need::From(index) => index,
    };
    // The same places without the profile: the folders that are copied as a whole.
    let no_profile = Environment {
        profile_name: None,
        ..env.clone()
    };
    let old_files = legacy_candidate_paths(os, env);
    let old_roots = legacy_candidate_paths(os, &no_profile);
    let new_roots = location::candidate_paths(os, &no_profile);
    let (old_file, old_root, new_root) = (&old_files[index], &old_roots[index], &new_roots[index]);
    let (Some(from), Some(to)) = (old_root.parent(), new_root.parent()) else {
        return Outcome::NothingToMigrate;
    };
    // A whole folder is copied only when it is UME Editor's own settings folder (`ume-editor` in the OS's folder
    // for the settings of programs, `location::own_settings_dir`): it holds nothing but the settings. Any other
    // folder may hold more: the folder of the program (a portable UME in a folder that happens to be named
    // `ume-editor` too), the folder that holds the macOS bundle (it may be `/Applications`), a folder that
    // `matsu.exe.ini` chose (the user's folder, Documents, ...). There only the settings file is copied, and
    // nothing else in the folder is read.
    let own_folder = location::own_settings_dir(os, env, OLD_APP_DIR).as_deref() == Some(from);
    let result = if own_folder {
        copy_folder(from, to, old_file)
    } else {
        let target = with_new_name(old_file, from, to);
        copy_settings_file(old_file, &target).map(|()| 0)
    };
    match result {
        Ok(skipped) => Outcome::Migrated {
            from: from.to_path_buf(),
            to: to.to_path_buf(),
            skipped,
        },
        Err(e) => Outcome::Failed {
            from: from.to_path_buf(),
            error: e.to_string(),
        },
    }
}

/// Where `old_file` (under `from`) goes under `to`, with `ume.ini` named `matsu.ini`.
fn with_new_name(old_file: &Path, from: &Path, to: &Path) -> PathBuf {
    let relative = old_file.strip_prefix(from).unwrap_or(old_file);
    let mut target = to.join(relative);
    if relative.file_name().is_some_and(|n| n == OLD_FILE_NAME) {
        target.set_file_name(location::FILE_NAME);
    }
    target
}

/// Copies the regular files of `from` (with its sub folders) into `to`. Files that are in `to` already stay.
/// The settings files are copied last; `primary` (the `ume.ini` that was found) is the one whose failure is an error.
/// Returns how many other files and folders could not be copied or read.
fn copy_folder(from: &Path, to: &Path, primary: &Path) -> io::Result<usize> {
    let mut others = Vec::new();
    let mut settings = Vec::new();
    let mut skipped = collect(from, &mut others, &mut settings);
    if !settings.iter().any(|s| s == primary) {
        // The folder could not be listed (no read permission), but the file itself is known.
        settings.push(primary.to_path_buf());
    }
    for file in others {
        let target = to.join(file.strip_prefix(from).unwrap_or(&file));
        if copy_published(&file, &target, |b| b.to_vec()).is_err() {
            skipped += 1;
        }
    }
    for file in settings {
        let target = with_new_name(&file, from, to);
        let copied = copy_settings_file(&file, &target);
        if file == primary {
            copied?;
        } else if copied.is_err() {
            skipped += 1;
        }
    }
    Ok(skipped)
}

/// Lists the regular files under `dir` (symbolic links are skipped), the `ume.ini` files in `settings`.
/// A folder or entry that cannot be read is skipped; returns how many.
fn collect(dir: &Path, others: &mut Vec<PathBuf>, settings: &mut Vec<PathBuf>) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 1;
    };
    let mut skipped = 0;
    for entry in entries {
        let Ok(entry) = entry else {
            skipped += 1;
            continue;
        };
        let path = entry.path();
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => skipped += collect(&path, others, settings),
            Ok(kind) if kind.is_file() => {
                if entry.file_name() == OLD_FILE_NAME {
                    settings.push(path);
                } else {
                    others.push(path);
                }
            }
            Ok(_) => {}
            Err(_) => skipped += 1,
        }
    }
    skipped
}

/// Like [`copy_published`] for the settings file (it is the file whose presence says that the migration is
/// done), with the own section renamed.
fn copy_settings_file(from: &Path, to: &Path) -> io::Result<()> {
    copy_published(from, to, rename_own_section)
}

/// Copies `from` to `to` (through `change`) unless `to` is there. Makes the folder. The target appears whole or
/// not at all, and is never replaced: the bytes go to a temporary file of this call alone, which is then linked
/// under the final name. Two launches that migrate at the same time (before the single-instance check) each
/// write their own temporary file; the one that links first wins and the other finds the target there.
fn copy_published(from: &Path, to: &Path, change: impl Fn(&[u8]) -> Vec<u8>) -> io::Result<()> {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    if to.exists() {
        return Ok(());
    }
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut temp = to.as_os_str().to_owned();
    temp.push(format!(
        ".migrating-{}-{}",
        std::process::id(),
        COUNT.fetch_add(1, Ordering::Relaxed)
    ));
    let temp = PathBuf::from(temp);
    let published = fs::read(from)
        .and_then(|bytes| fs::write(&temp, change(&bytes)))
        .and_then(|()| match fs::hard_link(&temp, to) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            // A file system without hard links: replace only if nobody was faster.
            Err(_) if !to.exists() => fs::rename(&temp, to),
            other => other,
        });
    fs::remove_file(&temp).ok();
    published
}

/// The settings file with the line `[UME]` named `[MATSU]`, and the file name in its header comment changed. The file is UTF-8 or Shift_JIS; in both a line that is
/// exactly `[UME]` is ASCII, and every other byte is passed on as it is (line endings, BOM, other sections).
fn rename_own_section(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 8);
    // A line ends at CR, LF or CR LF (the file may use any; CR LF is two pieces here, both come out unchanged).
    for (i, line) in bytes
        .split_inclusive(|&b| b == b'\n' || b == b'\r')
        .enumerate()
    {
        let (bom, rest) = match line.strip_prefix(b"\xEF\xBB\xBF") {
            Some(rest) if i == 0 => (&line[..3], rest),
            _ => (&line[..0], line),
        };
        let body_len = rest
            .iter()
            .rposition(|&b| b != b'\r' && b != b'\n')
            .map_or(0, |p| p + 1);
        let (body, ending) = rest.split_at(body_len);
        out.extend_from_slice(bom);
        if body.eq_ignore_ascii_case(b"[UME]") {
            out.extend_from_slice(b"[MATSU]");
        } else if i == 0 && body.starts_with(OLD_HEADER_START) {
            // The header comment (`; ume.ini ...`): only the file name in it changes, the rest of the bytes stay.
            out.extend_from_slice(NEW_HEADER_START);
            out.extend_from_slice(&body[OLD_HEADER_START.len()..]);
        } else {
            out.extend_from_slice(body);
        }
        out.extend_from_slice(ending);
    }
    out
}

#[cfg(test)]
mod tests;
