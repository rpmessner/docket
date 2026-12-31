//! Project owner chats and the guarded Antigravity session protocol.
use super::{Client, Terminal, scan_deadline, snapshot_client, snapshot_query};
use crate::{
    Repository,
    herdr::terminal_id,
    model_defaults::{Catalog, Kind, Store},
};
use docket_platform::checkout::run;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

mod project;
pub use project::open_project_chat;

const BUDGET: Duration = Duration::from_secs(4);
const PROMPT: &str = "You are owner-chat. Read and follow ~/.agents/skills/dispatch/chat.md. Run orient read-only. Answer the owner from docket, pull requests and build documents. Record requests as tickets and instructions; file questions from this conversation. Never launch or steer builds, publish, merge or close work. Record those requests for the coordinator instead.";
pub const SESSION_HOOK: &str = "agy-chat-session-hook";

pub(super) fn guard(home: &Path) -> Option<PathBuf> {
    let dir = [".agents/skills/dispatch", ".claude/skills/dispatch"]
        .into_iter()
        .filter_map(|path| {
            let Ok(dispatch) = home.join(path).canonicalize() else {
                return None;
            };
            Some(dispatch.ancestors().nth(2)?.join("pi/house-guard"))
        })
        .find(|dir| dir.join("agy-hook.py").is_file() && dir.join("check-file.py").is_file())?;
    // Run the adapter via Python, like Pi's destination checker, rather than relying on its shebang.
    let hooks = home.join(".claude/hooks");
    [
        "docket-owner.py",
        "block-dangerous-shell.sh",
        "block-sensitive-commit.sh",
    ]
    .into_iter()
    .all(|name| hooks.join(name).is_file())
    .then(|| dir.join("agy-hook.py"))
}

pub(crate) fn guard_available(home: &Path) -> bool {
    guard(home).is_some() && docket_platform::checkout::installed_command("python3").is_some()
}

fn workspace(main: &Path) -> io::Result<PathBuf> {
    // Keep the extra workspace under the existing house-guard write boundary.
    Ok(docket_platform::data_dir()?
        .join(crate::settings::store::SETTINGS)
        .join("agy-chat")
        .join(crate::digest::json(&main)?))
}

/// Preserve the existing launcher for other chats and keep a live agy chat when the default changes.
#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Legacy { after_agy: bool },
    Agy { model: Option<String> },
}

pub(super) fn terminal(hc: &Client, addr: &str, end: Instant) -> io::Result<Terminal> {
    if !terminal_id(addr) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let t: Terminal = snapshot_query(hc, &["get", addr, "--json"], end)?;
    if t.address.as_deref() != Some(addr) {
        return Err(io::Error::other("Herdr returned a different terminal"));
    }
    if !t.live() {
        return Err(io::Error::other(super::Refused("terminal finished")));
    }
    Ok(t)
}

pub(super) fn belongs(t: &Terminal, main: &Path, role: &str) -> bool {
    t.labels.as_ref().is_some_and(|labels| {
        labels.role.as_deref() == Some(role)
            && labels.scope.is_none()
            && labels.ticket.is_none()
            && labels.scratch.is_none()
    }) && t.cwd.as_ref().is_some_and(|cwd| {
        cwd == main || (cwd.is_absolute() && cwd.canonicalize().is_ok_and(|path| path == main))
    })
}

pub(super) fn managed(t: &Terminal) -> bool {
    t.labels.as_ref().and_then(|l| l.session_agent.as_deref()) == Some("agy")
}

/// # Errors
/// A formerly agy project must reverify its live chat before passing it to another launcher.
pub fn mode(main: &Path, chat: Option<&str>) -> io::Result<Mode> {
    // With no readable model choice, leave selection to the existing launcher.
    if let Ok(saved) = Store::open().and_then(|store| store.read())
        && saved.chats.starts_with("agy:")
    {
        // Availability affects new sessions, not an already-running chat.
        if chat.is_some() {
            return Ok(Mode::Agy { model: None });
        }
        let next = Catalog::discover().resolve(Kind::Chats, &saved.chats, false);
        let next = next.model.ok_or_else(|| io::Error::other("No project chat model is available. Check Model defaults and the Antigravity house guard."))?;
        if let Some(model) = next.id.strip_prefix("agy:") {
            return Ok(Mode::Agy {
                model: Some(model.to_owned()),
            });
        }
    }
    let after_agy = workspace(main).is_ok_and(|path| path.is_dir());
    if after_agy && let Some(addr) = chat {
        let t = terminal(&snapshot_client()?, addr, scan_deadline(BUDGET)?)?;
        if belongs(&t, main, "owner-chat") && managed(&t) {
            return Ok(Mode::Agy { model: None });
        }
    }
    Ok(Mode::Legacy { after_agy })
}

