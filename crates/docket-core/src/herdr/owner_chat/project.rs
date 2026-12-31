use super::{
    BUDGET, Catalog, Client, Kind, LaunchReply, PROMPT, Repository, Role, Store, Terminal, belongs,
    chat_in_space, focus, fs, interrupted_chat, io, live_chat, new_claude_session, prepare_agy,
    project_name, scan_deadline, snapshot_client, snapshot_query, start_agy, terminal,
    terminal_args, valid_session, workspace,
};
use std::path::Path;

/// Focus this project's live owner chat, or launch only that role in its main checkout.
///
/// # Errors
/// Refuses to launch if the main checkout or live Herdr roster cannot be verified,
/// another launch is in progress, or the configured agent cannot be started safely.
pub fn open_project_chat(root: &Path) -> io::Result<()> {
    let main = Repository::main_checkout(root).map_err(io::Error::other)?;
    let lock = fs::File::open(&main)?;
    // One discovery-and-launch at a time, including clicks in separate windows or worktrees.
    lock.try_lock().map_err(|error| match error {
        fs::TryLockError::WouldBlock => io::Error::other("This project’s chat is already opening."),
        fs::TryLockError::Error(error) => error,
    })?;
    let hc = snapshot_client().map_err(|error| unreachable(&error))?;
    let address = find_or_start(&hc, &main)?;
    focus(&address)
}

pub(super) fn unreachable(error: &io::Error) -> io::Error {
    io::Error::other(format!("Cannot reach Herdr to open Chat: {error}"))
}

fn find_or_start(hc: &Client, main: &Path) -> io::Result<String> {
    let live = live_chat(hc, main, scan_deadline(BUDGET)?)?;
    if let Some(chat) = &live
        && !restored_shell(chat)
    {
        return chat
            .address
            .clone()
            .ok_or_else(|| io::ErrorKind::InvalidData.into());
    }
    let stopped = live.as_ref();
    let saved = Store::open()?.read()?.chats;
    let choice = Catalog::discover().resolve(Kind::Chats, &saved, false);
    let model = choice.model.as_ref().map(|model| model.id.as_str());
    let space = stopped
        .and_then(|chat| chat.labels.as_ref()?.space.as_deref())
        .filter(|space| !space.is_empty())
        .or_else(|| main.file_name().and_then(std::ffi::OsStr::to_str))
        .ok_or_else(|| io::Error::other("The main checkout needs a project name."))?;
    if let Some(model) = model.and_then(|id| id.strip_prefix("agy:")) {
        let work = workspace(main)?;
        fs::create_dir_all(&work)?;
        let lock = docket_platform::open_private_lock(&work.join("launch.lock"))?;
        lock.try_lock().map_err(io::Error::other)?;
        let command = prepare_agy(main, &work, space, model)?;
        close_restored_shell(hc, main, stopped)?;
        return start_agy(hc, main, space, command);
    }
    start_legacy(
        hc,
        main,
        space,
        saved == crate::model_defaults::AUTOMATIC,
        model,
        stopped,
    )
}

fn restored_shell(chat: &Terminal) -> bool {
    chat.recoverable_shell(Role::OwnerChat.label())
        && chat.argv.as_ref().is_some_and(|argv| argv.len() == 1)
        && chat.foreground.as_ref().is_some_and(|p| {
            matches!(
                p.name.as_str(),
                "sh" | "bash" | "zsh" | "fish" | "dash" | "ksh" | "nu"
            ) && chat
                .pid
                .zip(p.pid)
                .is_none_or(|(root, foreground)| root == foreground)
        })
}

fn close_restored_shell(hc: &Client, main: &Path, stopped: Option<&Terminal>) -> io::Result<()> {
    let Some(stopped) = stopped else {
        return Ok(());
    };
    let address = stopped
        .address
        .as_deref()
        .ok_or(io::ErrorKind::InvalidData)?;
    let end = scan_deadline(BUDGET)?;
    let current = terminal(hc, address, end)?;
    if !belongs(&current, main, Role::OwnerChat.label())
        || !restored_shell(&current)
        || current.created_ms != stopped.created_ms
        || current.pid != stopped.pid
    {
        return Err(io::Error::other(
            "The chat terminal changed or is in use. Try Chat again.",
        ));
    }
    let _reply: serde::de::IgnoredAny =
        super::super::run(hc.command()?.args(["kill", address, "--json"]), end)?;
    let closed: Terminal = snapshot_query(hc, &["get", address, "--json"], end)?;
    if closed.live()
        || closed.address.as_deref() != Some(address)
        || !belongs(&closed, main, Role::OwnerChat.label())
    {
        return Err(io::Error::other(
            "Herdr didn’t confirm the stopped chat closed.",
        ));
    }
    Ok(())
}

fn start_legacy(
    hc: &Client,
    main: &Path,
    space: &str,
    automatic: bool,
    model: Option<&str>,
    stopped: Option<&Terminal>,
) -> io::Result<String> {
    let restored = stopped
        .and_then(|chat| chat.labels.as_ref())
        .filter(|labels| labels.session.as_deref().is_some_and(valid_session));
    let history = if restored.is_none() {
        interrupted_chat(hc, main, scan_deadline(BUDGET)?)?
    } else {
        None
    };
    let previous = restored.or(history.as_ref());
    let mut args = terminal_args(Role::OwnerChat, main, space, &project_name(main), "chat");
    // Pi is not a project chat default, but Automatic can resume a legacy Pi chat.
    let pi = automatic
        && previous.is_some_and(|labels| labels.session_agent.as_deref() == Some("pi"))
        && docket_platform::checkout::installed_command("pi").is_some();
    let agent = if pi { "pi" } else { "claude" };
    let resumed = previous
        .filter(|labels| labels.session_agent.as_deref().unwrap_or("claude") == agent)
        .and_then(|labels| labels.session.as_deref())
        .filter(|id| valid_session(id));
    let session = resumed.map_or_else(new_claude_session, |id| Ok(id.to_owned()))?;
    args.extend(["--label".into(), format!("session={session}").into()]);
    if pi {
        args.extend(["--label".into(), "session-agent=pi".into()]);
    }
    args.extend(["--".into(), "env".into()]);
    args.extend(docket_platform::herdr::terminal_docket_environment()?);
    args.push(agent.into());
    let model = if pi {
        previous.and_then(|labels| labels.session_model.as_deref())
    } else {
        Some(
            model
                .and_then(|id| id.strip_prefix("claude:"))
                .ok_or_else(|| {
                    io::Error::other("No project chat model is available. Check Model defaults.")
                })?,
        )
    };
    if let Some(model) = model.filter(|_| pi || resumed.is_none()) {
        args.extend(["--model".into(), model.into()]);
    }
    let session_arg = if pi || resumed.is_none() {
        "--session-id"
    } else {
        "--resume"
    };
    args.extend([session_arg.into(), session.into(), PROMPT.into()]);
    close_restored_shell(hc, main, stopped)?;
    let end = scan_deadline(BUDGET)?;
    let reply: LaunchReply = super::super::run(hc.command()?.args(args), end)?;
    chat_in_space(&terminal(hc, &reply.address, end)?, main, space)
}
