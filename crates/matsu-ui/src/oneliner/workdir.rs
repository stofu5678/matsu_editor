//! The working folder of an AI one-liner (ADR-0030 decision 8): a new, empty folder for each run, so that a tool that
//! reads or writes files around its working folder sees none of the document's neighbours. It is removed when the
//! run ends, whatever the outcome (the value is dropped). The end of the app removes the ones that are left
//! ([`remove_at_quit`]).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};

/// How long the end of the app waits for the folders to go: ending a tool takes 0.2 to 0.8 s on Windows.
const QUIT_WAIT: Duration = Duration::from_secs(1);
/// The pause between two tries at the end of the app.
const QUIT_PAUSE: Duration = Duration::from_millis(20);

/// The folders of this process that exist.
static FOLDERS: Folders = Folders::new();

/// A list of the folders that were made and not removed yet.
#[derive(Debug)]
struct Folders(Mutex<Vec<PathBuf>>);

impl Folders {
    const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    fn list(&self) -> MutexGuard<'_, Vec<PathBuf>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tries once to remove the folder. Returns whether it is gone; then it is off the list.
    fn try_remove(&self, path: &Path) -> bool {
        let gone = std::fs::remove_dir_all(path).is_ok() || !path.exists();
        if gone {
            self.list().retain(|p| p != path);
        }
        gone
    }

    /// Tries to remove every folder on the list until none is left or `limit` is over. Returns whether all are gone.
    /// The work is on a thread of its own, so that one large folder does not hold the caller beyond the limit.
    fn remove_all(&'static self, limit: Duration) -> bool {
        if self.list().is_empty() {
            return true;
        }
        let end = Instant::now() + limit;
        let (done, wait) = mpsc::channel();
        std::thread::spawn(move || {
            loop {
                // not under the lock: a run that ends meanwhile takes its folder off the list
                let left = self.list().clone();
                for path in &left {
                    self.try_remove(path);
                }
                if self.list().is_empty() {
                    let _ = done.send(());
                    return;
                }
                if Instant::now() >= end {
                    return;
                }
                std::thread::sleep(QUIT_PAUSE);
            }
        });
        wait.recv_timeout(limit).is_ok()
    }

    /// See [`remove_at_quit`].
    async fn remove_at_quit(&'static self) {
        self.remove_all(QUIT_WAIT);
    }
}

/// Removes the folders that are left when the app ends: a closed window leaves its folder to a thread that ends with
/// the app, and a run that still goes on does not drop its folder at all.
///
/// To be returned from a handler of `App::on_app_quit`, not called in it. The handlers that stop the runs come later than
/// the one of the app, but GPUI calls every handler and closes the windows before it polls the first of the futures, so
/// here every run has been told to stop. The wait blocks, because GPUI gives the futures only 200 ms.
pub(crate) fn remove_at_quit() -> impl Future<Output = ()> {
    FOLDERS.remove_at_quit()
}

/// A folder made for one run and removed when this is dropped.
#[derive(Debug)]
pub(crate) struct WorkDir {
    path: PathBuf,
    /// The list that the folder is on.
    folders: &'static Folders,
}

impl WorkDir {
    /// Makes a new folder under the temporary folder of the OS. `create_dir` fails when the name exists, so a folder
    /// that somebody else made first (or a link put there) is never used; on Unix only the user can enter it.
    pub(crate) fn create() -> std::io::Result<Self> {
        Self::create_in(&std::env::temp_dir(), &FOLDERS)
    }

