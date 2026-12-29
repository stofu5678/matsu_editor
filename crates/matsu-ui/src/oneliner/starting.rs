//! The start of the process of a run, and who ends that process until the box of the run is there.
//!
//! The process is started on a background thread, and the app can end meanwhile. The box 「コマンド実行中・・・」 owns the
//! stop from the moment it exists (`crate::exec::running`); before that it is [`EndOfStart`].

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gpui::{AsyncWindowContext, Subscription};
use matsu_oneliner::{Request, Run, StartError, start};
use matsu_platform::exec::Stopper;

/// What is known of a process that is being started.
enum State {
    Starting,
    Runs(Stopper),
    /// The app ends: a process that comes now is stopped at once.
    Ended,
}

/// Ends a process whose start is under way, whichever comes first: the process or the end.
#[derive(Clone)]
struct EndOfStart(Arc<Mutex<State>>);

impl EndOfStart {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(State::Starting)))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The process has started.
    fn runs(&self, stopper: Stopper) {
        let mut state = self.state();
        if matches!(*state, State::Ended) {
            stopper.stop();
        } else {
            *state = State::Runs(stopper);
        }
    }

    /// The app ends.
    fn end(&self) {
        if let State::Runs(stopper) = std::mem::replace(&mut *self.state(), State::Ended) {
            stopper.stop();
        }
    }
}

/// A start that is over.
pub(super) struct Started {
    pub(super) run: Result<Run, StartError>,
    /// Ends the process when the app ends. To be kept until the box is open or the process is stopped.
    pub(super) until_box: Subscription,
}

/// Starts `request` off the thread of the window: [`start`] reads the whole text once for `cmd` (to see that the code
/// page can write it). `None` when the window is gone; nothing was started then.
pub(super) async fn start_run(cx: &mut AsyncWindowContext, request: Request) -> Option<Started> {
    let end = EndOfStart::new();
    // Nothing is sent: it closes when the start is over and its process, if it has to be, is stopped.
    let (over, wait) = async_channel::bounded::<()>(1);
    let until_box = cx
        .update(|_, app| {
            let end = end.clone();
            app.on_app_quit(move |_| {
                end.end();
                // the app waits a moment for this, so that a process that is just being started is stopped too
                let wait = wait.clone();
                async move {
                    wait.recv().await.ok();
                }
            })
        })
        .ok()?;
    let run = cx
        .background_executor()
        .spawn(async move {
            let run = start(request);
            if let Ok(run) = &run {
                end.runs(run.stopper());
            }
            drop(over);
            run
        })
        .await;
    Some(Started { run, until_box })
}

#[cfg(all(test, unix))]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use gpui::TestAppContext;
    use matsu_oneliner::{OutputKind, TextFor};
    use matsu_platform::exec::{self, Event, Spec};

    use super::*;

    /// Whether the process was stopped, once it has ended.
    fn stopped(mut run: exec::Run) -> bool {
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(20) {
            if let Some(Event::Exited(exit)) = run.poll(Duration::from_millis(100)) {
                return exit.stopped;
            }
        }
        panic!("the process still runs");
    }

    #[test]
    fn the_end_stops_the_process_whichever_comes_first() {
        for end_first in [true, false] {
            let run = exec::start(Spec::new("sleep 60".to_owned())).unwrap();
            let end = EndOfStart::new();
            if end_first {
                end.end();
                end.runs(run.stopper());
            } else {
                end.runs(run.stopper());
                end.end();
            }
            assert!(stopped(run), "end first: {end_first}");
        }
    }

    /// The app ends at every step of a start whose flow does nothing about it: no process goes on.
    #[gpui::test]
    fn the_end_of_the_app_ends_a_process_that_is_being_started(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let folder = tempfile::tempdir().unwrap();
        let mut steps = 0;
        loop {
            let file = folder.path().join(format!("late{steps}"));
            let request = Request {
                shell: "/bin/sh".to_owned(),
                line: format!("sleep 1; echo x > '{}'", file.display()),
                folder: None,
                input: Arc::new(|_| Ok(())),
                text_for: TextFor::Program,
                output: OutputKind::Window,
                path: None,
            };
            let is_over = Rc::new(Cell::new(false));
            let window = cx.add_empty_window();
            window.update(|window, app| {
                let is_over = is_over.clone();
                window
                    .spawn(app, async move |cx| {
                        let _started = start_run(cx, request).await;
                        is_over.set(true);
                        std::future::pending::<()>().await;
                    })
                    .detach();
            });
            for _ in 0..steps {
                cx.executor().tick();
            }
            let last = is_over.get();
            cx.quit();
            std::thread::sleep(Duration::from_millis(1500));
            assert!(!file.exists(), "after {steps} steps: the process went on");
            if last {
                break;
            }
            steps += 1;
            assert!(steps < 50, "the start is never over");
        }
        assert!(steps > 1, "there are steps before the end of the start");
    }
}
