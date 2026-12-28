//! Read-only projection of the Blocked lane from shared ticket-state answers.
use super::{Answer, State};
use jiff::Timestamp;
use serde::Serialize;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct TicketRef<'a> {
    pub project: Option<&'a Path>,
    pub id: &'a str,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target<'a> {
    Ticket {
        ticket: TicketRef<'a>,
    },
    Cycle {
        anchor: TicketRef<'a>,
    },
    Date {
        project: Option<&'a Path>,
        at: Timestamp,
    },
    Planning {
        map: TicketRef<'a>,
    },
    Owner {
        ticket: TicketRef<'a>,
        reason: &'a str,
    },
    Question {
        ask: TicketRef<'a>,
    },
    Step {
        ask: TicketRef<'a>,
    },
    Pull {
        project: Option<&'a Path>,
        url: &'a str,
    },
    Other {
        project: Option<&'a Path>,
        reason: &'a str,
    },
}

#[derive(Debug)]
pub struct Ticket<'a> {
    pub key: TicketRef<'a>,
    pub title: &'a str,
    pub answer: Answer<'a>,
    pub blockers: Vec<Target<'a>>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    WaitingForYou,
    OtherWork,
    DatesAndMachines,
    OtherReasons,
}

#[derive(Debug, Serialize)]
pub struct Group<'a> {
    pub category: Category,
    pub backlog: bool,
    #[serde(flatten)]
    pub target: Target<'a>,
    pub label: String,
    pub state: Option<State>,
    pub holds_up: usize,
    pub tickets: Vec<TicketRef<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cycle_members: Vec<TicketRef<'a>>,
}

/// Resolve only in-scope Blocked tickets, using all supplied tickets to follow chains.
/// Supply one state answer per project-qualified ticket. Unreadable targets are not
/// assumed to be in Backlog or unapproved.
#[must_use]
pub fn resolve<'a>(
    tickets: &[Ticket<'a>],
    in_scope: impl Fn(TicketRef<'a>) -> bool,
    now: Timestamp,
) -> Vec<Group<'a>> {
    let by_key: Catalog<'_, '_> = tickets.iter().map(|row| (row.key, row)).collect();
    let cycles = Cycles::find(&by_key);
    let candidates: Vec<_> = by_key
        .values()
        .filter(|row| row.answer.state == Some(State::Blocked) && in_scope(row.key))
        .map(|row| (row.key, reachable(row, &by_key, &cycles)))
        .collect();
    let mut reach = BTreeMap::<_, usize>::new();
    for (_, targets) in &candidates {
        for &target in targets {
            let count = reach.entry(target).or_default();
            *count = count.saturating_add(1);
        }
    }
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for (ticket, targets) in candidates {
        let best = targets.into_iter().min_by(|a, b| {
            let owner = |target| category(target, &by_key) == Category::WaitingForYou;
            owner(*b)
                .cmp(&owner(*a))
                .then_with(|| reach.get(b).cmp(&reach.get(a)))
                .then_with(|| target_order(*a, *b))
        });
        if let Some(target) = best {
            groups.entry(target).or_default().push(ticket);
        }
    }
    let mut groups: Vec<_> = groups
        .into_iter()
        .map(|(target, tickets)| describe(target, tickets, &by_key, &cycles, now))
        .collect();
    groups.sort_by(|a, b| {
        a.category
            .cmp(&b.category)
            .then_with(|| b.holds_up.cmp(&a.holds_up))
            .then_with(|| target_order(a.target, b.target))
    });
    groups
}

fn describe<'a>(
    target: Target<'a>,
    mut tickets: Vec<TicketRef<'a>>,
    by_key: &Catalog<'a, '_>,
    cycles: &Cycles<'a>,
    now: Timestamp,
) -> Group<'a> {
    tickets.sort_by(|a, b| ticket_order(*a, *b));
    let mut group = Group {
        target,
        category: category(target, by_key),
        backlog: false,
        label: String::new(),
        state: None,
        holds_up: tickets.len(),
        tickets,
        cycle_members: Vec::new(),
    };
    group.label = match target {
        Target::Ticket { ticket } => {
            let cause = by_key.get(&ticket);
            let title = cause.map_or(ticket.id, |row| row.title);
            group.state = cause.and_then(|row| row.answer.state);
            group.backlog = cause.is_some() && group.state.is_none();
            if group.backlog {
                format!("In Backlog: {title}")
            } else if group.state == Some(State::NeedsApproval) {
                format!("Needs your approval: {title}")
            } else {
                title.to_owned()
            }
        }
        Target::Cycle { anchor } => {
            group.cycle_members = cycles.members.get(&anchor).cloned().unwrap_or_default();
            "Waiting for each other".into()
        }
        Target::Date { at, .. } => {
            let prefix = if at < now { "Was due" } else { "Due" };
            format!("{prefix} {}", at.strftime("%-d %B"))
        }
        Target::Planning { .. } => "Planning you're doing in chat".into(),
        Target::Owner { reason, .. } | Target::Other { reason, .. } => reason.to_owned(),
        Target::Question { ask } | Target::Step { ask } => ask.id.to_owned(),
        Target::Pull { .. } => "Review the pull request".into(),
    };
    group
}

