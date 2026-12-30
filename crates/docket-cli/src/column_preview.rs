//! Read legacy evidence for a one-time migration proposal, never for admission.
use crate::{CliError, args::Args, output, stalled, usage};
mod switch;
use docket_core::{
    Approval, Decision, Repository, Status, Ticket, TicketType,
    column::Column,
    coordinator::Config,
    doc::read_loop_in,
    forge,
    herdr::{self, Build, Turn},
    owner_ops::pull_listing::{Readiness, parse_open_pulls},
    pickup::{Hold, HoldKind},
    question::{Kind, Questions, State, design_wait},
    steps::{self, Steps},
    ticket_state::Stage,
};
use jiff::Timestamp;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    path::Path,
};
pub(super) use switch::run as switch;

#[derive(Serialize)]
struct Report<'a> {
    checkout: &'a Path,
    tickets: Vec<Row<'a>>,
    uncertain: Vec<Uncertain<'a>>,
}

#[derive(Serialize)]
struct Row<'a> {
    id: &'a str,
    column: Column,
    reason: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pull: Option<(&'a str, &'a str)>,
}

#[derive(Serialize)]
struct Uncertain<'a> {
    id: &'a str,
    reasons: Vec<&'static str>,
}

#[derive(Default)]
struct Asks {
    states: BTreeMap<String, Status>,
    design_waits: BTreeSet<String>,
    may_block: BTreeSet<String>,
    unreadable: bool,
}

impl Asks {
    fn read(repo: &Repository) -> Self {
        let mut asks = Self::default();
        match Questions::read_for_column_preview(repo) {
            Ok(read) => {
                asks.unreadable = !read.unreadable.is_empty();
                if !asks.unreadable {
                    for ticket in repo.list(None, None) {
                        match design_wait(ticket, &read.questions) {
                            Ok(Some(_)) => {
                                asks.design_waits.insert(ticket.id.clone());
                            }
                            Ok(None) => {}
                            Err(_) => asks.unreadable = true,
                        }
                    }
                }
                for q in read.questions {
                    let target = q.header.id;
                    let status = match q.header.status {
                        State::Answered | State::Withdrawn => Status::Closed,
                        State::Absent | State::Open | State::SetAside | State::NeedsEvidence => {
                            Status::Open
                        }
                    };
                    if status == Status::Open
                        && q.header.kind != Kind::Design
                        && let Some(id) = q.header.ticket
                    {
                        asks.may_block.insert(id);
                    }
                    asks.states.insert(target, status);
                }
            }
            Err(_) => asks.unreadable = true,
        }
        match Steps::read_for_column_preview(repo) {
            Ok(read) => {
                asks.unreadable |= !read.unreadable.is_empty();
                for step in read.steps {
                    let status = if step.state == steps::State::Open {
                        if let Some(id) = step.ticket {
                            asks.may_block.insert(id);
                        }
                        Status::Open
                    } else {
                        Status::Closed
                    };
                    asks.states.insert(step.id, status);
                }
            }
            Err(_) => asks.unreadable = true,
        }
        asks
    }
}

struct Pull {
    url: String,
    head: String,
    conflict: bool,
}

type Pulls = BTreeMap<String, Vec<Pull>>;

fn open_pulls(root: &Path) -> Option<Pulls> {
    let Some(remote) = Repository::code_remote(root) else {
        return Some(Pulls::new());
    };
    let remote = remote.repo()?;
    let index = stalled::pull_index(root)?;
    let Ok(listed) = parse_open_pulls(&index.listed) else {
        return None;
    };
    if listed.len() >= forge::MAX_ROWS {
        return None;
    }
    let mut result = Pulls::new();
    for row in listed {
        let p = &row.metadata;
        if !remote.pull(p.number).eq_ignore_ascii_case(&p.url) {
            return None;
        }
        for id in forge::review_tickets(&p.head_ref_name, &row.body) {
            result.entry(id).or_default().push(Pull {
                url: p.url.clone(),
                head: p.head_ref_oid.clone(),
                conflict: p.readiness() == Readiness::Conflicts,
            });
        }
    }
    Some(result)
}

