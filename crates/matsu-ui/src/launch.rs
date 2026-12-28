//! Starting MATSU Editor: one process for each settings file ([ADR-0016]).
//!
//! `matsu [--separate-process] [Sakura's options] [--] [path...]`. A launch first looks for a MATSU
//! Editor that runs with the same settings file (`matsu_platform::instance`). If there is one, the
//! launch hands it the arguments and the working folder, and ends. If not, it becomes the one that
//! others hand their launches to. Either way, the files named on a command line, the files of a
//! later launch, and the files that macOS sends to a running application (Finder, the Dock) all
//! arrive as an [`OpenRequest`] at the same place: `file_ops::windows::open_from_outside`.
//!
//! The arguments are read where the documents are opened: a handed-over launch brings its
//! arguments as they are, and the process that receives them reads them
//! (`command_line`, Sakura's options). The one option that has to be read
//! before that is `-PROF=`, because the profile decides the settings file, and the settings file
//! decides which running MATSU Editor a launch joins (as Sakura's profiles do).
//!
//! `--separate-process` runs this launch as a process of its own, without looking for another and
//! without being found (tests and development). `--` ends the options, so that a file whose name
//! starts with `-` can be opened; it is kept in the arguments that are handed over, because the
//! receiver reads them again.
//!
//! [ADR-0016]: https://github.com/stofu5678/matsu_editor/blob/main/docs/adr/0016-single-instance.md

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use matsu_i18n::Language;
use matsu_platform::instance::{Joined, Key, Request};

use crate::command_line::{self, CommandLine};

/// The option that runs a launch as a process of its own.
pub const SEPARATE_PROCESS: &str = "--separate-process";

/// What to open: the files of a command line, of a later launch, or of the OS. No file means one
/// new, empty window (Sakura: a launch without a file, `CControlTray::OpenNewEditor`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRequest {
    pub paths: Vec<PathBuf>,
    /// Sakura's options of the command line (the files are in `paths`).
    pub(crate) options: CommandLine,
    /// The working folder of the launch, for what the options name without a place (the macro,
    /// the folder of a Grep). Empty for the OS: the folder of this process.
    pub(crate) cwd: PathBuf,
}

impl OpenRequest {
    /// The request of a launch: relative files are in the launch's working folder, and the
    /// options are read (`command_line::parse_with`, with the response file `-@=` read from
    /// the working folder too).
    pub fn from_launch(request: &Request) -> OpenRequest {
        let mut options = command_line::parse_with(&request.args, &mut |path| {
            let bytes = std::fs::read(request.cwd.join(path)).ok()?;
            Some(command_line::response_text(&bytes))
        });
        let paths = std::mem::take(&mut options.files)
            .iter()
            .map(|file| request.cwd.join(file))
            .collect();
        OpenRequest {
            paths,
            options,
            cwd: request.cwd.clone(),
        }
    }

    /// The files of the URLs that macOS passes to a running application. Only `file:` URLs count.
    pub fn from_urls(urls: &[String]) -> OpenRequest {
        OpenRequest {
            paths: urls.iter().filter_map(|u| path_of_file_url(u)).collect(),
            options: CommandLine::default(),
            cwd: PathBuf::new(),
        }
    }
}

/// The arguments without `--separate-process` (before a `--`), and whether it was among them.
pub fn split_options(args: Vec<OsString>) -> (bool, Vec<OsString>) {
    let mut separate = false;
    let mut rest = Vec::new();
    let mut options_end = false;
    for arg in args {
        if options_end {
            rest.push(arg);
        } else if arg == "--" {
            options_end = true;
            rest.push(arg);
        } else if arg == SEPARATE_PROCESS {
            separate = true;
        } else {
            rest.push(arg);
        }
    }
    (separate, rest)
}

/// `file:///Users/me/a%20b.txt` is `/Users/me/a b.txt`. Another kind of URL is no file.
pub(crate) fn path_of_file_url(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    // `file://localhost/path`: the host is this machine. Any other host is not a local file.
    let path = match rest.find('/') {
        Some(0) => rest,
        Some(i) if rest[..i].eq_ignore_ascii_case("localhost") => &rest[i..],
        _ => return None,
    };
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let mut bytes = Vec::with_capacity(path.len());
    let raw = path.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%'
            && let Some(hex) = raw.get(i + 1..i + 3)
            && let Ok(hex) = std::str::from_utf8(hex)
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            bytes.push(byte);
            i += 3;
        } else {
            bytes.push(raw[i]);
            i += 1;
        }
    }
    Some(PathBuf::from(String::from_utf8_lossy(&bytes).into_owned()))
}

