use super::{Asker, State, store::valid_question_id};
use crate::herdr::{Caller, Terminal, query, query_with_caller};
use std::{
    env, io,
    time::{Duration, Instant},
};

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
    crate::herdr::require_notice_fixture();
    // macOS runs both the passive server status probe and get under this deadline.
    get_within(address, Duration::from_secs(5))
}

fn get_within(address: &str, budget: Duration) -> Result<Terminal, String> {
    if address.is_empty() || address.starts_with('-') {
        return Err("invalid terminal address".into());
    }
    let terminal: Terminal =
        query(&["get", address, "--json"], deadline(budget)?).map_err(|e| failure(&e))?;
    if terminal.address.as_deref() != Some(address) || !terminal.live() {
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
    let name = get_within(&address, Duration::from_millis(500)).map_or(None, |t| t.name);
    Some(Asker { name, address })
}

/// Tell the configured coordinator about a published answer, without PR text.
/// # Errors
/// Returns a receipt-safe failure if the agent is unavailable or delivery fails.
pub fn coordinator(address: &crate::coordinator::Route, id: &str) -> Result<(), String> {
    tell(address, id, State::Answered, "answered accept").map_err(DeliveryError::reason)
}

/// Notify the coordinator without including any pull title or body.
/// # Errors
/// Refuses malformed URLs and reports failed delivery with its kind, so a
/// refusal before any paste stays safe to retry.
pub fn watched_pull(address: &crate::coordinator::Route, url: &str) -> Result<(), DeliveryError> {
    if crate::forge::pull_identity(url).is_none() || url.len() > 4000 {
        return Err(DeliveryError::Invalid("Invalid pull URL".into()));
    }
    pull_notice_result(address, &approved_line(url))
}

fn approved_line(url: &str) -> String {
    format!("[docket pull] Approved. Verify: docket pull show {url} --json")
}

/// Inform the build owner without delegating a merge.
/// # Errors
/// Reject malformed URLs and report guarded delivery failures.
pub fn approval_copy(route: &crate::coordinator::Route, url: &str) -> Result<(), String> {
    if crate::forge::pull_identity(url).is_none() || url.len() > 4000 {
        return Err("Invalid pull URL".into());
    }
    pull_notice(
        route,
        &format!(
            "[docket pull] For information only: {url} approved. The repo coordinator handles the merge."
        ),
    )
}

fn pull_notice(route: &crate::coordinator::Route, line: &str) -> Result<(), String> {
    pull_notice_result(route, line).map_err(DeliveryError::reason)
}

fn pull_notice_result(route: &crate::coordinator::Route, line: &str) -> Result<(), DeliveryError> {
    let address = route
        .address()
        .ok_or_else(|| DeliveryError::Refused(route.to_string()))?
        .to_owned();
    let line = format!("{line}{}", route.notice_suffix());
    if line.len() > 4096 {
        return Err(DeliveryError::Invalid("Notice too long".into()));
    }
    let name = get(&address).map_err(DeliveryError::Refused)?.name;
    guarded(&Asker { name, address }, &line, &line, Caller::Inherit)
}

// Even a done agent can fall back to a shell. Limit forge identifiers to
// plain text and keep links and the original untrusted names in the record.
fn identifier(text: &str) -> String {
    text.chars()
        .take(120)
        .map(|c| {
            if c.is_ascii_alphanumeric() || " ._-/".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn sent_back_line(record: &crate::pull::sent_back::Record) -> Result<String, &'static str> {
    let url = &record.pull;
    let (slug, number) = crate::forge::pull_identity(url).ok_or("Invalid pull URL")?;
    let (_, repo) = slug.split_once('/').ok_or("Invalid repository")?;
    let sha = record
        .head
        .get(..7)
        .filter(|s| {
            crate::pull::valid_head(&record.head) && s.bytes().all(|c| c.is_ascii_hexdigit())
        })
        .ok_or("Invalid commit")?;
    let mut reasons = Vec::new();
    if let Some(base) = &record.conflicts_with {
        reasons.push(format!("conflicts with {}", identifier(base)));
    }
    if !record.checks.is_empty() {
        let mut names: Vec<_> = record
            .checks
            .iter()
            .take(20)
            .map(|c| identifier(&c.name))
            .collect();
        if record.checks.len() > names.len() {
            names.push("...".into());
        }
        reasons.push(format!("checks failed: {}", names.join(", ")));
    }
    if !record.design_gaps.is_empty() {
        let gaps = record
            .design_gaps
            .iter()
            .map(|gap| {
                gap.split(": ")
                    .map(identifier)
                    .collect::<Vec<_>>()
                    .join(": ")
            })
            .collect::<Vec<_>>();
        reasons.push(format!("design evidence: {}", gaps.join(", ")));
    }
    if reasons.is_empty() {
        return Err("Invalid send-back record");
    }
    let reason = reasons.join(", ");
    let mut line = format!(
        "[docket] {repo} #{number} sent back: {reason} at {sha}. Run: docket pull sent-back {url}"
    );
    if line.len() > 4096 && !record.design_gaps.is_empty() {
        line = format!(
            "[docket] {repo} #{number} sent back at {sha}. See all {} design gaps: docket pull sent-back {url}",
            record.design_gaps.len()
        );
    }
    if line.len() > 4096 {
        return Err("Send-back notice too long");
    }
    Ok(line)
}

/// Notify the coordinator about a published request for a fix.
/// # Errors
/// Reject malformed identities and report guarded delivery failures.
pub fn sent_back(
    address: &crate::coordinator::Route,
    record: &crate::pull::sent_back::Record,
) -> Result<(), String> {
    sent_back_result(address, record).map_err(DeliveryError::reason)
}

/// Notify the coordinator about a published request for a fix, preserving whether
/// failure happened before any paste (`Refused`) or ambiguously (`Uncertain`).
/// # Errors
/// Reject malformed identities and report guarded delivery failures.
pub fn sent_back_result(
    address: &crate::coordinator::Route,
    record: &crate::pull::sent_back::Record,
) -> Result<(), DeliveryError> {
    let line = sent_back_line(record).map_err(|reason| DeliveryError::Invalid(reason.into()))?;
    pull_notice_result(address, &line)
}

/// Choose the recipient after publication. Fall back only before attempting a send:
/// a timeout is not evidence that the first paste failed.
pub fn answer(
    asker: Option<&Asker>,
    route: Option<&crate::coordinator::Route>,
    id: &str,
    state: State,
    message: &str,
) -> (String, Result<(), String>) {
    let (target, result) = answer_result(asker, route, id, state, message);
    (target, result.map_err(DeliveryError::reason))
}

/// A terminal as a person knows it: `name (address)`, or the address alone.
fn terminal_label(name: Option<&str>, address: &str) -> String {
    match name {
        Some(name) if name != address => format!("{name} ({address})"),
        _ => address.to_owned(),
    }
}

/// Like `answer`, but a timed-out send stays `Uncertain` instead of becoming text.
pub fn answer_result(
    asker: Option<&Asker>,
    route: Option<&crate::coordinator::Route>,
    id: &str,
    state: State,
    message: &str,
) -> (String, Result<(), DeliveryError>) {
    use crate::coordinator::Route;
    let route = route.unwrap_or(&Route::NotConfigured);
    if matches!(route, Route::NotConfigured | Route::Parked) {
        return (
            "coordinator".into(),
            Err(DeliveryError::Refused(route.to_string())),
        );
    }
    if let Some(asker) = asker
        && get(&asker.address).is_ok_and(|t| t.name == asker.name && t.agent().is_ok())
    {
        return (
            terminal_label(asker.name.as_deref(), &asker.address),
            send_result(asker, id, state, message),
        );
    }
    let Some(address) = route.address() else {
        return (
            "coordinator".into(),
            Err(DeliveryError::Refused(route.to_string())),
        );
    };
    let result = coordinator_response(route, id, state);
    // The name only decorates the label; a lookup failure leaves the bare address.
    let name = match get(address) {
        Ok(terminal) => terminal.name,
        Err(_) => None,
    };
    (terminal_label(name.as_deref(), address), result)
}

/// Point a configured terminal at the saved response, without forwarding private text.
/// # Errors
/// Returns a receipt-safe failure if the agent is unavailable or delivery fails.
fn coordinator_response(
    address: &crate::coordinator::Route,
    id: &str,
    state: State,
) -> Result<(), DeliveryError> {
    let verb = if state == State::Open {
        "reopened"
    } else {
        state.as_str()
    };
    tell(address, id, state, verb)
}

fn tell(
    route: &crate::coordinator::Route,
    id: &str,
    state: State,
    verb: &str,
) -> Result<(), DeliveryError> {
    if !valid_question_id(id) {
        return Err(DeliveryError::Invalid("invalid question id".into()));
    }
    let address = route
        .address()
        .ok_or_else(|| DeliveryError::Refused(route.to_string()))?
        .to_owned();
    let name = get(&address).map_err(DeliveryError::Refused)?.name;
    let suffix = route.notice_suffix();
    let line = format!("[docket question {id}] {verb}.{suffix} Run: docket question show {id}");
    let safe = if state == State::Open {
        "reopened"
    } else {
        state.as_str()
    };
    let pointer = format!("[docket question {id}] {safe}.{suffix} Run: docket question show {id}");
    guarded(&Asker { name, address }, &line, &pointer, Caller::Inherit)
}

/// Deliver only after publication. Never retry an ambiguous timeout.
/// # Errors
/// Returns a receipt-safe reason for refusal or failed delivery.
pub fn send(asker: &Asker, id: &str, state: State, message: &str) -> Result<(), String> {
    send_result(asker, id, state, message).map_err(DeliveryError::reason)
}
fn send_result(asker: &Asker, id: &str, state: State, message: &str) -> Result<(), DeliveryError> {
    if !valid_question_id(id) {
        return Err(DeliveryError::Invalid("invalid question id".into()));
    }
    let verb = if state == State::Open {
        "reopened"
    } else {
        state.as_str()
    };
    let pointer = format!("[docket question {id}] {verb}. Run: docket question show {id}");
    guarded(asker, message, &pointer, Caller::Inherit)
}

/// The only non-question lines allowed on the unguarded resting-agent path.
#[derive(Debug)]
pub enum Wake {
    Triage(String, Option<crate::Triage>),
    RemovedGo(String),
    Proposal(std::sync::Arc<crate::work_approval::Incomplete>),
    Ready(Vec<String>),
    Granted {
        ticket: String,
        job: crate::slots::JobKind,
        start_by: String,
    },
    NewTickets(Vec<String>),
    Merged(String, u64),
    Closed(String, u64),
    SentBack(Box<crate::pull::sent_back::Record>),
    Unparked(String),
    Advisory {
        pull: String,
        head: String,
        check: String,
    },
    Approved(String),
    /// The owner accepted a research ticket's results (docket-u0h).
    ResultsAccepted {
        ticket: String,
        question: String,
        next: Option<super::review::Next>,
    },
}

#[derive(Debug)]
pub enum DeliveryError {
    Refused(String),
    Uncertain(String),
    Invalid(String),
}

impl DeliveryError {
    #[must_use]
    pub fn reason(self) -> String {
        match self {
            Self::Refused(reason) | Self::Uncertain(reason) | Self::Invalid(reason) => reason,
        }
    }
}

pub(crate) fn pull_outcome(
    route: &crate::coordinator::Route,
    op: &str,
    url: &str,
) -> Result<(), DeliveryError> {
    if !matches!(op, "merged" | "closed") || crate::forge::pull_identity(url).is_none() {
        return Err(DeliveryError::Invalid("Invalid pull outcome".into()));
    }
    let address = route
        .address()
        .ok_or_else(|| DeliveryError::Invalid(route.to_string()))?;
    let line = format!("[docket] {op}: {url}{}", route.notice_suffix());
    let name = get(address).map_err(DeliveryError::Refused)?.name;
    guarded(
        &Asker {
            name,
            address: address.to_owned(),
        },
        &line,
        &line,
        Caller::Inherit,
    )
}

/// Why an offered run needs the coordinator's attention.
#[derive(Clone, Copy, Debug)]
pub enum ForemanOfferProblem {
    Disconnected,
    Refused,
}

/// # Errors
/// Rejects invalid tickets and reports an unavailable route or paste.
pub fn foreman_offer_problem(
    route: &crate::coordinator::Route,
    ticket: &str,
    problem: ForemanOfferProblem,
) -> Result<(), DeliveryError> {
    if !crate::valid_id(ticket) {
        return Err(DeliveryError::Invalid("invalid wake identifier".into()));
    }
    let address = route
        .address()
        .ok_or_else(|| DeliveryError::Invalid(route.to_string()))?;
    let line = match problem {
        ForemanOfferProblem::Disconnected => format!(
            "[docket] Foreman disconnected before claiming {ticket}. The offer is still open; do not start a second build. See docket show {ticket}."
        ),
        ForemanOfferProblem::Refused => format!(
            "[docket] Foreman refused to start {ticket}. It no longer holds a slot. See docket show {ticket}."
        ),
    };
    deliver(
        address.to_owned(),
        line,
        route.notice_suffix(),
        Caller::Omit,
    )
}

/// The grant notice's route line. Its fields are checked before any Herdr contact.
fn grant_line(
    ticket: &str,
    job: crate::slots::JobKind,
    start_by: &str,
) -> Result<String, DeliveryError> {
    if !crate::valid_id(ticket) || !crate::slots::notice::valid_start_by(start_by) {
        return Err(DeliveryError::Invalid("invalid wake identifier".into()));
    }
    Ok(format!(
        "[docket] {}",
        crate::slots::notice::text(ticket, job, start_by)
    ))
}

fn valid_repo(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
}

impl Wake {
    /// # Errors
    /// Reject invalid identifiers and oversized pastes before contacting the coordinator.
    pub fn send(&self, address: String) -> Result<(), String> {
        self.send_line(address, "").map_err(DeliveryError::reason)
    }

    /// # Errors
    /// Only `Refused` proves a transient failure happened before any paste.
    pub fn attempt(&self, route: &crate::coordinator::Route) -> Result<(), DeliveryError> {
        let address = route
            .address()
            .ok_or_else(|| DeliveryError::Invalid(route.to_string()))?;
        self.send_line(address.to_owned(), route.notice_suffix())
    }

    fn send_line(&self, address: String, suffix: &'static str) -> Result<(), DeliveryError> {
        let line = match self {
            Self::RemovedGo(id) if crate::valid_id(id) => {
                format!(
                    "[docket] triage: {id} removed direct Go. Recheck capacity before dispatch."
                )
            }
            Self::Proposal(problem) if crate::valid_id(&problem.id) => {
                format!(
                    "[docket] Backlog: owner tried to approve {}. Complete its proposal. {}",
                    problem.id,
                    problem.diagnostics()
                )
            }
            Self::Triage(id, action) if crate::valid_id(id) => {
                format!(
                    "[docket] triage: {id} {}",
                    action.map_or("undo", crate::Triage::name)
                )
            }
            Self::NewTickets(ids)
                if !ids.is_empty() && ids.iter().all(|id| crate::valid_id(id)) =>
            {
                let line = format!("[docket] needs your decision in Go: {}", ids.join(" "));
                if line.len().saturating_add(suffix.len()) > 4096 {
                    format!(
                        "[docket] {} new tickets need your decision in Go",
                        ids.len()
                    )
                } else {
                    line
                }
            }
            Self::Ready(ids) if !ids.is_empty() && ids.iter().all(|id| crate::valid_id(id)) => {
                format!("[docket] ready: {}", ids.join(" "))
            }
            Self::Granted {
                ticket,
                job,
                start_by,
            } => grant_line(ticket, *job, start_by)?,
            Self::Advisory { pull, head, check }
                if crate::forge::pull_identity(pull).is_some()
                    && crate::pull::valid_head(head)
                    && !check.is_empty()
                    && !check.contains(char::is_control) =>
            {
                format!(
                    "[docket] {pull} at {head}: advisory check {check} failed. File a ticket for this failure."
                )
            }
            Self::SentBack(record) => {
                sent_back_line(record).map_err(|reason| DeliveryError::Invalid(reason.into()))?
            }
            Self::Approved(url)
                if crate::forge::pull_identity(url).is_some() && url.len() <= 4000 =>
            {
                approved_line(url)
            }
            Self::Merged(repo, number) | Self::Closed(repo, number)
                if *number > 0 && valid_repo(repo) =>
            {
                let verb = if matches!(self, Self::Merged(..)) {
                    "is merged."
                } else {
                    "closed without merge"
                };
                format!("[docket] {repo} #{number} {verb}")
            }
            Self::Unparked(project) if valid_repo(project) => {
                format!("[docket] unparked: {project}")
            }
            Self::ResultsAccepted {
                ticket,
                question,
                next,
            } if crate::valid_id(ticket) && valid_question_id(question) => {
                let next = next.map_or(String::new(), |n| format!(" \u{b7} {}", n.name()));
                format!(
                    "[docket] {ticket}: the owner accepted the results{next}. Follow-up work may start; proposals cite note sections. Run: docket question show {question}"
                )
            }
            Self::Triage(..)
            | Self::RemovedGo(_)
            | Self::Proposal(_)
            | Self::Ready(_)
            | Self::NewTickets(_)
            | Self::Merged(..)
            | Self::Advisory { .. }
            | Self::Approved(_)
            | Self::Closed(..)
            | Self::Unparked(_)
            | Self::ResultsAccepted { .. } => {
                return Err(DeliveryError::Invalid("invalid wake identifier".into()));
            }
        };
        deliver(address, line, suffix, self.caller())
    }

    fn caller(&self) -> Caller {
        if matches!(self, Self::Granted { .. }) {
            Caller::Omit
        } else {
            Caller::Inherit
        }
    }
}

/// Append the route's suffix, refuse an oversized line, and paste it through the guard.
fn deliver(
    address: String,
    mut line: String,
    suffix: &str,
    caller: Caller,
) -> Result<(), DeliveryError> {
    line.push_str(suffix);
    // Never truncate an ID into a different valid ticket. The full queue remains on disk.
    if line.len() > 4096 {
        return Err(DeliveryError::Invalid("wake exceeds 4096 bytes".into()));
    }
    let name = get(&address).map_err(DeliveryError::Refused)?.name;
    guarded(&Asker { name, address }, &line, &line, caller)
}

pub(crate) fn owner_step(
    address: &str,
    id: &str,
    state: crate::steps::State,
    result: Option<&str>,
    suffix: &str,
) -> Result<(), DeliveryError> {
    let outcome = match state {
        crate::steps::State::Done => "done",
        crate::steps::State::CannotDo => "cannot do",
        crate::steps::State::Open | crate::steps::State::Withdrawn => {
            return Err(DeliveryError::Invalid("not an owner outcome".into()));
        }
    };
    let asker = Asker {
        name: get(address).map_err(DeliveryError::Refused)?.name,
        address: address.into(),
    };
    let pointer = format!("[docket step {id}] {outcome}.{suffix} Run: docket step show {id}");
    let message = result.map(|text| format!("{pointer}\nResult: {text}"));
    guarded(
        &asker,
        message.as_deref().unwrap_or(&pointer),
        &pointer,
        Caller::Inherit,
    )
}

fn guarded(
    asker: &Asker,
    message: &str,
    pointer: &str,
    caller: Caller,
) -> Result<(), DeliveryError> {
    use DeliveryError::{Refused, Uncertain};
    let terminal = get(&asker.address).map_err(Refused)?;
    if terminal.name != asker.name {
        return Err(Refused("asking terminal changed name".into()));
    }
    let state = terminal.agent().map_err(|reason| Refused(reason.into()))?;
    let mut args = vec!["send", "--json"];
    match state {
        "idle" | "working" => args.extend(["--if", state, &asker.address, message]),
        "done" | "error" => {
            // hc 0.1.23 cannot guard these states. The agent can exit after get:
            // never interpolate the answer (or any other free text) into this paste.
            args.extend([asker.address.as_str(), pointer]);
        }
        _ => return Err(Refused("unknown agent status".into())),
    }
    // Even without --wait, hc holds input for a person's draft (default 60s),
    // then can take ~5.2s to acknowledge an idle paste. Leave scheduling margin.
    let until = deadline(Duration::from_secs(75)).map_err(Refused)?;
    query_with_caller::<serde::de::IgnoredAny>(&args, until, caller)
        .map(|_| ())
        .map_err(|e| {
            if let Some(cause) = e.get_ref()
                && cause.is::<crate::herdr::Refused>()
            {
                Refused(failure(&e))
            } else {
                Uncertain(failure(&e))
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_rejects_text_and_oversized_lines_before_contacting_herdr() {
        for notice in [
            Wake::Ready(vec!["test-1\nnext".into()]),
            Wake::Closed("alpha; next".into(), 1),
            Wake::Approved("https://github.com/o/r/pull/7; next".into()),
            Wake::Unparked(String::new()),
            Wake::Unparked(".".into()),
            Wake::Unparked("..".into()),
            Wake::Unparked("alpha; next".into()),
            Wake::Unparked("alpha\nnext".into()),
            Wake::Granted {
                ticket: "alpha; next".into(),
                job: crate::slots::JobKind::New,
                start_by: "14:32".into(),
            },
            Wake::Granted {
                ticket: "alpha-1".into(),
                job: crate::slots::JobKind::New,
                start_by: "14:32\nnext".into(),
            },
            Wake::ResultsAccepted {
                ticket: "test-1; next".into(),
                question: "test-q-0123456789abcdef".into(),
                next: None,
            },
            Wake::ResultsAccepted {
                ticket: "test-1".into(),
                question: "test-q-01234567\nnext".into(),
                next: None,
            },
            Wake::Advisory {
                pull: "https://github.com/demo/alpha/pull/7".into(),
                head: "a".repeat(40),
                check: "mac\nnext".into(),
            },
        ] {
            assert_eq!(
                notice.send(String::new()),
                Err("invalid wake identifier".into())
            );
        }
        assert_eq!(
            Wake::Ready(vec!["test-1".into(); 600]).send(String::new()),
            Err("wake exceeds 4096 bytes".into())
        );
        let invalid_send_back = crate::pull::sent_back::Record {
            pull: "https://github.com/demo/alpha/pull/7".into(),
            head: "a".repeat(40),
            at: "2026-12-18T00:00:00Z".into(),
            conflicts_with: None,
            checks: Vec::new(),
            design_gaps: Vec::new(),
            delivery: crate::pull::sent_back::Delivery::Unknown,
        };
        assert_eq!(
            Wake::SentBack(Box::new(invalid_send_back)).send(String::new()),
            Err("Invalid send-back record".into())
        );
        assert_eq!(
            Wake::Unparked("a".repeat(4100)).send(String::new()),
            Err("wake exceeds 4096 bytes".into())
        );
    }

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
