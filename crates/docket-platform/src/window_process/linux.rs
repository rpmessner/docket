//! Pin a Linux window process across the stop, without a PID reuse race.
use crate::control;
use rustix::{
    event::{PollFd, PollFlags, poll},
    io::Errno,
    process::{
        Pid, PidfdFlags, Signal, getpgid, getpgrp, getsid, getuid, pidfd_open, pidfd_send_signal,
    },
};
use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    fs, io,
    os::{fd::OwnedFd, unix::ffi::OsStringExt},
    path::PathBuf,
    time::Duration,
};

#[derive(Debug)]
pub struct WindowProcess {
    pid: Pid,
    handle: OwnedFd,
}

impl WindowProcess {
    /// Open a handle before verifying the process through its live control socket.
    /// # Errors
    /// The PID is invalid or the kernel could not pin it.
    pub fn open(pid: u32) -> io::Result<Self> {
        let raw = i32::try_from(pid).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        let pid = Pid::from_raw(raw).ok_or(io::ErrorKind::InvalidInput)?;
        let handle = pidfd_open(pid, PidfdFlags::empty())?;
        Ok(Self { pid, handle })
    }

    /// # Errors
    /// The window's original login environment could not be read.
    pub fn environment(&self) -> io::Result<BTreeMap<OsString, OsString>> {
        let bytes = fs::read(format!("/proc/{}/environ", self.pid.as_raw_pid()))?;
        Ok(bytes
            .split(|b| *b == 0)
            .filter_map(|pair| {
                let (key, value) = pair.split_at(pair.iter().position(|b| *b == b'=')?);
                Some((
                    OsString::from_vec(key.to_vec()),
                    OsString::from_vec(value.get(1..)?.to_vec()),
                ))
            })
            .collect())
    }

    /// # Errors
    /// The window's session or process group could not be read.
    pub fn detached(&self) -> io::Result<bool> {
        Ok(getsid(Some(self.pid))? != getsid(None)? && getpgid(Some(self.pid))? != getpgrp())
    }

    /// # Errors
    /// Signaling the pinned process failed.
    pub fn stop(&self) -> io::Result<()> {
        Ok(pidfd_send_signal(&self.handle, Signal::TERM)?)
    }

    /// # Errors
    /// Waiting on the process handle failed.
    pub fn wait(&self, limit: Duration) -> io::Result<bool> {
        let limit = limit.try_into().map_err(io::Error::other)?;
        match poll(
            &mut [PollFd::new(&self.handle, PollFlags::IN)],
            Some(&limit),
        ) {
            Ok(count) => Ok(count != 0),
            Err(Errno::INTR) => Err(io::ErrorKind::Interrupted.into()),
            Err(error) => Err(error.into()),
        }
    }
}

/// Find the window control directory, including from a terminal outside the desktop login.
/// # Errors
/// The caller provided an invalid runtime directory.
pub fn relaunch_runtime() -> io::Result<PathBuf> {
    control::runtime().or_else(|error| {
        if env::var_os("XDG_RUNTIME_DIR").is_none() {
            Ok(PathBuf::from(format!(
                "/run/user/{}/docket",
                getuid().as_raw()
            )))
        } else {
            Err(error)
        }
    })
}
