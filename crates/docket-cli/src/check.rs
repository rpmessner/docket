use crate::{CliError, output};
use docket_core::{Repository, check};
use std::{env, process::ExitCode};

pub(super) fn run(root: &std::path::Path, args: &crate::Args<'_>) -> Result<ExitCode, CliError> {
    let setup = args.cmd.path == "repo add";
    if setup && !args.options.contains_key("--owner") {
        return Err(crate::usage(
            "Only the owner may add a checkout. Agents use docket repo request.",
        )
        .into());
    }
    let change = if setup {
        let config = docket_platform::window_config()?;
        let added = docket_core::onboarding::add_local(&config, root)?;
        Some((config, added))
    } else {
        None
    };
    if let Some(id) = args.options.get("--clean-closed") {
        if args.options.contains_key("--clean-go") {
            return Err(
                crate::usage("choose either --clean-closed ID or --clean-go --owner").into(),
            );
        }
        Repository::clean_closed(root, id)?;
    } else if args.options.contains_key("--clean-go") {
        Repository::clean_go(
            root,
            args.options
                .contains_key("--owner")
                .then_some(docket_core::Role::Owner),
        )?;
    }
    let mut report = check::check_claims(root, args.options.contains_key("--all"));
    // Only the open window has delivery receipts. Never infer them from saved answers.
    if let Some(warning) = answer_warning(root) {
        report.warnings.push(warning);
    }
    if let Ok(config) = docket_core::coordinator::Config::read() {
        report
            .warnings
            .extend(config.deprecations().into_iter().map(str::to_owned));
    }
    if Repository::main_checkout(root).is_ok_and(|main| main == root) {
        match docket_platform::window_config()
            .and_then(|path| docket_core::capacity::Limits::read(&path))
        {
            Ok(limits) if limits.global.is_none() => report
                .warnings
                .push("Global build limit unset. The owner can set it in Builds.".into()),
            Ok(_) => {}
            Err(error) => report
                .warnings
                .push(format!("Cannot read build limits: {error}")),
        }
    }
    if let Some((config, added)) = change {
        output::setup(root, &config, added, &report, args.json)?;
    } else {
        output::check(&report, args.json)?;
    }
    Ok(if report.valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

fn answer_warning(root: &std::path::Path) -> Option<String> {
    let Ok(pid) = env::var_os("DOCKET_WINDOW_PID")
        .map(|s| s.to_string_lossy().parse())
        .transpose()
    else {
        return None;
    };
    let Ok((_, socket)) = docket_platform::control::connect(pid) else {
        return None;
    };
    if docket_wire::write(&socket, &docket_wire::Request::State, &[]).is_err() {
        return None;
    }
    let Ok((docket_wire::Reply::State(state), _)) = docket_wire::read(&socket) else {
        return None;
    };
    state.undelivered_answers.get(root)?;
    state.coordinator_warnings.get(root).cloned()
}
