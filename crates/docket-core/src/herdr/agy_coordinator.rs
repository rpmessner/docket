//! A guarded Antigravity coordinator for a project's main checkout.
use super::{Terminal, owner_chat as agy, scan_deadline, snapshot_client, snapshot_query};
use crate::{
    Repository,
    herdr::terminal_id,
    model_defaults::{Catalog, Kind, Store},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const ROLE: agy::Role = agy::Role::Coordinator;
const PROMPT: &str = "You are the coordinator for this repo. Run the orient skill read-only, consulting a standing handoff only if present. After orient, you have approval to switch to the dispatch skill without waiting: read docket ready --json, docket capacity --json, and docket instruction pending --json, follow dispatch, then report actions and blockers. A Ready card is not a launch grant.";
const MISSING_HOOKS: &str = "Antigravity coordinator didn’t start: guard hooks are missing. Run task dot:symlink in dotfiles, then retry.";
const MERGE_GUARD_OFF: &str = "Antigravity coordinator didn’t start: merge approval is off. See Merge approval in dotfiles/agents/README.md.";
const NO_CONVERSATION: &str = "No Antigravity conversation was recorded for this terminal. Use Start fresh to open a new one.";
pub const SESSION_HOOK: &str = "agy-coordinator-session-hook";

pub(crate) fn guard_ready(home: &Path) -> Result<(), &'static str> {
    let hooks = home.join(".claude/hooks");
    if !agy::guard_available(home)
        || ["merge-approval.py", "removal-check.py", "hook-python.sh"]
            .into_iter()
            .any(|name| !hooks.join(name).is_file())
    {
        return Err(MISSING_HOOKS);
    }
    if !docket_platform::herdr::merge_approval_switch(home).is_file() {
        return Err(MERGE_GUARD_OFF);
    }
    Ok(())
}

#[must_use]
pub fn is_guard_error(message: &str) -> bool {
    matches!(message, MISSING_HOOKS | MERGE_GUARD_OFF)
}

/// The requested model, not a fallback to a different tool.
/// # Errors
/// Reports an unreadable saved choice.
pub fn choice() -> io::Result<Option<String>> {
    let saved = match Store::open()?.read() {
        // A non-directory parent cannot contain a saved model choice.
        Err(error) if error.kind() == io::ErrorKind::NotADirectory => return Ok(None),
        result => result?,
    };
    Ok(saved.coordinators.strip_prefix("agy:").map(str::to_owned))
}

pub(crate) fn owns(t: &Terminal, main: &Path) -> bool {
    agy::belongs(t, main, ROLE.label()) && agy::managed(t)
}

fn workspace(main: &Path) -> io::Result<PathBuf> {
    Ok(docket_platform::data_dir()?
        .join(crate::settings::store::SETTINGS)
        .join("agy-coordinator")
        .join(crate::digest::json(&main)?))
}

/// Resume pins both the Herdr terminal and the conversation it recorded.
#[derive(Clone, Copy, Debug)]
pub enum Start<'a> {
    New { model: &'a str },
    Resume { address: &'a str, stopped: bool },
}

#[derive(Deserialize, Serialize)]
struct Conversation {
    terminal: String,
    id: String,
    model: String,
}

fn read_conversation(work: &Path) -> io::Result<Conversation> {
    let bytes = match fs::read(work.join("session.json")) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(io::Error::other(NO_CONVERSATION));
        }
        result => result?,
    };
    Ok(serde_json::from_slice(&bytes)?)
}

fn conversation(work: &Path, address: &str) -> io::Result<Conversation> {
    let row = read_conversation(work)?;
    if row.terminal != address || !agy::valid_session(&row.id) {
        return Err(io::Error::other(NO_CONVERSATION));
    }
    Ok(row)
}

#[derive(Deserialize)]
struct Started {
    address: String,
}

