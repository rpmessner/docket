//! Raw terminal input and size discovery. Escape sequences belong to the caller.
use std::{io, time::Duration};

#[cfg(unix)]
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    termios::{self, OptionalActions, Termios},
};

#[derive(Debug)]
pub struct RawMode {
    #[cfg(unix)]
    original: Termios,
}

impl RawMode {
    /// Preserve the current mode and switch stdin to raw input until dropped.
    /// # Errors
    /// Refuses if stdin is not a supported, configurable terminal.
    pub fn enter() -> io::Result<Self> {
        #[cfg(unix)]
        {
            let stdin = io::stdin();
            let original = termios::tcgetattr(&stdin)?;
            let mut raw = original.clone();
            raw.make_raw();
            termios::tcsetattr(&stdin, OptionalActions::Flush, &raw)?;
            Ok(Self { original })
        }
        #[cfg(not(unix))]
        Err(io::Error::other(
            "raw terminal input is unavailable on this platform",
        ))
    }
}

#[cfg(unix)]
impl Drop for RawMode {
    fn drop(&mut self) {
        let restored = termios::tcsetattr(io::stdin(), OptionalActions::Flush, &self.original)
            .map_err(io::Error::from);
        drop(restored);
    }
}

/// Return the current stdout terminal's columns and rows.
/// # Errors
/// Refuses unavailable or unsupported terminal geometry.
pub fn dimensions() -> io::Result<(u16, u16)> {
    #[cfg(unix)]
    {
        let size = termios::tcgetwinsize(io::stdout())?;
        Ok((size.ws_col, size.ws_row))
    }
    #[cfg(not(unix))]
    Err(io::ErrorKind::Unsupported.into())
}

/// Read directly from the stdin descriptor when it becomes ready.
/// `None` is timeout or interruption; `Some(0)` is EOF.
/// # Errors
/// Propagates polling and read failures other than interruption.
#[cfg(unix)]
pub fn read_ready(bytes: &mut [u8], wait: Duration) -> io::Result<Option<usize>> {
    let stdin = io::stdin();
    let mut fds = [PollFd::new(&stdin, PollFlags::IN)];
    let timeout = Timespec {
        tv_sec: i64::try_from(wait.as_secs()).map_err(io::Error::other)?,
        tv_nsec: wait.subsec_nanos().into(),
    };
    // Stdin's ordinary reader can buffer bytes that descriptor polling cannot see.
    match poll(&mut fds, Some(&timeout)) {
        Ok(0) | Err(rustix::io::Errno::INTR) => Ok(None),
        Ok(_) => match rustix::io::read(&stdin, bytes) {
            Ok(count) => Ok(Some(count)),
            Err(rustix::io::Errno::INTR) => Ok(None),
            Err(error) => Err(error.into()),
        },
        Err(error) => Err(error.into()),
    }
}

/// # Errors
/// Raw terminal reads are not supported on this platform.
#[cfg(not(unix))]
pub fn read_ready(_bytes: &mut [u8], _wait: Duration) -> io::Result<Option<usize>> {
    Err(io::ErrorKind::Unsupported.into())
}
