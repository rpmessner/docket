use super::{Accounted, CliError, Evidence, Repository, output};
use crate::parked_hold::ParkedWait;
use docket_core::{
    Approval, Decision, Status, TicketType,
    coordinator::Config,
    pickup::{Hold, Pickup},
    stalled::StaleHold,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Serialize)]
#[serde(rename_all = "snake_case")]
enum Availability {
    #[default]
    Empty,
    Work,
}

#[derive(Default, Serialize)]
pub(super) struct Board<'a> {
    #[serde(rename = "board")]
    availability: Availability,
    stale_holds: Vec<StaleHold>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    parked_holds: BTreeMap<&'a str, ParkedHold<'a>>,
    finished_epics: Vec<Finished<'a>>,
    go_outside_queue: Vec<Outside<'a>>,
    needs_design: Vec<Design<'a>>,
    needs_attention: Vec<Stop>,
    skipped_builds: Vec<Stop>,
    unreported: Option<Vec<Unreported<'a>>>,
    unreported_reason: Option<&'static str>,
}

#[derive(Serialize)]
struct ParkedHold<'a> {
    waits_on: &'a str,
    #[serde(flatten)]
    wait: ParkedWait<'a>,
}

impl<'a> Board<'a> {
    pub(super) fn observe_parked_holds(
        &mut self,
        holds: &'a BTreeMap<String, Hold>,
        config: &Config,
        read_succeeded: bool,
        owns: &dyn Fn(&str) -> bool,
    ) {
        for (id, hold) in holds.iter().filter(|(id, _)| owns(id)) {
            if let Some(wait) = ParkedWait::observe(hold, config, read_succeeded) {
                if wait.ready() {
                    self.availability = Availability::Work;
                }
                self.parked_holds.insert(
                    id,
                    ParkedHold {
                        waits_on: &hold.waits_on,
                        wait,
                    },
                );
            }
        }
    }

    fn stopped_build(&mut self, id: &str, state: &Accounted, reason: Option<&'static str>) {
        let stop = Stop {
            id: id.to_owned(),
            state: state.clone(),
            reason,
        };
        if reason.is_some() {
            self.skipped_builds.push(stop);
        } else {
            self.needs_attention.push(stop);
        }
        self.availability = Availability::Work;
    }

    pub(super) fn parked() -> Self {
        Self {
            unreported_reason: Some("Repository is parked."),
            ..Self::default()
        }
    }
}

#[derive(Serialize)]
struct Finished<'a> {
    id: &'a str,
    title: &'a str,
    children: usize,
}

#[derive(Serialize)]
struct Outside<'a> {
    id: &'a str,
    title: &'a str,
    status: Status,
    go: bool,
    blocked_by: &'a [String],
    root: String,
    why: String,
}

#[derive(Serialize)]
struct Design<'a> {
    id: &'a str,
    why: &'static str,
}

#[derive(Serialize)]
struct Stop {
    id: String,
    #[serde(flatten)]
    state: Accounted,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
}

#[derive(Serialize)]
struct Unreported<'a> {
    id: &'a str,
    report: std::path::PathBuf,
}

fn unreported<'a>(
    repo: &'a Repository,
    main: &std::path::Path,
    evidence: &Evidence<'_>,
    branches: Option<&BTreeSet<String>>,
    skipped: &[Stop],
    owns: &dyn Fn(&str) -> bool,
) -> Result<Vec<Unreported<'a>>, &'static str> {
    if evidence.terminals.is_none() {
        return Err("Terminals were not read.");
    }
    let mut reports = Vec::new();
    let mut stopped = None;
    for ticket in repo.list(None, None) {
        let id = ticket.id.as_str();
        if !owns(id)
            || ticket.status() != Status::InProgress
            || ticket.ticket_type == TicketType::Epic
            || skipped.iter().any(|row| row.id == id)
            || repo.unreadable_hold(id)
            || docket_core::pickup::open_question(evidence.questions, id).is_some()
            || evidence.steps.iter().any(|step| {
                step.ticket.as_deref() == Some(id) && step.state == docket_core::steps::State::Open
            })
            || evidence
                .holds
                .and_then(|holds| holds.get(id))
                .is_some_and(|hold| hold.waits_on != "rescope")
        {
            continue;
        }
        let Some(current) = docket_core::doc::current_report(main, id)
            .map_err(|_unreadable| "Build loop read failed.")?
        else {
            continue;
        };
        if let Ok(relative) = current.path.strip_prefix(main)
            && evidence.questions.iter().any(|q| {
                q.header.kind == docket_core::question::Kind::Review
                    && q.header.ticket.as_deref() == Some(id)
                    && docket_core::question::review::verdict(q).is_some()
                    && q.evidence
                        .iter()
                        .any(|item| std::path::Path::new(item) == relative)
            })
        {
            continue;
        }
        let addresses = stopped
            .get_or_insert_with(docket_core::herdr::stopped_addresses)
            .as_ref()
            .map_err(|_unavailable| "Terminal history was not read.")?;
        if addresses.contains(&current.terminal)
            && !branches
                .ok_or("Open pull request list unavailable or incomplete.")?
                .contains(&current.branch)
        {
            reports.push(Unreported {
                id,
                report: current.path,
            });
        }
    }
    Ok(reports)
}

pub(super) fn observe<'a>(
    repo: &'a Repository,
    main: &std::path::Path,
    evidence: &Evidence<'_>,
    live: Option<&BTreeSet<String>>,
    pulls: (Option<&BTreeSet<String>>, Option<&'static str>),
    owns: &dyn Fn(&str) -> bool,
    slots: &docket_core::stalled::Slotted,
) -> Result<(BTreeMap<String, Accounted>, Board<'a>), CliError> {
    observe_with(
        repo,
        main,
        evidence,
        live,
        pulls,
        owns,
        docket_core::stalled::board_account_slotted(repo, evidence, jiff::Timestamp::now(), slots),
    )
}

