//! Runs an expression in Wolfram Engine and reads the answer back as a formula.

use std::{
    io::Read,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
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

/// Seconds the engine may spend on one expression.
const LIMIT: u64 = 30;
/// What the whole process may take, including starting the engine.
const DEADLINE: Duration = Duration::from_secs(LIMIT + 30);
const MARKER: &str = "mp:";

pub fn evaluate(expression: &str) -> Result<Answer, Msg> {
    let executable = std::env::var_os("WOLFRAM_SCRIPT").unwrap_or_else(|| "wolframscript".into());
    let mut command = Command::new(executable);
    command
        .args(["-code", &program(expression)])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // no console

    let mut child = command
        .spawn()
        .map_err(|error| Msg::CouldNotStartEngine(error.to_string()))?;
    // Read while waiting, so a long answer cannot fill a pipe and stall.
    let output = drain(child.stdout.take().ok_or(Msg::EngineNoOutput)?);
    let errors = drain(child.stderr.take().ok_or(Msg::EngineNoOutput)?);

    let start = Instant::now();
    while child
        .try_wait()
        .map_err(|e| Msg::Raw(e.to_string()))?
        .is_none()
    {
        if start.elapsed() > DEADLINE {
            // Failing to kill means it has just exited.
            let _ = child.kill();
            let _ = child.wait();
            return Err(Msg::EngineTookTooLong);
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