/// The internal argument that the uninstaller passes: removes the file associations that the type
/// list made, for the current user, and ends. Not an option of the command line for users.
pub const REMOVE_ASSOCIATIONS: &str = "--remove-associations";

/// Whether the arguments are the uninstaller's call (the only argument).
fn is_remove_associations(args: &[OsString]) -> bool {
    matches!(args, [only] if only == REMOVE_ASSOCIATIONS)
}

/// [`REMOVE_ASSOCIATIONS`]: the exit code, 0 when everything went well and 1 otherwise. What failed goes to
/// the standard error (the uninstaller logs the code only).
fn remove_associations() -> i32 {
    match matsu_platform::file_association::remove_all_from_system() {
        Ok(report) if report.failed.is_empty() => 0,
        Ok(report) => {
            for (ext, error) in &report.failed {
                eprintln!("{REMOVE_ASSOCIATIONS}: .{}: {error}", ext.as_str());
            }
            1
        }
        Err(error) => {
            eprintln!("{REMOVE_ASSOCIATIONS}: {error}");
            1
        }
    }
}

/// The environment variable with the language of the texts (`ja`, `en`), to look at a translation while the texts
/// move to `matsu-i18n` (ADR-0036). Not for users, who get a setting when every text has moved: until then the rest
/// of the program stays Japanese.
const LANGUAGE_ENV: &str = "MATSU_LANGUAGE";

/// The language that [`LANGUAGE_ENV`] asks for: none when it is not set or is empty, and (told on the standard
/// error) when MATSU Editor does not have it.
fn language_of_env(value: Option<&OsStr>) -> Option<Language> {
    let value = value.filter(|value| !value.is_empty())?;
    let language = value.to_str().and_then(Language::from_tag);
    if language.is_none() {
        let value = value.display();
        eprintln!(
            "matsu: {LANGUAGE_ENV}={value}: MATSU Editor does not have this language; ignored"
        );
    }
    language
}

