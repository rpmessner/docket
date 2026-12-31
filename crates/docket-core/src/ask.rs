//! One open ask per ticket: filing the same ask again reuses the open record.
//!
//! The rule is the one dispatch's `ask.py` keeps. Callers run it under the
//! checkout write lock, so two sessions filing at once make one record.

use crate::{
    question::{Kind, Question, State as QuestionState},
    steps::{OwnerStep, State as StepState},
};

/// The ask being filed.
pub(crate) enum Wanted<'a> {
    Step {
        instruction: &'a str,
    },
    Question {
        kind: Kind,
        title: &'a str,
        ask: &'a str,
    },
}

/// An open record that already covers the ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Existing {
    Step(String),
    Question(String),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Reuse {
        existing: Existing,
        release: bool,
    },
    /// The ticket waits on an open pull request, which is the ask.
    Pull(String),
    /// `--one-ask`: a different ask is already open on the ticket.
    Conflict {
        kind: &'static str,
        id: String,
    },
    /// `--one-ask`: the pull request read failed, so the ticket cannot be judged.
    Refused(String),
    File {
        release: bool,
    },
}

/// The ticket an ask is filed on and how many open asks it may carry.
#[derive(Debug, Clone, Copy)]
pub struct Reuse<'a> {
    pub ticket: &'a str,
    pub scope: Scope<'a>,
}

impl std::fmt::Debug for Scope<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Many => "Many",
            Self::One(_) => "One",
        })
    }
}

/// How many open asks a ticket may carry.
#[derive(Clone, Copy)]
pub enum Scope<'a> {
    /// A different ask files a new record.
    Many,
    /// One ask per ticket, as dispatch's `ask.py` keeps. A different open ask
    /// is a conflict. With no open record and no hold, the lookup names the
    /// ticket's open pull request: `Ok(Some(url))` is the ask, `Ok(None)` means
    /// there is none or no forge to ask, `Err` that the read was skipped.
    One(&'a dyn Fn() -> Result<Option<String>, String>),
}

/// How a filing ended.
#[derive(Debug)]
pub enum Outcome<T> {
    Filed(T),
    Reused(T),
    /// The ticket waits on this pull request; nothing was filed.
    Pull(String),
    /// `--one-ask`: a different open ask on the ticket refused the filing.
    Conflict {
        kind: &'static str,
        id: String,
    },
    /// `--one-ask`: the filing was refused with this reason.
    Refused(String),
}

fn norm(text: &str) -> Option<&str> {
    let text = text.trim();
    (!text.is_empty()).then_some(text)
}

fn same(wanted: &str, record: &str) -> bool {
    norm(wanted).is_some_and(|w| norm(record) == Some(w))
}

fn is_pull_url(waits_on: &str) -> bool {
    crate::forge::pull_identity(waits_on).is_some()
}

