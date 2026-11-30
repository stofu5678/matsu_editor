//! What the type list does on macOS, over a [`Workspace`] (the real one is `NSWorkspace`, in
//! `real`; the tests fake it).
//!
//! * Reading: for every type of the extensions, ask the system which application opens it
//!   (`urlForApplication(toOpen:)`) and which applications can (`urlsForApplications(toOpen:)`).
//!   Nothing is remembered: the check boxes show only what the system answers. 右クリックメニュー
//!   に追加 is "MATSU can open the type" (the declaration of `Info.plist`, which the package makes);
//!   ダブルクリックで開く is "the system opens it with MATSU".
//! * Turning ダブルクリックで開く on: `setDefaultApplication(at:toOpen:)` for each type. The system
//!   may ask the user to confirm, and answers later, once for each call; every call is made first
//!   and the answers are gathered, with a time limit.
//! * Turning it off: macOS has no "remove the default" (there is no call; the default is a setting
//!   of the user's, kept by Launch Services). The nearest thing is that the user chooses another
//!   application in Finder (Get Info, Open with, Change All). So the box cannot be turned off here
//!   (`file_association::can_turn_off`) and the dialog says how (ADR-0032, addendum for macOS).

use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::uti_map::is_candidate;
use crate::file_association::{
    Applied, CancelFlag, Change, Ext, TypeOutcome, TypeState, extensions_of,
};

/// How long the answers of `setDefaultApplication` are waited for. The system may be waiting for the
/// user to confirm, and asks once for each call, so this is long; what has not answered by then is
/// reported as not answered (and may still take effect later).
#[cfg(target_os = "macos")]
pub(crate) const ANSWER_LIMIT: Duration = Duration::from_secs(120);

/// A type that the system has for an extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ContentType {
    /// The identifier (`public.plain-text`, `dyn.…` when nobody declares the extension).
    pub(crate) identifier: String,
    /// Does it conform to `public.text`? The types that MATSU may become the default of are text.
    pub(crate) is_text: bool,
}

/// Called with the result of one `setDefaultApplication`: `Err` carries the system's own message.
pub(crate) type Done = Box<dyn FnOnce(Result<(), String>) + Send>;

/// The calls of macOS that the flows need.
pub(crate) trait Workspace {
    /// Can this macOS do it at all? (`setDefaultApplication(at:toOpen:)` for a content type is
    /// macOS 12; `LSMinimumSystemVersion` of the app is 11.)
    fn check(&self) -> io::Result<()>;
    /// The app bundle of the running program, or `None` when it does not run from `….app`.
    fn bundle(&self) -> Option<PathBuf>;
    /// `UTType(filenameExtension:conformingTo: .data)`.
    fn content_type(&self, ext: &Ext) -> Option<ContentType>;
    /// `urlForApplication(toOpen:)`: the application that opens files of the type.
    fn default_app(&self, type_id: &str) -> Option<PathBuf>;
    /// `urlsForApplications(toOpen:)`: the applications that can open files of the type.
    fn apps_for(&self, type_id: &str) -> Vec<PathBuf>;
    /// Starts `setDefaultApplication(at: app, toOpenContentType:)`; the answer comes through `done`,
    /// from any thread, later (or never).
    fn set_default(&self, app: &Path, type_id: &str, done: Done);
}

/// The bundle that a program path is inside: `<name>.app/Contents/MacOS/<program>`.
pub(crate) fn app_bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    let is_app = macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && app.extension()? == "app";
    is_app.then(|| app.to_path_buf())
}

/// Are the two paths the same application? Links are followed where the paths exist.
fn same_app(a: &Path, b: &Path) -> bool {
    let a = std::fs::canonicalize(a).unwrap_or_else(|_| a.to_path_buf());
    let b = std::fs::canonicalize(b).unwrap_or_else(|_| b.to_path_buf());
    a == b
}

/// The name of an application as the user knows it: the file name without `.app`.
fn app_name(app: &Path) -> String {
    app.file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

/// The types of the extensions of a type of the list: each once, in the order of the list. The
/// extensions that cannot have a type are left out; the ones the system gives no text type are
/// returned as the second list, with the extension.
fn types_of(ws: &dyn Workspace, type_exts: &str) -> (Vec<ContentType>, Vec<Ext>) {
    let mut types: Vec<ContentType> = Vec::new();
    let mut refused = Vec::new();
    for ext in extensions_of(type_exts).into_iter().filter(is_candidate) {
        match ws.content_type(&ext) {
            Some(ct) if ct.is_text => {
                if !types.iter().any(|t| t.identifier == ct.identifier) {
                    types.push(ct);
                }
            }
            _ => refused.push(ext),
        }
    }
    (types, refused)
}

fn not_a_bundle() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        "MATSU Editor is not running from an app (…app/Contents/MacOS), so macOS does not know it",
    )
}

