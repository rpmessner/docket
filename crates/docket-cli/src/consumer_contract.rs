use docket_core::consumer_contract::{Contract, JSON};
use serde::Deserialize;
use std::{
    env, fs,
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
    let Some(home) = env::home_dir() else { return };
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".local/state"))
        .join("docket/consumer-contract");
    let required = contract.version;
    for consumer in contract.consumers {
        let version = declared(&home.join(&consumer.declaration));
        if version.is_some_and(|v| v >= required) {
            continue;
        }
        let marker = state.join(format!("{}-{required}", consumer.id));
        if fs::create_dir_all(&state)
            .and_then(|()| fs::File::create_new(marker))
            .is_err_and(|e| e.kind() == io::ErrorKind::AlreadyExists)
        {
            continue;
        }
        let declared = version.map_or_else(
            || "declares no version".into(),
            |v| format!("declares version {v}"),
        );
        drop(writeln!(
            io::stderr().lock(),
            "warning: {} {declared}; Docket needs consumer contract version {required}. Update it to support {}, then have its installer write {{\"version\":{required}}} to ~/{}.",
            consumer.name,
            consumer.must_learn,
            consumer.declaration,
        ));
    }
}