/// Runs MATSU Editor for a command line (the arguments after the program name) until the last window
/// closes. Returns at once if the arguments were handed to a MATSU Editor that is running already.
pub fn launch(args: Vec<OsString>) {
    // The uninstaller's call (`packaging/windows/matsu.iss`): no window, no settings, no editor.
    if is_remove_associations(&args) {
        std::process::exit(remove_associations());
    }
    // Before the first text is shown, by the process of the profile manager below too.
    if let Some(language) = language_of_env(std::env::var_os(LANGUAGE_ENV).as_deref()) {
        matsu_i18n::set_language(language);
    }
    // The process that shows the profile manager alone, for the launch that waits for it
    // (`profile_manager::startup`).
    if crate::profile_manager::startup::is_picker(&args) {
        crate::profile_manager::startup::run_picker();
        return;
    }
    // Before anything that GPUI logs: `MATSU_FONT_DIAGNOSTICS` installs the logger (and nothing
    // otherwise).
    let diagnostics = crate::font_diagnostics::install_from_env();
    // `MATSU_GPU_DIAGNOSTICS`: the same logger, and a line about the graphics memory (see `report`).
    let diagnostics = crate::gpu_diagnostics::install_from_env() || diagnostics;
    let (separate, args) = split_options(args);
    // Saves ask the OS for the free space before they write (ADR-0020, chapter 4).
    matsu_core::file::set_default_free_space_probe(Some(matsu_core::file::FreeSpaceProbe(
        matsu_platform::free_space::available,
    )));
    let request = Request::from_current_process(args);
    let (tx, rx) = async_channel::unbounded();
    let mut first = OpenRequest::from_launch(&request);
    // The digits in the name of this program choose the encoding (`ParseKanjiCodeFromFileName`).
    // A launch that is handed to a running MATSU Editor has lost its program name: only this
    // process reads it.
    if let Some(program) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.file_name().map(|n| n.to_string_lossy().into_owned()))
    {
        first.options.default_code_from_program(&program);
    }
    // A Grep to the standard output (`-GOPT=U`) writes to the standard output of this process: it is not
    // handed to the MATSU Editor that is running, whose output is somewhere else.
    let separate = separate || first.options.greps_to_stdout();
    // The profile: `-PROF=`, or the default one of `matsu_prof.ini`, or the one the user picks in the profile
    // manager (`-PROFMGR`). Closing the manager ends the launch, as in Sakura.
    let headless = first.options.greps_to_stdout();
    if !crate::profile_manager::startup::settle(&mut first.options, headless) {
        return;
    }
    // `-PROF=`: before anything looks for the settings file.
    choose_profile(&first.options);
    // A profile with a name is marked as in use while this process runs (the profile manager refuses to
    // rename or delete it). Before the settings of the profile or anything else of it is read: the mark
    // is made under the lock that a rename holds, so the two are ordered (`in_use::mark_ordered`).
    crate::profile_manager::in_use::mark_this_process();
    // The settings of the old name are copied to the new places before the file is read.
    crate::settings::migrate_old_settings();
    // The store of the settings file: the one way every reader and writer of `matsu.ini` goes through while the program
    // runs (`matsu_config::ini_store`). Made here, where the file is first read.
    let store = crate::settings::open_store();
    // The one-liners that were marked for a generative AI move to `[AI]` (ADR-0035), still before the file is read.
    crate::ai_send::startup::move_at_start(store.as_ref());
    // The files of this command line come first, through the entry that the others use.
    tx.send_blocking(first).ok();
    // The one read of the file at the start: `UserSettings` is built from what the store reads.
    let user = crate::settings::UserSettings::load(store.as_ref());
    let _receiver = if separate {
        None
    } else {
        match join(&user, &request, tx.clone()) {
            Some(Joined::Delivered) => {
                if diagnostics {
                    eprintln!(
                        "matsu: the files were handed to the MATSU Editor that is running; no font \
                         diagnostics are printed (end it first, or add --separate-process)"
                    );
                }
                crate::profile_manager::in_use::release();
                return;
            }
            Some(Joined::Receiver(receiver)) => Some(receiver),
            Some(Joined::Standalone(why)) => {
                eprintln!("matsu: {why}; running as a process of its own");
                None
            }
            None => {
                eprintln!("matsu: no place for the settings file; running as a process of its own");
                None
            }
        }
    };
    // The `PATH` of the login shell is read while the window is made (macOS, not from a terminal).
    matsu_platform::login_path::start();
    crate::app::run(user, store, tx, rx);
}

/// `-PROF=name`: the settings file of the profile, a sub folder of the places for `matsu.ini`
/// (`matsu_config::location`). A name that is empty is the default profile; one that would leave
/// the folder is refused. `-PROFMGR` was read before this (`profile_manager::startup::settle`).
fn choose_profile(options: &CommandLine) {
    match options.profile.as_deref() {
        None | Some("") => {}
        Some(name) => match command_line::valid_profile_name(name) {
            Some(name) => {
                matsu_config::location::set_process_profile_name(name);
            }
            None => eprintln!("matsu: -PROF={name}: not a name for a folder; ignored"),
        },
    }
}