fn shell_path(path: &Path) -> io::Result<String> {
    let text = path.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    Ok(format!("'{}'", text.replace('\'', "'\"'\"'")))
}

pub(super) fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[derive(Serialize)]
struct Hook {
    command: String,
    timeout: u8,
}

#[derive(Serialize)]
struct Handler {
    matcher: &'static str,
    hooks: [Hook; 1],
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct Guard {
    pre_tool_use: [Handler; 1],
    session_start: [Hook; 1],
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Role {
    OwnerChat,
    Coordinator,
}

impl Role {
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::OwnerChat => "owner-chat",
            Self::Coordinator => "coordinator",
        }
    }

    const fn hook(self) -> &'static str {
        match self {
            Self::OwnerChat => SESSION_HOOK,
            Self::Coordinator => super::agy_coordinator::SESSION_HOOK,
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::OwnerChat => "docket-owner-chat",
            Self::Coordinator => "docket-coordinator",
        }
    }
}

// The merge check in the shared shell guard is opt-in. Keep refusing tools if
// the owner turns it off while this coordinator is still running.
const REQUIRE_APPROVAL: &str = "from pathlib import Path; import os,runpy,sys; os.environ.pop('HOUSE_GUARD_HOOKS_DIR',None); runpy.run_path(sys.argv[1],run_name='__main__') if Path.home().resolve()==Path(sys.argv[3]).resolve() and Path(sys.argv[2]).is_file() else print('{\"decision\":\"deny\",\"reason\":\"Docket merge approval is not enabled.\"}')";

pub(super) fn install_guard(work: &Path, role: Role) -> io::Result<()> {
    let unavailable = || io::Error::other("Antigravity chat needs the installed house guard");
    let home = docket_platform::expand_home("~".into());
    let guard = guard(&home).ok_or_else(unavailable)?;
    let python = docket_platform::checkout::installed_command("python3").ok_or_else(unavailable)?;
    let docket = std::env::current_exe()?;
    let dir = work.join(".agents");
    fs::create_dir_all(&dir)?;
    let python = shell_path(&python)?;
    let guard = shell_path(&guard)?;
    let command = match role {
        Role::OwnerChat => format!("{python} -IB {guard}"),
        Role::Coordinator => format!(
            "{python} -IB -c {} {guard} {} {}",
            shell_path(Path::new(REQUIRE_APPROVAL))?,
            shell_path(&docket_platform::herdr::merge_approval_switch(&home))?,
            shell_path(&home)?,
        ),
    };
    let config = BTreeMap::from([(
        role.key(),
        Guard {
            pre_tool_use: [Handler {
                matcher: "*",
                hooks: [Hook {
                    command,
                    timeout: 30,
                }],
            }],
            session_start: [Hook {
                command: format!("{} {}", shell_path(&docket)?, role.hook()),
                timeout: 10,
            }],
        },
    )]);
    replace(&dir.join("hooks.json"), &serde_json::to_vec(&config)?)
}

pub(super) fn valid_session(id: &str) -> bool {
    id.split('-').map(str::len).eq([8, 4, 4, 4, 12])
        && id.bytes().all(|b| b == b'-' || b.is_ascii_hexdigit())
}