fn category(target: Target<'_>, by_key: &Catalog<'_, '_>) -> Category {
    if let Target::Ticket { ticket } = target
        && by_key
            .get(&ticket)
            .is_some_and(|row| matches!(row.answer.state, None | Some(State::NeedsApproval)))
    {
        Category::WaitingForYou
    } else {
        match target {
            Target::Planning { .. }
            | Target::Owner { .. }
            | Target::Question { .. }
            | Target::Step { .. }
            | Target::Pull { .. } => Category::WaitingForYou,
            Target::Date { .. } => Category::DatesAndMachines,
            Target::Other { .. } => Category::OtherReasons,
            Target::Ticket { .. } | Target::Cycle { .. } => Category::OtherWork,
        }
    }
}

fn ticket_order(a: TicketRef<'_>, b: TicketRef<'_>) -> Ordering {
    crate::natural_cmp(a.id, b.id).then_with(|| a.project.cmp(&b.project))
}

fn target_order(a: Target<'_>, b: Target<'_>) -> Ordering {
    let anchor = |target| match target {
        Target::Ticket { ticket }
        | Target::Cycle { anchor: ticket }
        | Target::Planning { map: ticket }
        | Target::Owner { ticket, .. } => Some(ticket),
        Target::Question { ask } | Target::Step { ask } => Some(ask),
        Target::Date { .. } | Target::Pull { .. } | Target::Other { .. } => None,
    };
    match (anchor(a), anchor(b)) {
        (Some(a), Some(b)) => ticket_order(a, b),
        (a, b) => b.is_some().cmp(&a.is_some()),
    }
    .then_with(|| a.cmp(&b))
}

type Catalog<'a, 't> = BTreeMap<TicketRef<'a>, &'t Ticket<'a>>;
type Edges<'a> = BTreeMap<TicketRef<'a>, Vec<TicketRef<'a>>>;

#[derive(Default)]
struct Cycles<'a> {
    anchors: BTreeMap<TicketRef<'a>, TicketRef<'a>>,
    members: Edges<'a>,
}

impl<'a> Cycles<'a> {
    fn find(by_key: &Catalog<'a, '_>) -> Self {
        let (forward, reverse) = Self::edges(by_key);
        let mut seen = BTreeSet::new();
        let mut result = Self::default();
        for start in finish_order(&forward).into_iter().rev() {
            let mut pending = vec![start];
            let mut members = Vec::new();
            while let Some(next) = pending.pop() {
                if seen.insert(next) {
                    members.push(next);
                    pending.extend(reverse.get(&next).into_iter().flatten().copied());
                }
            }
            let self_wait = forward
                .get(&start)
                .is_some_and(|edges| edges.contains(&start));
            if members.len() > 1 || (members.len() == 1 && self_wait) {
                members.sort_by(|a, b| ticket_order(*a, *b));
                if let Some(&anchor) = members.first() {
                    result
                        .anchors
                        .extend(members.iter().map(|&member| (member, anchor)));
                    result.members.insert(anchor, members);
                }
            }
        }
        result
    }

    fn edges(by_key: &Catalog<'a, '_>) -> (Edges<'a>, Edges<'a>) {
        let mut forward = Edges::new();
        let mut reverse = Edges::new();
        for row in by_key
            .values()
            .filter(|row| row.answer.state == Some(State::Blocked))
        {
            let outgoing = forward.entry(row.key).or_default();
            for &target in &row.blockers {
                if let Target::Ticket { ticket } = target
                    && by_key
                        .get(&ticket)
                        .is_some_and(|row| row.answer.state == Some(State::Blocked))
                {
                    outgoing.push(ticket);
                    reverse.entry(ticket).or_default().push(row.key);
                }
            }
        }
        (forward, reverse)
    }
}

fn finish_order<'a>(forward: &Edges<'a>) -> Vec<TicketRef<'a>> {
    let mut seen = BTreeSet::new();
    let mut finished = Vec::new();
    for &start in forward.keys() {
        let mut pending = vec![(start, false)];
        while let Some((next, explored)) = pending.pop() {
            if explored {
                finished.push(next);
            } else if seen.insert(next) {
                pending.push((next, true));
                pending.extend(
                    forward
                        .get(&next)
                        .into_iter()
                        .flatten()
                        .map(|&key| (key, false)),
                );
            }
        }
    }
    finished
}

