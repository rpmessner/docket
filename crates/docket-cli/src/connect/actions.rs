//! Ticket, question and approval operations used by the wire.
use super::ledger::{Filed, Ledger, Refused, Run};
use docket_core::{
    Repository, RepositoryError, Status, Ticket,
    ask::{Outcome, Scope},
    column::{Actor, Column, Event as ColumnEvent, Run as ColumnRun},
    coordinator::Config,
    herdr::{self, Snapshot},
    pull::sent_back,
    question::{
        self, Action, DesignOptions, Draft, Kind, Questions,
        delivery::{self, ForemanOfferProblem},
    },
    slots::{
        JobKind,
        history::{History, WaitLine},
        reading::{
            LegacyPickups, LegacyStart, foreman_start, legacy_positive_pickups, legacy_starts,
        },
    },
    status::{Event, today},
};
use docket_wire::connect::{
    AnswerOutcome, FinishOutcome, FromDocket, Question, RefusalCode, Request,
};
use jiff::Timestamp;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::PathBuf,
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct Scheduled {
    pub(super) diagnostics: Vec<FromDocket>,
    pub(super) legacy: Option<LegacyPoll>,
}

pub(super) struct LegacyPoll {
    reader: Repository,
    config: Config,
    finishing: BTreeMap<String, JobKind>,
}

impl LegacyPoll {
    pub(super) fn run(self) -> io::Result<()> {
        use crate::slots::{Machine, Slots};
        let machine = Machine::load(&self.reader, &self.config)?;
        let (_, slots) = machine.read_cutover(&self.reader, &self.config, None, &self.finishing)?;
        match slots {
            Slots::Paused(error) => Err(error),
            Slots::Unranked | Slots::Refused(_) | Slots::Ranked(_) => Ok(()),
        }
    }
}

fn read_projects(config: &Config, diagnostics: &mut Vec<FromDocket>) -> Vec<Repository> {
    let mut seen = BTreeSet::new();
    let repos: Vec<_> = config
        .repos
        .iter()
        .cloned()
        .filter_map(|root| {
            let Ok(root) = Repository::main_checkout(&docket_platform::expand_home(root)) else {
                return None;
            };
            if !seen.insert(root.clone()) {
                return None;
            }
            let Ok(repo) = Repository::load(&root) else {
                return None;
            };
            repo.prefix()?;
            Some(repo)
        })
        .collect();
    let now = Timestamp::now();
    let mut projects = Vec::new();
    for repo in repos {
        let result = crate::board_events::settle_waits(&repo, now).and_then(|()| {
            if repo.columns_current()? {
                Ok(repo)
            } else {
                Repository::load(&repo.root)
            }
        });
        match result {
            Ok(repo) => projects.push(repo),
            Err(error) => diagnostics.push(super::refusal(
                None,
                RefusalCode::Unavailable,
                error.to_string(),
            )),
        }
    }
    projects
}

