//! Display-only projection. Never change the dispatch queue or serialized account.
use super::{Accounted, Evidence};
use crate::{
    Ticket,
    question::{Kind, State, design_wait},
};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Target {
    Question(String),
    Options(String),
    Step(String),
    Pull(u64),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Row {
    Owner(Target),
    InHand(&'static str, Option<String>),
    Waiting(String, String),
    Stuck(String),
}

/// Map work keeps the idle display the window has always shown. Changing that is the owner's call.
fn display(account: Option<&Accounted>, id: &str) -> Option<Accounted> {
    match account {
        Some(Accounted::Map { .. }) => Some(Accounted::Stalled {
            root: id.into(),
            why: super::IDLE.into(),
        }),
        other => other.cloned(),
    }
}

impl Evidence<'_> {
    fn pending_pick(&self, id: &str) -> Option<&crate::question::Question> {
        self.questions.iter().find(|q| {
            q.header.kind == Kind::Design
                && !q.header.options.is_empty()
                && q.header.ticket.as_deref() == Some(id)
                && matches!(q.header.status, State::Open | State::SetAside)
                && !self
                    .questions
                    .iter()
                    .any(|r| r.header.supersedes.as_ref() == Some(&q.header.id))
        })
    }

    /// `live` includes running IDs even when there is no turn detail.
    #[must_use]
    pub fn ledger_row(
        &self,
        ticket: &Ticket,
        account: Option<&Accounted>,
        live: Option<&std::collections::BTreeSet<String>>,
        unreadable: bool,
    ) -> Row {
        let id = &ticket.id;
        let account = display(account, id);
        let design = if unreadable && ticket.labels.iter().any(|l| l == "design") {
            Some("unknown")
        } else {
            design_wait(ticket, self.questions).unwrap_or(Some("unknown"))
        };
        if let Some((_, why)) = account.as_ref().and_then(|s| s.problem_with_live(id, live)) {
            return Row::Stuck(match design {
                _ if matches!(account, Some(Accounted::GateStalled { .. })) => why,
                Some(_) if why == super::IDLE => "No mockup round is running.".into(),
                Some(_) => format!("No mockup round is running. {why}"),
                None => why,
            });
        }
        let building = live.is_some_and(|ids| ids.contains(id))
            || matches!(account, Some(Accounted::Building { .. }));
        if building {
            return Row::InHand(
                if design.is_some() {
                    "Mockups being prepared"
                } else {
                    "Building"
                },
                None,
            );
        }
        if design == Some("pending")
            && let Some(q) = self.pending_pick(id)
        {
            return Row::Owner(Target::Options(q.header.id.clone()));
        }
        if design.is_some()
            && !matches!(
                account,
                Some(Accounted::Held { .. } | Accounted::BlockedBy { .. } | Accounted::Paused)
            )
        {
            return Row::InHand(
                "Mockups not started",
                Some(
                    match design {
                        Some("incomplete") => "The coordinator needs to add evidence.",
                        Some("not_approved") => "The coordinator needs to revise the proposal.",
                        Some("unknown") => "Cannot read questions. Check the project warning.",
                        _ => "The coordinator needs to send mockups.",
                    }
                    .into(),
                ),
            );
        }
        match account.as_ref() {
            Some(Accounted::Asked { id: ask }) => {
                if self
                    .steps
                    .iter()
                    .any(|s| s.id == *ask && s.state == crate::steps::State::Open)
                {
                    return Row::Owner(Target::Step(ask.clone()));
                }
                if self.questions.iter().any(|q| {
                    q.header.id == *ask
                        && q.header.status == State::Open
                        && q.header.kind != Kind::Design
                }) {
                    return Row::Owner(Target::Question(ask.clone()));
                }
                Row::InHand(
                    "Held",
                    self.holds
                        .and_then(|h| h.get(id))
                        .map(|h| h.instruction().to_owned()),
                )
            }
            Some(Accounted::InReview { pull }) => Row::Owner(Target::Pull(*pull)),
            Some(Accounted::Held { reason, .. }) => Row::InHand(
                if design.is_some() {
                    "Mockups being prepared"
                } else {
                    "Held"
                },
                Some(reason.clone()),
            ),
            Some(Accounted::WaitingForSlot { .. }) => Row::InHand("Waiting for a slot", None),
            Some(Accounted::WaitingForUndo) => Row::InHand("Waiting for Undo", None),
            Some(Accounted::Paused) => Row::InHand("Paused", None),
            Some(Accounted::BlockedBy { ticket, reason, .. }) => {
                Row::Waiting(ticket.clone(), reason.clone())
            }
            Some(_) => Row::InHand("Building", None),
            None => Row::InHand("Epic", None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_work_keeps_the_idle_display_in_the_ledger() {
        let ticket = crate::parse(include_str!("../../tests/fixtures/complete.ticket")).unwrap();
        let state = Accounted::Map { map: None };
        assert_eq!(
            Evidence::default().ledger_row(&ticket, Some(&state), None, false),
            Row::Stuck(super::super::IDLE.into())
        );
        assert_eq!(serde_json::to_value(state).unwrap()["kind"], "map");
    }

    #[test]
    fn idle_design_is_stuck_without_rewriting_the_account() {
        let mut ticket =
            crate::parse(include_str!("../../tests/fixtures/complete.ticket")).unwrap();
        ticket.labels.push("design".into());
        let state = Accounted::Stalled {
            root: ticket.id.clone(),
            why: "Nothing is working on this".into(),
        };
        let evidence = Evidence::default();
        assert_eq!(
            evidence.ledger_row(&ticket, Some(&state), None, false),
            Row::Stuck("No mockup round is running.".into())
        );
        let live = std::collections::BTreeSet::from([ticket.id.clone()]);
        assert!(matches!(
            evidence.ledger_row(&ticket, Some(&state), Some(&live), false),
            Row::InHand("Mockups being prepared", _)
        ));
        assert_eq!(serde_json::to_value(state).unwrap()["kind"], "stalled");
        assert_eq!(design_wait(&ticket, &[]).unwrap(), Some("missing"));
    }
}
