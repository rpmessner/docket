use super::{Accounted, CliError, Evidence, Repository};
use docket_core::{
    Ticket, TicketType,
    column::{Column, Move},
    question::{self, State},
    slots::reading::Standing,
    stalled::Slotted,
    steps,
};
use jiff::Timestamp;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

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
    stale_holds: [(); 0],
    finished_epics: Vec<Finished<'a>>,
    go_outside_queue: [(); 0],
    needs_design: Vec<Design<'a>>,
    pub(super) needs_attention: Vec<Stop>,
    skipped_builds: Vec<Stop>,
    unreported: Option<Vec<Unreported<'a>>>,
    unreported_reason: Option<&'static str>,
}

#[derive(Serialize)]
struct Finished<'a> {
    id: &'a str,
    title: &'a str,
    children: usize,
}

#[derive(Serialize)]
struct Design<'a> {
    id: &'a str,
    why: &'static str,
}

#[derive(Serialize)]
pub(super) struct Stop {
    pub(super) id: String,
    #[serde(flatten)]
    pub(super) state: Accounted,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
}

#[derive(Serialize)]
struct Unreported<'a> {
    id: &'a str,
    report: std::path::PathBuf,
}

fn open_ask<'a>(evidence: &'a Evidence<'_>, ticket: &Ticket) -> Option<&'a str> {
    let owns = |id: Option<&str>| id == Some(ticket.id.as_str());
    evidence
        .questions
        .iter()
        .find_map(|q| {
            (q.header.status == State::Open && owns(q.header.ticket.as_deref()))
                .then_some(q.header.id.as_str())
        })
        .or_else(|| {
            evidence.steps.iter().find_map(|s| {
                (s.state == steps::State::Open && owns(s.ticket.as_deref()))
                    .then_some(s.id.as_str())
            })
        })
}

fn card_observation(
    repo: &Repository,
    ticket: &Ticket,
    evidence: &Evidence<'_>,
    slots: &Slotted,
    now: Timestamp,
) -> Option<Accounted> {
    let column = ticket.column();
    if !ticket.on_board() || column == Column::Done {
        return None;
    }
    let id = &ticket.id;
    let build = evidence.build_observation(id, now);
    if matches!(
        build,
        Some(Accounted::Building { .. } | Accounted::GateStalled { .. })
    ) {
        return build;
    }
    if let Some(ask) = open_ask(evidence, ticket) {
        return Some(Accounted::Asked { id: ask.into() });
    }
    if let Some(Standing::Waiting { job, place }) = slots.get(id)
        && (column == Column::Ready || column == Column::Review && job.finishing())
    {
        return Some(Accounted::WaitingForSlot {
            why: docket_core::capacity::SlotWait::InLine,
            place: *place,
        });
    }
    let moved = ticket.column_move();
    let reason = moved.and_then(Move::public_reason);
    if column == Column::Blocked {
        if let Some(blocker) = moved.and_then(Move::wait_target).filter(|target| {
            ticket.blocked_by.iter().any(|id| id == target) && !repo.blocker_closed(ticket, target)
        }) {
            return Some(Accounted::BlockedBy {
                ticket: blocker.into(),
                reason: reason.unwrap_or("Waiting for another ticket").into(),
                error: None,
            });
        }
        if let Some(reason) = reason {
            return Some(Accounted::Held {
                reason: reason.into(),
                clearable: None,
            });
        }
    }
    if column == Column::Review
        && let Some(&pull) = evidence.pulls.get(id)
    {
        return Some(Accounted::InReview { pull });
    }
    build.or_else(|| {
        (column == Column::InProgress && evidence.terminals.is_some()).then(|| Accounted::Stalled {
            root: id.clone(),
            why: "Claimed, nothing running".into(),
        })
    })
}