    fn create_in(base: &Path, folders: &'static Folders) -> std::io::Result<Self> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let mut last = None;
        for _ in 0..16 {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let name = format!(
                "matsu-ai-{}-{nanos:x}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            );
            let path = base.join(name);
            match make_private_dir(&path) {
                Ok(()) => {
                    folders.list().push(path.clone());
                    return Ok(Self { path, folders });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = Some(e),
                Err(e) => return Err(e),
            }
        }
        Err(last.unwrap_or_else(|| std::io::Error::other("no free folder name")))
    }

    /// Removes the folder now, trying again a few times for a process that is still ending (Windows). Blocks: call it
    /// off the thread of the window.
    pub(crate) fn remove(&self) {
        for _ in 0..4 {
            if self.folders.try_remove(&self.path) {
                return;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        // Normally [`WorkDir::remove`] has run and nothing is left. A run that ended early (the editor closed)
        // leaves the removal to a thread, so that a large tree is not deleted on the thread of the window; it tries
        // a few times for a process that is still ending (Windows). What still cannot be removed is tried again when
        // the app ends, and then left to the OS's temporary folder.
        let folders = self.folders;
        if !folders.list().contains(&self.path) {
            return;
        }
        let path = std::mem::take(&mut self.path);
        std::thread::spawn(move || {
            for _ in 0..20 {
                if folders.try_remove(&path) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        });
    }
}

#[cfg(unix)]
fn make_private_dir(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt as _;
    std::fs::DirBuilder::new().mode(0o700).create(path)
}

#[cfg(not(unix))]
fn make_private_dir(path: &Path) -> std::io::Result<()> {
    std::fs::create_dir(path)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    /// A list for one test: the one of the process has the folders of the other tests.
    fn folders() -> &'static Folders {
        Box::leak(Box::new(Folders::new()))
    }

    fn wait_until_empty(folders: &Folders) {
        let began = Instant::now();
        while !folders.list().is_empty() {
            assert!(began.elapsed() < Duration::from_secs(20), "{folders:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_removed_or_dropped_folder_is_off_the_list() {
        let base = tempfile::tempdir().unwrap();
        let folders = folders();
        let removed = WorkDir::create_in(base.path(), folders).unwrap();
        let dropped = WorkDir::create_in(base.path(), folders).unwrap();
        std::fs::write(dropped.path().join("file"), "x").unwrap();
        assert_eq!(folders.list().len(), 2);

        removed.remove();
        assert!(!removed.path().exists());
        assert_eq!(*folders.list(), [dropped.path().to_owned()]);

        let path = dropped.path().to_owned();
        drop(dropped);
        wait_until_empty(folders);
        assert!(!path.exists());
    }

    #[test]
    fn the_folders_that_were_never_dropped_are_removed() {
        let base = tempfile::tempdir().unwrap();
        let folders = folders();
        assert!(folders.remove_all(Duration::ZERO), "nothing to do");
        for _ in 0..2 {
            let dir = WorkDir::create_in(base.path(), folders).unwrap();
            std::fs::write(dir.path().join("file"), "x").unwrap();
            std::mem::forget(dir);
        }
        assert!(folders.remove_all(Duration::from_secs(20)));
        assert!(folders.list().is_empty());
        assert_eq!(std::fs::read_dir(base.path()).unwrap().count(), 0);
    }

    /// Makes the folder one that cannot be removed until the returned function is called. `None` where that does not
    /// work (root on Unix).
    #[cfg(unix)]
    fn hold(dir: &Path) -> Option<impl FnOnce() + use<>> {
        use std::os::unix::fs::PermissionsExt as _;
        let base = dir.parent().unwrap().to_owned();
        let allow = |base: &Path, mode| {
            std::fs::set_permissions(base, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        allow(&base, 0o500);
        if std::fs::write(base.join("root"), "x").is_ok() {
            allow(&base, 0o700);
            return None;
        }
        Some(move || allow(&base, 0o700))
    }

    #[cfg(windows)]
    fn hold(dir: &Path) -> Option<impl FnOnce() + use<>> {
        use std::os::windows::fs::OpenOptionsExt as _;
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .share_mode(0)
            .open(dir.join("file"))
            .unwrap();
        Some(move || drop(file))
    }

    #[test]
    fn a_folder_that_cannot_be_removed_is_given_up_after_the_limit() {
        let base = tempfile::tempdir().unwrap();
        let folders = folders();
        let dir = WorkDir::create_in(base.path(), folders).unwrap();
        let Some(let_go) = hold(dir.path()) else {
            return;
        };
        let limit = Duration::from_millis(200);
        let began = Instant::now();
        assert!(!folders.remove_all(limit));
        assert!(began.elapsed() >= limit);
        assert!(dir.path().exists());
        assert_eq!(folders.list().len(), 1);

        // it is tried again and again: it goes when the holder lets go during the wait
        let holder = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            let_go();
        });
        assert!(folders.remove_all(Duration::from_secs(20)));
        holder.join().unwrap();
        assert!(!dir.path().exists());
    }

    /// The handler of the app is there first, before the ones that stop the runs; the folders go after all of them.
    #[gpui::test]
    fn the_end_of_the_app_removes_after_every_handler(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let base = tempfile::tempdir().unwrap();
        let folders = folders();
        let path = base.path().to_owned();
        cx.update(|cx| {
            cx.on_app_quit(move |_| folders.remove_at_quit()).detach();
            cx.on_app_quit(move |_| {
                assert!(folders.list().is_empty());
                std::mem::forget(WorkDir::create_in(&path, folders).unwrap());
                async {}
            })
            .detach();
        });
        cx.quit();
        assert!(folders.list().is_empty(), "{folders:?}");
        assert_eq!(std::fs::read_dir(base.path()).unwrap().count(), 0);
    }
}
