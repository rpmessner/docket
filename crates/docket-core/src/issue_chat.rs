//! A chat is navigation, never a coordinator candidate or build.
use crate::{Repository, herdr, remote::terminal_id};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
};

pub const OFFLINE: &str = "Chat didn’t start. Herdr is offline. Start Herdr and try again.";
const UPDATE: &str =
    "Chat didn’t start. Install or update coordinator-start with issue chat support.";
const INVALID: &str = "Could not verify the issue chat. Check Herdr and try again.";

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct Chat {
    pub address: String,
    pub idle: bool,
}

impl herdr::Snapshot {
    #[must_use]
    pub fn issue_chats(&self) -> BTreeMap<(PathBuf, String), Chat> {
        self.terminals
            .iter()
            .filter_map(|(address, t)| {
                let labels = t.labels.as_ref()?;
                if !t.live()
                    || !t.issue_chat()
                    || !terminal_id(address)
                    || labels.scratch.as_deref() == Some("1")
                    || labels.space.as_deref()?.is_empty()
                {
                    return None;
                }
                let idle = t
                    .status
                    .as_ref()
                    .is_some_and(|s| matches!(s.state.as_str(), "idle" | "done"));
                Some((
                    (t.cwd.clone()?, labels.ticket.clone()?),
                    Chat {
                        address: address.clone(),
                        idle,
                    },
                ))
            })
            .collect()
    }
}

#[derive(Deserialize)]
struct Reply {
    chat: Target,
}
#[derive(Deserialize)]
struct Target {
    address: String,
    role: String,
    ticket: String,
}

/// Return a local address only after checking the actual terminal. The launcher
/// owns the per-project lock, including races with another Docket window.
/// # Errors
/// Fails closed on a stale ticket, lost observation or unsupported launcher.
pub fn open(root: &Path, id: &str, launcher: Option<&Path>) -> Result<Chat, &'static str> {
    let key = (root.to_owned(), id.to_owned());
    let read = || {
        herdr::snapshot()
            .map_err(|_error| OFFLINE)
            .map(|s| s.issue_chats().remove(&key))
    };
    let existing = read()?;
    if !Repository::load(root).is_ok_and(|repo| {
        repo.get(id)
            .is_some_and(|ticket| ticket.status() != crate::Status::Closed)
    }) {
        return Err("Chat didn’t start. Check that the ticket is still open.");
    }
    if let Some(chat) = existing {
        return Ok(chat);
    }
    let mut command = Command::new(launcher.ok_or(UPDATE)?);
    command
        .arg(root)
        .args(["--issue", id, "--headless", "--json"]);
    let output = crate::remote::run_launcher(command).map_err(|_error| UPDATE)?;
    if !output.status.success() {
        return Err(if output.status.code() == Some(2) {
            UPDATE
        } else {
            "Chat didn’t start. Check coordinator-start and Herdr, then try again."
        });
    }
    let reply = serde_json::from_slice::<Reply>(&output.stdout)
        .map_err(|_error| INVALID)?
        .chat;
    read()?
        .filter(|c| reply.role == "issue-chat" && reply.ticket == id && reply.address == c.address)
        .ok_or(INVALID)
}
