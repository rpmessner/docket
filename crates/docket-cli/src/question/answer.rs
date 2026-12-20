use super::{Action, CliError, Questions, report_change, usage};

pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    let Some((id, args)) = args.split_first() else {
        return Err(usage("expected answer <id> --owner <response>").into());
    };
    let (role, args) = match args {
        [flag, rest @ ..] if flag == "--owner" => (Some(docket_core::Role::Owner), rest),
        _ => (None, args),
    };
    let (always, args) = match args {
        [flag, rest @ ..] if flag == "--always" => (true, rest),
        _ => (false, args),
    };
    let action = match args {
        [flag] if flag == "--accept" => Action::Accept,
        [flag] if flag == "--not-now" => Action::SetAside,
        [flag] if flag == "--needs-evidence" => Action::RequestEvidence,
        [text] if !text.starts_with("--") => Action::Write(text.clone()),
        [flag, text] if flag == "--text" => Action::Write(text.clone()),
        [flag, items @ ..] if flag == "--pick" => Action::Pick(items.to_vec()),
        _ => {
            return Err(usage(
                "expected text, --accept, --pick <options...>, --not-now or --needs-evidence",
            )
            .into());
        }
    };
    let result = if always {
        store.change_always(id, action, role)?
    } else {
        store.change(id, action, role)?
    };
    report_change(store, result, json)
}
