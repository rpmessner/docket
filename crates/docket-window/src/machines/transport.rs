use docket_core::{
    herdr,
    remote::{Config, Overview},
};
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize)]
pub(super) struct Identity {
    pub id: String,
    pub session: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct Machine {
    pub name: String,
    #[serde(flatten)]
    pub key: Identity,
    pub state: String,
    pub since_ms: Option<u64>,
}

#[derive(Deserialize)]
struct Directory {
    machines: Vec<Machine>,
}

pub(super) fn directory() -> Option<Vec<Machine>> {
    let end = Instant::now().checked_add(Duration::from_secs(2))?;
    let Ok(list) = herdr::query::<Directory>(&["machine", "ls", "--json"], end) else {
        return None;
    };
    let mut names = BTreeSet::new();
    for m in &list.machines {
        if m.key.id.is_empty()
            || m.name.is_empty()
            || m.name.starts_with('-')
            || m.name.chars().any(char::is_whitespace)
            || !names.insert(&m.name)
        {
            return None;
        }
    }
    Some(list.machines)
}

#[derive(Deserialize)]
struct Reply {
    code: i32,
    #[serde(rename = "signal")]
    _signal: (),
    timed_out: bool,
    truncated: bool,
    stdout: String,
    stderr: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Problem {
    Missing,
    Old,
    Failed(&'static str),
    Lost,
}

pub(super) fn send(machine: &Machine, op: herdr::Far<'_>) -> Option<docket_core::remote::Receipt> {
    let deadline = Instant::now().checked_add(Duration::from_secs(15))?;
    if !directory()?
        .iter()
        .any(|m| m.key == machine.key && m.name == machine.name && m.state == "connected")
    {
        return None;
    }
    let Ok(reply) = herdr::far::<Reply>(&machine.name, deadline, op) else {
        return None;
    };
    if reply.code != 0 || reply.timed_out || reply.truncated {
        return None;
    }
    let Ok(receipt) = serde_json::from_slice(&decode(&reply.stdout)?) else {
        return None;
    };
    Some(receipt)
}

pub(super) struct PairRoute(pub(super) Machine);

impl PairRoute {
    fn available(&self, machines: &[Machine]) -> bool {
        machines
            .iter()
            .any(|m| m.key == self.0.key && m.name == self.0.name && m.state == "connected")
    }
}

impl docket_core::pull::signed::exchange::Courier for PairRoute {
    fn send(&self, request: &[u8]) -> std::io::Result<Vec<u8>> {
        use std::io::{Error, ErrorKind};
        let connected = || directory().is_some_and(|list| self.available(&list));
        if !connected() {
            return Err(ErrorKind::NotConnected.into());
        }
        let deadline = Instant::now()
            .checked_add(Duration::from_secs(15))
            .ok_or_else(|| Error::from(ErrorKind::TimedOut))?;
        let reply: Reply = herdr::far(&self.0.name, deadline, herdr::Far::Pair(request))?;
        if !connected() || reply.code != 0 || reply.timed_out || reply.truncated {
            return Err(ErrorKind::NotConnected.into());
        }
        if reply.stdout.len() > 22_000 {
            return Err(ErrorKind::InvalidData.into());
        }
        let bytes = decode(&reply.stdout).ok_or_else(|| Error::from(ErrorKind::InvalidData))?;
        if bytes.len() > docket_core::pull::signed::exchange_wire::LIMIT {
            return Err(ErrorKind::InvalidData.into());
        }
        Ok(bytes)
    }
}

pub(super) fn fetch(machine: &Machine, lookup: &[String]) -> Result<Overview, Problem> {
    read(machine, herdr::Far::Snapshot(lookup))
}

pub(super) fn tickets(machine: &Machine, lookup: &[String]) -> Result<Overview, Problem> {
    ticket_snapshot(read(machine, herdr::Far::Tickets(lookup))?)
}

pub(super) fn ticket_snapshot(data: Overview) -> Result<Overview, Problem> {
    if data
        .projects
        .iter()
        .any(|p| p.kind == docket_core::remote::Kind::Repos && p.sections.tickets.is_none())
    {
        return Err(Problem::Old);
    }
    Ok(data)
}

pub(super) fn home(
    machine: &Machine,
    store: &str,
    request: &docket_core::remote::HomeRequest,
) -> Option<docket_core::remote::HomeSnapshot> {
    let Ok(reply) = snapshot_reply(machine, herdr::Far::Home(request)) else {
        return None;
    };
    if reply.code != 0 || reply.timed_out || reply.truncated {
        return None;
    }
    let Ok(page) =
        serde_json::from_slice::<docket_core::remote::HomeSnapshot>(&decode(&reply.stdout)?)
    else {
        return None;
    };
    (page.v == 1 && page.store == store && page.project == request.project).then_some(page)
}

pub(super) fn allocation(
    machine: &Machine,
    store: &str,
) -> Option<docket_core::slots::reading::Allocation> {
    let Ok(reply) = snapshot_reply(machine, herdr::Far::Allocation) else {
        return None;
    };
    if reply.code != 0 || reply.timed_out || reply.truncated {
        return None;
    }
    let Ok(data) =
        serde_json::from_slice::<docket_core::remote::AllocationSnapshot>(&decode(&reply.stdout)?)
    else {
        return None;
    };
    (data.store == store).then_some(data.allocation).flatten()
}

pub(super) fn triage(machine: &Machine, store: &str) -> Option<docket_core::remote::TriagePage> {
    let Ok(reply) = snapshot_reply(machine, herdr::Far::Triage) else {
        return None;
    };
    if reply.code != 0 || reply.timed_out || reply.truncated {
        return None;
    }
    let Ok(snapshot) =
        serde_json::from_slice::<docket_core::remote::TriageSnapshot>(&decode(&reply.stdout)?)
    else {
        return None;
    };
    (snapshot.store == store).then_some(snapshot.page).flatten()
}

fn read(machine: &Machine, op: herdr::Far<'_>) -> Result<Overview, Problem> {
    unpack(&snapshot_reply(machine, op)?)
}

fn snapshot_reply(machine: &Machine, op: herdr::Far<'_>) -> Result<Reply, Problem> {
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(15))
        .ok_or(Problem::Failed("Invalid deadline"))?;
    let reply = herdr::far::<Reply>(&machine.name, deadline, op);
    // The route may have been renamed or replaced during exec. Never install
    // data solely on the strength of the alias we submitted.
    if !directory().is_some_and(|list| {
        list.iter()
            .any(|m| m.key == machine.key && m.name == machine.name && m.state == "connected")
    }) {
        return Err(Problem::Lost);
    }
    reply.map_err(|_error| Problem::Failed("No complete reply from docket"))
}

pub(super) fn document(
    machine: &Machine,
    req: &docket_core::remote::DocumentRequest,
) -> Result<String, String> {
    let connected = || {
        directory().is_some_and(|list| {
            list.iter()
                .any(|r| r.key == machine.key && r.name == machine.name && r.state == "connected")
        })
    };
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(15))
        .ok_or("Invalid deadline")?;
    if !connected() {
        return Err("Not connected".into());
    }
    let reply = herdr::far::<Reply>(&machine.name, deadline, herdr::Far::Document(req))
        .map_err(|_error| "No complete reply from docket")?;
    if !connected() {
        return Err("Not connected".into());
    }
    unpack_document(&reply, &req.store)
}

#[cfg(test)]
pub(super) fn fixture_document(store: &str) -> Result<String, String> {
    let reply:Reply = serde_json::from_str(r#"{"code":0,"signal":null,"timed_out":false,"truncated":false,"stdout":"eyJ2IjoxLCJzdG9yZSI6ImFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhIiwiYXNfb2YiOiIyMDI2LTEyLTE1VDAwOjAwOjAwWiIsImRldGFpbCI6eyJraW5kIjoiZG9jdW1lbnQiLCJ0ZXh0IjoiVGlja2V0IGRvY3VtZW50IGZyb20gd29ya19tYWMiLCJlcnJvciI6bnVsbCwiYnl0ZXMiOm51bGx9LCJuZXh0IjpudWxsfQ==","stderr":""}"#).map_err(|error|error.to_string())?;
    unpack_document(&reply, store)
}

fn unpack_document(reply: &Reply, store: &str) -> Result<String, String> {
    if reply.code != 0 || reply.truncated || reply.timed_out {
        return Err("Document read failed. Retry.".into());
    }
    let data: docket_core::remote::DocumentReply =
        serde_json::from_slice(&decode(&reply.stdout).ok_or("Invalid document encoding")?)
            .map_err(|_error| "Invalid document reply")?;
    if data.v != 1 || data.store != store || data.as_of.is_empty() || data.detail.kind != "document"
    {
        return Err("Incompatible document reply".into());
    }
    match (data.detail.text, data.detail.error) {
        (Some(text), None) if text.len() <= 1_048_576 => Ok(text),
        (None, Some(reason)) if !reason.is_empty() => Err(reason),
        _ => Err("Incomplete document reply".into()),
    }
}

pub(super) fn picture(
    machine: &Machine,
    req: &docket_core::remote::ImageRequest,
) -> Result<Vec<u8>, &'static str> {
    const OFFLINE: &str = "Machine unavailable";
    const INVALID: &str = "Invalid image reply";
    let connected = || {
        directory().is_some_and(|list| {
            list.iter()
                .any(|r| r.key == machine.key && r.name == machine.name && r.state == "connected")
        })
    };
    if !connected() {
        return Err(OFFLINE);
    }
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(15))
        .ok_or(OFFLINE)?;
    let reply = herdr::far::<Reply>(&machine.name, deadline, herdr::Far::Image(req))
        .map_err(|_error| OFFLINE)?;
    if reply.code != 0 || reply.truncated || reply.timed_out || !connected() {
        return Err(OFFLINE);
    }
    let data = serde_json::from_slice::<docket_core::remote::ImageReply>(
        &decode(&reply.stdout).ok_or(INVALID)?,
    )
    .map_err(|_error| INVALID)?;
    if data.v != 1 || data.store != req.store || data.detail.kind != "image" {
        return Err(INVALID);
    }
    if let Some(error) = data.detail.error {
        // Never paint arbitrary text supplied by a remote executable.
        return Err([
            "GitHub unavailable or offline",
            "GitHub timed out",
            "gh not installed",
            "gh response too large",
            "Pull changed",
            "Empty image",
            "Project unavailable",
            "Sign in with gh auth login",
        ]
        .into_iter()
        .find(|message| *message == error)
        .unwrap_or("Image unavailable"));
    }
    decode(data.detail.bytes.as_deref().ok_or(INVALID)?)
        .filter(|v| v.len() <= 4_000_000)
        .ok_or(INVALID)
}