fn session(work: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(work.join("session")) {
        Ok(id) if valid_session(&id) => Ok(Some(id)),
        Ok(_) => Err(io::Error::other("Invalid Antigravity conversation ID")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Settings<'a> {
    trusted_workspaces: [&'a Path; 2],
}

fn start_command(
    main: &Path,
    work: &Path,
    space: &str,
    model: &str,
    id: Option<&str>,
) -> io::Result<Vec<OsString>> {
    agy_args(Role::OwnerChat, main, work, space, model, (id, PROMPT))
}

pub(super) fn agy_args(
    role: Role,
    main: &Path,
    work: &Path,
    space: &str,
    model: &str,
    (id, prompt): (Option<&str>, &str),
) -> io::Result<Vec<OsString>> {
    let mut args = terminal_args(role, main, space);
    args.extend(["--label".into(), "session-agent=agy".into()]);
    if role == Role::Coordinator {
        args.extend(["--label".into(), format!("session-model={model}").into()]);
    }
    args.extend(["--".into(), "env".into()]);
    args.extend(docket_platform::herdr::terminal_docket_environment()?);
    args.extend([
        "agy".into(),
        "--no-server".into(),
        "--model".into(),
        model.into(),
        "--settings".into(),
        serde_json::to_string(&Settings {
            trusted_workspaces: [main, work],
        })?
        .into(),
        "--add-dir".into(),
        work.as_os_str().into(),
    ]);
    if let Some(id) = id {
        args.extend(["--conversation".into(), id.into()]);
    } else {
        args.extend(["--prompt-interactive".into(), prompt.into()]);
    }
    Ok(args)
}

fn project_name(main: &Path) -> String {
    let name: String = main.file_name().map_or_else(
        || "project".into(),
        |name| {
            name.to_string_lossy()
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                        c.to_ascii_lowercase()
                    } else {
                        '-'
                    }
                })
                .skip_while(|c| !c.is_ascii_alphanumeric())
                .take(23)
                .collect()
        },
    );
    if name.is_empty() {
        "project".into()
    } else {
        name
    }
}

fn terminal_args(role: Role, main: &Path, space: &str) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["run", "--bg", "--outlive-parent", "--no-parent", "--json"]
        .map(OsString::from)
        .into();
    // Herdr names are globally unique, but owner chat identity is the main checkout path.
    if role == Role::Coordinator {
        args.extend([
            "--name".into(),
            format!("{}-agy-coord", project_name(main)).into(),
        ]);
    }
    args.extend([
        "--cwd".into(),
        main.as_os_str().into(),
        "--label".into(),
        format!("role={}", role.label()).into(),
        "--label".into(),
        format!("herdr.space={space}").into(),
    ]);
    args
}

fn live_chat(hc: &Client, main: &Path, end: Instant) -> io::Result<Option<Terminal>> {
    let mut chats = live_project_roles(hc, main, Role::OwnerChat, end)?;
    if chats.len() > 1 {
        return Err(io::Error::other("More than one live project chat in Herdr"));
    }
    Ok(chats.pop())
}

fn live_project_roles(
    hc: &Client,
    main: &Path,
    role: Role,
    end: Instant,
) -> io::Result<Vec<Terminal>> {
    let label = format!("role={}", role.label());
    let scan = || {
        let list: super::Listing = snapshot_query(hc, &["ls", "--label", &label, "--json"], end)
            .map_err(|error| project::unreachable(&error))?;
        let mut found = Vec::new();
        for row in list
            .local_terminals()
            .filter(|row| matches!(row.state, super::State::Live))
        {
            let t = terminal(hc, &row.address, end)?;
            if belongs(&t, main, role.label()) {
                found.push(t);
            }
        }
        Ok(found)
    };
    // Restart once rather than use a partial roster to decide whether to launch.
    scan().or_else(|error| {
        if super::stale_terminal(&error) {
            scan()
        } else {
            Err(error)
        }
    })
}

#[derive(Deserialize)]
struct LaunchReply {
    address: String,
}

