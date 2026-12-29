//! Machine contract only. No repository discovery, record reads or policy decisions.
use crate::{args, catalog, output, remote, ui};
use docket_core::store_paths as stores;
use serde::Serialize;
use std::{io, path::PathBuf};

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
    // The wire protocol is dispatched before the public command catalog.
    owner_commands.push([remote::GROUP, remote::ACT].join(" "));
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