pub(super) fn schedule(ledger: &mut Ledger) -> io::Result<Scheduled> {
    let config = Config::read()?;
    let mut diagnostics = Vec::new();
    let projects = read_projects(&config, &mut diagnostics);
    let has_ready = projects.iter().any(|repo| {
        repo.list(None, None)
            .iter()
            .any(|ticket| ticket.column() == Column::Ready && ready_attempt(ledger, ticket))
    });
    if !has_ready
        && !projects.iter().any(|repo| {
            repo.list(None, None)
                .iter()
                .any(|ticket| legacy_candidate(ledger, repo, ticket) || legacy_stop(ledger, ticket))
        })
    {
        return Ok(Scheduled {
            diagnostics,
            legacy: None,
        });
    }

    // Just a cutover interlock with the legacy launcher, not a slot read or rank.
    // A legacy redeem and a Foreman offer for the same card cannot pass each other.
    let history = History::new(&docket_platform::data_dir()?);
    let lock = history.lock(crate::slots::LOCK_WAIT)?;
    let journal = history.read_replay()?;
    if !has_ready {
        let starts = legacy_starts(&journal);
        drop(lock);
        let legacy = pending_legacy(projects, config, &starts, &BTreeSet::new(), ledger);
        return Ok(Scheduled {
            diagnostics,
            legacy,
        });
    }
    let snapshot = herdr::snapshot()?;
    let observed_at = Timestamp::now();
    // Ticket text can change without a column move, including dependencies
    // saved while Herdr was being read. Use a fresh repository for offers.
    let projects = read_projects(&config, &mut diagnostics);
    let (observed, live) = observe_legacy_pickups(
        &projects,
        ledger,
        &history,
        &journal,
        &snapshot,
        observed_at,
    )?;
    let legacy = observed.starts;
    for repo in &projects {
        let columns_current = repo.columns_current().map_err(io::Error::other)?;
        record_legacy_pickups(repo, &observed.pickups, observed_at);
        if !columns_current {
            continue;
        }
        let Some(project) = repo.prefix() else {
            continue;
        };
        let ready = match crate::slots::evidence::ready_for_foreman(repo) {
            Ok(tickets) => tickets,
            Err(error) => {
                diagnostics.push(super::refusal(
                    None,
                    RefusalCode::Unavailable,
                    format!("{project}: {error}"),
                ));
                continue;
            }
        };
        let tickets = ready
            .into_iter()
            .filter(|ticket| {
                !live.contains(&ticket.id)
                    && ticket
                        .column_move()
                        .is_none_or(|moved| observed.pickups.get(&ticket.id) != Some(&moved.at()))
                    && !matches!(legacy.get(&ticket.id), Some(LegacyStart::InFlight(_)))
                    && legacy_finishing(ledger, ticket, legacy.get(&ticket.id)).is_none()
                    && ready_attempt(ledger, ticket)
            })
            .collect::<Vec<_>>();
        if tickets.is_empty() {
            continue;
        }
        offer_project(ledger, repo, project, &tickets, &legacy, &mut diagnostics)?;
    }
    drop(lock);

    let legacy = pending_legacy(projects, config, &legacy, &live, ledger);
    Ok(Scheduled {
        diagnostics,
        legacy,
    })
}

fn observe_legacy_pickups(
    projects: &[Repository],
    ledger: &Ledger,
    history: &History,
    journal: &[WaitLine],
    snapshot: &Snapshot,
    at: Timestamp,
) -> io::Result<(LegacyPickups, BTreeSet<String>)> {
    let live = snapshot.live_build_turns();
    let working = herdr::building_ids(&snapshot.builds);
    let ready = projects
        .iter()
        .flat_map(|repo| repo.list(None, None))
        .filter(|ticket| ticket.column() == Column::Ready && ready_attempt(ledger, ticket))
        .filter_map(|ticket| Some((ticket.id.clone(), ticket.column_move()?.at())))
        .collect();
    let observed = legacy_positive_pickups(journal, &ready, &live, &working, at);
    history.append(&observed.lines)?;
    Ok((observed, live.into_keys().collect()))
}

fn record_legacy_pickups(repo: &Repository, pickups: &BTreeMap<String, Timestamp>, at: Timestamp) {
    for (id, revision) in pickups {
        if let Some(mut card) = crate::board_events::Card::from_repo(&repo.root, repo, id)
            && card.last().column() == Column::Ready
            && card.last().at() == *revision
        {
            crate::board_events::warn(id, card.pickup(Actor::Coordinator, at));
        }
    }
}

fn pending_legacy(
    projects: Vec<Repository>,
    config: Config,
    legacy: &BTreeMap<String, LegacyStart>,
    live: &BTreeSet<String>,
    ledger: &Ledger,
) -> Option<LegacyPoll> {
    // Observe legacy pickups even if there was no grant or finishing request.
    let mut reconcile = false;
    let mut finishing = BTreeMap::new();
    for repo in &projects {
        for ticket in repo.list(None, None) {
            let start = legacy.get(&ticket.id);
            reconcile |= (ticket.column() == Column::Ready
                && (matches!(start, Some(LegacyStart::InFlight(_)))
                    || live.contains(&ticket.id) && ready_attempt(ledger, ticket)))
                || (start != Some(&LegacyStart::Paused) && legacy_stop(ledger, ticket));
            if legacy_candidate(ledger, repo, ticket)
                && let Some(job) = legacy_finishing(ledger, ticket, start)
            {
                finishing.insert(ticket.id.clone(), job);
            }
        }
    }
    projects
        .into_iter()
        .next()
        .filter(|_| reconcile || !finishing.is_empty())
        .map(|reader| LegacyPoll {
            reader,
            config,
            finishing,
        })
}

