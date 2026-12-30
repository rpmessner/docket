//! Existing ticket, question, approval and slot operations used by the wire.
use super::ledger::{Filed, Ledger, Refused, Run};
use docket_core::{
    Repository, RepositoryError, Status,
    ask::{Outcome, Scope},
    capacity::{BuildSettings, Limits},
    column::{Actor, Event as ColumnEvent, Run as ColumnRun},
    coordinator::Config,
    pull::sent_back,
    question::{
        self, Action, DesignOptions, Draft, Kind, Questions,
        delivery::{self, ForemanOfferProblem},
    },
    slots::reading::Live,
    status::{Event, today},
};
use docket_wire::connect::{AnswerOutcome, FinishOutcome, Question, RefusalCode, Request};
use jiff::Timestamp;
use std::{io, path::PathBuf, process::Command, time::Duration};

pub(super) fn schedule(ledger: &mut Ledger) -> io::Result<Vec<docket_wire::connect::FromDocket>> {
    let config = Config::read()?;
    let limits = Limits::read(&docket_platform::window_config()?)?;
    if limits.global.is_none() {
        return Ok(Vec::new());
    }
    let Some(repo) = config.repos.iter().find_map(|root| {
        let Ok(repo) = Repository::load(&docket_platform::expand_home(root.clone())) else {
            return None;
        };
        repo.prefix()?;
        Some(repo)
    }) else {
        return Ok(Vec::new());
    };
    let machine = crate::slots::Machine::load(&repo, &config)?;
    let settings = BuildSettings::new(&limits, &config, machine.caps(&repo));
    let mut diagnostics = Vec::new();
    machine.offer_to_foreman(&repo, &config, &settings, &mut |project, grant| {
        ledger.offer(project, grant, &mut diagnostics)
    })?;
    Ok(diagnostics)
}

pub(super) fn checkout(repo: &Repository, grant: &Live) -> io::Result<(PathBuf, String)> {
    let branches = Repository::branches(&repo.root).map_err(io::Error::other)?;
    let checkout = branches.code_repo.unwrap_or_else(|| repo.root.clone());
    if let Some(admission) = &grant.admission {
        return Ok((checkout, admission.tip.clone()));
    }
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
    let config = Config::read()
        .map_err(|error| Refused::new(RefusalCode::Unavailable, error.to_string()))?;
    let repo = Repository::load(&run.root).map_err(repo_refusal)?;
    if repo.board_active() {
        let mut card = crate::board_events::Card::load(&run.root, &run.ticket)
            .map_err(board_refusal)?
            .filter(|card| card.last().column() == docket_core::column::Column::Ready)
            .ok_or_else(|| {
                Refused::new(
                    RefusalCode::OutOfDate,
                    "The offered card is no longer Ready.",
                )
            })?;
        return card
            .pickup(Actor::Foreman, Timestamp::now())
            .map_err(board_refusal);
    }
    edit(run, |repo, ticket| {
        claimable(&config, repo, &run.ticket)?;
        match ticket.status() {
            Status::Open => {
                let by_settings = repo.record_started_alone(&run.ticket)?;
                ticket.transition(Event::Start, &today());
                if by_settings {
                    ticket.add_note("docket", "Started by settings, not by the owner's Go");
                }
            }
            Status::InProgress => {}
            Status::Closed | Status::Deferred => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "The offered ticket is no longer open.",
                ));
            }
        }
        Ok(())
    })
    .map_err(|mut refusal| {
        if refusal.code == RefusalCode::Invalid {
            refusal.code = RefusalCode::OutOfDate;
        }
        refusal
    })?;
    if let Some(mut card) =
        crate::board_events::Card::load(&run.root, &run.ticket).map_err(board_refusal)?
    {
        card.pickup(Actor::Foreman, Timestamp::now())
            .map_err(board_refusal)?;
    }
    Ok(())
}

fn claimable(config: &Config, repo: &Repository, ticket: &str) -> io::Result<()> {
    let live = std::collections::BTreeSet::new();
    let refused = |reason| io::Error::new(io::ErrorKind::InvalidInput, reason);
    if repo.board_active() || repo.go_source(ticket).is_none() {
        return Err(refused("Go no longer covers the offered ticket."));
    }
    if config.is_parked(&repo.root)
        || repo.unreadable_hold(ticket)
        || repo.observed_holds(&config.repos).contains_key(ticket)
        || !repo
            .ready_go_with_live(None, None, Some(&live))
            .iter()
            .any(|ready| ready.id == ticket)
    {
        return Err(refused("The offered ticket is no longer startable."));
    }
    Ok(())
}

pub(super) fn notify_offer(run: &Run, problem: ForemanOfferProblem) {
    let Ok(config) = Config::read() else { return };
    let snapshot = docket_core::herdr::coordinator_snapshot();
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
    let card = repo.get(&run.ticket)?.column_move()?;
    let target = card.wait_target()?.strip_prefix("instruction:")?;
    let ticket = repo.get(&run.ticket)?;
    let Ok(items) = docket_core::instruction::read(&ticket.id, &ticket.body) else {
        return None;
    };
    docket_core::instruction::binding_stops(&items)
        .iter()
        .any(|item| item.id == target)
        .then(|| card.public_reason().map(str::to_owned))
        .flatten()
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
    let lookup = || crate::stalled::open_review_at(&run.root, &run.ticket);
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

pub(super) fn answer(run: &Run, filed: &Filed, refresh: bool) -> Option<Answer> {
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
                Ok(None) if refresh => {}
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
        if !post_merge_ready(run, pull, pin, after_merge)? {
            return Ok(());
        }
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

fn post_merge_ready(
    run: &Run,
    pull: &str,
    pin: &str,
    after_merge: &[String],
) -> Result<bool, Refused> {
    let repo = Repository::load(&run.root).map_err(repo_refusal)?;
    let ticket = repo
        .get(&run.ticket)
        .ok_or_else(|| Refused::new(RefusalCode::OutOfDate, "The run's ticket is gone."))?;
    if ticket.status() == Status::Closed {
        return Ok(true);
    }
    let required = docket_core::pull::receipt::post_merge_commands(&repo, ticket, || {
        let Ok(facts) = crate::pull::merged_facts(pull, pin) else {
            return None;
        };
        Some(facts)
    });
    if after_merge.is_empty() && !required.as_ref().is_ok_and(Vec::is_empty) {
        // Finish the run and free its slot, not the ticket. Close-out stays in Review.
        crate::board_events::observe_pull(
            &run.root,
            &run.ticket,
            pull,
            crate::board_events::PullEvent::Merged,
            Timestamp::now(),
        )
        .map_err(board_refusal)?;
        return Ok(false);
    }
    let required =
        required.map_err(|error| Refused::new(RefusalCode::Unavailable, error.to_string()))?;
    let missing: std::collections::BTreeSet<_> = required
        .iter()
        .map(|cmd| cmd.trim())
        .filter(|required| {
            !after_merge
                .iter()
                .any(|reported| reported.trim() == *required)
        })
        .collect();
    if missing.is_empty() {
        Ok(true)
    } else {
        Err(Refused::new(
            RefusalCode::NotAllowed,
            format!("Required after-merge commands not reported: {missing:?}."),
        ))
    }
}

fn edit(
    run: &Run,
    apply: impl FnOnce(&Repository, &mut docket_core::Ticket) -> io::Result<()>,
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