fn valid_coordinator(c: &docket_core::remote::Coordinator) -> bool {
    use docket_core::remote::{Presence, terminal_id};
    let mut seen = BTreeSet::new();
    !c.version.is_empty()
        && c.issue_chats.as_ref().is_none_or(|chats| {
            chats.iter().all(|(id, chat)| {
                !id.is_empty()
                    && terminal_id(&chat.address)
                    && seen.insert(&chat.address)
                    && c.chat.as_ref() != Some(&chat.address)
                    && !matches!(&c.presence, Presence::Live{address} if address==&chat.address)
            })
        })
        && c.chat.as_ref().is_none_or(|chat| {
            terminal_id(chat)
                && matches!(&c.presence, Presence::Live { address } if address != chat)
        })
        && c.candidates
            .iter()
            .all(|s| terminal_id(&s.address) && seen.insert(&s.address))
        && match &c.presence {
            Presence::Live { address } => terminal_id(address) && c.covered.is_none(),
            Presence::Ended { ended } => {
                terminal_id(&ended.address) && matches!(ended.exit, 0 | 129 | 143)
            }
            Presence::Missing | Presence::Offline | Presence::Choose | Presence::Trouble { .. } => {
                true
            }
        }
}

fn unpack(reply: &Reply) -> Result<Overview, Problem> {
    #[derive(Deserialize)]
    struct Version {
        v: Option<u32>,
        error: Option<String>,
        as_of: Option<String>,
        store: Option<String>,
    }
    const INVALID: Problem = Problem::Failed("Incomplete reply from docket");
    if reply.timed_out || reply.truncated {
        return Err(INVALID);
    }
    if reply.code != 0 {
        let err =
            String::from_utf8(decode(&reply.stderr).ok_or(INVALID)?).map_err(|_error| INVALID)?;
        if reply.code == 127
            && err.contains("docket")
            && (err.contains("not found") || err.contains("No such file"))
        {
            return Err(Problem::Missing);
        }
        if err.contains("unknown command 'remote'")
            || err.contains("unknown command 'remote snapshot'")
        {
            return Err(Problem::Old);
        }
        return Err(Problem::Failed("Couldn’t read the projects"));
    }
    let bytes = decode(&reply.stdout).ok_or(INVALID)?;
    let value: Version = serde_json::from_slice(&bytes).map_err(|_error| INVALID)?;
    if value.error.as_deref() == Some("unsupported") || value.v.is_some_and(|v| v != 1) {
        return Err(Problem::Old);
    }
    if value.v == Some(1) && value.as_of.is_some() && value.store.is_none() {
        return Err(Problem::Old);
    }
    let data: Overview = serde_json::from_slice(&bytes).map_err(|_error| INVALID)?;
    let mut keys = BTreeSet::new();
    if data
        .global
        .as_ref()
        .is_some_and(|c| c.chat.is_some() || !valid_coordinator(c))
        || data.as_of.is_empty()
        || data.store.is_empty()
        || (data.config == Config::Error && data.reason.is_none())
        || data.projects.iter().any(|p| {
            let s = &p.sections;
            let mut targets = BTreeSet::new();
            p.key.is_empty()
                || p.name.is_empty()
                || p.coordinator
                    .as_ref()
                    .is_some_and(|c| !valid_coordinator(c))
                || !keys.insert(&p.key)
                || !s.questions.valid()
                || s.questions.rows.iter().flatten().any(|q| {
                    q.version.is_empty()
                        || q.question.header.id.is_empty()
                        || !targets.insert(&q.question.header.id)
                })
                || !s.steps.valid()
                || s.steps.rows.iter().flatten().any(|step| {
                    step.id.is_empty()
                        || !targets.insert(&step.id)
                        || s.step_versions
                            .as_ref()
                            .is_some_and(|v| v.get(&step.id).is_none_or(String::is_empty))
                })
                || s.step_versions
                    .as_ref()
                    .is_some_and(|v| v.len() != s.steps.rows.as_ref().map_or(0, Vec::len))
                || s.tickets.as_ref().is_some_and(|section| {
                    let mut ids = BTreeSet::new();
                    p.kind == docket_core::remote::Kind::Watch
                        || !section.valid()
                        || section.error.as_ref().is_some_and(String::is_empty)
                        || section.rows.iter().flatten().any(|row| {
                            !docket_core::valid_id(&row.id)
                                || !ids.insert(&row.id)
                                || !matches!(
                                    row.status.as_str(),
                                    "open" | "in_progress" | "closed" | "deferred"
                                )
                                || !matches!(
                                    row.state.as_str(),
                                    "blocked" | "ready" | "building" | "closed"
                                )
                        })
                })
                || !s.go.valid()
                || !s.pulls.valid()
        })
    {
        return Err(INVALID);
    }
    Ok(data)
}