/// Decide from the ticket's hold and every record. An owner hold's own step is
/// not an ask: a new ask replaces the hold.
pub(crate) fn decide(
    ticket: &str,
    waits_on: Option<&str>,
    steps: &[OwnerStep],
    questions: &[Question],
    wanted: &Wanted<'_>,
    scope: Scope<'_>,
) -> Decision {
    if let Some(url) = waits_on.filter(|w| is_pull_url(w)) {
        return Decision::Pull(url.to_owned());
    }
    let release = waits_on == Some("owner");
    let hold_step = format!("-s-hold-{ticket}-");
    let open_steps: Vec<&OwnerStep> = steps
        .iter()
        .filter(|s| {
            s.ticket.as_deref() == Some(ticket)
                && s.state == StepState::Open
                && !(release && s.id.contains(&hold_step))
        })
        .collect();
    let open_questions: Vec<&Question> = questions
        .iter()
        .filter(|q| {
            q.header.ticket.as_deref() == Some(ticket) && q.header.status == QuestionState::Open
        })
        .collect();
    for step in &open_steps {
        if let Wanted::Step { instruction } = wanted
            && same(instruction, &step.instruction)
        {
            return Decision::Reuse {
                existing: Existing::Step(step.id.clone()),
                release,
            };
        }
    }
    for q in &open_questions {
        if let Wanted::Question { kind, title, ask } = wanted
            && q.header.kind == *kind
            && same(title, &q.header.title)
            && same(ask, &q.ask)
        {
            return Decision::Reuse {
                existing: Existing::Question(q.header.id.clone()),
                release,
            };
        }
    }
    let Scope::One(open_pull) = scope else {
        return Decision::File { release };
    };
    if let Some(step) = open_steps.first() {
        return Decision::Conflict {
            kind: "step",
            id: step.id.clone(),
        };
    }
    if let Some(q) = open_questions.first() {
        return Decision::Conflict {
            kind: "question",
            id: q.header.id.clone(),
        };
    }
    if waits_on.is_none() {
        match open_pull() {
            Ok(Some(url)) => return Decision::Pull(url),
            Ok(None) => {}
            Err(reason) => return Decision::Refused(reason),
        }
    }
    Decision::File { release }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(id: &str, ticket: &str, instruction: &str, state: StepState) -> OwnerStep {
        OwnerStep {
            id: id.into(),
            repo: "t".into(),
            ticket: Some(ticket.into()),
            instruction: instruction.into(),
            then: "go".into(),
            copy: None,
            evidence: vec![],
            details: None,
            result: None,
            asked_by: "t1".into(),
            created: "2026-12-26T00:00:00Z".into(),
            state,
            reason: None,
            resolved: None,
            remote_id: None,
        }
    }

    fn wanted(instruction: &str) -> Wanted<'_> {
        Wanted::Step { instruction }
    }

    fn decide(
        ticket: &str,
        waits_on: Option<&str>,
        steps: &[OwnerStep],
        questions: &[Question],
        wanted: &Wanted<'_>,
    ) -> Decision {
        super::decide(ticket, waits_on, steps, questions, wanted, Scope::Many)
    }

    fn decide_one(
        waits_on: Option<&str>,
        steps: &[OwnerStep],
        lookup: &dyn Fn() -> Result<Option<String>, String>,
    ) -> Decision {
        super::decide(
            "t-1",
            waits_on,
            steps,
            &[],
            &wanted("Unplug it"),
            Scope::One(lookup),
        )
    }

    #[test]
    fn one_ask_refuses_a_different_open_step_and_still_reuses_the_same() {
        let steps = [step("t-s-1", "t-1", "Plug it in", StepState::Open)];
        let never = || -> Result<Option<String>, String> { panic!("no lookup with an open ask") };
        assert_eq!(
            decide_one(None, &steps, &never),
            Decision::Conflict {
                kind: "step",
                id: "t-s-1".into()
            }
        );
        let same = super::decide(
            "t-1",
            None,
            &steps,
            &[],
            &wanted("Plug it in"),
            Scope::One(&never),
        );
        assert!(matches!(same, Decision::Reuse { .. }));
    }

    #[test]
    fn one_ask_treats_an_open_pull_request_as_the_ask() {
        let url = "https://github.com/o/r/pull/9";
        let found = || Ok(Some(url.to_owned()));
        assert_eq!(decide_one(None, &[], &found), Decision::Pull(url.into()));
    }

    #[test]
    fn one_ask_files_when_no_pull_request_is_open() {
        let none = || Ok(None);
        assert_eq!(
            decide_one(None, &[], &none),
            Decision::File { release: false }
        );
    }

    #[test]
    fn one_ask_is_refused_when_the_pull_request_read_was_skipped() {
        let skipped = || Err("Pull request read skipped.".to_owned());
        assert_eq!(
            decide_one(None, &[], &skipped),
            Decision::Refused("Pull request read skipped.".into())
        );
    }

    #[test]
    fn one_ask_skips_the_pull_request_read_under_a_hold() {
        let never =
            || -> Result<Option<String>, String> { panic!("a hold accounts for the ticket") };
        assert_eq!(
            decide_one(Some("owner"), &[], &never),
            Decision::File { release: true }
        );
    }

    #[test]
    fn same_instruction_ignoring_outer_whitespace_reuses_the_open_step() {
        let steps = [step("t-s-1", "t-1", "  Plug it in\n", StepState::Open)];
        let got = decide("t-1", None, &steps, &[], &wanted("Plug it in"));
        assert_eq!(
            got,
            Decision::Reuse {
                existing: Existing::Step("t-s-1".into()),
                release: false
            }
        );
    }

    #[test]
    fn blank_instruction_never_matches() {
        let steps = [step("t-s-1", "t-1", "  ", StepState::Open)];
        let got = decide("t-1", None, &steps, &[], &wanted(" "));
        assert_eq!(got, Decision::File { release: false });
    }

    #[test]
    fn closed_steps_and_other_tickets_do_not_count() {
        let steps = [
            step("t-s-1", "t-1", "Plug it in", StepState::Done),
            step("t-s-2", "t-2", "Plug it in", StepState::Open),
        ];
        let got = decide("t-1", None, &steps, &[], &wanted("Plug it in"));
        assert_eq!(got, Decision::File { release: false });
    }

    #[test]
    fn a_different_open_ask_files_a_new_one() {
        let steps = [step("t-s-1", "t-1", "Plug it in", StepState::Open)];
        let got = decide("t-1", None, &steps, &[], &wanted("Unplug it"));
        assert_eq!(got, Decision::File { release: false });
    }

    #[test]
    fn an_owner_hold_is_replaced_not_a_conflict() {
        let steps = [step("t-s-hold-t-1-5", "t-1", "Wait", StepState::Open)];
        let got = decide("t-1", Some("owner"), &steps, &[], &wanted("Plug it in"));
        assert_eq!(got, Decision::File { release: true });
    }

    #[test]
    fn a_pull_request_hold_is_the_ask() {
        let url = "https://github.com/o/r/pull/3";
        let got = decide("t-1", Some(url), &[], &[], &wanted("x"));
        assert_eq!(got, Decision::Pull(url.into()));
    }
}
