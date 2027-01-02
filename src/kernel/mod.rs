//! Runs an expression in Wolfram Engine and reads the answer back as a formula.

use std::{
    io::Read,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

mod answer;
mod program;
#[cfg(test)]
mod tests;

use answer::read;
use program::program;

use crate::i18n::Msg;
use crate::model::Row;

#[derive(Debug, PartialEq)]
pub enum Answer {
    Formula(Row),
    /// An answer whose notation cannot be drawn yet, as Wolfram text.
    Text(String),
}

const MARKER: &str = "mp:";

/// One run of the engine, with no time limit. Stopping or dropping it ends the process,
/// so that closing the window leaves no engine behind.
#[derive(Default)]
pub struct Run(Arc<Mutex<Process>>);

#[derive(Default)]
struct Process {
    child: Option<Child>,
    stopped: bool,
}

impl Run {
    /// The work of evaluating `expression`, to be done on another thread.
    pub fn job(&self, expression: String) -> impl FnOnce() -> Result<Answer, Msg> + Send + use<> {
        let process = self.0.clone();
        move || {
            let executable =
                std::env::var_os("WOLFRAM_SCRIPT").unwrap_or_else(|| "wolframscript".into());
            let mut command = Command::new(executable);
            command.args(["-code", &program(&expression)]);
            #[cfg(windows)]
            std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // no console
            finish(command, &process)
        }
    }

    pub fn stop(&self) {
        let mut process = lock(&self.0);
        process.stopped = true;
        if let Some(child) = process.child.as_mut() {
            // Failing to kill means it has already exited.
            let _ = child.kill();
        }
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        self.stop();
    }
}

fn lock(process: &Mutex<Process>) -> MutexGuard<'_, Process> {
    process.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs `command` until it exits or is stopped, and reads its answer.
fn finish(mut command: Command, process: &Mutex<Process>) -> Result<Answer, Msg> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let (output, errors) = {
        // Held while starting, so a stop cannot fall between the check and the child.
        let mut process = lock(process);
        if process.stopped {
            return Err(Msg::Stopped);
        }
        let mut child = command
            .spawn()
            .map_err(|error| Msg::CouldNotStartEngine(error.to_string()))?;
        let (output, errors) = (child.stdout.take(), child.stderr.take());
        process.child = Some(child);
        (output, errors)
    };
    // Read while waiting, so a long answer cannot fill a pipe and stall.
    let output = drain(output.ok_or(Msg::EngineNoOutput)?);
    let errors = drain(errors.ok_or(Msg::EngineNoOutput)?);

    loop {
        {
            let mut process = lock(process);
            let stopped = process.stopped;
            let Some(child) = process.child.as_mut() else {
                return Err(Msg::EngineNoOutput);
            };
            if child
                .try_wait()
                .map_err(|e| Msg::Raw(e.to_string()))?
                .is_some()
            {
                // The readers are left behind: nothing of a stopped run is wanted.
                if stopped {
                    return Err(Msg::Stopped);
                }
                break;
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    let text = |reader: thread::JoinHandle<std::io::Result<Vec<u8>>>| {
        let bytes = reader
            .join()
            .map_err(|_| Msg::EngineReadFailed)?
            .map_err(|error| Msg::Raw(error.to_string()))?;
        Ok::<_, Msg>(String::from_utf8_lossy(&bytes).into_owned())
    };
    let mut output = text(output)?;
    // What went wrong may only be on stderr; the answer is looked for first.
    output.push('\n');
    output.push_str(&text(errors)?);
    read(&output)
}

fn drain(mut pipe: impl Read + Send + 'static) -> thread::JoinHandle<std::io::Result<Vec<u8>>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).map(|_| bytes)
    })
}
