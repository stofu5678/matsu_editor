//! With `MultiUser=1` in the file next to the program ([`crate::location::ExeIni`]), the first start copies the
//! `matsu.ini` that is next to the program to the per-user place (the user's decision, 2026-11-30).
//!
//! Sakura reads the file next to the program when the per-user file does not exist yet, and saves to the
//! per-user one (`GetIniFileNameForIO`, `CShareData_IO.cpp`), so the settings carry over. MATSU's writers read
//! the file again and write it back by sections, so they cannot read one file and write another; the copy
//! gives the same result.
//!
//! - It happens once: when the per-user file exists, nothing is done, and a file there is never overwritten.
//! - The original stays as it is (it is copied, not moved).
//! - The target appears whole or not at all: a temporary file next to it is hard linked under the final name,
//!   and a hard link fails when the target is there, so a file that another launch made first is never
//!   replaced. There is no other way (`rename` replaces, and a file made with `create_new` can be read by
//!   another launch before it is written).
//! - When the hard link is not supported (exFAT, some network shares) or anything else fails, nothing is
//!   copied and both files stay as they were. The start goes on with the defaults, as it does without the
//!   per-user file, and says so with both paths ([`Outcome::notice`]): the settings beside the program were
//!   not carried over, and can be copied by hand. Nothing is retried or blocked: the settings are written
//!   as usual, and the next start copies only while the per-user file is not there.
//! - Only `matsu.ini` is copied (also in the sub folder of a profile), not the files beside it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use matsu_i18n::tr;

use crate::location::{self, Environment, Os};

/// What [`copy_to_user_place`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing to do: no `MultiUser=1`, no file next to the program, or the per-user file exists.
    NotNeeded,
    /// The file `from` next to the program was copied to `to`.
    Copied { from: PathBuf, to: PathBuf },
    /// The copy failed. Both files are as they were; the start uses the defaults.
    Failed {
        from: PathBuf,
        to: PathBuf,
        error: String,
    },
}

impl Outcome {
    /// The message for the status bar, if the user should hear about it.
    pub fn notice(&self) -> Option<String> {
        match self {
            Outcome::NotNeeded => None,
            Outcome::Copied { from, to } => Some(tr!(
                "system-settings-copied",
                from = from.display().to_string(),
                to = to.display().to_string(),
            )),
            Outcome::Failed { from, to, error } => Some(tr!(
                "system-settings-not-copied",
                from = from.display().to_string(),
                to = to.display().to_string(),
                reason = error.as_str(),
            )),
        }
    }
}

/// Copies the `matsu.ini` next to the program to the per-user place when `MultiUser=1` and the per-user file
/// is not there yet (see the module). Call it once at the start, after `-PROF=`, before the settings file is
/// read.
pub fn copy_to_user_place(os: Os, env: &Environment) -> Outcome {
    copy_to_user_place_with(os, env, copy_new)
}

/// [`copy_to_user_place`] with the function that copies (the tests give one that fails).
fn copy_to_user_place_with(
    os: Os,
    env: &Environment,
    copy: impl FnOnce(&Path, &Path) -> io::Result<bool>,
) -> Outcome {
    if !env.exe_ini.present || !env.exe_ini.multi_user {
        return Outcome::NotNeeded;
    }
    let Some(target) = location::candidate_paths(os, env).into_iter().next() else {
        return Outcome::NotNeeded;
    };
    let Some(dir) = env.program_dir.clone() else {
        return Outcome::NotNeeded;
    };
    let source = location::with_profile(dir, env, location::FILE_NAME);
    if source == target || target.exists() || !source.is_file() {
        return Outcome::NotNeeded;
    }
    match copy(&source, &target) {
        Ok(true) => Outcome::Copied {
            from: source,
            to: target,
        },
        // somebody else made it meanwhile
        Ok(false) => Outcome::NotNeeded,
        Err(e) => Outcome::Failed {
            from: source,
            to: target,
            error: e.to_string(),
        },
    }
}

