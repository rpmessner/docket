use super::{Asker, State, store::valid_question_id};
use crate::herdr::query;
use serde::Deserialize;
use std::{
    env, io,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
struct Terminal {
    address: String,
    name: Option<String>,
    state: String,
    status: Option<Status>,
    foreground: Option<Program>,
}
#[derive(Deserialize)]
struct Program {
    name: String,
}
#[derive(Deserialize)]
struct Status {
    state: String,
    app: Option<String>,
}

fn deadline(duration: Duration) -> Result<Instant, String> {
    Instant::now()
        .checked_add(duration)
        .ok_or_else(|| "invalid deadline".into())
}

// Do not surface arbitrary client output (including echoed answer text) in the journal.
fn failure(error: &io::Error) -> String {
    if error.kind() == io::ErrorKind::TimedOut {
        "hc timed out".into()
    } else if error.kind() == io::ErrorKind::NotFound {
        "hc not installed".into()
    } else if error.kind() == io::ErrorKind::Other {
        error.to_string()
    } else {
        "invalid or unavailable hc reply".into()
    }
}

fn get(address: &str) -> Result<Terminal, String> {
    if address.is_empty() || address.starts_with('-') {
        return Err("invalid terminal address".into());
    }
    let terminal: Terminal = query(
        &["get", address, "--json"],
        deadline(Duration::from_millis(500))?,
    )
    .map_err(|e| failure(&e))?;
    if terminal.address != address || terminal.state != "live" {
        return Err("asking terminal no longer live".into());
    }
    Ok(terminal)
}
/// Capture the terminal that is asking the question.
#[must_use]
pub fn asker() -> Option<Asker> {
    let Ok(address) = env::var("HC_TERMINAL_ID") else {
        return None;
    };
    let name = get(&address).map_or(None, |t| t.name);
    Some(Asker { name, address })
}

/// Tell the configured coordinator about a published answer, without PR text.
/// # Errors
/// Returns a receipt-safe failure if the agent is unavailable or delivery fails.
pub fn coordinator(address: String, id: &str) -> Result<(), String> {
    tell(address, id, State::Answered, "answered accept")
}

/// Point a configured terminal at the saved response, without forwarding private text.
/// # Errors
/// Returns a receipt-safe failure if the agent is unavailable or delivery fails.
pub fn coordinator_response(address: String, id: &str, state: State) -> Result<(), String> {
    let verb = if state == State::Open {
        "reopened"
    } else {
        state.as_str()
    };
    tell(address, id, state, verb)
}

fn tell(address: String, id: &str, state: State, verb: &str) -> Result<(), String> {
    let name = get(&address)?.name;
    send(
        &Asker { name, address },
        id,
        state,
        &format!("[docket question {id}] {verb}. Run: docket question show {id}"),
    )
}

/// Deliver only after publication. Never retry an ambiguous timeout.
/// # Errors
/// Returns a receipt-safe reason for refusal or failed delivery.
pub fn send(asker: &Asker, id: &str, state: State, message: &str) -> Result<(), String> {
    if !valid_question_id(id) {
        return Err("invalid question id".into());
    }
    let terminal = get(&asker.address)?;
    if terminal.name != asker.name {
        return Err("asking terminal changed name".into());
    }
    let status = terminal.status.ok_or("no agent in terminal")?;
    let app = status
        .app
        .filter(|a| !a.is_empty())
        .ok_or("no agent in terminal")?;
    let mut args = vec!["send", "--json"];
    let pointer;
    match status.state.as_str() {
        "idle" | "working" => args.extend(["--if", &status.state, &asker.address, message]),
        "blocked" => return Err("agent blocked".into()),
        "done" | "error" => {
            // hc 0.1.23 cannot guard these states. The agent can exit after get:
            // never interpolate the answer (or any other free text) into this paste.
            let program = terminal.foreground.ok_or("no foreground agent")?;
            if program.name != app && !(app == "claude-code" && program.name == "claude") {
                return Err("agent no longer in foreground".into());
            }
            let verb = if state == State::Open {
                "reopened"
            } else {
                state.as_str()
            };
            pointer = format!("[docket question {id}] {verb}. Run: docket question show {id}");
            args.extend([asker.address.as_str(), pointer.as_str()]);
        }
        _ => return Err("unknown agent status".into()),
    }
    // Even without --wait, hc takes ~5.2s to acknowledge an idle paste
    // if no new turn starts. Leave headroom but bound a stalled client.
    query::<serde::de::IgnoredAny>(&args, deadline(Duration::from_secs(7))?)
        .map(|_| ())
        .map_err(|e| failure(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_id_refused_before_contacting_herdr() {
        let asker = Asker {
            address: String::new(),
            name: None,
        };
        for id in [
            "bad;id-q-0123456789abcdef",
            "app-q-0123456789abcdef\n",
            "app-q-xyz",
            "x-1.2-q-0123456789abcdef",
        ] {
            assert_eq!(
                send(&asker, id, State::Answered, "private"),
                Err("invalid question id".into())
            );
        }
    }
}