#[cfg(test)]
pub(super) fn observe_at_secs<'a>(
    repo: &'a Repository,
    main: &std::path::Path,
    evidence: &Evidence<'_>,
    live: Option<&BTreeSet<String>>,
    pulls: (Option<&BTreeSet<String>>, Option<&'static str>),
    owns: &dyn Fn(&str) -> bool,
    now_secs: i64,
) -> Result<(BTreeMap<String, Accounted>, Board<'a>), CliError> {
    observe_with(
        repo,
        main,
        evidence,
        live,
        pulls,
        owns,
        docket_core::stalled::board_account_at_secs(repo, evidence, now_secs),
    )
}

fn observe_with<'a>(
    repo: &'a Repository,
    main: &std::path::Path,
    evidence: &Evidence<'_>,
    live: Option<&BTreeSet<String>>,
    (branches, skip): (Option<&BTreeSet<String>>, Option<&'static str>),
    owns: &dyn Fn(&str) -> bool,
    (states, mut stale_holds): (BTreeMap<String, Accounted>, Vec<StaleHold>),
) -> Result<(BTreeMap<String, Accounted>, Board<'a>), CliError> {
    stale_holds.retain(|hold| owns(&hold.id));
    let has_clearable = stale_holds.iter().any(|hold| hold.clearable == Some(true));
    let mut board = Board {
        availability: if has_clearable {
            Availability::Work
        } else {
            Availability::Empty
        },
        stale_holds,
        ..Board::default()
    };
    record_attention(&mut board, &states, skip, owns);
    match unreported(repo, main, evidence, branches, &board.skipped_builds, owns) {
        Ok(rows) => board.unreported = Some(rows),
        Err(reason) => board.unreported_reason = Some(reason),
    }
    let facts = output::Facts::observed(repo, evidence)?;
    let mut queued = BTreeSet::new();
    for ticket in repo.ready_go_with_live(None, None, Some(live.unwrap_or(&BTreeSet::new()))) {
        if !owns(&ticket.id) || (live.is_none() && !facts.available_offline(repo, ticket)) {
            continue;
        }
        let id = ticket.id.as_str();
        queued.insert(id);
        match facts.pickup(ticket) {
            Pickup::Unclaimed => board.availability = Availability::Work,
            Pickup::NeedsDesign => {
                if let Some(why) = facts.design(ticket).filter(|why| *why != "pending") {
                    board.needs_design.push(Design { id, why });
                    board.availability = Availability::Work;
                }
            }
            Pickup::Building
            | Pickup::TurnEnded
            | Pickup::BuildBlocked
            | Pickup::BuildError
            | Pickup::Held
            | Pickup::InReview
            | Pickup::WaitingOnYou
            | Pickup::WaitingForUndo
            | Pickup::WaitingForSlot
            | Pickup::Granted
            | Pickup::Paused
            | Pickup::Map => {}
        }
    }
    if repo.ready_with_live(None, None, live).iter().any(|ticket| {
        owns(&ticket.id)
            && repo.pause_for(&ticket.id).is_none()
            && ticket.status() == Status::Open
            && facts.design(ticket).is_none()
            && !queued.contains(ticket.id.as_str())
    }) {
        board.availability = Availability::Work;
    }
    for ticket in repo.list(None, None) {
        let id = ticket.id.as_str();
        if !owns(id) {
            continue;
        }
        let title = ticket.title.as_str();
        if ticket.ticket_type == TicketType::Epic {
            if let Some(children) = repo.finished_epic(id) {
                board.finished_epics.push(Finished {
                    id,
                    title,
                    children,
                });
                board.availability = Availability::Work;
            }
            continue;
        }
        if repo.pause_for(id).is_some()
            || !matches!(ticket.status(), Status::Open | Status::Deferred)
            || !matches!(ticket.decision(), Decision::Go(Approval::Own { .. }))
            || queued.contains(id)
            || live.is_some_and(|ids| ids.contains(id))
        {
            continue;
        }
        let (root, why) = match states.get(id) {
            Some(Accounted::BlockedBy { .. }) if ticket.status() == Status::Open => continue,
            Some(Accounted::Stalled { root, why }) => (root.clone(), why.clone()),
            _ => (id.to_owned(), "Not eligible for ready --go".into()),
        };
        board.go_outside_queue.push(Outside {
            id,
            title,
            status: ticket.status(),
            go: true,
            blocked_by: &ticket.blocked_by,
            root,
            why,
        });
    }
    Ok((states, board))
}

fn record_attention(
    board: &mut Board<'_>,
    states: &BTreeMap<String, Accounted>,
    skip: Option<&'static str>,
    owns: &dyn Fn(&str) -> bool,
) {
    for (id, state) in states {
        if !owns(id) {
            continue;
        }
        match state {
            Accounted::TurnEnded { .. }
            | Accounted::BuildBlocked { .. }
            | Accounted::BuildError { .. }
            | Accounted::AgentDead { .. } => board.stopped_build(id, state, skip),
            // A live build stuck on the gate or stopped on a usage limit cannot be explained away by an unread PR.
            Accounted::GateStalled { .. } | Accounted::UsageLimit { .. } => {
                board.stopped_build(id, state, None);
            }
            Accounted::Building { .. }
            | Accounted::Asked { .. }
            | Accounted::Held { .. }
            | Accounted::InReview { .. }
            | Accounted::WaitingForSlot { .. }
            | Accounted::Map { .. }
            | Accounted::WaitingForUndo
            | Accounted::Paused
            | Accounted::BlockedBy { .. }
            | Accounted::Stalled { .. } => {}
        }
    }
}