/// Copies `from` to `to` unless `to` is there. Makes the folder. The bytes go to a temporary file of this call
/// alone, which is then hard linked under the final name, so `to` appears whole or not at all and is never
/// replaced; of two launches at the same time one wins. Returns whether this call made `to`.
///
/// A file system that cannot make a hard link (exFAT, some network shares) is an error and nothing is copied
/// (see the module).
fn copy_new(from: &Path, to: &Path) -> io::Result<bool> {
    copy_new_with(from, to, |temp, to| fs::hard_link(temp, to))
}

/// [`copy_new`] with the function that links the temporary file under the final name (the tests give one that
/// fails like a file system without hard links).
fn copy_new_with(
    from: &Path,
    to: &Path,
    link: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<bool> {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let numbers = std::iter::repeat_with(|| COUNT.fetch_add(1, Ordering::Relaxed)).take(TEMP_TRIES);
    copy_new_numbered(from, to, link, numbers)
}

/// How many temporary names are tried before the copy is given up.
const TEMP_TRIES: usize = 8;

/// [`copy_new_with`] with the numbers that the temporary names are made of.
fn copy_new_numbered(
    from: &Path,
    to: &Path,
    link: impl FnOnce(&Path, &Path) -> io::Result<()>,
    numbers: impl Iterator<Item = usize>,
) -> io::Result<bool> {
    use std::io::Write;
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    let bytes = fs::read(from)?;
    // The name can be guessed, and the folder may be writable by others: the file is made with `create_new`,
    // which fails when anything (a symbolic link too) has the name, and written through that handle, so a link
    // that was put there is neither followed nor removed.
    let mut made = None;
    for number in numbers {
        let mut name = to.as_os_str().to_owned();
        name.push(format!(".copying-{}-{number}", std::process::id()));
        let path = PathBuf::from(name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                // From here the file is ours: it is removed when this function ends, however it ends (an
                // error, a panic). Never before: the guard must not remove somebody else's file.
                made = Some((TempFile(path), file));
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    let Some((temp, mut file)) = made else {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "no free name for a temporary file",
        ));
    };
    file.write_all(&bytes)?;
    drop(file);
    match link(&temp.0, to) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(io::Error::new(
            e.kind(),
            format!("the file system cannot make a hard link ({e})"),
        )),
    }
}

