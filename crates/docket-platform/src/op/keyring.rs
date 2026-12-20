//! The Linux user-default session keyring (`@us`) is shared by the UID, not
//! tied to screen lock or logout. The kernel expires each entry after 8 hours.
use crate::bounded::wait_within;
use std::{
    io::{self, Read, Write},
    os::{
        linux::net::SocketAddrExt,
        unix::net::{SocketAddr, UnixDatagram},
    },
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const TTL_SECONDS: &str = "28800";

// Stage the key in a disposable anonymous session. Publish it only after the
// timeout is installed, so a crash cannot leave an unexpiring shared key. The
// owner can read/search even outside this session; group and other get nothing.
const PUBLISH: &str = "
    id=$(keyctl padd user \"$1\" @s) &&
    keyctl setperm \"$id\" 0x3f0b0000 &&
    keyctl timeout \"$id\" \"$2\" &&
    keyctl link \"$id\" \"$3\" &&
    printf '%s\\n' \"$id\"
";

pub(super) struct Entry(String);

impl Entry {
    pub(super) fn evict(&self, budget: Duration) {
        // `unlink` can remove a replacement with the same description even when
        // passed the old serial. `invalidate` acts on the exact key object.
        drop(keyctl(&["invalidate", &self.0], None, budget));
    }
}

pub(super) struct Hit {
    pub(super) text: String,
    pub(super) entry: Option<Entry>,
}

/// An unavailable backend is an error (use process-local caching). A busy
/// backend that spends the entire budget waiting is not a second op prompt.
pub(super) fn read_through(
    digest: &str,
    deadline: Duration,
    load: impl FnOnce(Duration) -> Option<String>,
) -> io::Result<Option<Hit>> {
    let started = Instant::now();
    let remaining = || deadline.saturating_sub(started.elapsed());
    let ring = serial(keyctl(&["id", "@us"], None, remaining())?)?;
    let name = format!("docket:jev:{digest}");
    let addr = SocketAddr::from_abstract_name(format!("{name}:{ring}"))?;
    let Some(_claim) = claim(&addr, remaining)? else {
        return Ok(None);
    };
    if let Ok(id) = keyctl(&["search", &ring, "user", &name], None, remaining()).and_then(serial)
        && let Ok(bytes) = keyctl(&["pipe", &id], None, remaining())
        && let Ok(text) = String::from_utf8(bytes)
        && super::usable(&text)
    {
        return Ok(Some(Hit {
            text,
            entry: Some(Entry(id)),
        }));
    }
    let budget = remaining();
    if budget.is_zero() {
        return Ok(None);
    }
    Ok(load(budget).map(|text| {
        let result = keyctl(
            &[
                "session",
                "-",
                "sh",
                "-c",
                PUBLISH,
                "sh",
                &name,
                TTL_SECONDS,
                &ring,
            ],
            Some(&text),
            remaining(),
        )
        .and_then(serial);
        let entry = match result {
            Ok(id) => Some(Entry(id)),
            Err(_unavailable) => None,
        };
        Hit { text, entry }
    }))
}

// Abstract sockets leave no file behind and the kernel releases the claim on
// process exit. Include the ring's serial so unrelated users don't contend.
fn claim(addr: &SocketAddr, remaining: impl Fn() -> Duration) -> io::Result<Option<UnixDatagram>> {
    loop {
        let budget = remaining();
        if budget.is_zero() {
            return Ok(None);
        }
        match UnixDatagram::bind_addr(addr) {
            Ok(socket) => return Ok(Some(socket)),
            Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
                thread::sleep(budget.min(Duration::from_millis(25)));
            }
            Err(e) => return Err(e),
        }
    }
}

fn serial(bytes: Vec<u8>) -> io::Result<String> {
    let text =
        String::from_utf8(bytes).map_err(|_utf8| io::Error::other("invalid keyctl output"))?;
    if let Ok(id) = text.trim().parse::<i32>()
        && id > 0
    {
        Ok(id.to_string())
    } else {
        Err(io::Error::other("keyctl returned an invalid serial"))
    }
}

fn keyctl(args: &[&str], input: Option<&str>, budget: Duration) -> io::Result<Vec<u8>> {
    if budget.is_zero() {
        return Err(io::ErrorKind::TimedOut.into());
    }
    let started = Instant::now();
    let mut child = Command::new("keyctl")
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    // Only the bounded user-key payload goes on stdin, never on argv or env.
    let writer = input.zip(child.stdin.take()).map(|(text, mut stdin)| {
        let text = text.to_owned();
        thread::spawn(move || stdin.write_all(text.as_bytes()))
    });
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("no stdout"))?;
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).map(|_| bytes)
    });
    let status = wait_within(&mut child, budget, started)?;
    if let Some(writer) = writer {
        writer
            .join()
            .map_err(|_panic| io::Error::other("keyctl input failed"))??;
    }
    if !status.success() {
        return Err(io::Error::other("keyctl failed"));
    }
    reader
        .join()
        .map_err(|_panic| io::Error::other("keyctl output failed"))?
}
