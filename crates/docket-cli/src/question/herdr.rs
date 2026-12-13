use docket_core::question::Asker;
use serde::Deserialize;
use std::{env, process::Command};

#[derive(Deserialize)]
struct Terminal {
    address: String,
    name: Option<String>,
    status: Option<Status>,
}
#[derive(Deserialize)]
struct Status {
    state: String,
}

fn get(address: &str) -> Option<Terminal> {
    if address.is_empty() || address.starts_with('-') {
        return None;
    }
    let Ok(reply) = Command::new("hc").args(["get", address, "--json"]).output() else {
        return None;
    };
    if reply.status.success()
        && let Ok(terminal) = serde_json::from_slice::<Terminal>(&reply.stdout)
        && terminal.address == address
    {
        return Some(terminal);
    }
    None
}
pub(super) fn asker() -> Option<Asker> {
    let Ok(address) = env::var("HC_TERMINAL_ID") else {
        return None;
    };
    Some(Asker {
        name: get(&address).and_then(|t| t.name),
        address,
    })
}
// Never paste into a shell or an agent waiting for a permission decision.
pub(super) fn send(asker: &Asker, message: &str) -> bool {
    let Some(terminal) = get(&asker.address) else {
        return false;
    };
    let Some(status) = terminal.status else {
        return false;
    };
    terminal.name == asker.name
        && matches!(status.state.as_str(), "idle" | "working")
        && Command::new("hc")
            .args(["send", "--if", &status.state, &asker.address, message])
            .output()
            .is_ok_and(|reply| reply.status.success())
}
