//! Where MATSU Editor's settings file `matsu.ini` is.
//!
//! Sakura keeps its own file like this (`sakura_core/_main/CControlProcess.cpp`, `GetIniFileName` and
//! `GetPrivateIniFileName`; `sakura_core/env/CShareData_IO.cpp`, `GetIniFileNameForIO`):
//!
//! 1. Normally it is `sakura.ini` next to `sakura.exe` (in a sub folder with the profile name, if the
//!    command line has `-PROF`).
//! 2. If `sakura.exe.ini` next to the exe has `[Settings] MultiUser=1`, it is
//!    `<root>\<UserSubFolder>\sakura.ini`, where `UserSubFolder` defaults to `sakura` and the root is
//!    `%APPDATA%` (`UserRootFolder` 0, the default), the user's folder (1), Documents (2) or the Desktop
//!    folder in the user's folder (3).
//! 3. Reading prefers the multi-user file when it exists (`GetIniFileNameForIO`).
//!
//! MATSU Editor uses the same format but its own file name and folders, so that it never reads or overwrites
//! Sakura's file (the user's decision, 2026-10-15). [`sakura_ini_path`] only says where Sakura's file usually
//! is, for a later "import Sakura's settings" feature.
//!
//! The file next to the program that Sakura calls `sakura.exe.ini` is read too (the user's decisions of
//! 2026-11-25 and 2026-11-29, [`ExeIni`]): its name depends on the OS ([`exe_ini_path`]), and with it the
//! rules above apply to MATSU's own names and folders. Without it the list of [`candidate_paths`] below is
//! used, which is MATSU Editor's proposal. It is plain data, so it is easy to change.

use std::path::{Path, PathBuf};

use crate::private_profile::PrivateProfile;

/// The name of MATSU Editor's settings file.
pub const FILE_NAME: &str = "matsu.ini";

/// The folder name MATSU Editor uses for its settings file on every OS.
pub const APP_DIR: &str = "matsu-editor";

/// The folder name Sakura uses under `%APPDATA%`.
const SAKURA_DIR: &str = "sakura";

/// The name of Sakura's own settings file.
const SAKURA_FILE_NAME: &str = "sakura.ini";

/// The operating system, as far as the location is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Windows,
    MacOs,
    Linux,
}

impl Os {
    /// The OS this build runs on. Other Unix systems are treated like Linux.
    pub fn current() -> Self {
        if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::MacOs
        } else {
            Os::Linux
        }
    }
}

/// `UserRootFolder` of the `[Settings]` section of the file next to the program (`GetPrivateIniFileName`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UserRoot {
    /// 0 (and any value out of range, as `default:` of Sakura's `switch`): `%APPDATA%` on Windows, the OS's
    /// settings folder that MATSU uses without the file on macOS and Linux.
    #[default]
    Settings,
    /// 1: the user's folder.
    Home,
    /// 2: Documents.
    Documents,
    /// 3: the Desktop (in the user's folder; Sakura appends `Desktop` to `FOLDERID_Profile`).
    Desktop,
}

/// What the file next to the program says (`matsu.exe.ini`, `matsu.app.ini` or `matsu.bin.ini`, see
/// [`exe_ini_path`]). `ExeIni::default()` is "there is no such file".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExeIni {
    /// The file exists and could be read. Without it the usual places are used; with it and without
    /// [`multi_user`](Self::multi_user), the settings file is next to the program.
    pub present: bool,
    /// `[Settings] MultiUser`, a number that is not zero (`GetPrivateProfileInt`, default 0).
    pub multi_user: bool,
    /// `[Settings] UserRootFolder`.
    pub root: UserRoot,
    /// `[Settings] UserSubFolder`; `None` (not there or empty) is the default, MATSU's folder name.
    pub sub_folder: Option<String>,
}

