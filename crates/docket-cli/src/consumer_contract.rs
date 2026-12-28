use docket_core::{
    consumer_contract::{Consumer, Contract, JSON, LauncherDeclaration},
    status::today,
};
use serde::Deserialize;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    version: u64,
}

pub(super) fn print() -> io::Result<()> {
    io::stdout().lock().write_all(JSON.as_bytes())
}

fn declared(path: &Path) -> Option<u64> {
    // A declaration is a tiny regular file, not input to wait on indefinitely.
    if !path.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    let Ok(file) = fs::File::open(path) else {
        return None;
    };
    if file.take(257).read_to_end(&mut bytes).is_err()
        || bytes.len() > 256
        || !bytes.trim_ascii_start().starts_with(b"{")
    {
        return None;
    }
    let Ok(declaration) = serde_json::from_slice::<Declaration>(&bytes) else {
        return None;
    };
    (declaration.version > 0).then_some(declaration.version)
}

pub(super) fn warn_once() {
    let Ok(contract) = serde_json::from_str::<Contract>(JSON) else {
        return;
    };
    let home = docket_platform::expand_home(PathBuf::from("~"));
    if !home.is_absolute() {
        return;
    }
    let Ok(data) = docket_platform::data_dir() else {
        return;
    };
    let state = data.join("consumer-contract-warnings");
    let day = today();
    for consumer in &contract.consumers {
        if let Some(warning) = warning(&home, &state, consumer, contract.version, &day) {
            drop(writeln!(io::stderr().lock(), "{warning}"));
        }
    }
}

fn warning(
    home: &Path,
    state: &Path,
    consumer: &Consumer,
    required: u64,
    day: &str,
) -> Option<String> {
    let path = home.join(&consumer.declaration);
    let version = if consumer.id == "launcher" {
        LauncherDeclaration::read(&path).map(|declaration| declaration.version)
    } else {
        declared(&path)
    };
    if version.is_some_and(|v| v >= required) {
        return None;
    }
    let stamp = version.map_or_else(
        || state.join(format!("{}-{required}", consumer.id)),
        |v| state.join(format!("{}-{required}-declared-{v}", consumer.id)),
    );
    if !claim_warning(state, &stamp, day).unwrap_or(true) {
        return None;
    }
    let declared = version.map_or_else(
        || "declares no version".into(),
        |v| format!("declares version {v}"),
    );
    Some(format!(
        "warning: {} {declared}; Docket needs consumer contract version {required}. Update it to support {}, then have its installer write {{\"version\":{required}}} to ~/{}.",
        consumer.name, consumer.must_learn, consumer.declaration,
    ))
}

fn claim_warning(state: &Path, stamp: &Path, day: &str) -> io::Result<bool> {
    fs::create_dir_all(state)?;
    let lock_path = state.join("warnings.lock");
    if lock_path
        .symlink_metadata()
        .is_ok_and(|meta| !meta.is_file())
    {
        return Err(io::Error::other("expected a regular warning lock file"));
    }
    let lock = docket_platform::open_private_lock(&lock_path)?;
    lock.lock()?;
    match stamp.symlink_metadata() {
        Ok(meta) if !meta.is_file() => {
            return Err(io::Error::other("expected a warning stamp file"));
        }
        Ok(_) => {
            let mut bytes = Vec::new();
            fs::File::open(stamp)?.take(32).read_to_end(&mut bytes)?;
            if bytes == day.as_bytes() {
                return Ok(false);
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e),
    }
    docket_platform::write_private_atomic(state, stamp, day.as_bytes())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{Contract, JSON, fs, warning};

    #[test]
    fn the_catalog_supports_every_advertised_command_and_flag() {
        let contract: Contract = serde_json::from_str(JSON).unwrap();
        for (path, flags) in &contract.commands {
            // Exact argv fast paths; their output is exercised by CLI integration tests.
            if matches!(path.as_str(), "guard paths" | "pull checkout") {
                assert_eq!(flags, &["--json"]);
                continue;
            }
            let command = crate::catalog::COMMANDS
                .iter()
                .find(|cmd| cmd.path == path)
                .unwrap_or_else(|| panic!("missing command: {path}"));
            for flag in flags {
                assert!(
                    matches!(flag.as_str(), "--help" | "--json")
                        || command.flags.iter().any(|(name, _, _)| *name == flag),
                    "{path}: missing {flag}"
                );
            }
        }
        for command in contract.command_arguments.keys() {
            assert!(
                contract.commands.contains_key(command),
                "arguments for unknown path: {command}"
            );
        }
    }

    #[test]
    fn a_new_declared_problem_warns_immediately_even_on_the_same_day() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let state = home.join("warnings");
        let contract: Contract = serde_json::from_str(JSON).unwrap();
        let consumer = contract
            .consumers
            .iter()
            .find(|c| c.id == "launcher")
            .unwrap();
        let declaration = home.join(&consumer.declaration);
        let config = declaration.parent().unwrap();
        fs::create_dir_all(config).unwrap();
        // A synthetic requirement lets positive, behind declarations exercise this branch.
        let warn = || warning(home, &state, consumer, 3, "2026-12-22");
        assert!(warn().unwrap().contains("declares no version"));
        for version in [1, 2] {
            docket_platform::write_private_atomic(
                config,
                &declaration,
                format!("{{\"version\":{version}}}").as_bytes(),
            )
            .unwrap();
            let message = warn().expect("an unseen version should warn immediately");
            assert!(
                message.contains(&format!("declares version {version}")),
                "{message}"
            );
            assert!(
                message.contains("installer write {\"version\":3}"),
                "{message}"
            );
            assert!(warn().is_none());
        }
        fs::remove_file(declaration).unwrap();
        assert!(warn().is_none(), "missing already warned today");
    }
}