/// Start the unchanged Claude owner chat when its coordinator is managed by Docket in agy.
/// # Errors
/// Refuses if the coordinator, chat history, or Herdr reply cannot be verified.
pub fn ensure_claude(main: &Path, coordinator: &str) -> io::Result<String> {
    let lock = fs::File::open(main)?;
    lock.try_lock().map_err(io::Error::other)?;
    let hc = snapshot_client()?;
    let end = scan_deadline(BUDGET)?;
    let current = terminal(&hc, coordinator, end)?;
    if !super::agy_coordinator::owns(&current, main) {
        return Err(io::Error::other(
            "Cannot verify the project's Antigravity coordinator",
        ));
    }
    let space = current
        .labels
        .as_ref()
        .and_then(|l| l.space.as_deref())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| io::Error::other("The coordinator has no Herdr space"))?;
    if let Some(chat) = live_chat(&hc, main, end)? {
        return chat_in_space(&chat, main, space);
    }
    let previous = claude_history(&hc, main, end)?;
    let session = match &previous {
        Some(id) => id.clone(),
        None => new_claude_session()?,
    };
    let mut args = terminal_args(Role::OwnerChat, main, space);
    args.extend([
        "--label".into(),
        format!("session={session}").into(),
        "--".into(),
        "env".into(),
    ]);
    args.extend(docket_platform::herdr::terminal_docket_environment()?);
    args.push("claude".into());
    if previous.is_some() {
        args.extend(["--resume".into(), session.into()]);
    } else {
        let saved = Store::open()?.read()?;
        if let Some(model) = Catalog::discover()
            .resolve(Kind::Chats, &saved.chats, false)
            .model
            && let Some(model) = model.id.strip_prefix("claude:")
        {
            args.extend(["--model".into(), model.into()]);
        }
        args.extend(["--session-id".into(), session.into()]);
    }
    args.push(PROMPT.into());
    let end = scan_deadline(BUDGET)?;
    let reply: LaunchReply = super::run(hc.command()?.args(args), end)?;
    chat_in_space(&terminal(&hc, &reply.address, end)?, main, space)
}

fn chat_in_space(chat: &Terminal, main: &Path, space: &str) -> io::Result<String> {
    if !belongs(chat, main, Role::OwnerChat.label())
        || chat.labels.as_ref().and_then(|l| l.space.as_deref()) != Some(space)
    {
        return Err(io::Error::other(
            "The chat and coordinator have different Herdr spaces",
        ));
    }
    chat.address
        .clone()
        .ok_or_else(|| io::ErrorKind::InvalidData.into())
}

fn claude_history(hc: &Client, main: &Path, end: Instant) -> io::Result<Option<String>> {
    Ok(interrupted_chat(hc, main, end)?
        .filter(|labels| {
            labels
                .session_agent
                .as_deref()
                .is_none_or(|agent| agent == "claude")
        })
        .and_then(|labels| labels.session)
        .filter(|id| valid_session(id)))
}

fn interrupted_chat(hc: &Client, main: &Path, end: Instant) -> io::Result<Option<super::Labels>> {
    let list: super::Listing = snapshot_query(
        hc,
        &["ls", "--all", "--label", "role=owner-chat", "--json"],
        end,
    )?;
    let mut recent = None;
    for entry in list
        .local_terminals()
        .filter(|row| matches!(row.state, super::State::Finished))
    {
        let row: Terminal = match snapshot_query(hc, &["get", &entry.address, "--json"], end) {
            Ok(row) => row,
            Err(error) if super::terminal_refusal(&error) == Some("terminal not found") => continue,
            Err(error) => return Err(error),
        };
        if !row.live()
            && row.address.as_deref() == Some(&entry.address)
            && belongs(&row, main, Role::OwnerChat.label())
            && recent
                .as_ref()
                .is_none_or(|old: &Terminal| old.finished_ms < row.finished_ms)
        {
            recent = Some(row);
        }
    }
    Ok(recent
        .filter(|row| {
            matches!(row.signal, Some(1 | 15)) || matches!(row.exit_code, Some(129 | 143))
        })
        .and_then(|row| row.labels))
}

fn new_claude_session() -> io::Result<String> {
    let a = getrandom::u64().map_err(io::Error::other)?;
    let b = getrandom::u64().map_err(io::Error::other)?;
    // RFC 9562 UUIDv4: the version and variant bits are not random.
    Ok(format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        a >> 32,
        (a >> 16) & 0xffff,
        (a & 0xfff) | 0x4000,
        ((b >> 48) & 0x3fff) | 0x8000,
        b & 0xffff_ffff_ffff
    ))
}