impl ExeIni {
    /// The values of a file that is read, by the rules of `GetPrivateProfileString` and
    /// `GetPrivateProfileInt` (`private_profile`: case of the names and white space do not matter). A
    /// value that is not a number, or is out of range, is the default (`CControlProcess::GetIniFileName` and
    /// `GetPrivateIniFileName`).
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let file = PrivateProfile::parse(bytes);
        let root = match file.get_int("Settings", "UserRootFolder", 0) {
            1 => UserRoot::Home,
            2 => UserRoot::Documents,
            3 => UserRoot::Desktop,
            _ => UserRoot::Settings,
        };
        ExeIni {
            present: true,
            multi_user: file.get_int("Settings", "MultiUser", 0) != 0,
            root,
            sub_folder: file
                .get("Settings", "UserSubFolder")
                .filter(|v| !v.is_empty())
                .map(str::to_owned),
        }
    }

    /// Reads `path`. A file that is not there or cannot be read is [`ExeIni::default`].
    pub fn load(path: &Path) -> Self {
        std::fs::read(path).map_or_else(|_| ExeIni::default(), |bytes| Self::from_bytes(&bytes))
    }
}

/// The file next to the program, read once: it is decided when the process starts, and an edit applies after
/// a restart. Every later [`Environment::from_process`] has the same answer, so a read error or an edit during
/// the session cannot send later reads and writes to another `matsu.ini`.
static PROCESS_EXE_INI: std::sync::OnceLock<std::sync::Arc<ExeIni>> = std::sync::OnceLock::new();

/// The name of the file next to the program, and where it is, for the program `exe` on `os`
/// (the user's decision, 2026-11-29):
///
/// - Windows: `matsu.exe.ini` in the folder of `matsu.exe`.
/// - macOS: `matsu.app.ini` in the folder that holds the bundle (`MATSU Editor.app`), not inside it (a file
///   inside the bundle would break the signature). A program that is not in a bundle uses its own folder.
/// - Linux: `matsu.bin.ini` in the folder of the executable (`matsu.ini` would be the settings file itself).
pub fn exe_ini_path(os: Os, exe: &Path) -> Option<PathBuf> {
    program_dir(os, exe).map(|dir| dir.join(exe_ini_name(os)))
}

/// The name of the file next to the program on `os`.
pub fn exe_ini_name(os: Os) -> &'static str {
    match os {
        Os::Windows => "matsu.exe.ini",
        Os::MacOs => "matsu.app.ini",
        Os::Linux => "matsu.bin.ini",
    }
}

/// The folder "next to the program" on `os`: the folder of the executable, but on macOS the folder that
/// holds the `.app` bundle the executable is in.
pub fn program_dir(os: Os, exe: &Path) -> Option<PathBuf> {
    if os == Os::MacOs
        && let Some(bundle) = exe
            .ancestors()
            .find(|a| a.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")))
    {
        return bundle.parent().map(Path::to_path_buf);
    }
    exe.parent().map(Path::to_path_buf)
}

/// The folders the candidates are made from. Tests fill it by hand; [`Environment::from_process`] fills it
/// from the running process.
#[derive(Debug, Clone, Default)]
pub struct Environment {
    /// The folder of the executable.
    pub exe_dir: Option<PathBuf>,
    /// The folder "next to the program" ([`program_dir`]): `exe_dir`, but on macOS the folder that holds the
    /// bundle. Where the portable settings file of [`ExeIni`] is.
    pub program_dir: Option<PathBuf>,
    /// What the file next to the program says (read once per process, see [`Environment::from_process`]).
    pub exe_ini: std::sync::Arc<ExeIni>,
    /// The user's Documents folder (`UserRootFolder=2`).
    pub documents: Option<PathBuf>,
    /// The user's Desktop folder (`UserRootFolder=3`).
    pub desktop: Option<PathBuf>,
    /// The user's home folder (`%USERPROFILE%`, `$HOME`).
    pub home: Option<PathBuf>,
    /// `%APPDATA%` (Windows).
    pub app_data: Option<PathBuf>,
    /// `$XDG_CONFIG_HOME` (Linux).
    pub xdg_config_home: Option<PathBuf>,
    /// The profile name of `-PROF`; Sakura uses a sub folder with this name.
    pub profile_name: Option<String>,
    /// The folder of the profile of this process, when it was settled at the start
    /// ([`set_process_profile_dir`]): the settings file is looked for there and nowhere else. `None`
    /// looks for the file in the usual places.
    pub profile_dir: Option<PathBuf>,
}

/// The profile of this process (`-PROF=`), set once at the start.
static PROCESS_PROFILE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Makes `name` the profile of this process: [`Environment::from_process`] has it, so that every
/// place that looks for the settings file uses the sub folder of the profile. Only the first call
/// counts (the profile is chosen when the process starts); returns whether this call was it.
pub fn set_process_profile_name(name: &str) -> bool {
    PROCESS_PROFILE.set(name.to_owned()).is_ok()
}

/// The profile name of this process (`-PROF=`), or `None`. For a caller that needs only the name, so that it
/// does not build a whole [`Environment`] (which reads the folders and copies the file next to the program).
pub fn process_profile_name() -> Option<&'static str> {
    PROCESS_PROFILE.get().map(String::as_str)
}