fn reachable<'a>(
    start: &Ticket<'a>,
    by_key: &Catalog<'a, '_>,
    cycles: &Cycles<'a>,
) -> BTreeSet<Target<'a>> {
    let mut reached = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut pending = vec![start];
    while let Some(row) = pending.pop() {
        if !seen.insert(row.key) {
            continue;
        }
        if let Some(&anchor) = cycles.anchors.get(&row.key) {
            reached.insert(Target::Cycle { anchor });
        }
        if row.blockers.is_empty() {
            reached.insert(Target::Other {
                project: row.key.project,
                reason: row.answer.reason.unwrap_or("No recorded reason"),
            });
        }
        for &target in &row.blockers {
            if let Target::Ticket { ticket } = target
                && let Some(next) = by_key
                    .get(&ticket)
                    .filter(|row| row.answer.state == Some(State::Blocked))
            {
                pending.push(next);
            } else {
                reached.insert(target);
            }
        }
    }
    reached
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(id: &str) -> TicketRef<'_> {
        TicketRef {
            project: Some(Path::new("/alpha")),
            id,
        }
    }

    fn edge(id: &str) -> Target<'_> {
        Target::Ticket { ticket: key(id) }
    }

    fn ticket<'a>(id: &'a str, state: State, blockers: Vec<Target<'a>>) -> Ticket<'a> {
        Ticket {
            key: key(id),
            title: id,
            answer: Answer {
                state: Some(state),
                reason: None,
                cause: None,
                started_at: None,
                round: None,
                conflict: false,
                deck: None,
            },
            blockers,
        }
    }

    #[test]
    fn a_ticket_with_no_readable_cause_still_counts() {
        let mut unreadable = ticket("alpha-2", State::Blocked, vec![]);
        unreadable.answer.reason = Some("Its hold can't be read");
        let tickets = [
            ticket("alpha-1", State::Blocked, vec![edge("alpha-2")]),
            unreadable,
        ];
        let groups = resolve(&tickets, |_| true, Timestamp::UNIX_EPOCH);
        assert_eq!(groups.len(), 1);
        let group = groups.first().unwrap();
        assert_eq!(group.category, Category::OtherReasons);
        assert_eq!(group.label, "Its hold can't be read");
        assert_eq!(group.tickets, [key("alpha-1"), key("alpha-2")]);
    }

    #[test]
    fn passed_dates_stay_blocked() {
        let at = "2026-12-27T12:00:00Z".parse().unwrap();
        let future = "2026-12-30T12:00:00Z".parse().unwrap();
        let date = |at| Target::Date {
            project: key("alpha-1").project,
            at,
        };
        let tickets = [
            ticket("alpha-1", State::Blocked, vec![date(at)]),
            ticket("alpha-2", State::Blocked, vec![date(future)]),
        ];
        let groups = resolve(&tickets, |_| true, "2026-12-28T12:00:00Z".parse().unwrap());
        let observed: Vec<_> = groups
            .into_iter()
            .map(|g| (g.category, g.label, g.tickets))
            .collect();
        assert_eq!(
            observed,
            [
                (
                    Category::DatesAndMachines,
                    "Was due 27 December".into(),
                    vec![key("alpha-1")]
                ),
                (
                    Category::DatesAndMachines,
                    "Due 30 December".into(),
                    vec![key("alpha-2")]
                ),
            ]
        );
    }

    #[test]
    fn overlapping_circles_form_one_cause() {
        let tickets = [
            ticket("alpha-1", State::Blocked, vec![edge("alpha-2")]),
            ticket(
                "alpha-2",
                State::Blocked,
                vec![edge("alpha-3"), edge("alpha-4")],
            ),
            ticket("alpha-3", State::Blocked, vec![edge("alpha-2")]),
            ticket("alpha-4", State::Blocked, vec![edge("alpha-2")]),
        ];
        let groups = resolve(&tickets, |_| true, Timestamp::UNIX_EPOCH);
        assert_eq!(groups.len(), 1);
        let group = groups.first().unwrap();
        assert_eq!(group.label, "Waiting for each other");
        assert_eq!(
            group.tickets,
            [
                key("alpha-1"),
                key("alpha-2"),
                key("alpha-3"),
                key("alpha-4")
            ]
        );
    }

    #[test]
    fn ranks_circle_and_outside_causes_together() {
        for (outside, extra_waiter, expected) in [
            (State::OnDeck, false, "Waiting for each other"),
            (State::OnDeck, true, "alpha-9"),
            (State::NeedsApproval, false, "Needs your approval: alpha-9"),
        ] {
            let mut tickets = vec![
                ticket(
                    "alpha-1",
                    State::Blocked,
                    vec![edge("alpha-2"), edge("alpha-9")],
                ),
                ticket("alpha-2", State::Blocked, vec![edge("alpha-1")]),
                ticket("alpha-9", outside, vec![]),
            ];
            if extra_waiter {
                tickets.push(ticket("alpha-3", State::Blocked, vec![edge("alpha-9")]));
            }
            let groups = resolve(&tickets, |_| true, Timestamp::UNIX_EPOCH);
            assert_eq!(groups.len(), 1);
            let group = groups.first().unwrap();
            assert_eq!(group.label, expected);
            assert_eq!(group.holds_up, if extra_waiter { 3 } else { 2 });
        }
    }

    #[test]
    fn puts_foreign_work_that_needs_the_owner_ahead_of_more_reachable_work() {
        let foreign = TicketRef {
            id: "beta-1",
            project: Some(Path::new("/beta")),
        };
        let backlog = TicketRef {
            id: "beta-2",
            ..foreign
        };
        let mut unapproved = ticket(foreign.id, State::NeedsApproval, vec![]);
        unapproved.key = foreign;
        let mut parked = ticket(backlog.id, State::OnDeck, vec![]);
        parked.key = backlog;
        parked.answer.state = None;
        let tickets = [
            ticket(
                "alpha-1",
                State::Blocked,
                vec![edge("alpha-4"), Target::Ticket { ticket: foreign }],
            ),
            ticket(
                "alpha-2",
                State::Blocked,
                vec![edge("alpha-4"), Target::Ticket { ticket: backlog }],
            ),
            ticket("alpha-3", State::Blocked, vec![edge("alpha-4")]),
            ticket("alpha-4", State::OnDeck, vec![]),
            unapproved,
            parked,
        ];
        let groups = resolve(
            &tickets,
            |key| key.project == Some(Path::new("/alpha")),
            Timestamp::UNIX_EPOCH,
        );
        let observed: Vec<_> = groups
            .into_iter()
            .map(|g| (g.target, g.state, g.label, g.tickets))
            .collect();
        assert_eq!(
            observed,
            [
                (
                    Target::Ticket { ticket: foreign },
                    Some(State::NeedsApproval),
                    "Needs your approval: beta-1".into(),
                    vec![key("alpha-1")]
                ),
                (
                    Target::Ticket { ticket: backlog },
                    None,
                    "In Backlog: beta-2".into(),
                    vec![key("alpha-2")]
                ),
                (
                    edge("alpha-4"),
                    Some(State::OnDeck),
                    "alpha-4".into(),
                    vec![key("alpha-3")]
                ),
            ]
        );
    }

    #[test]
    fn ranks_by_distinct_reach_then_natural_ticket_number() {
        let owner = Target::Owner {
            ticket: key("alpha-3"),
            reason: "Decide",
        };
        let tickets = [
            ticket(
                "alpha-1",
                State::Blocked,
                vec![edge("alpha-20"), edge("alpha-30"), edge("alpha-2")],
            ),
            ticket("alpha-2", State::Blocked, vec![edge("alpha-20")]),
            ticket("alpha-3", State::Blocked, vec![edge("alpha-30"), owner]),
            ticket(
                "alpha-4",
                State::Blocked,
                vec![edge("alpha-10"), edge("alpha-9")],
            ),
            ticket("alpha-5", State::Blocked, vec![edge("alpha-30")]),
            ticket("alpha-9", State::OnDeck, vec![]),
            ticket("alpha-10", State::OnDeck, vec![]),
            ticket("alpha-20", State::OnDeck, vec![]),
            ticket("alpha-30", State::OnDeck, vec![]),
        ];
        let groups = resolve(&tickets, |_| true, Timestamp::UNIX_EPOCH);
        let observed: Vec<_> = groups.into_iter().map(|g| (g.target, g.tickets)).collect();
        assert_eq!(
            observed,
            [
                (owner, vec![key("alpha-3")]),
                (edge("alpha-30"), vec![key("alpha-1"), key("alpha-5")]),
                (edge("alpha-9"), vec![key("alpha-4")]),
                (edge("alpha-20"), vec![key("alpha-2")]),
            ]
        );
    }

    #[test]
    fn counts_each_blocked_ticket_at_the_end_of_its_chain() {
        let tickets = [
            ticket("alpha-1", State::Blocked, vec![edge("alpha-2")]),
            ticket("alpha-2", State::Blocked, vec![edge("alpha-3")]),
            ticket("alpha-3", State::Stuck, vec![]),
        ];
        let groups = resolve(&tickets, |_| true, Timestamp::UNIX_EPOCH);
        let observed: Vec<_> = groups
            .into_iter()
            .map(|g| (g.target, g.state, g.holds_up, g.tickets))
            .collect();
        assert_eq!(
            observed,
            [(
                edge("alpha-3"),
                Some(State::Stuck),
                2,
                vec![key("alpha-1"), key("alpha-2")]
            )]
        );
    }
}