/// Looks for the MATSU Editor of the settings file `user` uses, and becomes it or reaches it.
/// `None` if the OS has no place for the settings file, so that nothing names the process.
fn join(
    user: &crate::settings::UserSettings,
    request: &Request,
    tx: async_channel::Sender<OpenRequest>,
) -> Option<Joined> {
    let file = crate::settings::history_file(user)?;
    let key = Key::for_settings_file(&file);
    let handler = Box::new(move |later: Request| {
        // The UI thread takes it from the channel; this thread only passes it on.
        tx.send_blocking(OpenRequest::from_launch(&later)).is_ok()
    });
    Some(matsu_platform::instance::join(&key, request, handler))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    #[test]
    fn the_separate_process_option_is_taken_out() {
        let (separate, rest) = split_options(os(&["a.txt", SEPARATE_PROCESS, "b.txt"]));
        assert!(separate);
        assert_eq!(rest, os(&["a.txt", "b.txt"]));
        let (separate, rest) = split_options(os(&["a.txt"]));
        assert!(!separate);
        assert_eq!(rest, os(&["a.txt"]));
    }

    #[test]
    fn the_uninstallers_argument_is_the_only_argument() {
        assert!(is_remove_associations(&os(&["--remove-associations"])));
        assert!(!is_remove_associations(&os(&[])));
        assert!(!is_remove_associations(&os(&[
            "--remove-associations",
            "a.txt"
        ])));
        assert!(!is_remove_associations(&os(&[
            "a.txt",
            REMOVE_ASSOCIATIONS
        ])));
        assert!(!is_remove_associations(&os(&["--remove-association"])));
    }

    #[test]
    fn the_language_variable_names_a_language_that_there_is() {
        let language = |value: &str| language_of_env(Some(OsStr::new(value)));
        assert_eq!(language("en"), Some(Language::English));
        assert_eq!(language("ja"), Some(Language::Japanese));
        assert_eq!(language("xx"), None);
        assert_eq!(language(""), None);
        assert_eq!(language_of_env(None), None);
    }

    #[test]
    fn after_two_dashes_everything_is_a_file() {
        let (separate, rest) = split_options(os(&["--", SEPARATE_PROCESS, "--", "-x"]));
        assert!(!separate);
        // the `--` stays: the process that reads the arguments needs it
        assert_eq!(rest, os(&["--", SEPARATE_PROCESS, "--", "-x"]));
    }

    #[test]
    fn relative_files_of_a_launch_are_in_its_working_folder() {
        let cwd = if cfg!(windows) { r"C:\work" } else { "/work" };
        let absolute = if cfg!(windows) {
            r"D:\x\y.txt"
        } else {
            "/x/y.txt"
        };
        let request = Request {
            cwd: PathBuf::from(cwd),
            args: os(&["a.txt", absolute, "", "日本語.txt"]),
        };
        let open = OpenRequest::from_launch(&request);
        assert_eq!(
            open.paths,
            [
                Path::new(cwd).join("a.txt"),
                PathBuf::from(absolute),
                Path::new(cwd).join("日本語.txt"),
            ]
        );
    }

    /// The real path of a launch: the sender (`Request::from_launch_in`, which `launch` calls with the
    /// working folder) glues the arguments of a name with blanks that was not quoted and makes them
    /// absolute, and `from_launch` reads the result. The folder has a blank in its own name, as the
    /// one that failed on Windows (`C:\tmp\my dir`).
    #[test]
    fn an_unquoted_name_with_blanks_opens_one_file_through_the_whole_path() {
        let dir = tempfile::Builder::new()
            .prefix("my dir ")
            .tempdir()
            .unwrap();
        std::fs::write(dir.path().join("my notes.txt"), b"x").unwrap();
        std::fs::write(dir.path().join("b.txt"), b"x").unwrap();
        let request = Request::from_launch_in(
            dir.path().to_owned(),
            os(&["my", "notes.txt", "-X=3", "b.txt"]),
        );
        let open = OpenRequest::from_launch(&request);
        assert_eq!(
            open.paths,
            [dir.path().join("my notes.txt"), dir.path().join("b.txt")]
        );
        assert_eq!(open.options.caret_x, Some(2));
        // a launch handed to a running MATSU Editor travels as bytes and is read the same way
        let sent = Request::decode(&request.encode()[4..]).unwrap();
        assert_eq!(OpenRequest::from_launch(&sent).paths, open.paths);
    }

    #[test]
    fn a_launch_without_files_opens_no_path() {
        let request = Request {
            cwd: PathBuf::from("/work"),
            args: Vec::new(),
        };
        assert!(OpenRequest::from_launch(&request).paths.is_empty());
    }

    #[test]
    fn file_urls_become_paths() {
        let urls = [
            "file:///Users/me/a%20b.txt".to_owned(),
            "file://localhost/tmp/%E6%97%A5%E6%9C%AC.txt".to_owned(),
            "file:///tmp/100%25.txt".to_owned(),
            "file:///tmp/broken%2.txt".to_owned(),
            "https://example.com/a.txt".to_owned(),
            "file://server/share/a.txt".to_owned(),
            "file:relative.txt".to_owned(),
        ];
        assert_eq!(
            OpenRequest::from_urls(&urls).paths,
            [
                PathBuf::from("/Users/me/a b.txt"),
                PathBuf::from("/tmp/日本.txt"),
                PathBuf::from("/tmp/100%.txt"),
                PathBuf::from("/tmp/broken%2.txt"),
            ]
        );
    }
}
