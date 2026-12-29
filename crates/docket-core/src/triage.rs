//! The machine-wide Triage read model.
use crate::{
    Repository, Status, Ticket, TicketType,
    ticket_state::{
        Answer, Cause, Wait,
        blocked::{self, Group, Target, TicketRef},
    },
};
use jiff::Timestamp;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Debug)]
pub struct Card<'a> {
    pub repo: &'a Repository,
    pub ticket: &'a Ticket,
    pub project: String,
    pub answer: Answer<'a>,
}

type Edges<'a> = BTreeMap<TicketRef<'a>, Vec<TicketRef<'a>>>;

#[derive(Debug)]
pub struct Page<'a> {
    pub cards: BTreeMap<TicketRef<'a>, Card<'a>>,
    pub first: Vec<TicketRef<'a>>,
    pub in_turn: Vec<TicketRef<'a>>,
    pub paused: Vec<TicketRef<'a>>,
    children: Edges<'a>,
    waits: Edges<'a>,
    holds: Edges<'a>,
    pub first_reach: BTreeMap<TicketRef<'a>, BTreeSet<TicketRef<'a>>>,
    reasons: blocked::Reasons<'a>,
    first_pauses: BTreeMap<TicketRef<'a>, Vec<Group<'a>>>,
}

fn key<'a>(repo: &'a Repository, id: &'a str) -> TicketRef<'a> {
    TicketRef {
        project: Some(&repo.root),
        id,
    }
}

fn visible(card: &Card<'_>) -> bool {
    card.ticket.parent.is_none() || card.ticket.ticket_type == TicketType::Epic
}

type Prefixes<'a> = BTreeMap<&'a str, Option<&'a Path>>;

fn owning_project<'a>(prefixes: &Prefixes<'a>, id: &str) -> Option<&'a Path> {
    let (prefix, _) = id.split_once('-')?;
    prefixes.get(prefix).copied().flatten()
}

fn catalog<'a>(
    repos: &[&'a Repository],
    selected: Option<TicketRef<'a>>,
) -> Vec<(&'a Repository, &'a Ticket, String)> {
    let mut cards = Vec::new();
    for &repo in repos {
        let project = repo
            .root
            .file_name()
            .unwrap_or(repo.root.as_os_str())
            .to_string_lossy();
        let mut tickets = repo.list(None, None);
        tickets.retain(|ticket| {
            ticket.status() != Status::Closed || selected == Some(key(repo, &ticket.id))
        });
        tickets.sort_by(|a, b| crate::natural_cmp(&a.id, &b.id));
        cards.extend(
            tickets
                .into_iter()
                .map(|ticket| (repo, ticket, project.to_string())),
        );
    }
    cards
}