fn legacy_candidate(ledger: &Ledger, repo: &Repository, ticket: &Ticket) -> bool {
    crate::slots::legacy_finishing_card(repo, ticket)
        && !ledger.active().any(|(id, _)| id == ticket.id)
}

fn legacy_stop(ledger: &Ledger, ticket: &Ticket) -> bool {
    crate::slots::owner_stop_card(ticket) && !ledger.active().any(|(id, _)| id == ticket.id)
}

fn legacy_finishing(
    ledger: &Ledger,
    ticket: &Ticket,
    start: Option<&LegacyStart>,
) -> Option<JobKind> {
    let job = match *start? {
        LegacyStart::Waiting(job) | LegacyStart::Grant { job, .. } | LegacyStart::InFlight(job) => {
            job
        }
        LegacyStart::Paused => JobKind::Resume,
    };
    (!foreman_start(job, ledger.resumable().any(|id| id == ticket.id))).then_some(job)
}

fn ready_attempt(ledger: &Ledger, ticket: &Ticket) -> bool {
    let Some(moved) = ticket.column_move() else {
        return false;
    };
    ledger.available(&ticket.id, moved.at())
}

fn offer_project(
    ledger: &mut Ledger,
    repo: &Repository,
    project: &str,
    tickets: &[&Ticket],
    legacy: &BTreeMap<String, LegacyStart>,
    diagnostics: &mut Vec<FromDocket>,
) -> io::Result<()> {
    let pin = match checkout(repo) {
        Ok(pin) => pin,
        Err(error) => {
            diagnostics.extend(tickets.iter().map(|ticket| {
                super::refusal(
                    None,
                    RefusalCode::Unavailable,
                    format!(
                        "{}: cannot pin the checkout's work branch: {error}",
                        ticket.id
                    ),
                )
            }));
            return Ok(());
        }
    };
    for ticket in tickets {
        let grant = match legacy.get(&ticket.id) {
            Some(LegacyStart::Grant { id, .. }) => Some(*id),
            Some(LegacyStart::Waiting(_) | LegacyStart::InFlight(_) | LegacyStart::Paused)
            | None => None,
        };
        ledger.offer(repo, project, ticket, &pin, grant)?;
    }
    Ok(())
}

fn checkout(repo: &Repository) -> io::Result<(PathBuf, String)> {
    let branches = Repository::branches(&repo.root).map_err(io::Error::other)?;
    let checkout = branches.code_repo.unwrap_or_else(|| repo.root.clone());
    let reference = format!("refs/remotes/origin/{}^{{commit}}", branches.work_branch);
    let git = docket_platform::checkout::run(&checkout, None, Duration::from_secs(3), 256, {
        let mut git = Command::new("git");
        git.args(["rev-parse", "--verify", "--end-of-options", &reference]);
        git
    });
    let bytes = docket_core::forge::response(git).map_err(io::Error::other)?;
    let pin = String::from_utf8(bytes).map_err(io::Error::other)?;
    let pin = pin.trim();
    if !full_commit(pin) {
        return Err(io::Error::other("Cannot pin the work branch for foreman."));
    }
    Ok((checkout, pin.to_owned()))
}

pub(super) fn claim(run: &Run) -> Result<(), Refused> {
    let repo = Repository::load(&run.root).map_err(repo_refusal)?;
    let mut card = crate::board_events::Card::from_repo(&run.root, &repo, &run.ticket)
        .filter(|_| {
            repo.get(&run.ticket)
                .is_some_and(|ticket| crate::slots::foreman_card(&repo, ticket))
        })
        .ok_or_else(|| {
            Refused::new(
                RefusalCode::OutOfDate,
                "The offered card is no longer Ready.",
            )
        })?;
    card.pickup(Actor::Foreman, Timestamp::now())
        .map_err(board_refusal)
}

pub(super) fn notify_offer(run: &Run, problem: ForemanOfferProblem) {
    let Ok(config) = Config::read() else { return };
    let snapshot = herdr::coordinator_snapshot();
    let route = config.resolve(&run.root, &snapshot);
    drop(delivery::foreman_offer_problem(
        &route,
        &run.ticket,
        problem,
    ));
}

