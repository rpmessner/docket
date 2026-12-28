//! Existing ticket, question, approval and slot operations used by the wire.
use super::ledger::{Filed, Ledger, Refused, Run};
use docket_core::{
    Repository, RepositoryError, Status,
    ask::{Outcome, Scope},
    capacity::{BuildSettings, Limits},
    coordinator::Config,
    pickup::HoldKind,
    question::{self, Action, DesignOptions, Draft, Kind, Questions},
    slots::reading::Live,
    status::{Event, today},
};
use docket_wire::connect::{AnswerOutcome, FinishOutcome, Question, RefusalCode, Request};
use std::{io, path::PathBuf, process::Command, time::Duration};

pub(super) fn schedule(ledger: &mut Ledger) -> io::Result<()> {
    let config = Config::read()?;
    let limits = Limits::read(&docket_platform::window_config()?)?;
    if limits.global.is_none() {
        return Ok(());
    }
    let Some(repo) = config.repos.iter().find_map(|root| {
        let Ok(repo) = Repository::load(&docket_platform::expand_home(root.clone())) else {
            return None;
        };
        repo.prefix()?;
        Some(repo)
    }) else {
        return Ok(());
    };
    let machine = crate::slots::Machine::load(&repo, &config)?;
    let settings = BuildSettings::new(&limits, &config, machine.caps(&repo));
    machine.offer_to_foreman(&repo, &config, &settings, &mut |project, grant| {
        ledger.offer(project, grant)
    })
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
    edit(run, |repo, ticket| {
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
}

pub(super) fn stop_reason(run: &Run) -> Option<String> {
    let Ok(repo) = Repository::load(&run.root) else {
        return None;
    };
    let holds = repo.observed_holds(&[]);
    let hold = holds.get(&run.ticket)?;
    (hold.kind() == Some(HoldKind::Instruction)).then(|| hold.reason.clone())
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
            let live = crate::pull::for_run(&run.root, &run.project, &run.ticket, &merge.pull)
                .map_err(pull_refusal)?;
            if live.merged {
                return Err(Refused::new(
                    RefusalCode::OutOfDate,
                    "This pull request has already merged.",
                ));
            }
            let answer = merge_answer(&live, &merge.commit);
            let approved = answer
                .as_ref()
                .is_some_and(|answer| answer.outcome == AnswerOutcome::Approved);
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

pub(super) struct Answer {
    pub(super) outcome: AnswerOutcome,
    pub(super) text: Option<String>,
    pub(super) option: Option<String>,
    pub(super) commit: Option<String>,
}

pub(super) fn answer(run: &Run, filed: &Filed) -> Option<Answer> {
    let mut answer = Answer {
        outcome: AnswerOutcome::Answered,
        text: None,
        option: None,
        commit: None,
    };
    match filed {
        Filed::Question(id) => {
            let Ok(q) = Questions::open(&run.root).and_then(|store| store.show(id)) else {
                return None;
            };
            if q.header.ticket.as_deref() != Some(run.ticket.as_str()) {
                return None;
            }
            if q.header.status == question::State::Withdrawn {
                answer.outcome = AnswerOutcome::Withdrawn;
            } else {
                if q.header.status != question::State::Answered {
                    return None;
                }
                // The store validates owner-only transitions on replay, including
                // text and choice records without an explicit role field.
                match q.header.answer.as_ref()? {
                    Action::Write(text) => answer.text = Some(text.clone()),
                    Action::Pick(options) => {
                        let [option] = options.as_slice() else {
                            return None;
                        };
                        answer.option = Some(option.clone());
                    }
                    Action::Accept
                    | Action::SetAside
                    | Action::RequestEvidence
                    | Action::AddEvidence(_)
                    | Action::Reopen
                    | Action::Withdraw
                    | Action::Review(_) => return None,
                }
            }
        }
        Filed::Merge { pull, commit, .. } => {
            let Ok(live) = crate::pull::for_run(&run.root, &run.project, &run.ticket, pull) else {
                return None;
            };
            return merge_answer(&live, commit);
        }
    }
    Some(answer)
}

fn merge_answer(live: &crate::pull::RunVerdict, commit: &str) -> Option<Answer> {
    let outcome = if live.head != commit || live.closed {
        AnswerOutcome::OutOfDate
    } else if live.approved {
        AnswerOutcome::Approved
    } else {
        return None;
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
    asks: impl Iterator<Item = &'a Filed>,
) -> Result<(), Refused> {
    if summary.trim().is_empty() || commit.is_some_and(|pin| !full_commit(pin)) {
        return Err(Refused::new(
            RefusalCode::Invalid,
            "Finish needs a summary and any supplied commit must be full-length.",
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
                Filed::Question(_) | Filed::Merge { .. } => None,
            })
            .ok_or_else(|| {
                Refused::new(
                    RefusalCode::NotAllowed,
                    "Docket did not approve this head for this run.",
                )
            })?;
        let live = crate::pull::for_run(&run.root, &run.project, &run.ticket, pull)
            .map_err(pull_refusal)?;
        if !live.merged || live.head != pin {
            return Err(Refused::new(
                RefusalCode::OutOfDate,
                "The approved pull request has not merged at this head.",
            ));
        }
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
    })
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
