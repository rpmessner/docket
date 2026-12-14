//! A projection of a single observation, not a stored status or a pickup rule.
use crate::{
    Decision, Repository, Status, Ticket, TicketType, pickup::Hold, question::Question, steps,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Accounted {
    Building { terminal: String },
    Asked { id: String },
    Held { reason: String },
    InReview { pull: u64 },
    WaitingForSlot { why: crate::capacity::SlotWait },
    BlockedBy { ticket: String, reason: String },
    Stalled { root: String, why: String },
}

#[derive(Debug, Default)]
pub struct Evidence<'a> {
    pub terminals: BTreeMap<String, String>,
    pub capacity: Option<crate::capacity::Capacity>,
    pub questions: &'a [Question],
    pub steps: &'a [steps::OwnerStep],
    pub holds: Option<&'a BTreeMap<String, Hold>>,
    pub pulls: BTreeMap<String, u64>,
}

// Match dispatch's stale_holds grace period for coordinator re-scoping.
const RESCOPE_GRACE: jiff::SignedDuration = jiff::SignedDuration::from_hours(1);

impl Evidence<'_> {
    fn direct(&self, id: &str, now: jiff::Timestamp) -> Option<Accounted> {
        if let Some(terminal) = self.terminals.get(id) {
            return Some(Accounted::Building {
                terminal: terminal.clone(),
            });
        }
        if let Some(question) = crate::pickup::open_question(self.questions, id) {
            return Some(Accounted::Asked {
                id: question.header.id.clone(),
            });
        }
        if let Some(step) = self
            .steps
            .iter()
            .find(|s| s.ticket.as_deref() == Some(id) && s.state == steps::State::Open)
        {
            return Some(Accounted::Asked {
                id: step.id.clone(),
            });
        }
        if let Some(hold) = self.holds.and_then(|holds| holds.get(id)) {
            if hold.waits_on == "rescope"
                && let Ok(at) = hold.at.parse::<jiff::Timestamp>()
                && now.duration_since(at) > RESCOPE_GRACE
            {
                return Some(Accounted::Stalled {
                    root: id.into(),
                    why: format!("held over an hour without a wait target: {}", hold.reason),
                });
            }
            return Some(Accounted::Held {
                reason: hold.reason.clone(),
            });
        }
        None
    }
}

fn waiting(repo: &Repository, ticket: &Ticket, known: &BTreeMap<String, Accounted>) -> Accounted {
    use Accounted::{Asked, BlockedBy, Building, Held, InReview, Stalled};
    let mut first = None;
    for id in &ticket.blocked_by {
        if repo.blocker_closed(ticket, id) {
            continue;
        }
        let stalled = |why| Stalled {
            root: id.clone(),
            why,
        };
        let reason = match known.get(id) {
            Some(Stalled { root, .. }) => {
                return Stalled {
                    root: root.clone(),
                    why: format!("blocked by {id}, which is stalled"),
                };
            }
            Some(Building { terminal }) => format!("building in {terminal}"),
            Some(Asked { id }) => format!("waiting for {id}"),
            Some(Held { reason }) => format!("held: {reason}"),
            Some(InReview { pull }) => format!("pull request #{pull}"),
            Some(Accounted::WaitingForSlot { .. }) => "waiting for a slot".into(),
            Some(BlockedBy { ticket, .. }) => format!("blocked by {ticket}"),
            None => match repo.get(id).map(Ticket::decision) {
                Some(Decision::Backlog { .. }) => "in Backlog".into(),
                Some(Decision::Undecided) => {
                    return stalled(format!("blocked by {id}, which has no Go"));
                }
                Some(Decision::Go(_)) => return stalled(format!("dependency cycle through {id}")),
                None if ticket.foreign_blockers.get(id).and_then(|edge| edge.status)
                    == Some(Status::Deferred) =>
                {
                    "in Backlog".into()
                }
                None => {
                    return stalled(format!(
                        "blocked by {}, whose progress is unknown",
                        ticket.blocker_label(id)
                    ));
                }
            },
        };
        first.get_or_insert_with(|| BlockedBy {
            ticket: id.clone(),
            reason,
        });
    }
    first.unwrap_or_else(|| Stalled {
        root: ticket.id.clone(),
        why: "no build, open question, owner step, hold or pull request".into(),
    })
}

/// Resolve each blocker once, before its dependants. Direct evidence wins over
/// dependencies. A single unaccounted open blocker is enough to stall the row.
#[must_use]
pub fn account(repo: &Repository, evidence: &Evidence<'_>) -> BTreeMap<String, Accounted> {
    account_at(repo, evidence, jiff::Timestamp::now())
}

/// Use a single observation time for all tickets and their blockers.
#[must_use]
pub fn account_at(
    repo: &Repository,
    evidence: &Evidence<'_>,
    now: jiff::Timestamp,
) -> BTreeMap<String, Accounted> {
    // Capacity does not read pulls. Keep its queue order, then let review
    // evidence win for the ticket itself without reallocating its slot.
    let waits = evidence.capacity.as_ref().map(|capacity| {
        capacity.slot_waits(repo, |ticket| evidence.direct(&ticket.id, now).is_none())
    });
    let mut known = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    let mut stack: Vec<_> = repo.approved_work().map(|t| (t, false)).collect();
    while let Some((ticket, returning)) = stack.pop() {
        let id = &ticket.id;
        if known.contains_key(id)
            || ticket.status() == Status::Closed
            || !matches!(ticket.decision(), Decision::Go(_))
        {
            continue;
        }
        if returning {
            known.insert(id.clone(), waiting(repo, ticket, &known));
        } else if let Some(value) = evidence.direct(id, now) {
            known.insert(id.clone(), value);
        } else if let Some(&pull) = evidence.pulls.get(id) {
            known.insert(id.clone(), Accounted::InReview { pull });
        } else if let Some(&why) = waits.as_ref().and_then(|map| map.get(id)) {
            known.insert(id.clone(), Accounted::WaitingForSlot { why });
        } else if visiting.insert(id) {
            stack.push((ticket, true));
            stack.extend(
                ticket
                    .blocked_by
                    .iter()
                    .filter_map(|b| repo.get(b))
                    .map(|b| (b, false)),
            );
        }
    }
    known.retain(|id, _| {
        repo.get(id)
            .is_some_and(|t| t.ticket_type != TicketType::Epic)
    });
    known
}