pub(super) fn stop_reason(run: &Run) -> Option<String> {
    let Ok(repo) = Repository::load(&run.root) else {
        return None;
    };
    let ticket = repo.get(&run.ticket)?;
    let card = ticket.column_move()?;
    let target = card.wait_target()?;
    if docket_core::instruction::binding_stop_target(ticket, target) == Ok(true) {
        card.public_reason().map(str::to_owned)
    } else {
        None
    }
}

pub(super) fn file(
    run: &Run,
    ask: &str,
    request: &Request,
) -> Result<(Filed, Option<Answer>), Refused> {
    match request {
        Request::Merge(merge) => {
            if !full_commit(&merge.commit)
                || docket_core::forge::pull_identity(&merge.pull).is_none()
            {
                return Err(Refused::new(
                    RefusalCode::Invalid,
                    "A merge ask needs a pull request URL and a full commit.",
                ));
            }
            if merge.checks.iter().any(|cmd| cmd.trim().is_empty()) {
                return Err(Refused::new(
                    RefusalCode::Invalid,
                    "Check commands cannot be blank.",
                ));
            }
            if merge.records {
                if !merge.checks.is_empty() {
                    return Err(Refused::new(
                        RefusalCode::Invalid,
                        "A records ask uses the forge's checks, not a check attestation.",
                    ));
                }
                let outcome = crate::pull::records_for_run(&run.root, &merge.pull, &merge.commit)
                    .map_err(pull_refusal)?;
                return Ok((
                    Filed::Records,
                    Some(Answer {
                        outcome,
                        text: None,
                        option: None,
                        commit: Some(merge.commit.clone()),
                    }),
                ));
            }
            let live = crate::pull::for_run(
                &run.root,
                &run.project,
                &run.ticket,
                &merge.pull,
                Some(&merge.commit),
                &merge.checks,
            )
            .map_err(pull_refusal)?;
            let answer = sent_back_answer(&merge.pull, &merge.commit)
                .map_err(|error| Refused::new(RefusalCode::Unavailable, error.to_string()))?
                .or_else(|| merge_answer(&live, &merge.commit, false));
            let approved = answer.as_ref().is_some_and(Answer::covers_pin);
            Ok((
                Filed::Merge {
                    pull: merge.pull.clone(),
                    commit: merge.commit.clone(),
                    approved,
                },
                answer,
            ))
        }
        Request::Question(question) => {
            file_question(run, ask, question, None).map(|filed| (filed, None))
        }
        Request::Pictures(pictures) => {
            let map = serde_json::to_vec(&pictures.design_options).map_err(invalid)?;
            let design = serde_json::from_slice::<DesignOptions>(&map).map_err(invalid)?;
            let mut question = pictures.question.clone();
            if question.options.is_empty() {
                question.options = pictures.design_options.keys().cloned().collect();
            }
            file_question(run, ask, &question, Some(design)).map(|filed| (filed, None))
        }
    }
}

fn file_question(
    run: &Run,
    ask: &str,
    question: &Question,
    design: Option<DesignOptions>,
) -> Result<Filed, Refused> {
    if crate::question::requests_pull_approval(
        Some(&question.title),
        Some(&question.text),
        &question.evidence,
    ) {
        return Err(Refused::new(
            RefusalCode::NotAllowed,
            crate::question::PULL_REFUSAL,
        ));
    }
    let kind = if design.is_some() {
        Kind::Design
    } else if question.options.is_empty() {
        Kind::Text
    } else {
        Kind::Choice
    };
    let draft = Draft {
        ticket: Some(run.ticket.clone()),
        pull: None,
        title: question.title.clone(),
        kind,
        options: question.options.clone(),
        recommendation: question.recommendation.clone(),
        asked_by: None,
        ask: question.text.clone(),
        evidence: question.evidence.clone(),
    };
    let store = Questions::open(&run.root).map_err(repo_refusal)?;
    // A build's question is its own ask even while its pull request is open.
    let lookup = || Ok(None);
    match store
        .file_for_connection(
            draft,
            design.map(|map| (map, None)),
            Scope::One(&lookup),
            (&run.id, ask),
        )
        .map_err(repo_refusal)?
    {
        Outcome::Filed(question) | Outcome::Reused(question) => {
            let id = &question.header.id;
            if let Some(mut card) =
                crate::board_events::Card::load(&run.root, &run.ticket).map_err(board_refusal)?
            {
                card.wait_for_ask(id, &question_wait(id), Timestamp::now())
                    .map_err(board_refusal)?;
            }
            Ok(Filed::Question(question.header.id))
        }
        Outcome::Pull(url) => Err(Refused::new(
            RefusalCode::NotAllowed,
            format!("This ticket already waits on {url}."),
        )),
        Outcome::Conflict { kind, id } => Err(Refused::new(
            RefusalCode::NotAllowed,
            format!("This ticket already has an open {kind}: {id}."),
        )),
        Outcome::Refused(reason) => Err(Refused::new(RefusalCode::Unavailable, reason)),
    }
}