/// The folder of the profile of this process, set once at the start.
static PROCESS_PROFILE_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Settles the folder of the profile of this process: [`Environment::from_process`] has it, and the
/// settings file is looked for there only (the folder depends on which files exist, so it is looked up
/// once, under the lock of the profile manager, and kept). Only the first call counts.
pub fn set_process_profile_dir(dir: PathBuf) -> bool {
    PROCESS_PROFILE_DIR.set(dir).is_ok()
}

impl Environment {
    /// Reads the environment of the running process, with the profile of
    /// [`set_process_profile_name`].
    pub fn from_process() -> Self {
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let home = var(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
        let os = Os::current();
        let exe = std::env::current_exe().ok();
        Environment {
            exe_dir: exe
                .as_deref()
                .and_then(|p| p.parent().map(Path::to_path_buf)),
            program_dir: exe.as_deref().and_then(|p| program_dir(os, p)),
            exe_ini: PROCESS_EXE_INI
                .get_or_init(|| {
                    std::sync::Arc::new(
                        exe.as_deref()
                            .and_then(|p| exe_ini_path(os, p))
                            .map_or_else(ExeIni::default, |p| ExeIni::load(&p)),
                    )
                })
                .clone(),
            documents: home.as_ref().map(|h| h.join("Documents")),
            desktop: home.as_ref().map(|h| h.join("Desktop")),
            home,
            app_data: var("APPDATA"),
            xdg_config_home: var("XDG_CONFIG_HOME").filter(|p| p.is_absolute()),
            profile_name: PROCESS_PROFILE.get().cloned(),
            profile_dir: PROCESS_PROFILE_DIR.get().cloned(),
        }
    }
}

pub(crate) fn with_profile(mut dir: PathBuf, env: &Environment, file_name: &str) -> PathBuf {
    if let Some(name) = env.profile_name.as_deref().filter(|n| !n.is_empty()) {
        dir.push(name);
    }
    dir.join(file_name)
}

/// The places to look for the settings file on `os`, best first.
///
/// - Windows: `<exe folder>\matsu.ini` (a portable copy), then `%APPDATA%\matsu-editor\matsu.ini`.
/// - macOS: `~/Library/Application Support/matsu-editor/matsu.ini`.
/// - Linux: `$XDG_CONFIG_HOME/matsu-editor/matsu.ini`, or `~/.config/matsu-editor/matsu.ini`.
pub fn candidate_paths(os: Os, env: &Environment) -> Vec<PathBuf> {
    candidate_paths_named(os, env, APP_DIR, FILE_NAME)
}

/// [`candidate_paths`] for another folder and file name. The migration from the old name reads the old
/// places with it (`crate::migrate_old_name`).
pub(crate) fn candidate_paths_named(
    os: Os,
    env: &Environment,
    app_dir: &str,
    file_name: &str,
) -> Vec<PathBuf> {
    // a profile whose folder was settled at the start has no other place
    if app_dir == APP_DIR
        && let (Some(name), Some(dir)) = (env.profile_name.as_deref(), &env.profile_dir)
        && !name.is_empty()
    {
        return vec![dir.join(file_name)];
    }
    if env.exe_ini.present {
        return exe_ini_candidates(os, env, app_dir, file_name);
    }
    default_candidates(os, env, app_dir, file_name)
}

/// The usual places, when there is no file next to the program.
fn default_candidates(os: Os, env: &Environment, app_dir: &str, file_name: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    match os {
        Os::Windows => {
            if let Some(dir) = &env.exe_dir {
                out.push(with_profile(dir.clone(), env, file_name));
            }
            if let Some(dir) = settings_root(os, env) {
                out.push(with_profile(dir.join(app_dir), env, file_name));
            }
        }
        Os::MacOs | Os::Linux => {
            if let Some(dir) = settings_root(os, env) {
                out.push(with_profile(dir.join(app_dir), env, file_name));
            }
        }
    }
    out
}

/// With the file next to the program (`GetIniFileName`): `MultiUser=0` has the settings file next to the
/// program and nowhere else; `MultiUser=1` has `<root>/<UserSubFolder>/matsu.ini` and nowhere else. Sakura
/// reads a file next to the program too when the multi-user file is not there yet (`GetIniFileNameForIO`);
/// MATSU does not, because it would then keep writing that file or lose its other sections (see the PR of
/// `matsu.exe.ini`).
fn exe_ini_candidates(os: Os, env: &Environment, app_dir: &str, file_name: &str) -> Vec<PathBuf> {
    let ini = &env.exe_ini;
    if !ini.multi_user {
        return env
            .program_dir
            .iter()
            .map(|dir| with_profile(dir.clone(), env, file_name))
            .collect();
    }
    let root = match ini.root {
        UserRoot::Settings => settings_root(os, env),
        UserRoot::Home => env.home.clone(),
        UserRoot::Documents => env.documents.clone(),
        UserRoot::Desktop => env.desktop.clone(),
    };
    let sub = ini.sub_folder.as_deref().unwrap_or(app_dir);
    root.map(|root| with_profile(root.join(sub), env, file_name))
        .into_iter()
        .collect()
}

/// The folder that is a program's own settings folder on `os`: `app_dir` in the OS's folder for the settings of
/// programs. The one owner of that fact: a caller that copies whole folders (the migration from the old name)
/// asks it, and does not decide by a folder's name, because the folder of a program, or the folder that holds a
/// macOS bundle, may have the same name as the settings folder.
pub(crate) fn own_settings_dir(os: Os, env: &Environment, app_dir: &str) -> Option<PathBuf> {
    settings_root(os, env).map(|root| root.join(app_dir))
}

/// The OS's folder for the settings of programs, without MATSU's own folder in it: `%APPDATA%`,
/// `~/Library/Application Support`, `$XDG_CONFIG_HOME` or `~/.config`.
fn settings_root(os: Os, env: &Environment) -> Option<PathBuf> {
    match os {
        Os::Windows => env.app_data.clone(),
        Os::MacOs => env
            .home
            .as_ref()
            .map(|h| h.join("Library").join("Application Support")),
        Os::Linux => env
            .xdg_config_home
            .clone()
            .or_else(|| env.home.as_ref().map(|h| h.join(".config"))),
    }
}

/// Where Sakura's own `sakura.ini` usually is, for a later import of Sakura's settings. Nothing reads or copies
/// it yet. On Windows this is the multi-user place (`%APPDATA%\sakura\sakura.ini`); Sakura's default, next to
/// `sakura.exe`, depends on where Sakura is installed and is not known here. Other systems have no Sakura.
pub fn sakura_ini_path(os: Os, env: &Environment) -> Option<PathBuf> {
    match os {
        Os::Windows => env
            .app_data
            .as_ref()
            .map(|d| d.join(SAKURA_DIR).join(SAKURA_FILE_NAME)),
        Os::MacOs | Os::Linux => None,
    }
}

/// The file to read: the first candidate that exists.
pub fn find_existing(candidates: &[PathBuf]) -> Option<&Path> {
    candidates
        .iter()
        .map(PathBuf::as_path)
        .find(|p| p.is_file())
}

/// The settings file among [`candidate_paths`]: the one that exists, else the one [`write_path`] gives.
/// `env.profile_name` says the profile. This is the rule for the current file only. What a caller needs to
/// know about "the settings file of a profile" is `migrate_old_name::settings_file`, which follows
/// the old product name's file too and delegates here when there is none; use that one.
pub fn settings_file(os: Os, env: &Environment) -> Option<PathBuf> {
    let candidates = candidate_paths(os, env);
    write_path(&candidates).map(Path::to_path_buf)
}

/// The file to write: the one that exists, or else the last candidate, which is the user's own folder
/// (a file next to the executable may be in a folder the user cannot write to).
pub fn write_path(candidates: &[PathBuf]) -> Option<&Path> {
    find_existing(candidates).or_else(|| candidates.last().map(PathBuf::as_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Environment {
        Environment {
            exe_dir: Some(PathBuf::from("/app")),
            home: Some(PathBuf::from("/home/u")),
            app_data: Some(PathBuf::from("/appdata")),
            xdg_config_home: None,
            profile_name: None,
            profile_dir: None,
            ..Environment::default()
        }
    }

    #[test]
    fn a_settled_profile_folder_is_the_only_place() {
        let mut e = env();
        e.profile_name = Some("work".to_owned());
        e.profile_dir = Some(PathBuf::from("/settled/work"));
        for os in [Os::Windows, Os::MacOs, Os::Linux] {
            assert_eq!(
                candidate_paths(os, &e),
                [PathBuf::from("/settled/work/matsu.ini")]
            );
        }
        // without a profile name the folder means nothing
        e.profile_name = None;
        assert_ne!(
            candidate_paths(Os::Linux, &e),
            [PathBuf::from("/settled/work/matsu.ini")]
        );
    }

    #[test]
    fn sakuras_own_file_is_only_named() {
        assert_eq!(
            sakura_ini_path(Os::Windows, &env()),
            Some(PathBuf::from("/appdata/sakura/sakura.ini"))
        );
        assert_eq!(sakura_ini_path(Os::Linux, &env()), None);
        // MATSU Editor's candidates never include Sakura's file.
        for os in [Os::Windows, Os::MacOs, Os::Linux] {
            let sakura = sakura_ini_path(os, &env());
            assert!(
                candidate_paths(os, &env())
                    .iter()
                    .all(|p| Some(p) != sakura.as_ref())
            );
        }
    }

    #[test]
    fn windows_looks_next_to_the_exe_then_in_appdata() {
        assert_eq!(
            candidate_paths(Os::Windows, &env()),
            [
                PathBuf::from("/app/matsu.ini"),
                PathBuf::from("/appdata/matsu-editor/matsu.ini")
            ]
        );
    }

    #[test]
    fn profile_name_is_a_sub_folder() {
        let mut e = env();
        e.profile_name = Some("work".to_owned());
        assert_eq!(
            candidate_paths(Os::Windows, &e),
            [
                PathBuf::from("/app/work/matsu.ini"),
                PathBuf::from("/appdata/matsu-editor/work/matsu.ini")
            ]
        );
    }

    #[test]
    fn macos_and_linux_use_the_user_folder() {
        assert_eq!(
            candidate_paths(Os::MacOs, &env()),
            [PathBuf::from(
                "/home/u/Library/Application Support/matsu-editor/matsu.ini"
            )]
        );
        assert_eq!(
            candidate_paths(Os::Linux, &env()),
            [PathBuf::from("/home/u/.config/matsu-editor/matsu.ini")]
        );
        let mut e = env();
        e.xdg_config_home = Some(PathBuf::from("/xdg"));
        assert_eq!(
            candidate_paths(Os::Linux, &e),
            [PathBuf::from("/xdg/matsu-editor/matsu.ini")]
        );
    }

    #[test]
    fn no_folders_no_candidates() {
        assert!(candidate_paths(Os::Linux, &Environment::default()).is_empty());
        assert_eq!(write_path(&[]), None);
    }

    fn ini(text: &str) -> ExeIni {
        ExeIni::from_bytes(text.as_bytes())
    }

    /// An environment with the file next to the program read from `text`.
    fn with_exe_ini(text: &str) -> Environment {
        let mut e = env();
        e.program_dir = e.exe_dir.clone();
        e.documents = Some(PathBuf::from("/home/u").join("Documents"));
        e.desktop = Some(PathBuf::from("/home/u").join("Desktop"));
        e.exe_ini = std::sync::Arc::new(ini(text));
        e
    }

    fn matsu_ini(dir: &[&str]) -> PathBuf {
        let mut p = PathBuf::new();
        for part in dir {
            p.push(part);
        }
        p.join("matsu.ini")
    }

    #[test]
    fn the_file_next_to_the_program_has_a_name_for_each_os() {
        let windows = Path::new("/p").join("matsu.exe");
        assert_eq!(
            exe_ini_path(Os::Windows, &windows),
            Some(Path::new("/p").join("matsu.exe.ini"))
        );
        let linux = Path::new("/opt").join("matsu");
        assert_eq!(
            exe_ini_path(Os::Linux, &linux),
            Some(Path::new("/opt").join("matsu.bin.ini"))
        );
        // macOS: next to the bundle, not inside it
        let mac = [
            "/Applications",
            "MATSU Editor.app",
            "Contents",
            "MacOS",
            "matsu",
        ]
        .iter()
        .collect::<PathBuf>();
        assert_eq!(
            exe_ini_path(Os::MacOs, &mac),
            Some(Path::new("/Applications").join("matsu.app.ini"))
        );
        // a program that is not in a bundle: its own folder
        assert_eq!(
            exe_ini_path(Os::MacOs, &linux),
            Some(Path::new("/opt").join("matsu.app.ini"))
        );
        assert_eq!(exe_ini_path(Os::Linux, Path::new("")), None);
    }

    #[test]
    fn the_values_of_the_file_follow_sakuras_defaults() {
        assert!(!ExeIni::default().present);
        // an empty file: there, and everything is the default
        assert_eq!(
            ini(""),
            ExeIni {
                present: true,
                ..ExeIni::default()
            }
        );
        let full = ini("[Settings]\nMultiUser=1\nUserRootFolder=2\nUserSubFolder=mine\n");
        assert!(full.multi_user);
        assert_eq!(full.root, UserRoot::Documents);
        assert_eq!(full.sub_folder.as_deref(), Some("mine"));
        // `GetPrivateProfileInt` gives a number that is not zero for any of these; not a number is 0
        assert!(ini("[Settings]\nMultiUser=7\n").multi_user);
        assert!(!ini("[Settings]\nMultiUser=abc\n").multi_user);
        assert!(!ini("[Settings]\nMultiUser=0\n").multi_user);
        // out of range is the default root, an empty sub folder the default sub folder
        for v in ["0", "4", "-1", "99", "x"] {
            let t = format!("[Settings]\nUserRootFolder={v}\nUserSubFolder=\n");
            assert_eq!(ini(&t).root, UserRoot::Settings, "{v}");
            assert_eq!(ini(&t).sub_folder, None);
        }
        // base 0, as `GetPrivateProfileInt` reads (see `private_profile::parse_int`)
        let hex = ini("[Settings]\nMultiUser=0x1\nUserRootFolder=0x2\n");
        assert!(hex.multi_user);
        assert_eq!(hex.root, UserRoot::Documents);
        // the section matters
        assert!(!ini("[Other]\nMultiUser=1\n").multi_user);
        // the rules of `GetPrivateProfile*`: case and white space do not matter
        let loose = ini(
            "[settings]\r\n multiuser = 1 \r\nUSERROOTFOLDER = 1\r\nusersubfolder = \"a b\"\r\n",
        );
        assert!(loose.multi_user);
        assert_eq!(loose.root, UserRoot::Home);
        assert_eq!(loose.sub_folder.as_deref(), Some("a b"));
    }

    #[test]
    fn a_file_that_is_missing_or_cannot_be_read_is_the_default() {
        let dir = std::env::temp_dir().join(format!("matsu-config-exeini-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(ExeIni::load(&dir.join("none.ini")), ExeIni::default());
        // a folder in the place of the file cannot be read
        assert_eq!(ExeIni::load(&dir), ExeIni::default());
        let file = dir.join("matsu.exe.ini");
        std::fs::write(&file, "[Settings]\r\nMultiUser=1\r\n").unwrap();
        assert!(ExeIni::load(&file).multi_user);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn without_the_file_the_places_stay_as_they_were() {
        let mut absent = with_exe_ini("");
        absent.exe_ini = Default::default();
        assert_eq!(
            candidate_paths(Os::Windows, &absent),
            [
                matsu_ini(&["/app"]),
                matsu_ini(&["/appdata", "matsu-editor"])
            ]
        );
        assert_eq!(
            candidate_paths(Os::Linux, &absent),
            [matsu_ini(&["/home/u", ".config", "matsu-editor"])]
        );
    }

    #[test]
    fn multi_user_off_puts_the_file_next_to_the_program_on_every_os() {
        let e = with_exe_ini("[Settings]\nMultiUser=0\n");
        for os in [Os::Windows, Os::MacOs, Os::Linux] {
            assert_eq!(candidate_paths(os, &e), [matsu_ini(&["/app"])]);
        }
        // macOS: the folder that holds the bundle
        let mut mac = e;
        mac.program_dir = Some(PathBuf::from("/Applications"));
        assert_eq!(
            candidate_paths(Os::MacOs, &mac),
            [matsu_ini(&["/Applications"])]
        );
        // no folder for the program: no place
        mac.program_dir = None;
        assert!(candidate_paths(Os::MacOs, &mac).is_empty());
    }

    #[test]
    fn multi_user_on_uses_the_root_and_the_sub_folder() {
        let on = |extra: &str| with_exe_ini(&format!("[Settings]\nMultiUser=1\n{extra}"));
        // root 0: the OS's settings folder, with MATSU's folder name
        let e = on("");
        assert_eq!(
            candidate_paths(Os::Windows, &e),
            [matsu_ini(&["/appdata", "matsu-editor"])]
        );
        assert_eq!(
            candidate_paths(Os::MacOs, &e),
            [matsu_ini(&[
                "/home/u",
                "Library",
                "Application Support",
                "matsu-editor"
            ])]
        );
        assert_eq!(
            candidate_paths(Os::Linux, &e),
            [matsu_ini(&["/home/u", ".config", "matsu-editor"])]
        );
        let mut xdg = e.clone();
        xdg.xdg_config_home = Some(PathBuf::from("/xdg"));
        assert_eq!(
            candidate_paths(Os::Linux, &xdg),
            [matsu_ini(&["/xdg", "matsu-editor"])]
        );
        // the other roots are the same on every OS
        for (value, parts) in [
            ("1", vec!["/home/u"]),
            ("2", vec!["/home/u", "Documents"]),
            ("3", vec!["/home/u", "Desktop"]),
        ] {
            let mut dir = parts.clone();
            dir.push("matsu-editor");
            let e = on(&format!("UserRootFolder={value}\n"));
            for os in [Os::Windows, Os::MacOs, Os::Linux] {
                assert_eq!(candidate_paths(os, &e), [matsu_ini(&dir)], "{value} {os:?}");
            }
        }
        // out of range: root 0
        assert_eq!(
            candidate_paths(Os::Windows, &on("UserRootFolder=9\n")),
            candidate_paths(Os::Windows, &e)
        );
        // the sub folder
        assert_eq!(
            candidate_paths(Os::Windows, &on("UserSubFolder=mine\n")),
            [matsu_ini(&["/appdata", "mine"])]
        );
        assert_eq!(
            candidate_paths(Os::Linux, &on("UserRootFolder=1\nUserSubFolder=\n")),
            [matsu_ini(&["/home/u", "matsu-editor"])]
        );
        // a root the environment does not have: no place
        let mut none = on("UserRootFolder=2\n");
        none.documents = None;
        assert!(candidate_paths(Os::Windows, &none).is_empty());
    }

    #[test]
    fn a_profile_is_a_sub_folder_with_every_layout() {
        let profile = |mut e: Environment| {
            e.profile_name = Some("work".to_owned());
            e
        };
        assert_eq!(
            candidate_paths(Os::Windows, &profile(with_exe_ini("[Settings]\n"))),
            [matsu_ini(&["/app", "work"])]
        );
        let on = with_exe_ini("[Settings]\nMultiUser=1\nUserRootFolder=1\nUserSubFolder=mine\n");
        assert_eq!(
            candidate_paths(Os::Linux, &profile(on)),
            [matsu_ini(&["/home/u", "mine", "work"])]
        );
        // a profile folder that was settled at the start is still the only place
        let mut settled = profile(with_exe_ini("[Settings]\nMultiUser=1\n"));
        settled.profile_dir = Some(PathBuf::from("/settled/work"));
        assert_eq!(
            candidate_paths(Os::Linux, &settled),
            [matsu_ini(&["/settled/work"])]
        );
    }

    #[test]
    fn with_multi_user_only_the_user_file_is_read_even_when_a_file_next_to_the_program_exists() {
        // Sakura reads the multi-user file when it exists (`GetIniFileNameForIO`); MATSU has only that one
        // place, so a file next to the program can never win over it.
        let dir =
            std::env::temp_dir().join(format!("matsu-config-exeini-order-{}", std::process::id()));
        let (portable, private) = (dir.join("app"), dir.join("home"));
        std::fs::create_dir_all(&portable).unwrap();
        std::fs::create_dir_all(private.join("matsu-editor")).unwrap();
        std::fs::write(portable.join("matsu.ini"), "").unwrap();
        std::fs::write(private.join("matsu-editor").join("matsu.ini"), "").unwrap();
        let mut e = with_exe_ini("[Settings]\nMultiUser=1\nUserRootFolder=1\n");
        e.program_dir = Some(portable);
        e.home = Some(private.clone());
        let candidates = candidate_paths(Os::Windows, &e);
        assert_eq!(candidates, [private.join("matsu-editor").join("matsu.ini")]);
        assert_eq!(find_existing(&candidates), Some(candidates[0].as_path()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn existing_file_wins_and_new_files_go_to_the_user_folder() {
        let dir = std::env::temp_dir().join(format!("matsu-config-loc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.ini");
        let b = dir.join("b.ini");
        let list = [a.clone(), b.clone()];
        assert_eq!(find_existing(&list), None);
        assert_eq!(write_path(&list), Some(b.as_path()));
        std::fs::write(&a, "").unwrap();
        assert_eq!(find_existing(&list), Some(a.as_path()));
        assert_eq!(write_path(&list), Some(a.as_path()));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
