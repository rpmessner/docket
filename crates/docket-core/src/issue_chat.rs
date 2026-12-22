//! A chat is navigation, never a coordinator candidate or build.
use crate::{
    Repository,
    consumer_contract::{LAUNCHER_DECLARATION, LauncherDeclaration},
    herdr, remote,
    remote::terminal_id,
};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    ffi::OsString,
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

/// Startup snapshot of the installer declaration and launcher search path.
#[derive(Clone, Debug)]
pub struct LaunchSupport {
    executable: PathBuf,
    search_path: OsString,
}

impl LaunchSupport {
    #[must_use]
    pub fn read(home: &Path) -> Option<Self> {
        if !home.is_absolute() {
            return None;
        }
        let executable =
            LauncherDeclaration::read(&home.join(LAUNCHER_DECLARATION))?.issue_chat_executable()?;
        let Ok(search_path) = remote::launcher_search_path() else {
            return None;
        };
        Some(Self {
            executable,
            search_path,
        })
    }

    /// Return the declared executable only if it is the one the launch would use.
    #[must_use]
    pub fn matching_executable(&self, program: &Path) -> Option<PathBuf> {
        let candidate = if program.parent().is_some_and(|p| !p.as_os_str().is_empty()) {
            executable(program).then(|| program.to_owned())?
        } else {
            std::env::split_paths(&self.search_path)
                .map(|dir| dir.join(program))
                .find(|path| executable(path))?
        };
        let Ok(resolved) = candidate.canonicalize() else {
            return None;
        };
        (resolved == self.executable).then_some(resolved)
    }
}

fn executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    metadata.is_file()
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

fn observed(key: &(PathBuf, String)) -> Result<Option<Chat>, &'static str> {
    herdr::snapshot()
        .map_err(|_error| OFFLINE)
        .map(|s| s.issue_chats().remove(key))
}

fn existing(key: &(PathBuf, String)) -> Result<Option<Chat>, &'static str> {
    let (root, id) = key;
    let chat = observed(key)?;
    if !Repository::load(root).is_ok_and(|repo| {
        repo.get(id)
            .is_some_and(|ticket| ticket.status() != crate::Status::Closed)
    }) {
        return Err("Chat didn’t start. Check that the ticket is still open.");
    }
    Ok(chat)
}

/// Recheck a live chat without ever starting a launcher.
/// # Errors
/// The ticket or the live chat could not be verified.
pub fn reuse(root: &Path, id: &str) -> Result<Chat, &'static str> {
    existing(&(root.to_owned(), id.to_owned()))?.ok_or(INVALID)
}

/// Return a local address only after checking the actual terminal. The launcher
/// owns the per-project lock, including races with another Docket window.
/// # Errors
/// Fails closed on a stale ticket, lost observation or unsupported launcher.
pub fn open(root: &Path, id: &str, launcher: Option<&Path>) -> Result<Chat, &'static str> {
    let key = (root.to_owned(), id.to_owned());
    if let Some(chat) = existing(&key)? {
        return Ok(chat);
    }
    let mut command = Command::new(launcher.ok_or(UPDATE)?);
    command
        .arg(root)
        .args(["--issue", id, "--headless", "--json"]);
    let output = remote::run_launcher(command).map_err(|_error| UPDATE)?;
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
    observed(&key)?
        .filter(|c| reply.role == "issue-chat" && reply.ticket == id && reply.address == c.address)
        .ok_or(INVALID)
}