impl<'a> Page<'a> {
    /// Assemble the same page from the window's evidence or a headless peer read.
    #[must_use]
    pub fn read(
        repos: &[&'a Repository],
        selected: Option<TicketRef<'a>>,
        now: Timestamp,
        evidence: impl Fn(&'a Repository, &'a Ticket) -> (Answer<'a>, Option<Wait<'a>>, Vec<Target<'a>>),
    ) -> Self {
        let mut prefixes = Prefixes::new();
        for &repo in repos {
            if let Some(prefix) = repo.prefix() {
                prefixes
                    .entry(prefix)
                    .and_modify(|root| *root = None)
                    .or_insert(Some(repo.root.as_path()));
            }
        }
        let ordered = catalog(repos, selected);
        let mut page = Self {
            cards: BTreeMap::new(),
            first: Vec::new(),
            in_turn: Vec::new(),
            paused: Vec::new(),
            children: Edges::new(),
            waits: Edges::new(),
            holds: Edges::new(),
            first_reach: BTreeMap::new(),
            reasons: blocked::Reasons::default(),
            first_pauses: BTreeMap::new(),
        };
        let first = repos
            .first()
            .into_iter()
            .flat_map(|repo| repo.first_list().ids());
        page.first.extend(first.filter_map(|id| {
            let root = owning_project(&prefixes, id);
            ordered
                .iter()
                .find(|(repo, ticket, _)| {
                    ticket.id == *id
                        && Some(repo.root.as_path()) == root
                        && !ticket.is_backlogged()
                        && ticket.status() != Status::Closed
                })
                .map(|(repo, ticket, _)| key(repo, &ticket.id))
        }));
        let mut nodes = Vec::new();
        for (repo, ticket, project) in ordered {
            let target = key(repo, &ticket.id);
            let (answer, recorded_wait, blockers) = evidence(repo, ticket);
            let card = Card {
                repo,
                ticket,
                project,
                answer,
            };
            page.place_card(target, &card);
            let dependency = |id: &'a str| TicketRef {
                project: if card.repo.get(id).is_some() {
                    target.project
                } else if let Some(edge) = ticket.foreign_blockers.get(id) {
                    edge.repo.as_deref()
                } else {
                    owning_project(&prefixes, id)
                },
                id,
            };
            let mut waits: BTreeSet<_> = ticket
                .blocked_by
                .iter()
                .filter(|id| !card.repo.blocker_closed(ticket, id))
                .map(|id| dependency(id))
                .collect();
            for cause in card
                .answer
                .cause
                .into_iter()
                .chain(recorded_wait.map(|wait| wait.cause))
            {
                if let Cause::Ticket { id } = cause {
                    waits.insert(dependency(id));
                }
            }
            for &blocker in &blockers {
                if let Target::Ticket { ticket } = blocker {
                    waits.insert(ticket);
                }
            }
            page.waits.insert(target, waits.iter().copied().collect());
            for blocker in waits {
                page.holds.entry(blocker).or_default().push(target);
            }
            nodes.push(blocked::Ticket {
                key: target,
                title: &ticket.title,
                answer: card.answer,
                blockers,
            });
            page.cards.insert(target, card);
        }
        page.reasons = blocked::reasons(&nodes, |_| true, |target| page.paused_by(target), now);
        page.index_first_dependencies();
        page
    }

    fn place_card(&mut self, target: TicketRef<'a>, card: &Card<'a>) {
        if card.ticket.is_backlogged() || card.ticket.status() == Status::Closed {
            return;
        }
        let paused_by = card.repo.pause_for(target.id);
        if paused_by.is_some_and(|pause| pause.ticket == target.id) {
            self.paused.push(target);
        } else if visible(card) && paused_by.is_none() && self.order(target).is_none() {
            self.in_turn.push(target);
        }
        if let Some(parent) = card.ticket.parent.as_deref() {
            self.children
                .entry(key(card.repo, parent))
                .or_default()
                .push(target);
        }
    }

    fn index_first_dependencies(&mut self) {
        let mut affected = BTreeMap::<_, BTreeSet<_>>::new();
        for &first in &self.first {
            let edges = |target| {
                self.waits
                    .get(&target)
                    .into_iter()
                    .flatten()
                    .chain(self.children.get(&target).into_iter().flatten())
                    .copied()
            };
            let mut reached = walk(first, edges);
            reached.remove(&first);
            self.first_reach.insert(first, reached);
            // Shared Blocked reasons follow the dependency graph. First also
            // covers members of epics, so a pause there can stop a choice too.
            let stops = walk(first, |target| {
                let keep_going = self.paused_by(target).is_none();
                edges(target).filter(move |_| keep_going)
            });
            for paused in stops.into_iter().filter_map(|key| self.paused_by(key)) {
                affected.entry(paused).or_default().insert(first);
            }
        }
        for (paused, first) in affected {
            let mut affected = self.downstream(paused);
            affected.extend(first.iter().copied());
            for choice in first {
                self.first_pauses.entry(choice).or_default().push(Group {
                    category: blocked::Category::WaitingForYou,
                    backlog: false,
                    target: Target::Ticket { ticket: paused },
                    label: self
                        .cards
                        .get(&paused)
                        .map_or(paused.id, |card| card.ticket.title.as_str())
                        .to_owned(),
                    state: None,
                    holds_up: affected.len(),
                    tickets: affected.iter().copied().collect(),
                    cycle_members: Vec::new(),
                });
            }
        }
    }

    #[must_use]
    pub fn paused_by(&self, target: TicketRef<'a>) -> Option<TicketRef<'a>> {
        let card = self.cards.get(&target)?;
        let pause = card.repo.pause_for(target.id)?;
        Some(key(card.repo, &pause.ticket))
    }

    #[must_use]
    pub fn title(&self, target: TicketRef<'a>) -> &'a str {
        self.cards
            .get(&target)
            .map_or(target.id, |card| card.ticket.title.as_str())
    }

    #[must_use]
    pub fn order(&self, target: TicketRef<'_>) -> Option<usize> {
        self.first.iter().position(|candidate| *candidate == target)
    }

    #[must_use]
    pub fn default_selection(&self) -> Option<TicketRef<'a>> {
        self.first
            .first()
            .or_else(|| self.in_turn.first())
            .or_else(|| self.paused.first())
            .copied()
    }

    #[must_use]
    pub fn children(&self, target: TicketRef<'a>) -> Option<&[TicketRef<'a>]> {
        self.children.get(&target).map(Vec::as_slice)
    }

    fn descendants(&self, target: TicketRef<'a>) -> BTreeSet<TicketRef<'a>> {
        walk(target, |k| {
            self.children.get(&k).into_iter().flatten().copied()
        })
    }

    #[must_use]
    pub fn first_waiting(&self, target: TicketRef<'a>, preview: bool) -> Vec<TicketRef<'a>> {
        let covered = self.descendants(target);
        self.first
            .iter()
            .copied()
            .filter(|choice| {
                *choice != target
                    && self.first_reach.get(choice).is_some_and(|reached| {
                        reached.iter().any(|k| {
                            if preview {
                                covered.contains(k) && self.order(*k).is_none_or(|_| *k == target)
                            } else {
                                self.paused_by(*k) == Some(target)
                            }
                        })
                    })
            })
            .collect()
    }

    #[must_use]
    pub fn upstream(&self, target: TicketRef<'a>) -> BTreeSet<TicketRef<'a>> {
        let members = self.descendants(target);
        let mut upstream = BTreeSet::new();
        for blocker in members
            .iter()
            .flat_map(|member| self.waits.get(member).into_iter().flatten())
        {
            upstream.extend(walk(*blocker, |k| {
                self.waits
                    .get(&k)
                    .into_iter()
                    .flatten()
                    .chain(self.children.get(&k).into_iter().flatten())
                    .copied()
            }));
        }
        upstream.remove(&target);
        upstream
    }

    #[must_use]
    pub fn downstream(&self, target: TicketRef<'a>) -> BTreeSet<TicketRef<'a>> {
        let members = self.descendants(target);
        let mut downstream = BTreeSet::new();
        for &member in &members {
            downstream.extend(walk(member, |k| {
                self.holds.get(&k).into_iter().flatten().copied()
            }));
        }
        downstream.retain(|k| !members.contains(k));
        downstream
    }

    #[must_use]
    pub fn reasons(&self, target: TicketRef<'a>) -> Vec<&Group<'a>> {
        let mut causes = Vec::new();
        let mut seen = BTreeSet::new();
        for k in std::iter::once(target).chain(
            self.descendants(target)
                .into_iter()
                .filter(|k| *k != target),
        ) {
            causes.extend(
                self.reasons
                    .for_ticket(k)
                    .filter(|group| seen.insert(group.target)),
            );
        }
        causes.extend(
            self.first_pauses
                .get(&target)
                .into_iter()
                .flatten()
                .filter(|group| seen.insert(group.target)),
        );
        causes.sort_by_key(|group| {
            let paused = matches!(group.target, Target::Ticket { ticket } if self.paused_by(ticket).is_some());
            let owner = group.category == blocked::Category::WaitingForYou;
            (!paused, !owner, std::cmp::Reverse(group.holds_up))
        });
        causes
    }
}

fn walk<'a, I: IntoIterator<Item = TicketRef<'a>>>(
    start: TicketRef<'a>,
    edges: impl Fn(TicketRef<'a>) -> I,
) -> BTreeSet<TicketRef<'a>> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![start];
    while let Some(key) = pending.pop() {
        if seen.insert(key) {
            pending.extend(edges(key));
        }
    }
    seen
}
