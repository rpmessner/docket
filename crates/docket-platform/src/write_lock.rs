//! A directory lock compatible with writers that use `mkdir` alone.

use std::{
    fs::{self, File, TryLockError},
    io::{self, Read as _, Write as _},
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use rustix::fs::{Mode, OFlags, open, openat};
use rustix::process::{Pid, test_kill_process};

const OWNER: &str = "owner";

#[derive(Debug)]
pub struct WriteLock {
    path: PathBuf,
    _scratch: tempfile::TempDir,
    pending: PathBuf,
    _directory: File,
    published: bool,
}

impl WriteLock {
    /// Publish a fully initialized lock, or retire a provably dead holder and try once more.
    ///
    /// # Errors
    /// Reports `AlreadyExists` on contention or unverified ownership, or another I/O error.
    pub fn acquire(path: &Path) -> io::Result<Self> {
        let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let scratch = tempfile::tempdir_in(parent)?;
        let pending = scratch.path().join("pending");
        fs::create_dir(&pending)?;
        File::create_new(pending.join(OWNER))?.write_all(Owner::current().encode().as_bytes())?;
        let directory = open_dir(&pending)?;
        directory.lock()?;
        if let Err(error) = publish(&pending, path) {
            if error.kind() != io::ErrorKind::AlreadyExists {
                return Err(error);
            }
            recover(path, &scratch.path().join("stale"))?;
            publish(&pending, path).map_err(|error| {
                if error.kind() == io::ErrorKind::AlreadyExists {
                    busy_at(path)
                } else {
                    error
                }
            })?;
        }
        Ok(Self {
            path: path.into(),
            _scratch: scratch,
            pending,
            _directory: directory,
            published: true,
        })
    }

    /// Release the lock without exposing an ownerless directory at its public name.
    ///
    /// # Errors
    /// Fails if the published directory cannot be retired.
    pub fn release(mut self) -> io::Result<()> {
        self.retire()
    }

    fn retire(&mut self) -> io::Result<()> {
        if self.published {
            fs::rename(&self.path, &self.pending)?;
            self.published = false;
        }
        Ok(())
    }
}

impl Drop for WriteLock {
    fn drop(&mut self) {
        drop(self.retire());
    }
}

fn open_dir(path: &Path) -> io::Result<File> {
    Ok(open(
        path,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW,
        Mode::empty(),
    )?
    .into())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn publish(from: &Path, to: &Path) -> io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    // Ordinary rename can replace an empty directory held by an older live writer.
    Ok(renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE)?)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn publish(_from: &Path, _to: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

fn recover(path: &Path, retired: &Path) -> io::Result<()> {
    let directory = match open_dir(path) {
        Ok(directory) => directory,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(busy(Err(&error))),
    };
    let owner = Owner::read(&directory);
    match directory.try_lock() {
        Ok(()) if owner.as_ref().is_ok_and(Owner::is_gone) => (),
        Ok(()) | Err(TryLockError::WouldBlock) => return Err(busy(owner.as_ref())),
        Err(TryLockError::Error(error)) => return Err(error),
    }
    retire_stale(&directory, path, retired)
}

fn retire_stale(directory: &File, path: &Path, retired: &Path) -> io::Result<()> {
    // A competing recovery may have opened this same inode before we retired it.
    // With the inode locked, only rename it if the public path still points to it.
    let opened = directory.metadata()?;
    match fs::symlink_metadata(path) {
        Ok(named) if named.dev() == opened.dev() && named.ino() == opened.ino() => {
            fs::rename(path, retired)
        }
        Ok(_) => Err(busy_at(path)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn busy_at(path: &Path) -> io::Error {
    let owner = open_dir(path).and_then(|directory| Owner::read(&directory));
    busy(owner.as_ref())
}

fn busy(owner: Result<&Owner, &io::Error>) -> io::Error {
    let message = owner.map_or_else(
        |error| format!("write lock owner is unknown ({error}); verify no docket or foreman writer is using this checkout before moving the lock aside"),
        |owner| {
            let age = epoch_seconds().saturating_sub(owner.acquired);
            format!(
                "write lock held for {age}s by PID {} ({}); wait for the writer and retry. If ownership cannot be verified, do not move the lock until no docket or foreman writer is using this checkout",
                owner.pid.as_raw_pid(), owner.command,
            )
        },
    );
    io::Error::new(io::ErrorKind::AlreadyExists, message)
}

struct Owner {
    pid: Pid,
    started: String,
    acquired: u64,
    command: String,
}

impl Owner {
    fn current() -> Self {
        let pid = rustix::process::getpid();
        let command = std::env::current_exe().map_or_else(
            |_error| "unknown command".into(),
            |path| {
                path.file_name().map_or_else(
                    || "unknown command".into(),
                    |name| name.to_string_lossy().into_owned(),
                )
            },
        );
        Self {
            pid,
            started: process_start(pid).unwrap_or_else(|_error| String::new()),
            acquired: epoch_seconds(),
            command: command.escape_default().to_string(),
        }
    }

    fn encode(&self) -> String {
        format!(
            "docket-write-lock-v1\n{}\n{}\n{}\n{}\n",
            self.pid.as_raw_pid(),
            self.started,
            self.acquired,
            self.command
        )
    }

    fn read(directory: &File) -> io::Result<Self> {
        let fd = openat(
            directory,
            OWNER,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )?;
        let file = File::from(fd);
        let invalid = io::ErrorKind::InvalidData;
        if !file.metadata()?.is_file() {
            return Err(invalid.into());
        }
        let mut text = String::new();
        file.take(4096).read_to_string(&mut text)?;
        let [pid, started, acquired, command] = text
            .strip_prefix("docket-write-lock-v1\n")
            .and_then(|body| body.strip_suffix('\n'))
            .ok_or(invalid)?
            .split('\n')
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_fields| invalid)?;
        Ok(Self {
            pid: Pid::from_raw(pid.parse().map_err(|_error| invalid)?)
                .filter(|pid| pid.as_raw_pid().is_positive())
                .ok_or(invalid)?,
            started: started.into(),
            acquired: acquired.parse().map_err(|_error| invalid)?,
            command: command.into(),
        })
    }

    fn is_gone(&self) -> bool {
        if !valid_start(&self.started) {
            return false;
        }
        match test_kill_process(self.pid) {
            Err(rustix::io::Errno::SRCH) => true,
            Ok(()) => process_start(self.pid).is_ok_and(|start| start != self.started),
            Err(_) => false,
        }
    }
}

fn epoch_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(target_os = "linux")]
fn process_start(pid: Pid) -> io::Result<String> {
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    let stat = fs::read(format!("/proc/{}/stat", pid.as_raw_pid()))?;
    // The command is parenthesized and can contain spaces and closing parentheses.
    let invalid = io::ErrorKind::InvalidData;
    let fields = stat.rsplit(|&byte| byte == b')').next().ok_or(invalid)?;
    let fields = std::str::from_utf8(fields).map_err(|_error| invalid)?;
    let ticks: u64 = fields
        .split_whitespace()
        .nth(19)
        .ok_or(invalid)?
        .parse()
        .map_err(|_error| invalid)?;
    let identity = format!("{}:{ticks}", boot.trim());
    if valid_start(&identity) {
        Ok(identity)
    } else {
        Err(invalid.into())
    }
}

#[cfg(target_os = "linux")]
fn valid_start(start: &str) -> bool {
    start.split_once(':').is_some_and(|(boot, ticks)| {
        boot.len() == 36
            && boot
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
            && ticks.parse::<u64>().is_ok()
    })
}

#[cfg(target_os = "macos")]
fn process_start(pid: Pid) -> io::Result<String> {
    let output = std::process::Command::new("/bin/ps")
        .args(["-p", &pid.as_raw_pid().to_string(), "-o", "lstart="])
        .env("LC_ALL", "C")
        .env("TZ", "UTC0")
        .output()?;
    let invalid = io::ErrorKind::InvalidData;
    let started = std::str::from_utf8(&output.stdout)
        .map_err(|_error| invalid)?
        .trim();
    if output.status.success() && valid_start(started) {
        Ok(started.into())
    } else {
        Err(invalid.into())
    }
}

#[cfg(target_os = "macos")]
fn valid_start(start: &str) -> bool {
    // `ps lstart` in the C locale: Fri Dec 20 01:32:51 2026.
    let mut fields = start.split_ascii_whitespace();
    matches!((fields.next(), fields.next(), fields.next(), fields.next(), fields.next(), fields.next()),
        (Some(day), Some(month), Some(date), Some(time), Some(year), None)
            if day.len() == 3 && month.len() == 3 && date.parse::<u8>().is_ok()
                && time.len() == 8 && year.parse::<u16>().is_ok())
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn valid_start(_start: &str) -> bool {
    false
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn process_start(_pid: Pid) -> io::Result<String> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::{WriteLock, open_dir, retire_stale};
    use std::{
        fs::{self, File},
        io::{ErrorKind, Write as _},
    };

    #[test]
    fn second_recovery_cannot_move_the_successors_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lock");
        let stale = dir.path().join("stale");
        fs::create_dir(&path).unwrap();
        let old = open_dir(&path).unwrap();
        fs::rename(&path, &stale).unwrap();
        let successor = WriteLock::acquire(&path).unwrap();
        old.try_lock().unwrap();
        let error = retire_stale(&old, &path, &dir.path().join("wrong")).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::AlreadyExists);
        assert!(path.is_dir());
        successor.release().unwrap();
    }

    #[test]
    fn unreadable_owner_is_not_recovered() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lock");
        fs::create_dir(&path).unwrap();
        let metadata = path.join(super::OWNER);
        File::create_new(&metadata)
            .unwrap()
            .write_all(b"incomplete lock record")
            .unwrap();
        let error = WriteLock::acquire(&path).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::AlreadyExists);
        assert_eq!(
            fs::read_to_string(metadata).unwrap(),
            "incomplete lock record"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reused_pid_with_different_start_is_recovered() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lock");
        fs::create_dir(&path).unwrap();
        let mut owner = super::Owner::current();
        assert!(!owner.is_gone());
        let (boot, ticks) = owner.started.split_once(':').unwrap();
        let earlier = ticks.parse::<u64>().unwrap().checked_sub(1).unwrap();
        owner.started = format!("{boot}:{earlier}");
        File::create_new(path.join(super::OWNER))
            .unwrap()
            .write_all(owner.encode().as_bytes())
            .unwrap();
        WriteLock::acquire(&path).unwrap().release().unwrap();
        assert!(!path.exists());
    }
}
