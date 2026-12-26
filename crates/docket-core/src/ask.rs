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
    File {
        release: bool,
    },
}

/// How a filing ended.
#[derive(Debug)]
pub enum Outcome<T> {
    Filed(T),
    Reused(T),
    /// The ticket waits on this pull request; nothing was filed.
    Pull(String),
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
) -> Decision {
    if let Some(url) = waits_on.filter(|w| is_pull_url(w)) {
        return Decision::Pull(url.to_owned());
    }
    let release = waits_on == Some("owner");
    let hold_step = format!("-s-hold-{ticket}-");
    let open_steps = steps.iter().filter(|s| {
        s.ticket.as_deref() == Some(ticket)
            && s.state == StepState::Open
            && !s.id.contains(&hold_step)
    });
    let open_questions = questions.iter().filter(|q| {
        q.header.ticket.as_deref() == Some(ticket) && q.header.status == QuestionState::Open
    });
    for step in open_steps {
        if let Wanted::Step { instruction } = wanted
            && same(instruction, &step.instruction)
        {
            return Decision::Reuse {
                existing: Existing::Step(step.id.clone()),
                release,
            };
        }
    }
    for q in open_questions {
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
