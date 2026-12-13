//! Bounded JSON replies from the optional Herdr client.
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    collections::BTreeSet,
    io::{self, Read},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
struct Listing {
    terminals: Vec<Summary>,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Live,
    Finished,
}
#[derive(Deserialize)]
struct Summary {
    address: String,
    state: State,
}
#[derive(Deserialize)]
struct Terminal {
    state: State,
    labels: Labels,
}
#[derive(Deserialize)]
struct Labels {
    ticket: Option<String>,
}

/// A successful empty result differs from an unavailable or incomplete snapshot.
///
/// # Errors
/// Returns an error on missing, failed, malformed or slow `hc` replies.
/// Pass `None` to `build` in that case to fall back to ticket status.
pub fn live_tickets() -> io::Result<BTreeSet<String>> {
    live_builds().map(|ids| ids.into_iter().collect())
}

/// One ticket label per live terminal, including repeated IDs.
/// # Errors
/// Returns an error rather than a partial count if any query fails.
pub fn live_builds() -> io::Result<Vec<String>> {
    let deadline = Instant::now()
        .checked_add(Duration::from_millis(250))
        .ok_or_else(|| io::Error::other("invalid deadline"))?;
    let listing: Listing = query(&["ls", "--json"], deadline)?;
    let mut ids = Vec::new();
    // `ls` omits labels. Query per live terminal, not per ticket; recheck
    // state because a build may have finished since listing.
    for entry in listing.terminals {
        if matches!(entry.state, State::Live) {
            let terminal: Terminal = query(&["get", &entry.address, "--json"], deadline)?;
            if matches!(terminal.state, State::Live)
                && let Some(id) = terminal.labels.ticket
            {
                ids.push(id);
            }
        }
    }
    Ok(ids)
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .ok_or_else(|| io::ErrorKind::TimedOut.into())
}

/// Run one `hc` command with a caller-supplied deadline.
/// # Errors
/// Returns an error on failed execution, timeout, oversized or invalid JSON.
pub fn query<T: DeserializeOwned>(args: &[&str], deadline: Instant) -> io::Result<T> {
    remaining(deadline)?;
    let mut child = Command::new("hc")
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = read_reply(&mut child, deadline);
    if result.is_err() {
        // Always reap the client, including after a timeout or reader failure.
        if child.try_wait()?.is_none() {
            child.kill()?;
            child.wait()?;
        }
    }
    result
}

fn read_reply<T: DeserializeOwned>(child: &mut Child, deadline: Instant) -> io::Result<T> {
    const LIMIT: u64 = 1_048_576;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("missing hc stdout"))?;
    // Drain concurrently: waiting for exit first can deadlock on a full pipe.
    // A descendant holding the pipe open must not defeat the deadline either.
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new().spawn(move || {
        let mut bytes = Vec::new();
        let read = stdout.take(LIMIT).read_to_end(&mut bytes).map(|_| bytes);
        drop(sender.send(read));
    })?;
    let bytes = receiver
        .recv_timeout(remaining(deadline)?)
        .map_err(|error| match error {
            mpsc::RecvTimeoutError::Timeout => io::Error::from(io::ErrorKind::TimedOut),
            mpsc::RecvTimeoutError::Disconnected => io::Error::other(error),
        })??;
    if u64::try_from(bytes.len()).is_ok_and(|size| size >= LIMIT) {
        return Err(io::Error::other("hc output too large"));
    }
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(io::Error::other(match status.code() {
                    Some(3) => "terminal not found",
                    Some(9) => "terminal blocked",
                    Some(10) => "terminal status changed",
                    Some(11) => "terminal finished",
                    _ => "hc failed",
                }));
            }
            return serde_json::from_slice(&bytes)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error));
        }
        thread::sleep(remaining(deadline)?.min(Duration::from_millis(1)));
    }
}