fn question_wait(id: &str) -> String {
    format!("Waiting for the owner to answer {id}.")
}

pub(super) fn board_answer(run: &Run, id: &str) -> Result<(), RepositoryError> {
    let Some(mut card) = crate::board_events::Card::load(&run.root, &run.ticket)? else {
        return Ok(());
    };
    let cleared = format!("Owner response received for {id}.");
    if card.last().actor() == Actor::Foreman
        && card.last().public_reason() == Some(question_wait(id).as_str())
    {
        card.apply(
            ColumnEvent::ClearWait,
            Actor::Docket,
            ColumnRun::Idle,
            Some(&cleared),
            Timestamp::now(),
        )?;
    }
    // The ready receipt also identifies an ack replay after clearing the wait.
    if card.last().actor() == Actor::Docket && card.last().public_reason() == Some(cleared.as_str())
    {
        card.pickup(Actor::Foreman, Timestamp::now())?;
    }
    Ok(())
}

pub(super) fn board_failure(run: &Run, reason: &str) -> Result<(), RepositoryError> {
    if let Some(mut card) = crate::board_events::Card::load(&run.root, &run.ticket)? {
        card.wait(Actor::Foreman, reason, Timestamp::now())?;
    }
    Ok(())
}

pub(super) struct Answer {
    pub(super) outcome: AnswerOutcome,
    pub(super) text: Option<String>,
    pub(super) option: Option<String>,
    pub(super) commit: Option<String>,
}

impl Answer {
    pub(super) const fn covers_pin(&self) -> bool {
        matches!(
            self.outcome,
            AnswerOutcome::Approved | AnswerOutcome::Merged
        )
    }
}

/// What docket's own records say about a waiting merge ask.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Local {
    pub(super) approved: bool,
    pub(super) column: Option<Column>,
}

pub(super) fn local(run: &Run, pull: &str, commit: &str) -> Local {
    Local {
        approved: crate::pull::saved_approval(pull, commit),
        column: Repository::load(&run.root)
            .into_iter()
            .find_map(|repo| Some(repo.get(&run.ticket)?.column())),
    }
}

pub(super) fn answer(run: &Run, filed: &Filed, read_forge: bool) -> Option<Answer> {
    match filed {
        Filed::Records => None, // Every records ask is answered when filed.
        Filed::Question(id) => {
            let Ok(q) = Questions::open(&run.root).and_then(|store| store.show(id)) else {
                return None;
            };
            if q.header.ticket.as_deref() != Some(run.ticket.as_str()) {
                return None;
            }
            question_answer(q.header.status, q.header.answer.as_ref())
        }
        Filed::Merge {
            pull,
            commit,
            approved,
        } => {
            // The saved request belongs to the ask's pin, even if the live pull has moved.
            match sent_back_answer(pull, commit) {
                Ok(None) if read_forge => {}
                Ok(answer) => return answer,
                Err(_unreadable) => return None,
            }
            let Ok(live) =
                crate::pull::for_run(&run.root, &run.project, &run.ticket, pull, None, &[])
            else {
                return None;
            };
            merge_answer(&live, commit, *approved)
        }
    }
}

