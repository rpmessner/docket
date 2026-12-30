//! Read-only ownership checks for notice senders. The connection owns the ledger.
use crate::{Repository, pull::recorded::branch_ticket_id};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

pub const LEDGER_FILE: &str = "connect-runs.json";

#[derive(Default, Deserialize)]
struct Ledger {
    runs: BTreeMap<String, Run>,
}

#[derive(Deserialize)]
struct Run {
    ticket: String,
    project: String,
    root: PathBuf,
    state: String,
    asks: BTreeMap<String, Ask>,
}

#[derive(Deserialize)]
enum Ask {
    Question(serde::de::IgnoredAny),
    Merge { pull: String },
}

impl Ledger {
    fn read() -> io::Result<Self> {
        match fs::read(docket_platform::data_dir()?.join(LEDGER_FILE)) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    fn open_runs(&self) -> impl Iterator<Item = &Run> {
        self.runs.values().filter(|run| run.state != "finished")
    }
}

impl Run {
    fn matches_ticket(&self, root: &Path, ticket: &str) -> bool {
        self.ticket == ticket && (self.root == root || same_checkout(&self.root, root))
    }
}

/// An open run owns notices for its ticket, even while disconnected.
/// # Errors
/// Fails for an unreadable run ledger. An absent ledger means no foreman runs.
pub fn owns_ticket(root: &Path, ticket: &str) -> io::Result<bool> {
    Ok(Ledger::read()?
        .open_runs()
        .any(|run| run.matches_ticket(root, ticket)))
}

/// An open run owns pull notices for its ticket, even while disconnected.
/// Use the same branch-to-ticket association as the connection's merge ask.
/// A filed merge ask also identifies the pull when replay has no branch listing.
/// # Errors
/// Fails for an unreadable run ledger. An absent ledger means no foreman runs.
pub fn owns_pull(root: &Path, url: &str, branch: Option<&str>) -> io::Result<bool> {
    Ok(Ledger::read()?.open_runs().any(|run| {
        run.asks
            .values()
            .any(|ask| matches!(ask, Ask::Merge { pull } if pull.eq_ignore_ascii_case(url)))
            || branch
                .and_then(|branch| branch_ticket_id(branch, &run.project))
                .is_some_and(|ticket| run.matches_ticket(root, &ticket))
    }))
}

fn same_checkout(a: &Path, b: &Path) -> bool {
    Repository::main_checkout(a).is_ok_and(|a| Repository::main_checkout(b).is_ok_and(|b| a == b))
}