/// Install the guard before replacing a stopped shell or starting a terminal.
/// # Errors
/// Fails closed if guard readiness, role, model, or conversation cannot be verified.
pub fn start(main: &Path, request: Start<'_>, chat: Option<&str>) -> io::Result<String> {
    let home = docket_platform::expand_home("~".into());
    guard_ready(&home).map_err(io::Error::other)?;
    if Repository::main_checkout(main).map_err(io::Error::other)? != main {
        return Err(io::Error::other("Antigravity requires the main checkout"));
    }
    let work = workspace(main)?;
    let previous = match request {
        Start::New { .. } => None,
        Start::Resume { address, .. } => Some(conversation(&work, address)?),
    };
    let model = match request {
        Start::New { model } => model,
        Start::Resume { .. } => {
            &previous
                .as_ref()
                .ok_or_else(|| io::Error::other(NO_CONVERSATION))?
                .model
        }
    };
    if !Catalog::discover().allows(Kind::Coordinators, &format!("agy:{model}")) {
        guard_ready(&home).map_err(io::Error::other)?;
        return Err(io::Error::other(
            "Antigravity model unavailable. Check Model defaults.",
        ));
    }
    // Use the same checkout lock as coordinator-start. Do not race a legacy launch.
    let lock = File::open(main)?;
    lock.try_lock().map_err(io::Error::other)?;
    if let Some(row) = &previous {
        let now = conversation(&work, &row.terminal)?;
        if row.id != now.id || row.model != now.model {
            return Err(io::Error::other(
                "The Antigravity conversation changed. Try again.",
            ));
        }
    }
    let hc = snapshot_client()?;
    let end = scan_deadline(Duration::from_secs(5))?;
    let live = super::live_snapshot(&hc)?;
    let stopped = match request {
        Start::Resume {
            address,
            stopped: true,
        } if terminal_id(address) => Some(address),
        Start::Resume {
            address,
            stopped: false,
        } if terminal_id(address) => {
            let t: Terminal = snapshot_query(&hc, &["get", address, "--json"], end)?;
            if t.live() || t.address.as_deref() != Some(address) || !owns(&t, main) {
                return Err(io::Error::other(
                    "The ended coordinator changed. Check Herdr.",
                ));
            }
            None
        }
        Start::Resume { .. } => return Err(io::ErrorKind::InvalidInput.into()),
        Start::New { .. } => None,
    };
    if live.terminals.iter().any(|(address, t)| {
        agy::belongs(t, main, ROLE.label()) && stopped != Some(address.as_str())
    }) {
        return Err(io::Error::other(
            "A project coordinator is already running. Check Herdr.",
        ));
    }
    let mut space = main.file_name().and_then(std::ffi::OsStr::to_str);
    if let Some(chat) = chat {
        let t = live
            .terminals
            .get(chat)
            .filter(|terminal| agy::belongs(terminal, main, "owner-chat"));
        space = t
            .and_then(|t| t.labels.as_ref()?.space.as_deref())
            .or(space);
    }
    let space = space
        .filter(|space| !space.is_empty())
        .ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(&work)?;
    guard_ready(&home).map_err(io::Error::other)?;
    agy::install_guard(&work, ROLE)?;
    let args = agy::agy_args(
        ROLE,
        main,
        &work,
        space,
        model,
        (previous.as_ref().map(|row| row.id.as_str()), PROMPT),
    )?;
    if let Some(address) = stopped {
        close_shell(&hc, main, address, end)?;
    }
    let new: Started = super::run(hc.command()?.args(args), end)?;
    await_ready(&hc, main, space, &new.address)?;
    if let Some(previous) = previous {
        record_resume(&work, previous, &new.address)?;
    }
    Ok(new.address)
}

// agy 1.6.4 fires SessionStart for a new conversation, but not for --conversation.
fn record_resume(work: &Path, mut previous: Conversation, address: &str) -> io::Result<()> {
    let current = read_conversation(work)?;
    if current.id != previous.id
        || current.model != previous.model
        || (current.terminal != previous.terminal && current.terminal != address)
    {
        return Err(io::Error::other(
            "The Antigravity conversation changed. Check Herdr.",
        ));
    }
    address.clone_into(&mut previous.terminal);
    agy::replace(&work.join("session.json"), &serde_json::to_vec(&previous)?)
}

fn close_shell(hc: &super::Client, main: &Path, address: &str, end: Instant) -> io::Result<()> {
    let t = agy::terminal(hc, address, end)?;
    let shell = t.foreground.as_ref().is_some_and(|p| {
        matches!(
            p.name.as_str(),
            "sh" | "bash" | "zsh" | "fish" | "dash" | "ksh" | "nu"
        )
    });
    if !owns(&t, main) || !shell || !t.recoverable_shell(ROLE.label()) {
        return Err(io::Error::other(
            "The coordinator terminal is in use. Close it in Herdr, then resume.",
        ));
    }
    let _reply: serde::de::IgnoredAny =
        super::run(hc.command()?.args(["kill", address, "--json"]), end)?;
    let after: Terminal = snapshot_query(hc, &["get", address, "--json"], end)?;
    if after.live() || after.address.as_deref() != Some(address) || !owns(&after, main) {
        return Err(io::Error::other(
            "Herdr didn’t confirm the stopped coordinator closed.",
        ));
    }
    Ok(())
}

fn await_ready(hc: &super::Client, main: &Path, space: &str, address: &str) -> io::Result<()> {
    let ready = scan_deadline(Duration::from_secs(12))?;
    loop {
        let terminal = agy::terminal(hc, address, ready)?;
        if !owns(&terminal, main)
            || terminal.labels.as_ref().and_then(|l| l.space.as_deref()) != Some(space)
        {
            return Err(io::Error::other(
                "Herdr did not confirm the Antigravity coordinator",
            ));
        }
        if terminal.agent_or_child() {
            return Ok(());
        }
        if Instant::now() >= ready {
            return Err(io::Error::other(
                "Antigravity did not become ready. Check Herdr.",
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Focus only the requested project's verified Antigravity coordinator.
/// # Errors
/// Refuses a stale target or an unavailable desktop app.
pub fn focus(main: &Path, address: &str) -> io::Result<()> {
    let t = agy::terminal(
        &snapshot_client()?,
        address,
        scan_deadline(Duration::from_secs(2))?,
    )?;
    if !owns(&t, main) || !t.agent_or_child() {
        return Err(io::Error::other(
            "The Antigravity coordinator changed. Check Herdr.",
        ));
    }
    agy::focus_tab(address, ROLE.label())
}

/// Record the ID and model from the matching Antigravity `SessionStart` hook.
/// # Errors
/// Refuses unsolicited events and events from another terminal or checkout.
pub fn record_session(input: impl Read) -> io::Result<()> {
    let (work, id, t) = agy::read_start(input, ROLE, workspace)?;
    let terminal = t.address.ok_or(io::ErrorKind::InvalidData)?;
    let model = t
        .labels
        .and_then(|labels| labels.session_model)
        .ok_or(io::ErrorKind::InvalidData)?;
    let bytes = serde_json::to_vec(&Conversation {
        terminal,
        id,
        model,
    })?;
    agy::replace(&work.join("session.json"), &bytes)
}