fn question_answer(status: question::State, action: Option<&Action>) -> Option<Answer> {
    use question::State;
    let (outcome, text, option) = match status {
        State::Absent | State::Open => return None,
        State::SetAside => (
            AnswerOutcome::Unanswered,
            Some("The owner set the question aside.".into()),
            None,
        ),
        State::NeedsEvidence => (
            AnswerOutcome::Unanswered,
            Some("The owner asked for more evidence.".into()),
            None,
        ),
        State::Withdrawn => (AnswerOutcome::Withdrawn, None, None),
        State::Answered => match action {
            Some(Action::Write(text)) => (AnswerOutcome::Answered, Some(text.clone()), None),
            Some(Action::Pick(options)) if let [option] = options.as_slice() => {
                (AnswerOutcome::Answered, None, Some(option.clone()))
            }
            Some(
                Action::Accept
                | Action::Pick(_)
                | Action::SetAside
                | Action::RequestEvidence
                | Action::AddEvidence(_)
                | Action::Reopen
                | Action::Withdraw
                | Action::Review(_),
            )
            | None => (
                AnswerOutcome::Unanswered,
                Some("The owner's action was not a text answer or single pick.".into()),
                None,
            ),
        },
    };
    Some(Answer {
        outcome,
        text,
        option,
        commit: None,
    })
}

fn sent_back_answer(pull: &str, commit: &str) -> io::Result<Option<Answer>> {
    Ok(sent_back::read(pull, commit)?.map(|record| Answer {
        outcome: AnswerOutcome::Unanswered,
        text: Some(record.answer_text()),
        option: None,
        commit: Some(commit.to_owned()),
    }))
}

fn merge_answer(
    live: &crate::pull::RunVerdict,
    commit: &str,
    previously_approved: bool,
) -> Option<Answer> {
    use crate::pull::RunPullState;
    let outcome = if live.head == commit {
        match live.state {
            RunPullState::Merged { owner_approved } if previously_approved || owner_approved => {
                AnswerOutcome::Merged
            }
            RunPullState::Merged { .. } | RunPullState::Closed => AnswerOutcome::OutOfDate,
            RunPullState::Open if live.approved => AnswerOutcome::Approved,
            RunPullState::Open => return None,
        }
    } else {
        AnswerOutcome::OutOfDate
    };
    Some(Answer {
        outcome,
        text: None,
        option: None,
        commit: Some(commit.to_owned()),
    })
}

pub(super) fn finish<'a>(
    run: &Run,
    outcome: FinishOutcome,
    summary: &str,
    commit: Option<&str>,
    after_merge: &[String],
    asks: impl Iterator<Item = &'a Filed>,
) -> Result<(), Refused> {
    if summary.trim().is_empty() || commit.is_some_and(|pin| !full_commit(pin)) {
        return Err(Refused::new(
            RefusalCode::Invalid,
            "Finish needs a summary and any supplied commit must be full-length.",
        ));
    }
    if !after_merge.is_empty()
        && (outcome != FinishOutcome::Merged || after_merge.iter().any(|cmd| cmd.trim().is_empty()))
    {
        return Err(Refused::new(
            RefusalCode::Invalid,
            "Report completed after-merge commands only on a merged finish.",
        ));
    }
    let mut asks = asks;
    if outcome == FinishOutcome::Done && asks.any(|ask| matches!(ask, Filed::Merge { .. })) {
        return Err(Refused::new(
            RefusalCode::NotAllowed,
            "Use merged, stopped or failed for a run that asked to merge.",
        ));
    }
    if outcome == FinishOutcome::Merged {
        let pin = commit
            .ok_or_else(|| Refused::new(RefusalCode::Invalid, "Merged needs the approved head."))?;
        let pull = asks
            .find_map(|filed| match filed {
                Filed::Merge {
                    pull,
                    commit,
                    approved: true,
                } if commit == pin => Some(pull),
                Filed::Question(_) | Filed::Merge { .. } | Filed::Records => None,
            })
            .ok_or_else(|| {
                Refused::new(
                    RefusalCode::NotAllowed,
                    "Docket did not approve this head for this run.",
                )
            })?;
        let live = crate::pull::for_run(&run.root, &run.project, &run.ticket, pull, Some(pin), &[])
            .map_err(pull_refusal)?;
        if !matches!(live.state, crate::pull::RunPullState::Merged { .. }) || live.head != pin {
            return Err(Refused::new(
                RefusalCode::OutOfDate,
                "The approved pull request has not merged at this head.",
            ));
        }
        check_post_merge(run, pull, pin, after_merge)?;
    }
    if outcome == FinishOutcome::Failed {
        let reason = if run.has_started() {
            "The Foreman run failed. Check its report before retrying."
        } else {
            "Foreman could not launch this run. Check Foreman before retrying."
        };
        board_failure(run, reason).map_err(board_refusal)?;
    }
    edit(run, |_repo, ticket| {
        if ticket.status() != Status::Closed {
            if matches!(outcome, FinishOutcome::Merged | FinishOutcome::Done) {
                ticket.transition(Event::Close, &today());
                ticket.close_reason = Some(summary.to_owned());
            } else if ticket.status() == Status::InProgress {
                ticket.transition(Event::Reopen, &today());
            }
        }
        Ok(())
    })?;
    if matches!(outcome, FinishOutcome::Merged | FinishOutcome::Done) {
        crate::board_events::complete(&run.root, &run.ticket, true).map_err(board_refusal)?;
    }
    Ok(())
}