/// Start or reuse one chat in the verified coordinator's workspace.
/// # Errors
/// Refuses an unguarded launch, a changed coordinator, ambiguous roles or a missing Herdr reply.
pub fn ensure(
    main: &Path,
    coordinator: &str,
    model: Option<&str>,
    new_coordinator: bool,
) -> io::Result<String> {
    if Repository::main_checkout(main).map_err(io::Error::other)? != main {
        return Err(io::Error::other(
            "Antigravity chat requires the main checkout",
        ));
    }
    let work = workspace(main)?;
    fs::create_dir_all(&work)?;
    let lock = docket_platform::open_private_lock(&work.join("launch.lock"))?;
    lock.try_lock().map_err(|error| {
        io::Error::other(format!(
            "Could not lock the project's Antigravity chat: {error}"
        ))
    })?;
    let hc = snapshot_client()?;
    let end = scan_deadline(BUDGET)?;
    let c = terminal(&hc, coordinator, end)?;
    if !belongs(&c, main, "coordinator") {
        return Err(io::Error::other("Cannot verify the project's coordinator"));
    }
    let space = if let Some(space) = c
        .labels
        .as_ref()
        .and_then(|l| l.space.as_deref())
        .filter(|space| !space.is_empty())
    {
        space.to_owned()
    } else if new_coordinator {
        // The headless single-role launcher doesn't assign a space.
        let name = main
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .ok_or(io::ErrorKind::InvalidInput)?;
        let c: Terminal = super::run(
            hc.command()?.args([
                "label",
                coordinator,
                &format!("herdr.space={name}"),
                "--json",
            ]),
            end,
        )?;
        if !belongs(&c, main, "coordinator")
            || c.labels.as_ref().and_then(|l| l.space.as_deref()) != Some(name)
        {
            return Err(io::Error::other(
                "Could not verify the coordinator's new Herdr space",
            ));
        }
        name.to_owned()
    } else {
        return Err(io::Error::other(
            "Cannot pair chat: the coordinator has no Herdr space",
        ));
    };
    if let Some(chat) = live_chat(&hc, main, end)? {
        if chat.labels.as_ref().and_then(|l| l.space.as_deref()) != Some(space.as_str()) {
            return Err(io::Error::other(
                "The chat and coordinator have different Herdr spaces",
            ));
        }
        return chat
            .address
            .ok_or_else(|| io::ErrorKind::InvalidData.into());
    }
    let model =
        model.ok_or_else(|| io::Error::other("The Antigravity chat is no longer running"))?;
    start_agy(&hc, main, &work, &space, model)
}

fn start_agy(
    hc: &Client,
    main: &Path,
    work: &Path,
    space: &str,
    model: &str,
) -> io::Result<String> {
    install_guard(work, Role::OwnerChat)?;
    let id = session(work)?;
    let command = start_command(main, work, space, model, id.as_deref())?;
    let end = scan_deadline(BUDGET)?;
    let started: LaunchReply = super::run(hc.command()?.args(command), end)?;
    let new = terminal(hc, &started.address, end)?;
    if !managed(&new) {
        return Err(io::Error::other(
            "Herdr did not confirm the Antigravity chat",
        ));
    }
    chat_in_space(&new, main, space)
}

/// Focus a verified live chat in the desktop app, allowing time for terminal adoption.
/// # Errors
/// Returns a failure if Herdr cannot focus the address.
pub fn focus(address: &str) -> io::Result<()> {
    focus_tab(address, "chat")
}

