//! Owner review of research results (docket-u0h). A research ticket is
//! "waiting for review" while it has an open review question; the ticket
//! status itself never changes.
use super::{Kind, Question, State};

/// The open review question that holds `ticket` waiting, if any.
#[must_use]
pub fn waiting_review<'a>(
    questions: impl IntoIterator<Item = &'a Question>,
    ticket: &str,
) -> Option<&'a Question> {
    questions.into_iter().find(|q| {
        q.header.kind == Kind::Review
            && q.header.ticket.as_deref() == Some(ticket)
            && matches!(
                q.header.status,
                State::Open | State::SetAside | State::NeedsEvidence
            )
    })
}

/// Refusal text for follow-up work drawn from a ticket waiting for review.
#[must_use]
pub fn refusal(ticket: &str) -> String {
    format!(
        "nothing saved. {ticket} has results waiting for the owner's review.\nFollow-up work drawn from a research ticket waits until the owner accepts its\nresults in the window (Results to review). Check with: docket show {ticket}"
    )
}

#[cfg(test)]
mod tests {
    use super::waiting_review;
    use crate::question::{Header, Question};
    use crate::question::{Kind, State};

    fn review(ticket: &str, status: State) -> Question {
        Question {
            header: Header {
                id: "demo-q-0123456789abcdef".into(),
                ticket: Some(ticket.into()),
                pull: None,
                title: "Review".into(),
                kind: Kind::Review,
                options: vec![],
                design_options: None,
                supersedes: None,
                recommendation: None,
                asked_by: None,
                status,
                created: "2026-12-18".into(),
                answered: None,
                answer: None,
            },
            ask: "Read the note".into(),
            evidence: vec![],
            history: vec![],
        }
    }

    #[test]
    fn open_review_holds_its_ticket_and_only_that_ticket() {
        let open = review("demo-1", State::Open);
        let answered = review("demo-2", State::Answered);
        let all = [open.clone(), answered];
        assert_eq!(waiting_review(&all, "demo-1"), Some(&open));
        assert_eq!(waiting_review(&all, "demo-2"), None);
        assert_eq!(waiting_review(&all, "demo-3"), None);
    }

    #[test]
    fn only_review_kind_counts() {
        let mut confirm = review("demo-1", State::Open);
        confirm.header.kind = Kind::Confirm;
        assert_eq!(waiting_review(&[confirm], "demo-1"), None);
    }
}
