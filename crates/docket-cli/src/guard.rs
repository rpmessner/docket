//! `PreToolUse` hook output and the existing machine path contract.
use crate::{CliError, args, catalog, output, ui};
use docket_core::store_paths as stores;
use serde::Serialize;
use std::{env, io, path::PathBuf, process::ExitCode};

pub(super) fn pre_tool_use() -> Result<ExitCode, CliError> {
    #[derive(Serialize)]
    struct Reply {
        decision: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    }
    let payload: docket_core::guard::HookEvent = serde_json::from_reader(io::stdin().lock())
        .map_err(|err| crate::usage(&format!("invalid PreToolUse JSON: {err}")))?;
    let decision = payload.evaluate(&env::current_dir()?);
    if decision.antigravity {
        output::json(&Reply {
            decision: if decision.refusal.is_some() {
                "deny"
            } else {
                "allow"
            },
            reason: decision.refusal,
        })
        .map_err(CliError::Stdout)?;
    } else if let Some(reason) = decision.refusal {
        return Err(crate::usage(&reason).into());
    }
    Ok(ExitCode::SUCCESS)
}

#[derive(Serialize)]
struct Facts {
    git_common: Vec<PathBuf>,
    checkout: &'static [&'static str],
    data_root: PathBuf,
    data: Vec<&'static str>,
    config: PathBuf,
    projects: PathBuf,
    projects_local: PathBuf,
    owner_flags: [&'static str; 2],
    owner_commands: Vec<String>,
    owner_ui_send: &'static [&'static str],
    settings: Vec<PathBuf>,
}

pub(super) fn paths() -> io::Result<()> {
    let mut git_common: Vec<_> = stores::GIT_ONLY
        .iter()
        .chain(stores::GIT_AND_CHECKOUT)
        .chain(stores::GIT_AND_DATA)
        .map(|name| PathBuf::from(stores::ROOT).join(name))
        .collect();
    git_common.sort_unstable();
    let mut data = [stores::DATA_ONLY, stores::GIT_AND_DATA].concat();
    data.sort_unstable();
    let mut owner_commands: Vec<_> = catalog::COMMANDS
        .iter()
        .filter(|cmd| cmd.flags.iter().any(|flag| flag.0 == args::OWNER))
        .map(|cmd| cmd.path.to_owned())
        .collect();
    owner_commands.sort_unstable();
    let registry = docket_platform::registry_dir()
        .ok_or_else(|| io::Error::other("no project registry directory"))?;
    let registry = std::path::absolute(registry)?;
    let [projects, projects_local] =
        docket_platform::REGISTRY_FILES.map(|name| registry.join(name));
    output::json(&Facts {
        git_common,
        checkout: stores::GIT_AND_CHECKOUT,
        data_root: docket_platform::data_dir()?,
        data,
        config: docket_platform::window_config()?,
        projects,
        projects_local,
        owner_flags: [args::OWNER, args::OWNER_ALIAS],
        owner_commands,
        owner_ui_send: ui::OWNER_ACTIONS,
        settings: docket_core::settings::guarded_paths()?,
    })
}