type Wait<'a> = (&'static str, &'a str);

struct Observed<'a> {
    turn: Option<Turn>,
    pull: Option<&'a Pull>,
    hold: Option<&'a Hold>,
    pause: Option<&'a docket_core::pause::Pause>,
    wait: Option<Wait<'a>>,
    parked: bool,
    loop_evidence: LoopEvidence,
    multiple_pulls: bool,
}

struct Inputs<'a> {
    repo: &'a Repository,
    config: &'a Config,
    main: &'a Path,
    builds: Option<BTreeMap<String, Build>>,
    pulls: Option<Pulls>,
    asks: Asks,
    now: Timestamp,
    parked: bool,
}

impl Inputs<'_> {
    fn hold<'a>(&'a self, ticket: &Ticket) -> Option<&'a Hold> {
        self.repo
            .column_preview_hold(&ticket.id, &self.config.repos, |id| {
                self.asks.states.get(id).copied()
            })
    }

    fn observed<'a>(&'a self, ticket: &'a Ticket) -> Observed<'a> {
        let build = self
            .builds
            .as_ref()
            .and_then(|builds| builds.get(&ticket.id));
        let pulls = self.pulls.as_ref().and_then(|pulls| pulls.get(&ticket.id));
        let pull = pulls.and_then(|pulls| pulls.first());
        let pause = self.repo.pause_for(&ticket.id);
        let hold = self.hold(ticket);
        let parked =
            self.parked || hold.is_some_and(|h| matches!(h.kind(), Some(HoldKind::ParkedRepo(_))));
        let wait = self.wait(
            ticket,
            hold.filter(|h| !matches!(h.kind(), Some(HoldKind::ParkedRepo(_)))),
            pull,
        );
        let turn = build.map(|b| {
            if b.usage_limit.is_some() {
                Turn::Blocked
            } else {
                b.turn
            }
        });
        Observed {
            turn,
            pull,
            hold,
            pause,
            wait,
            parked,
            loop_evidence: loop_evidence(self.main, &ticket.id),
            multiple_pulls: pulls.is_some_and(|p| p.len() > 1),
        }
    }

    fn uncertainties(&self, ticket: &Ticket, seen: &Observed<'_>) -> Vec<&'static str> {
        let mut unsure = Vec::new();
        if self.pulls.is_none() {
            unsure.push("Pull request evidence is unavailable");
        }
        if self.builds.is_none() && ticket.ticket_type != TicketType::Epic {
            unsure.push("Live build evidence is unavailable");
        }
        if self.asks.unreadable || self.repo.unreadable_hold(&ticket.id) {
            unsure.push("Some wait records could not be read");
        }
        if seen.loop_evidence == LoopEvidence::Unreadable {
            unsure.push("The build loop could not be read");
        }
        if seen.multiple_pulls {
            unsure.push("More than one open pull request refers to this ticket");
        }
        if seen.hold.is_some_and(|h| match h.kind() {
            Some(HoldKind::Ask) => !self.asks.states.contains_key(&h.waits_on),
            Some(HoldKind::Pull) => seen
                .pull
                .is_none_or(|p| !p.url.eq_ignore_ascii_case(&h.waits_on)),
            Some(HoldKind::Condition(_)) => h.is_clearable_at(self.now),
            Some(HoldKind::Until(at)) => at <= self.now,
            Some(
                HoldKind::Owner
                | HoldKind::Instruction
                | HoldKind::Rescope
                | HoldKind::Ticket
                | HoldKind::Machine(_)
                | HoldKind::ParkedRepo(_),
            )
            | None => false,
        }) {
            unsure.push("Confirm that the recorded hold still stops the next action");
        }
        if self.asks.may_block.contains(&ticket.id) && seen.wait.is_none() {
            unsure.push("Check whether the open ask stops work or is informational");
        }
        if seen.pause.is_some_and(|p| p.until.is_some()) {
            unsure.push("Check whether the pause should become a dependency");
        }
        if matches!(ticket.decision(), Decision::Go(Approval::Settings { .. }))
            && seen.turn.is_none()
            && seen.pull.is_none()
        {
            unsure.push(
                "Settings allowed this ticket to start without Go; confirm whether to schedule it",
            );
        }

        unsure
    }

    fn ticket<'a>(&'a self, ticket: &'a Ticket) -> (Row<'a>, Vec<&'static str>) {
        let row = |column, reason, target| Row {
            id: &ticket.id,
            column,
            reason,
            target,
            pull: None,
        };
        if !self.repo.board_active() && ticket.status() == Status::Deferred {
            return (row(Column::Backlog, "Deferred ticket", None), vec![]);
        }
        if ticket.column_move().is_some() {
            return (row(ticket.column(), "Saved column", None), vec![]);
        }
        match ticket.status() {
            Status::Closed => return (row(Column::Done, "Closed ticket", None), vec![]),
            Status::Deferred => return (row(Column::Backlog, "Deferred ticket", None), vec![]),
            Status::Open | Status::InProgress => {}
        }
        let seen = self.observed(ticket);
        let mut unsure = self.uncertainties(ticket, &seen);
        let Observed {
            turn,
            pull,
            pause,
            wait,
            parked,
            loop_evidence,
            ..
        } = seen;
        let finishing = loop_evidence == LoopEvidence::Finishing;
        let scheduled = matches!(
            ticket.decision(),
            Decision::Go(Approval::Own { .. } | Approval::Inherited { .. })
        );
        let undo_pending = ticket
            .owner_request()
            .is_some_and(|request| request.seconds_left(self.now) > 0);
        let mut proposed = if turn == Some(Turn::Building) && !finishing {
            if wait.is_some() || pause.is_some() || parked {
                unsure.push("A live worker and a wait or pause both refer to this ticket");
            }
            row(Column::InProgress, "Live worker", None)
        } else if let Some((reason, target)) =
            wait.filter(|_| turn.is_some() || pull.is_some() || finishing)
        {
            row(Column::Blocked, reason, Some(target))
        } else if matches!(turn, Some(Turn::Blocked | Turn::Error | Turn::Dead)) {
            row(Column::Blocked, "Build needs intervention", None)
        } else if pull.is_some() || finishing || matches!(turn, Some(Turn::Ended | Turn::Building))
        {
            if pull.is_some() {
                unsure.push("Confirm any remaining pull request requirements");
            }
            row(
                Column::Review,
                "Unfinished review or handoff",
                pull.map(|p| p.url.as_str()),
            )
        } else if parked {
            row(Column::Backlog, "Parked project", None)
        } else if let Some(pause) = pause {
            row(Column::Backlog, "Paused work", Some(pause.ticket.as_str()))
        } else if ticket.status() == Status::InProgress {
            unsure.push("Legacy claim has no confirmed live worker or handoff");
            if let Some((reason, target)) = wait {
                row(Column::Blocked, reason, Some(target))
            } else {
                row(Column::InProgress, "Legacy in-progress status", None)
            }
        } else if undo_pending {
            unsure.push("The chat request is still awaiting its Undo window");
            row(Column::Backlog, "Go from chat is not final", None)
        } else if !scheduled {
            row(Column::Backlog, "No Go to indicate scheduling", None)
        } else if let Some((reason, target)) = wait {
            row(Column::Blocked, reason, Some(target))
        } else {
            if ticket.deferral_near_own_go() {
                unsure.push("A recent deferral and a direct Go both refer to this ticket");
            }
            row(Column::Ready, "Go suggests this work was scheduled", None)
        };
        if let Some(pull) = pull {
            proposed.pull = Some((&pull.url, &pull.head));
        }
        (proposed, unsure)
    }

    fn wait<'a>(
        &'a self,
        ticket: &'a Ticket,
        hold: Option<&'a Hold>,
        pull: Option<&'a Pull>,
    ) -> Option<Wait<'a>> {
        if let Some(hold) = hold {
            return Some(("Recorded hold", &hold.waits_on));
        }
        if let Some(pull) = pull.filter(|p| p.conflict) {
            return Some(("Pull request has conflicts", &pull.url));
        }
        if self.asks.design_waits.contains(&ticket.id) {
            return Some(("Design decision required", &ticket.id));
        }
        ticket
            .blocked_by
            .iter()
            .find(|id| !self.repo.blocker_closed(ticket, id))
            .map(|id| ("Ticket dependency", id.as_str()))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoopEvidence {
    Finishing,
    NotFinishing,
    Unreadable,
}

