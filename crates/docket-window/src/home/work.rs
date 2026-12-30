//! Summarize the same cards and resolved blockers already shown above the work table.
use super::{Card, Group, Lanes, TicketState};
use docket_core::{Repository, Status, Ticket, TicketType};
use std::{collections::BTreeMap, iter};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Activity {
    Moving,
    Held,
    Finished,
    Waiting,
}

pub(super) struct Epic<'a> {
    pub ticket: &'a Ticket,
    pub closed: usize,
    pub total: usize,
    pub activity: Activity,
    pub summary: String,
    pub blocker: Option<(&'a str, usize)>,
    pub own: Option<(&'a Card, Option<&'a str>)>,
    pub depth: usize,
}

pub(super) struct Project<'a> {
    pub epics: Vec<Epic<'a>>,
    pub standalone: Vec<(&'a Card, Option<&'a str>)>,
}

#[derive(Default)]
struct Work {
    has_open: bool,
    has_unparked: bool,
    moving: [usize; 3],
    blockers: BTreeMap<usize, usize>,
}

impl Work {
    fn observe(&mut self, card: Option<&Card>, blocker: Option<&usize>) {
        self.has_open = true;
        let Some(card) = card else { return };
        self.has_unparked = true;
        let slot = match card.state {
            TicketState::Building => self.moving.first_mut(),
            TicketState::FinishingUp => self.moving.get_mut(1),
            TicketState::Stuck => self.moving.last_mut(),
            TicketState::Done
            | TicketState::Blocked
            | TicketState::NeedsApproval
            | TicketState::OnDeck => None,
        };
        if let Some(n) = slot {
            *n = n.saturating_add(1);
        }
        if let Some(index) = blocker {
            let n = self.blockers.entry(*index).or_default();
            *n = n.saturating_add(1);
        }
    }

    fn row<'a>(
        self,
        repo: &Repository,
        ticket: &'a Ticket,
        groups: &'a [Group],
        own: Option<(&'a Card, Option<&'a str>)>,
    ) -> Option<Epic<'a>> {
        if self.has_open && !self.has_unparked {
            return None;
        }
        let (closed, total) = repo.epic_counts(&ticket.id).unwrap_or_default();
        let blocker = self
            .blockers
            .into_iter()
            .max_by_key(|&(index, n)| (n, std::cmp::Reverse(index)))
            .and_then(|(index, count)| {
                groups.get(index).map(|group| (blocker_title(group), count))
            });
        let (activity, summary) = if self.moving != [0; 3] {
            let summary = self
                .moving
                .into_iter()
                .zip(["building", "finishing", "stuck"])
                .filter(|(n, _)| *n != 0)
                .map(|(n, label)| format!("{n} {label}"))
                .collect::<Vec<_>>()
                .join(" · ");
            (Activity::Moving, summary)
        } else if blocker.is_some() {
            (Activity::Held, "Held".into())
        } else if total == 0 {
            (Activity::Waiting, "No tickets yet".into())
        } else if closed == total && repo.finished_epic(&ticket.id).is_some() {
            (Activity::Finished, "All done".into())
        } else {
            (Activity::Waiting, "Not started".into())
        };
        Some(Epic {
            ticket,
            closed,
            total,
            activity,
            summary,
            blocker,
            own,
            depth: 0,
        })
    }
}

fn blocker_title(group: &Group) -> &str {
    group
        .label
        .strip_prefix("Needs your approval: ")
        .unwrap_or(&group.label)
}

pub(super) fn parents<'a>(
    repo: &'a Repository,
    ticket: &'a Ticket,
) -> impl Iterator<Item = &'a Ticket> {
    iter::successors(
        ticket.parent.as_deref().and_then(|id| repo.get(id)),
        |row| repo.get(row.parent.as_deref()?),
    )
    .filter(|row| row.ticket_type == TicketType::Epic)
}

impl<'a> Project<'a> {
    pub(super) fn read(repo: &'a Repository, lanes: &'a Lanes) -> Self {
        let cards: BTreeMap<_, _> = lanes
            .cards
            .iter()
            .filter(|card| card.ticket.root.as_ref() == Some(&repo.root))
            .map(|card| (card.ticket.id.as_str(), card))
            .collect();
        let blockers: BTreeMap<_, _> = lanes
            .blocked
            .iter()
            .enumerate()
            .flat_map(|(index, group)| {
                group
                    .tickets
                    .iter()
                    .filter(|ticket| ticket.root.as_ref() == Some(&repo.root))
                    .map(move |ticket| (ticket.id.as_str(), index))
            })
            .collect();
        let mut work = BTreeMap::<&str, Work>::new();
        let mut epics = Vec::new();
        let mut standalone = Vec::new();
        for ticket in repo.list(None, None) {
            if ticket.status() == Status::Closed {
                continue;
            }
            if ticket.ticket_type == TicketType::Epic {
                if !ticket.is_backlogged() {
                    epics.push(ticket);
                }
                continue;
            }
            let card = cards.get(ticket.id.as_str()).copied();
            let blocker = blockers.get(ticket.id.as_str());
            let mut parents = parents(repo, ticket).peekable();
            if let Some(card) = card.filter(|_| parents.peek().is_none()) {
                standalone.push((
                    card,
                    blocker
                        .and_then(|&i| lanes.blocked.get(i))
                        .map(blocker_title),
                ));
            }
            for epic in parents {
                work.entry(&epic.id).or_default().observe(card, blocker);
            }
        }
        let mut rows: Vec<_> = epics
            .into_iter()
            .filter_map(|ticket| {
                let id = ticket.id.as_str();
                let own = cards
                    .get(id)
                    .filter(|card| card.state != TicketState::NeedsApproval)
                    .map(|&card| {
                        let reason = blockers.get(id).and_then(|&index| lanes.blocked.get(index));
                        (card, reason.map(|group| group.label.as_str()))
                    });
                work.remove(id)
                    .unwrap_or_default()
                    .row(repo, ticket, &lanes.blocked, own)
            })
            .collect();
        rows.sort_by_key(|row| (row.activity, row.total == 0, row.ticket.title.as_str()));
        let visible: std::collections::BTreeSet<_> =
            rows.iter().map(|row| row.ticket.id.as_str()).collect();
        let mut children = BTreeMap::<_, Vec<_>>::new();
        for row in rows {
            let parent = parents(repo, row.ticket).find(|p| visible.contains(p.id.as_str()));
            children
                .entry(parent.map(|p| p.id.as_str()))
                .or_default()
                .push(row);
        }
        let roots = children.remove(&None).unwrap_or_default();
        let mut pending: Vec<_> = roots.into_iter().rev().collect();
        let mut epics = Vec::new();
        while let Some(row) = pending.pop() {
            let depth = row.depth.saturating_add(1);
            if let Some(branch) = children.remove(&Some(row.ticket.id.as_str())) {
                pending.extend(
                    branch
                        .into_iter()
                        .rev()
                        .map(|child| Epic { depth, ..child }),
                );
            }
            epics.push(row);
        }
        Self { epics, standalone }
    }
}
