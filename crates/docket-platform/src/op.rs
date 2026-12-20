//! One secret read through 1Password's `op` CLI, inside a deadline. The secret
//! leaves on `op`'s stdout only: its stderr is dropped, so nothing it prints
//! can echo the secret into docket's output.
use crate::bounded::wait_within;
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fmt,
    io::{self, Read},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[cfg(target_os = "linux")]
mod keyring;

static PROCESS_KEYS: Mutex<BTreeMap<String, Arc<str>>> = Mutex::new(BTreeMap::new());

/// A redacted credential and the exact cache entry it came from.
#[derive(Clone)]
pub struct Credential {
    text: Arc<str>,
    origin: Origin,
}

#[derive(Clone)]
enum Origin {
    Process(String),
    #[cfg(target_os = "linux")]
    Kernel(Arc<keyring::Entry>),
}

impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Credential(..)")
    }
}

impl Credential {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Leave time within the request's deadline to invalidate a rejected kernel key.
    #[must_use]
    pub fn request_budget(&self, deadline: Duration) -> Duration {
        match &self.origin {
            Origin::Process(_) => deadline,
            #[cfg(target_os = "linux")]
            Origin::Kernel(_) => deadline.saturating_sub(Duration::from_millis(100)),
        }
    }

    /// Forget the rejected entry without removing a newer key for the same reference.
    pub fn reject(&self, budget: Duration) {
        match (&self.origin, budget) {
            (Origin::Process(digest), _) => {
                if let Ok(mut keys) = PROCESS_KEYS.lock()
                    && keys
                        .get(digest)
                        .is_some_and(|key| Arc::ptr_eq(key, &self.text))
                {
                    drop(keys.remove(digest));
                }
            }
            #[cfg(target_os = "linux")]
            (Origin::Kernel(entry), budget) => entry.evict(budget),
        }
    }
}

/// A Jev credential from `op`, keyed by the reference's SHA-256 digest. Use
/// the Linux keyring if available, otherwise keep successful reads only for
/// the lifetime of this process. A failed `op` read never enters either cache.
#[must_use]
pub fn jev_key(reference: &str, digest: &str, deadline: Duration) -> Option<Credential> {
    let started = Instant::now();
    if let Ok(keys) = PROCESS_KEYS.lock()
        && let Some(text) = keys.get(digest)
    {
        return Some(Credential {
            text: Arc::clone(text),
            origin: Origin::Process(digest.to_owned()),
        });
    }
    #[cfg(target_os = "linux")]
    if let Ok(key) = keyring::read_through(digest, deadline, |budget| read_key(reference, budget)) {
        let hit = key?;
        return Some(match hit.entry {
            Some(entry) => Credential {
                text: hit.text.into(),
                origin: Origin::Kernel(Arc::new(entry)),
            },
            None => remember(digest, hit.text),
        });
    }
    let budget = deadline.saturating_sub(started.elapsed());
    if budget.is_zero() {
        return None;
    }
    read_key(reference, budget).map(|text| remember(digest, text))
}

fn remember(digest: &str, text: String) -> Credential {
    let text: Arc<str> = text.into();
    if let Ok(mut keys) = PROCESS_KEYS.lock() {
        keys.insert(digest.to_owned(), Arc::clone(&text));
    }
    Credential {
        text,
        origin: Origin::Process(digest.to_owned()),
    }
}

fn usable(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_graphic())
}

fn read_key(reference: &str, budget: Duration) -> Option<String> {
    let Ok(text) = read_with(OsStr::new("op"), reference, budget) else {
        return None;
    };
    let text = text.trim();
    usable(text).then(|| text.to_owned())
}

fn read_with(program: &OsStr, reference: &str, deadline: Duration) -> io::Result<String> {
    let started = Instant::now();
    if !reference.starts_with("op://") || reference.chars().any(char::is_control) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected one op:// reference",
        ));
    }
    let mut child = Command::new(program)
        .args(["read", "--no-newline", reference])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("no stdout"))?;
    let reader = thread::spawn(move || {
        let mut out = Vec::new();
        stdout.read_to_end(&mut out).map(|_| out)
    });
    let status = wait_within(&mut child, deadline, started)?;
    // The pipe closes once op exits, so the join cannot block.
    let out = reader
        .join()
        .map_err(|_panic| io::Error::other("stdout reader failed"))??;
    if !status.success() {
        return Err(io::Error::other("op read failed"));
    }
    String::from_utf8(out)
        .map_err(|_utf8| io::Error::new(io::ErrorKind::InvalidData, "secret is not UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write, os::unix::fs::PermissionsExt, path::Path};

    const REF: &str = "op://Test/Jev/key";

    fn script(dir: &Path, body: &str) -> std::path::PathBuf {
        let path = dir.join("fake-op");
        fs::File::create(&path)
            .unwrap()
            .write_all(format!("#!/bin/sh\n{body}\n").as_bytes())
            .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    #[test]
    fn reads_the_secret_from_stdout_with_no_newline_flag() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(
            dir.path(),
            &format!(
                "printf '%s\\n' \"$@\" > {0}/argv\nprintf 'k3y-value\\n'",
                dir.path().display()
            ),
        );
        let secret = read_with(fake.as_os_str(), REF, Duration::from_secs(5)).unwrap();
        assert_eq!(secret, "k3y-value\n");
        let argv = fs::read_to_string(dir.path().join("argv")).unwrap();
        assert_eq!(argv, format!("read\n--no-newline\n{REF}\n"));
    }

    #[test]
    fn a_failed_read_is_an_error_that_drops_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(dir.path(), "printf 'leaked-secret' >&2\nexit 1");
        let error = read_with(fake.as_os_str(), REF, Duration::from_secs(5)).unwrap_err();
        assert!(!error.to_string().contains("leaked-secret"));
    }

    #[test]
    fn a_slow_op_times_out_at_the_deadline() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(dir.path(), "exec sleep 10");
        let started = Instant::now();
        let error = read_with(fake.as_os_str(), REF, Duration::from_millis(300)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn a_missing_op_is_an_error() {
        assert!(read_with(OsStr::new("/nonexistent/op"), REF, Duration::from_secs(1)).is_err());
    }

    #[test]
    fn refuses_anything_but_one_op_reference() {
        for reference in ["", "key", "https://x/y", "op://a\nb"] {
            let error = read_with(
                OsStr::new("/nonexistent"),
                reference,
                Duration::from_secs(1),
            )
            .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{reference:?}");
        }
    }
}