fn loop_evidence(main: &Path, id: &str) -> LoopEvidence {
    let record = match read_loop_in(main, id) {
        Ok(record) if !record.abandoned() => record,
        Ok(_) => return LoopEvidence::NotFinishing,
        Err(docket_core::RepositoryError::Io { source, .. })
            if source.kind() == io::ErrorKind::NotFound =>
        {
            return LoopEvidence::NotFinishing;
        }
        Err(_) => return LoopEvidence::Unreadable,
    };
    let stage = record
        .current_stage()
        .map(|(name, _)| Stage::recorded(name));
    match stage {
        Some(
            Stage::Review
            | Stage::TryIt
            | Stage::Publish
            | Stage::MergeApproval
            | Stage::Integrate
            | Stage::End,
        ) => LoopEvidence::Finishing,
        None if record.report_at(main).is_some() => LoopEvidence::Finishing,
        Some(Stage::Design | Stage::Build | Stage::Fix | Stage::Other) | None => {
            LoopEvidence::NotFinishing
        }
    }
}

fn inputs<'a>(repo: &'a Repository, config: &'a Config, main: &'a Path) -> Inputs<'a> {
    let now = Timestamp::now();
    let builds = herdr::window_snapshot().into_iter().next().map(|mut live| {
        live.inspect_usage_limits(repo);
        live.terminals_for(repo)
    });
    Inputs {
        repo,
        config,
        main,
        builds,
        pulls: open_pulls(&repo.root),
        asks: Asks::read(repo),
        now,
        parked: config.is_parked(&repo.root),
    }
}