fn check_post_merge(
    run: &Run,
    pull: &str,
    pin: &str,
    after_merge: &[String],
) -> Result<(), Refused> {
    let repo = Repository::load(&run.root).map_err(repo_refusal)?;
    let ticket = repo
        .get(&run.ticket)
        .ok_or_else(|| Refused::new(RefusalCode::OutOfDate, "The run's ticket is gone."))?;
    if ticket.status() == Status::Closed {
        return Ok(());
    }
    let required = docket_core::pull::receipt::post_merge_commands(&repo, ticket, || {
        let Ok(facts) = crate::pull::merged_facts(pull, pin) else {
            return None;
        };
        Some(facts)
    });
    let required =
        required.map_err(|error| Refused::new(RefusalCode::Unavailable, error.to_string()))?;
    let missing: BTreeSet<_> = required
        .iter()
        .map(|cmd| cmd.trim())
        .filter(|required| {
            !after_merge
                .iter()
                .any(|reported| reported.trim() == *required)
        })
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let mut lines = vec!["Required after-merge commands not reported.".to_owned()];
    for command in missing {
        let quoted = serde_json::to_string(command)
            .map_err(|error| Refused::new(RefusalCode::Unavailable, error.to_string()))?;
        lines.push(format!("missing: {quoted}"));
    }
    Err(Refused::new(RefusalCode::NotAllowed, lines.join("\n")))
}

fn edit(
    run: &Run,
    apply: impl FnOnce(&Repository, &mut Ticket) -> io::Result<()>,
) -> Result<(), Refused> {
    Repository::write(&run.root, |repo| {
        let mut ticket = repo
            .get(&run.ticket)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "The run's ticket is gone."))?;
        apply(repo, &mut ticket)?;
        Ok(ticket)
    })
    .map_err(repo_refusal)?;
    Ok(())
}

fn full_commit(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        && value.bytes().any(|b| b != b'0')
}

fn pull_refusal(reason: docket_core::pull::receipt::Verdict) -> Refused {
    use docket_core::pull::receipt::Verdict;
    let code = if matches!(reason, Verdict::Unavailable) {
        RefusalCode::Unavailable
    } else {
        RefusalCode::NotAllowed
    };
    Refused::new(
        code,
        format!("Cannot read the run's pull request: {reason:?}."),
    )
}

fn invalid(error: impl std::fmt::Display) -> Refused {
    Refused::new(RefusalCode::Invalid, error.to_string())
}

fn board_refusal(error: impl std::fmt::Display) -> Refused {
    Refused::new(RefusalCode::Unavailable, error.to_string())
}

fn repo_refusal(error: RepositoryError) -> Refused {
    let message = error.to_string();
    let code = match error {
        RepositoryError::Invalid { .. } => RefusalCode::NotAllowed,
        RepositoryError::Io { source, .. } if source.kind() == io::ErrorKind::InvalidInput => {
            RefusalCode::Invalid
        }
        RepositoryError::Io { .. } | RepositoryError::Parse { .. } => RefusalCode::Unavailable,
    };
    Refused::new(code, message)
}

#[cfg(test)]
mod tests {
    use super::{Action, AnswerOutcome, question, question_answer};

    #[test]
    fn an_owner_confirmation_or_review_is_not_a_protocol_approval() {
        let review = question::review::Verdict {
            decision: question::review::Decision::Accept,
            next: None,
            comments: Vec::new(),
        };
        for action in [Action::Accept, Action::Review(review)] {
            let answer = question_answer(question::State::Answered, Some(&action))
                .expect("non-answer signal");
            assert_eq!(answer.outcome, AnswerOutcome::Unanswered);
            assert!(!answer.covers_pin());
        }
    }
}
