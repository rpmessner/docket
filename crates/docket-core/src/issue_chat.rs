//! A chat is navigation, never a coordinator candidate or build.
use crate::{Repository, consumer_contract::LauncherDeclaration, herdr, herdr::terminal_id};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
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
    declared: Option<PathBuf>,
    search_path: OsString,
}

#[derive(Debug)]
pub enum LauncherCheck {
    Declared(PathBuf),
    Probe(HelpProbe),
}

impl LauncherCheck {
    #[must_use]
    pub fn executable(&self) -> &Path {
        match self {
            Self::Declared(path) => path,
            Self::Probe(probe) => &probe.executable,
        }
    }
}

#[derive(Debug)]
pub struct HelpProbe {
    executable: PathBuf,
    search_path: OsString,
}

impl HelpProbe {
    /// Run the bounded help check off the UI thread.
    #[must_use]
    pub fn supports_issue_chat(self) -> bool {
        let mut command = Command::new(self.executable);
        command.arg("--help");
        docket_platform::checkout::run(
            Path::new("."),
            Some(&self.search_path),
            Duration::from_secs(2),
            65_536,
            command,
        )
        .is_ok_and(|output| {
            output.status.success() && std::str::from_utf8(&output.stdout).is_ok_and(lists_issue)
        })
    }
}

fn lists_issue(help: &str) -> bool {
    let is_issue = |flag: &str| flag == "--issue" || flag.starts_with("--issue=");
    help.lines().any(|line| {
        let mut words = line.split_ascii_whitespace();
        match words.next() {
            Some("usage:" | "Usage:") => words.any(|word| is_issue(word.trim_matches(['[', ']']))),
            Some(word) => is_issue(word),
            None => false,
        }
    })
}

impl LaunchSupport {
    #[must_use]
    pub fn read(home: &Path) -> Option<Self> {
        if !home.is_absolute() {
            return None;
        }
        let path = docket_platform::herdr::issue_chat_declaration_path(home);
        let declared = match fs::symlink_metadata(&path) {
            Ok(_) => Some(LauncherDeclaration::read(&path)?.issue_chat_executable()?),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(_) => return None,
        };
        let Ok(search_path) = launcher_search_path() else {
            return None;
        };
        Some(Self {
            declared,
            search_path,
        })
    }

    /// Resolve the executable without running it. A present declaration is authoritative.
    #[must_use]
    pub fn resolve(&self, program: &Path) -> Option<LauncherCheck> {
        let executable = docket_platform::herdr::resolve_launcher(program, &self.search_path)?;
        if let Some(declared) = &self.declared {
            return (executable == *declared).then_some(LauncherCheck::Declared(executable));
        }
        Some(LauncherCheck::Probe(HelpProbe {
            executable,
            search_path: self.search_path.clone(),
        }))
    }

    /// Return the exact executable that supports issue chat. May run a bounded help check.
    #[must_use]
    pub fn matching_executable(&self, program: &Path) -> Option<PathBuf> {
        let check = self.resolve(program)?;
        let executable = check.executable().to_owned();
        match check {
            LauncherCheck::Declared(_) => Some(executable),
            LauncherCheck::Probe(probe) => probe.supports_issue_chat().then_some(executable),
        }
    }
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
    let output = run_launcher(command).map_err(|_error| UPDATE)?;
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

#[cfg(test)]
mod tests;

fn launcher_search_path() -> Result<OsString, &'static str> {
    let exe = std::env::current_exe().map_err(|_error| "Cannot locate docket")?;
    let path = docket_platform::herdr::client_path()
        .map_err(|_error| "Invalid launcher path")?
        .or_else(|| std::env::var_os("PATH"))
        .unwrap_or_default();
    std::env::join_paths(
        exe.parent()
            .into_iter()
            .map(Path::to_owned)
            .chain(std::env::split_paths(&path)),
    )
    .map_err(|_error| "Invalid launcher path")
}

fn run_launcher(cmd: Command) -> Result<std::process::Output, &'static str> {
    let paths = launcher_search_path()?;
    docket_platform::checkout::run(
        Path::new("."),
        Some(&paths),
        Duration::from_secs(10),
        4096,
        cmd,
    )
    .map_err(|_error| "Cannot confirm launch. Check coordinator-start and Herdr.")
}