fn unreported<'a>(
    repo: &'a Repository,
    main: &Path,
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
            || !matches!(ticket.column(), Column::InProgress | Column::Review)
            || skipped.iter().any(|row| row.id == id)
            || open_ask(evidence, ticket).is_some()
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
                q.header.kind == question::Kind::Review
                    && q.header.ticket.as_deref() == Some(id)
                    && question::review::verdict(q).is_some()
                    && q.evidence.iter().any(|item| Path::new(item) == relative)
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
    main: &Path,
    evidence: &Evidence<'_>,
    pulls: (Option<&BTreeSet<String>>, Option<&'static str>),
    owns: &dyn Fn(&str) -> bool,
    slots: &Slotted,
) -> Result<(BTreeMap<String, Accounted>, Board<'a>), CliError> {
    observe_at(repo, main, evidence, pulls, owns, slots, Timestamp::now())
}

#[cfg(test)]
pub(super) fn observe_at_secs<'a>(
    repo: &'a Repository,
    main: &Path,
    evidence: &Evidence<'_>,
    _live: Option<&BTreeSet<String>>,
    pulls: (Option<&BTreeSet<String>>, Option<&'static str>),
    owns: &dyn Fn(&str) -> bool,
    now_secs: i64,
) -> Result<(BTreeMap<String, Accounted>, Board<'a>), CliError> {
    observe_at(
        repo,
        main,
        evidence,
        pulls,
        owns,
        &Slotted::new(),
        Timestamp::from_second(now_secs).unwrap_or_else(|_| Timestamp::now()),
    )
}

fn observe_at<'a>(
    repo: &'a Repository,
    main: &Path,
    evidence: &Evidence<'_>,
    (branches, skip): (Option<&BTreeSet<String>>, Option<&'static str>),
    owns: &dyn Fn(&str) -> bool,
    slots: &Slotted,
    now: Timestamp,
) -> Result<(BTreeMap<String, Accounted>, Board<'a>), CliError> {
    let mut states = BTreeMap::new();
    let mut board = Board::default();
    for ticket in repo
        .list(None, None)
        .into_iter()
        .filter(|ticket| owns(&ticket.id))
    {
        let id = ticket.id.as_str();
        if ticket.ticket_type == TicketType::Epic
            && let Some(children) = repo.finished_epic(id)
        {
            board.finished_epics.push(Finished {
                id,
                title: &ticket.title,
                children,
            });
            board.availability = Availability::Work;
        }
        if let Some(state) = card_observation(repo, ticket, evidence, slots, now) {
            let reason = match &state {
                Accounted::TurnEnded { .. }
                | Accounted::BuildBlocked { .. }
                | Accounted::BuildError { .. }
                | Accounted::AgentDead { .. } => Some(skip),
                Accounted::GateStalled { .. }
                | Accounted::UsageLimit { .. }
                | Accounted::Stalled { .. } => Some(None),
                Accounted::Building { .. }
                | Accounted::Asked { .. }
                | Accounted::Held { .. }
                | Accounted::InReview { .. }
                | Accounted::WaitingForSlot { .. }
                | Accounted::Map { .. }
                | Accounted::WaitingForUndo
                | Accounted::Paused
                | Accounted::BlockedBy { .. } => None,
            };
            if let Some(reason) = reason {
                let row = Stop {
                    id: id.into(),
                    state: state.clone(),
                    reason,
                };
                if reason.is_some() {
                    board.skipped_builds.push(row);
                } else {
                    board.needs_attention.push(row);
                }
                board.availability = Availability::Work;
            }
            states.insert(id.into(), state);
        } else if ticket.column() == Column::Ready && !slots.contains_key(id) {
            match question::design_wait(ticket, evidence.questions)? {
                Some("pending") => {}
                Some(why) => {
                    board.needs_design.push(Design { id, why });
                    board.availability = Availability::Work;
                }
                None => board.availability = Availability::Work,
            }
        }
    }
    match unreported(repo, main, evidence, branches, &board.skipped_builds, owns) {
        Ok(rows) => board.unreported = Some(rows),
        Err(reason) => board.unreported_reason = Some(reason),
    }
    Ok((states, board))
}