pub(super) fn focus_tab(address: &str, title: &str) -> io::Result<()> {
    if !terminal_id(address) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let path = docket_platform::herdr::desktop_path()?;
    let deadline = scan_deadline(Duration::from_secs(2))?;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let out = run(
            Path::new("."),
            path.as_deref(),
            remaining,
            4096,
            docket_platform::herdr::focus_command(address),
        )?;
        if out.status.success() {
            // The direct launcher doesn't go through coordinator-start's tab naming.
            drop(name_tab(address, title, path.as_deref()));
            return Ok(());
        }
        let error = std::str::from_utf8(&out.stdout).map_err(io::Error::other)?;
        if !error.contains("no running terminal") || Instant::now() >= deadline {
            return Err(io::Error::other(format!(
                "Could not focus {title} {address}: {}",
                error.trim()
            )));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn name_tab(address: &str, title: &str, path: Option<&std::ffi::OsStr>) -> io::Result<()> {
    #[derive(Deserialize)]
    struct Layout {
        spaces: Vec<Space>,
    }
    #[derive(Deserialize)]
    struct Space {
        tabs: Vec<Tab>,
    }
    #[derive(Deserialize)]
    struct Tab {
        id: String,
        name: String,
        terminals: Vec<Pane>,
    }
    #[derive(Deserialize)]
    struct Pane {
        terminal: String,
    }
    let call = |args: &[&str]| {
        let mut app = std::process::Command::new("herdr-app");
        app.args(args);
        run(Path::new("."), path, Duration::from_secs(2), 65_536, app)
    };
    let out = call(&["ls"])?;
    if out.status.success() {
        let layout: Layout = serde_json::from_slice(&out.stdout)?;
        for tab in layout.spaces.into_iter().flat_map(|space| space.tabs) {
            if let [pane] = tab.terminals.as_slice()
                && pane.terminal == address
                && !tab.name.is_empty()
                && tab.name.bytes().all(|b| b.is_ascii_digit())
            {
                drop(call(&[
                    "do",
                    "tab.rename",
                    "--id",
                    &tab.id,
                    "--name",
                    title,
                ])?);
                break;
            }
        }
    }
    Ok(())
}

/// Save only the conversation ID from agy's `SessionStart` event for a qualified terminal.
/// # Errors
/// Rejects events not belonging to the Docket-launched project chat.
pub fn record_session(input: impl Read) -> io::Result<()> {
    let (work, id, _) = read_start(input, Role::OwnerChat, workspace)?;
    replace(&work.join("session"), id.as_bytes())
}

pub(super) fn read_start(
    input: impl Read,
    role: Role,
    workspace: impl Fn(&Path) -> io::Result<PathBuf>,
) -> io::Result<(PathBuf, String, Terminal)> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Started {
        hook_event_name: String,
        conversation_id: String,
        cwd: PathBuf,
        workspace_paths: Vec<PathBuf>,
    }
    let mut bytes = Vec::new();
    input.take(64 * 1024).read_to_end(&mut bytes)?;
    let event: Started = serde_json::from_slice(&bytes)?;
    if event.hook_event_name != "SessionStart"
        || !valid_session(&event.conversation_id)
        || !event.cwd.is_absolute()
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let main = event.cwd.canonicalize()?;
    let work = workspace(&main)?.canonicalize()?;
    let in_workspace = |expected: &Path| {
        event
            .workspace_paths
            .iter()
            .any(|path| path == expected || path.canonicalize().is_ok_and(|p| p == expected))
    };
    if !in_workspace(&main) || !in_workspace(&work) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let addr = std::env::var("HC_TERMINAL_ID").map_err(io::Error::other)?;
    let t = terminal(&snapshot_client()?, &addr, scan_deadline(BUDGET)?)?;
    if !belongs(&t, &main, role.label()) || !managed(&t) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok((work, event.conversation_id, t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_pins_the_recorded_conversation_instead_of_prompting_a_new_chat() {
        let work = tempfile::tempdir().unwrap();
        let main = Path::new("/repos/example");
        let id = "f9578d90-42ed-44b7-8418-8e914619baf1";
        let args =
            |chat| start_command(main, work.path(), "example", "gemini-4-neon-low", chat).unwrap();
        assert!(args(None).ends_with(&["--prompt-interactive".into(), PROMPT.into()]));
        assert!(args(Some(id)).ends_with(&["--conversation".into(), id.into()]));
        assert!(
            !args(Some(id))
                .iter()
                .any(|arg| arg == "--continue" || arg == "--prompt-interactive")
        );
        assert!(
            !args(Some(id))
                .iter()
                .any(|arg| arg == "--dangerously-skip-permissions")
        );
    }

    #[test]
    fn malformed_session_record_refuses_to_launch() {
        let work = tempfile::tempdir().unwrap();
        assert_eq!(session(work.path()).unwrap(), None);
        replace(&work.path().join("session"), b"random other conversation").unwrap();
        assert!(session(work.path()).is_err());
    }
}