// Standard padded base64, as in the farview probe.
fn decode(text: &str) -> Option<Vec<u8>> {
    let data = text.trim_end_matches('=');
    if !text.len().is_multiple_of(4) || text.len().saturating_sub(data.len()) > 2 {
        return None;
    }
    let mut bytes = Vec::new();
    let mut bits = 0_u32;
    let mut count = 0_u32;
    for c in data.bytes() {
        let digit = match c {
            b'A'..=b'Z' => c.checked_sub(b'A')?,
            b'a'..=b'z' => c.checked_sub(b'a')?.checked_add(26)?,
            b'0'..=b'9' => c.checked_sub(b'0')?.checked_add(52)?,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(digit);
        count = count.saturating_add(6);
        if count >= 8 {
            count = count.saturating_sub(8);
            bytes.push((bits >> count).to_le_bytes().first().copied()?);
            bits &= (1_u32 << count).saturating_sub(1);
        }
    }
    (bits == 0 && count < 6).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::{Identity, Machine, PairRoute, Problem, Reply, unpack};

    #[test]
    fn pairing_route_refuses_a_renamed_replaced_or_disconnected_machine() {
        let original = Machine {
            name: "recording".into(),
            key: Identity {
                id: "host".into(),
                session: Some("first".into()),
            },
            state: "connected".into(),
            since_ms: None,
        };
        let route = PairRoute(original.clone());
        assert!(route.available(std::slice::from_ref(&original)));
        for changed in [
            Machine {
                name: "renamed".into(),
                ..original.clone()
            },
            Machine {
                key: Identity {
                    id: "host".into(),
                    session: Some("second".into()),
                },
                ..original.clone()
            },
            Machine {
                state: "offline".into(),
                ..original
            },
        ] {
            assert!(!route.available(&[changed]));
        }
    }

    #[test]
    fn only_complete_compatible_replies_install() {
        assert!(super::fixture_document("other").is_err());
        let mut r:Reply=serde_json::from_str(r#"{"code":0,"signal":null,"timed_out":false,"truncated":false,"stdout":"eyJ2IjoxLCJzdG9yZSI6ImFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhIiwicmVjZWlwdHMiOltdLCJhc19vZiI6IjIwMjYtMTItMTRUMDA6MDA6MDBaIiwiY29uZmlnIjoib2siLCJyZWFzb24iOm51bGwsInByb2plY3RzIjpbXSwibmV4dCI6bnVsbH0=","stderr":""}"#).unwrap();
        assert!(unpack(&r).unwrap().projects.is_empty());
        r.truncated = true;
        assert!(matches!(unpack(&r), Err(Problem::Failed(_))));
        r.truncated = false;
        r.timed_out = true;
        assert!(unpack(&r).is_err());
        r.timed_out = false;
        for body in ["!!!!", "e30=", "eyJ2IjoxfQ=="] {
            body.clone_into(&mut r.stdout);
            assert!(matches!(unpack(&r), Err(Problem::Failed(_))));
        }
        "eyJ2IjoyfQ==".clone_into(&mut r.stdout);
        assert_eq!(unpack(&r).unwrap_err(), Problem::Old);
        r.code = 2;
        "ZXJyb3I6IHVua25vd24gY29tbWFuZCAncmVtb3RlJw==".clone_into(&mut r.stderr);
        assert_eq!(unpack(&r).unwrap_err(), Problem::Old);
        r.code = 127;
        "ZG9ja2V0OiBjb21tYW5kIG5vdCBmb3VuZA==".clone_into(&mut r.stderr);
        assert_eq!(unpack(&r).unwrap_err(), Problem::Missing);
    }
}
