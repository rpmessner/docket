//! Waits for a child process within a deadline, killing it when the deadline
//! passes. Shared by the curl request and the 1Password read.
use std::{
    io,
    process::{Child, ExitStatus},
    thread,
    time::{Duration, Instant},
};

const POLL: Duration = Duration::from_millis(20);

/// # Errors
/// `TimedOut` once `deadline` has passed since `started`; the child is killed.
pub(crate) fn wait_within(
    child: &mut Child,
    deadline: Duration,
    started: Instant,
) -> io::Result<ExitStatus> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if started.elapsed() >= deadline {
            drop(child.kill());
            drop(child.wait());
            return Err(io::Error::new(io::ErrorKind::TimedOut, "deadline passed"));
        }
        thread::sleep(POLL);
    }
}