/// A temporary file that is removed when it goes out of scope.
struct TempFile(PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        // The file may be gone already, or never made: nothing more can be done about it.
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::location::ExeIni;

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "matsu-config-portable-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Sandbox(dir)
        }

        /// MultiUser=1 with the root at the user's folder (`home`), the program in `app`.
        fn env(&self) -> Environment {
            Environment {
                program_dir: Some(self.0.join("app")),
                home: Some(self.0.join("home")),
                exe_ini: std::sync::Arc::new(ExeIni::from_bytes(
                    b"[Settings]\nMultiUser=1\nUserRootFolder=1\n",
                )),
                ..Environment::default()
            }
        }

        fn portable(&self) -> PathBuf {
            self.0.join("app").join("matsu.ini")
        }

        fn private(&self) -> PathBuf {
            self.0.join("home").join("matsu-editor").join("matsu.ini")
        }

        fn write_portable(&self, text: &str) {
            fs::create_dir_all(self.0.join("app")).unwrap();
            fs::write(self.portable(), text).unwrap();
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    #[test]
    fn the_first_start_copies_once_and_keeps_the_original() {
        let sb = Sandbox::new("once");
        sb.write_portable("[Common]\nx=1\n");
        let out = copy_to_user_place(Os::Windows, &sb.env());
        assert_eq!(
            out,
            Outcome::Copied {
                from: sb.portable(),
                to: sb.private()
            }
        );
        assert!(out.notice().is_some());
        assert_eq!(fs::read_to_string(sb.private()).unwrap(), "[Common]\nx=1\n");
        assert_eq!(
            fs::read_to_string(sb.portable()).unwrap(),
            "[Common]\nx=1\n"
        );
        // the next start does nothing, also when the original changed
        sb.write_portable("[Common]\nx=2\n");
        assert_eq!(
            copy_to_user_place(Os::Windows, &sb.env()),
            Outcome::NotNeeded
        );
        assert_eq!(fs::read_to_string(sb.private()).unwrap(), "[Common]\nx=1\n");
        // no temporary file is left
        let left = fs::read_dir(sb.private().parent().unwrap())
            .unwrap()
            .count();
        assert_eq!(left, 1);
    }

    #[test]
    fn an_existing_user_file_is_never_overwritten() {
        let sb = Sandbox::new("keep");
        sb.write_portable("[Common]\nx=1\n");
        fs::create_dir_all(sb.private().parent().unwrap()).unwrap();
        fs::write(sb.private(), "mine").unwrap();
        assert_eq!(copy_to_user_place(Os::Linux, &sb.env()), Outcome::NotNeeded);
        assert_eq!(fs::read_to_string(sb.private()).unwrap(), "mine");
        // not even an empty one
        fs::write(sb.private(), "").unwrap();
        assert_eq!(copy_to_user_place(Os::Linux, &sb.env()), Outcome::NotNeeded);
        assert_eq!(fs::read_to_string(sb.private()).unwrap(), "");
    }

    #[test]
    fn nothing_is_copied_without_multi_user_or_without_an_original() {
        let sb = Sandbox::new("none");
        // no original
        assert_eq!(copy_to_user_place(Os::Linux, &sb.env()), Outcome::NotNeeded);
        assert!(!sb.private().exists());
        sb.write_portable("x");
        let mut off = sb.env();
        off.exe_ini = std::sync::Arc::new(ExeIni::from_bytes(b"[Settings]\nMultiUser=0\n"));
        assert_eq!(copy_to_user_place(Os::Linux, &off), Outcome::NotNeeded);
        off.exe_ini = Default::default();
        assert_eq!(copy_to_user_place(Os::Linux, &off), Outcome::NotNeeded);
        assert!(!sb.private().exists());
    }

    #[test]
    fn a_profile_is_copied_from_and_to_its_sub_folder() {
        let sb = Sandbox::new("profile");
        fs::create_dir_all(sb.0.join("app").join("work")).unwrap();
        fs::write(sb.0.join("app").join("work").join("matsu.ini"), "w").unwrap();
        let mut env = sb.env();
        env.profile_name = Some("work".to_owned());
        let out = copy_to_user_place(Os::Linux, &env);
        let to =
            sb.0.join("home")
                .join("matsu-editor")
                .join("work")
                .join("matsu.ini");
        assert!(matches!(out, Outcome::Copied { .. }));
        assert_eq!(fs::read_to_string(to).unwrap(), "w");
    }

    #[test]
    fn a_file_system_without_hard_links_copies_nothing_and_says_so() {
        let sb = Sandbox::new("nolink");
        sb.write_portable("[Common]\nx=1\n");
        fs::create_dir_all(sb.private().parent().unwrap()).unwrap();
        let unsupported = |_: &Path, _: &Path| Err(io::Error::from(io::ErrorKind::Unsupported));
        let err = copy_new_with(&sb.portable(), &sb.private(), unsupported).unwrap_err();
        assert!(err.to_string().contains("hard link"), "{err}");
        // no target, no temporary file, the original as it was
        assert!(!sb.private().exists());
        assert_eq!(
            fs::read_dir(sb.private().parent().unwrap())
                .unwrap()
                .count(),
            0
        );
        assert_eq!(
            fs::read_to_string(sb.portable()).unwrap(),
            "[Common]\nx=1\n"
        );
        // through the whole start: the message has both paths and says that it can be copied by hand
        let out = copy_to_user_place_with(Os::Linux, &sb.env(), |from, to| {
            copy_new_with(from, to, unsupported)
        });
        let Outcome::Failed { from, to, .. } = &out else {
            panic!("{out:?}");
        };
        assert_eq!((from, to), (&sb.portable(), &sb.private()));
        let notice = out.notice().unwrap();
        assert!(notice.contains(&sb.portable().display().to_string()));
        assert!(notice.contains(&sb.private().display().to_string()));
        assert!(notice.contains("手でコピー"));
        assert!(!sb.private().exists());
        // a target that is there is never replaced, and that is not an error
        fs::write(sb.private(), "faster").unwrap();
        let exists = |_: &Path, _: &Path| Err(io::Error::from(io::ErrorKind::AlreadyExists));
        assert!(!copy_new_with(&sb.portable(), &sb.private(), exists).unwrap());
        assert_eq!(fs::read_to_string(sb.private()).unwrap(), "faster");
    }

    /// A symbolic link with the name of the temporary file is not followed (the file it points to is not
    /// truncated) and not removed; the next name is used.
    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_with_the_temporary_name_is_neither_followed_nor_removed() {
        let sb = Sandbox::new("symlink");
        sb.write_portable("[Common]\nx=1\n");
        let dir = sb.private().parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();
        let outside = sb.0.join("outside.txt");
        fs::write(&outside, "precious").unwrap();
        let name = |n: usize| {
            let mut name = sb.private().into_os_string();
            name.push(format!(".copying-{}-{n}", std::process::id()));
            PathBuf::from(name)
        };
        std::os::unix::fs::symlink(&outside, name(7)).unwrap();
        let real = |temp: &Path, to: &Path| fs::hard_link(temp, to);
        assert!(
            copy_new_numbered(&sb.portable(), &sb.private(), real, [7, 8].into_iter()).unwrap()
        );
        assert_eq!(fs::read_to_string(&outside).unwrap(), "precious");
        assert!(
            fs::symlink_metadata(name(7))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(!name(8).exists());
        assert_eq!(fs::read_to_string(sb.private()).unwrap(), "[Common]\nx=1\n");
        // when every name is taken the copy fails, and nothing is touched
        fs::remove_file(sb.private()).unwrap();
        std::os::unix::fs::symlink(&outside, name(9)).unwrap();
        let err =
            copy_new_numbered(&sb.portable(), &sb.private(), real, [7, 9].into_iter()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&outside).unwrap(), "precious");
        assert!(
            fs::symlink_metadata(name(7))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::symlink_metadata(name(9))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(!sb.private().exists());
    }

    #[test]
    fn the_temporary_file_is_removed_when_the_link_panics() {
        let sb = Sandbox::new("panic");
        sb.write_portable("x");
        fs::create_dir_all(sb.private().parent().unwrap()).unwrap();
        let dir = sb.private().parent().unwrap().to_path_buf();
        let (from, to) = (sb.portable(), sb.private());
        let result = std::panic::catch_unwind(|| {
            let _ = copy_new_with(&from, &to, |_, _| panic!("link"));
        });
        assert!(result.is_err());
        assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
    }

    #[test]
    fn a_failed_copy_leaves_both_untouched_and_says_so() {
        let sb = Sandbox::new("fail");
        sb.write_portable("[Common]\nx=1\n");
        // a file where the folder of the per-user file should be: the folder cannot be made
        fs::create_dir_all(sb.0.join("home")).unwrap();
        fs::write(sb.0.join("home").join("matsu-editor"), "in the way").unwrap();
        let out = copy_to_user_place(Os::Linux, &sb.env());
        assert!(matches!(out, Outcome::Failed { .. }), "{out:?}");
        assert!(out.notice().unwrap().contains("初期の設定"));
        assert_eq!(
            fs::read_to_string(sb.portable()).unwrap(),
            "[Common]\nx=1\n"
        );
        assert_eq!(
            fs::read_to_string(sb.0.join("home").join("matsu-editor")).unwrap(),
            "in the way"
        );
        assert!(!sb.private().exists());
        // the settings that the start then reads are the defaults: there is no file
        assert!(
            location::find_existing(&location::candidate_paths(Os::Linux, &sb.env())).is_none()
        );
    }
}
