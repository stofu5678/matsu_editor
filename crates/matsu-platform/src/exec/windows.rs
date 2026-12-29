//! Running a command on Windows as Sakura does: the command line as it is with `CreateProcess`,
//! and if that fails `cmd.exe /C` (`/K` when the output is not taken).

use std::os::windows::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};

use super::{Program, split_program};

/// `CREATE_NEW_CONSOLE`: Sakura's flag; a command whose output is not taken gets its own console.
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
/// `CREATE_NO_WINDOW`: a command whose output is taken shows nothing (Sakura: `SW_HIDE`).
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// `taskkill /T` needs the process that started the others to be there.
pub(super) const KILLS_AFTER_EXIT: bool = false;

/// The program and the rest of the line as `CreateProcess` reads them. The rest is given to the
/// process as it is, without Rust's quoting.
pub(super) fn direct_command(line: &str) -> Option<Command> {
    let (program, rest) = split_program(line)?;
    let mut command = Command::new(program);
    if !rest.is_empty() {
        command.raw_arg(rest.trim_start_matches([' ', '\t']));
    }
    Some(command)
}

/// The program with its arguments (each quoted by the rules of the C runtime), then the rest of
/// the command line as it is.
pub(super) fn program_command(program: &Program) -> Command {
    let mut command = Command::new(&program.program);
    command.args(&program.args);
    if let Some(raw) = &program.raw_args {
        command.raw_arg(raw);
    }
    command
}

/// `cmd.exe /C line` (`/K` when the output is not taken, `/U` for Unicode output). Sakura gives
/// the full path in the system directory; `COMSPEC` is that file.
pub(super) fn shell_command(line: &str, capture: bool, unicode: bool) -> Command {
    let shell = std::env::var_os("COMSPEC").unwrap_or_else(|| "cmd.exe".into());
    let mut command = Command::new(shell);
    command.raw_arg(format!(
        "{}{} {line}",
        if unicode { "/U " } else { "" },
        if capture { "/C" } else { "/K" }
    ));
    command
}

pub(super) fn prepare(command: &mut Command, capture: bool) {
    command.creation_flags(if capture {
        CREATE_NO_WINDOW
    } else {
        CREATE_NEW_CONSOLE
    });
}

pub(super) fn exit_code(status: ExitStatus) -> Option<i32> {
    status.code()
}

/// What [`super::Stopper`] ends a process with: the `taskkill` that was started for it, if one was.
#[derive(Debug, Default)]
pub(super) struct Killer(Option<Child>);

impl Killer {
    /// Starts to end the process and the ones it started: `taskkill /T /F` (a job object would need
    /// `unsafe`). It takes up to a second, so it is not waited for here; it goes on when this program
    /// ends. While one is under way no other is started.
    pub(super) fn kill_tree(&mut self, pid: u32) {
        if let Some(running) = &mut self.0
            && matches!(running.try_wait(), Ok(None))
        {
            return;
        }
        self.0 = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .ok();
    }

    /// Waits for the end of the `taskkill`: until then the id that it was given must stay the one of the
    /// process, so the handle of the process must be kept.
    pub(super) fn wait(self) {
        if let Some(mut taskkill) = self.0 {
            let _ = taskkill.wait();
        }
    }
}