fn report<'a>(inputs: &'a Inputs<'_>) -> Report<'a> {
    let mut report = Report {
        checkout: inputs.main,
        tickets: Vec::new(),
        uncertain: Vec::new(),
    };
    for ticket in inputs
        .repo
        .list(None, None)
        .into_iter()
        .filter(|ticket| ticket.on_board())
    {
        let (row, reasons) = inputs.ticket(ticket);
        if !reasons.is_empty() {
            report.uncertain.push(Uncertain {
                id: row.id,
                reasons,
            });
        }
        report.tickets.push(row);
    }
    report
}

pub(super) fn run(root: &Path, json: bool) -> Result<(), CliError> {
    let config = Config::read()?;
    let repo = Repository::load_for_column_preview(root, &config.repos)?;
    let main = Repository::main_checkout(root)?;
    if main != root {
        return Err(usage("preview from the main checkout").into());
    }
    let inputs = inputs(&repo, &config, &main);
    let report = report(&inputs);
    if json {
        return output::json(&report).map_err(CliError::Stdout);
    }
    let mut out = io::stdout().lock();
    for row in report.tickets {
        writeln!(
            out,
            "{}\t{}\t{}{}",
            row.id,
            row.column.label(),
            row.reason,
            row.target
                .map_or_else(String::new, |target| format!(": {target}"))
        )?;
    }
    writeln!(out, "\nUncertain cases ({}):", report.uncertain.len())?;
    for row in report.uncertain {
        writeln!(out, "{}\t{}", row.id, row.reasons.join("; "))?;
    }
    Ok(())
}
