use docket_core::herdr::query;
use docket_core::question::Asker;
use serde::Deserialize;
use std::{
    env,
    time::{Duration, Instant},
};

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
    let deadline = Instant::now().checked_add(Duration::from_millis(500))?;
    if let Ok(terminal) = query::<Terminal>(&["get", address, "--json"], deadline)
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
    let Some(deadline) = Instant::now().checked_add(Duration::from_secs(5)) else {
        return false;
    };
    terminal.name == asker.name
        && matches!(status.state.as_str(), "idle" | "working")
        && query::<serde::de::IgnoredAny>(
            &[
                "send",
                "--json",
                "--if",
                &status.state,
                &asker.address,
                message,
            ],
            deadline,
        )
        .is_ok()
}