/// What the check boxes show for the type with the extension list `type_exts`.
pub(crate) fn state(ws: &dyn Workspace, type_exts: &str) -> io::Result<TypeState> {
    ws.check()?;
    let (types, _) = types_of(ws, type_exts);
    if types.is_empty() {
        return Ok(TypeState::default());
    }
    let Some(bundle) = ws.bundle() else {
        // Not run from an app: macOS does not know MATSU, so nothing can be done. The box is
        // grey and the note says to start MATSU from its `.app` (ADR-0032).
        return Ok(TypeState {
            available: false,
            not_installed: true,
            ..TypeState::default()
        });
    };
    let mut state = TypeState {
        available: true,
        menu: true,
        default: true,
        ..TypeState::default()
    };
    for ct in &types {
        state.menu &= ws
            .apps_for(&ct.identifier)
            .iter()
            .any(|app| same_app(app, &bundle));
        match ws.default_app(&ct.identifier) {
            Some(app) if same_app(&app, &bundle) => {}
            other => {
                state.default = false;
                state.other_default.push((
                    ct.identifier.clone(),
                    other.map_or_else(String::new, |a| app_name(&a)),
                ));
            }
        }
    }
    Ok(state)
}

/// The click on a check box. Only turning ダブルクリックで開く on is possible.
pub(crate) fn apply(
    ws: &dyn Workspace,
    type_exts: &str,
    change: Change,
    limit: Duration,
    cancel: &CancelFlag,
) -> io::Result<Applied> {
    match change {
        Change::Menu(_) => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "the declaration is made by the app (Info.plist), not by this box",
        )),
        Change::Default(false) => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "macOS has no call that removes a default application",
        )),
        Change::Default(true) => make_default(ws, type_exts, limit, cancel),
    }
}

/// How often the wait for the answers looks at the cancel flag.
const SLICE: Duration = Duration::from_millis(100);

fn make_default(
    ws: &dyn Workspace,
    type_exts: &str,
    limit: Duration,
    cancel: &CancelFlag,
) -> io::Result<Applied> {
    ws.check()?;
    let bundle = ws.bundle().ok_or_else(not_a_bundle)?;
    let (types, refused) = types_of(ws, type_exts);
    let mut outcomes: Vec<TypeOutcome> = Vec::new();
    // Every call first, then the answers: the system may ask the user for each, and the answers
    // come from other threads.
    let (tx, rx) = mpsc::channel::<(usize, Result<(), String>)>();
    let mut asked: Vec<&ContentType> = Vec::new();
    for ct in &types {
        // A type that MATSU holds already is done: the system is not asked (and the user not
        // bothered with a confirmation for nothing).
        if ws
            .default_app(&ct.identifier)
            .is_some_and(|app| same_app(&app, &bundle))
        {
            outcomes.push(TypeOutcome::done(&ct.identifier));
            continue;
        }
        let index = asked.len();
        asked.push(ct);
        let tx = tx.clone();
        ws.set_default(
            &bundle,
            &ct.identifier,
            Box::new(move |result| {
                // The receiver is gone after the time limit: nobody waits for this one any more.
                let _ = tx.send((index, result));
            }),
        );
    }
    drop(tx);
    let mut answers: Vec<Option<Result<(), String>>> = vec![None; asked.len()];
    let deadline = Instant::now() + limit;
    let mut waiting = asked.len();
    while waiting > 0 {
        // The owner may give up (the dialog closes): look at the flag between short waits, so that
        // this thread does not stay blocked for the whole limit.
        if cancel.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "cancelled: the dialog was closed",
            ));
        }
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left.min(SLICE)) {
            Ok((index, result)) => {
                if let Some(slot) = answers.get_mut(index)
                    && slot.is_none()
                {
                    *slot = Some(result);
                    waiting -= 1;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if Instant::now() >= deadline {
                    break;
                }
            }
            // Every call has dropped its way to answer without answering.
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    for (ct, answer) in asked.into_iter().zip(answers) {
        let outcome = match answer {
            Some(Ok(())) => confirmed(ws, &bundle, ct),
            Some(Err(message)) => TypeOutcome::failed(&ct.identifier, message),
            None => TypeOutcome::failed(
                &ct.identifier,
                format!("no answer from macOS in {} s", limit.as_secs()),
            ),
        };
        outcomes.push(outcome);
    }
    for ext in refused {
        outcomes.push(TypeOutcome::failed(
            &format!(".{}", ext.as_str()),
            "macOS has no text type for this extension".to_owned(),
        ));
    }
    Ok(Applied {
        outcomes,
        ..Applied::default()
    })
}

/// The system said "done". It is asked again what opens the type now: an answer that is not MATSU
/// is told as it is (the user may have cancelled the confirmation, or another setting wins).
fn confirmed(ws: &dyn Workspace, bundle: &Path, ct: &ContentType) -> TypeOutcome {
    match ws.default_app(&ct.identifier) {
        Some(app) if same_app(&app, bundle) => TypeOutcome::done(&ct.identifier),
        other => TypeOutcome::failed(
            &ct.identifier,
            format!(
                "macOS answered that it was done, but the type is opened by {}",
                other.map_or_else(|| "no application".to_owned(), |a| app_name(&a))
            ),
        ),
    }
}
