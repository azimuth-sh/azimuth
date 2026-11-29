//! Starting `cargo` and the test binaries. Standard output belongs to the report, so everything
//! these processes write ends on standard error.

use std::io::Read;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::Duration;

use crate::error::{error, AdapterError};
use crate::interrupt;

pub fn spawn(command: &mut Command) -> Result<Child, AdapterError> {
    command.stdin(Stdio::null()).spawn().map_err(|cause| {
        error(format!(
            "`{}` could not be started: {cause}",
            command.get_program().to_string_lossy()
        ))
    })
}

/// Waits for the child, and leaves the adapter as soon as it is asked to stop.
pub fn wait(child: &mut Child) -> Result<ExitStatus, AdapterError> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                interrupt::exit_if_stopped();
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(cause) => return Err(error(format!("wait for a process: {cause}"))),
        }
    }
}

/// Runs the command with its standard output captured and its standard error passed on.
pub fn capture_stdout(command: &mut Command) -> Result<(ExitStatus, Vec<u8>), AdapterError> {
    let mut child = spawn(command.stdout(Stdio::piped()))?;
    let mut pipe = child.stdout.take().expect("standard output is piped");
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    });
    let status = wait(&mut child)?;
    Ok((status, reader.join().unwrap_or_default()))
}
