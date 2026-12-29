//! The local machine's First list, read from the same ticket evidence as the other views.
mod drag;
mod view;

use crate::{Event, Shell, State};
use docket_core::{
    Repository, Status, Ticket, TicketType,
    ticket_state::{
        self, Answer, Cause, Wait,
        blocked::{self, Group, Target, TicketRef},
    },
};
use gpui::{Context, ListAlignment, ListState, ScrollHandle, px};
use jiff::Timestamp;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Selection {
    pub(super) root: PathBuf,
    pub(super) id: String,
}

impl Selection {
    fn new(key: TicketRef<'_>) -> Option<Self> {
        Some(Self {
            root: key.project?.to_owned(),
            id: key.id.to_owned(),
        })
    }

    fn key(&self) -> TicketRef<'_> {
        TicketRef {
            project: Some(&self.root),
            id: &self.id,
        }
    }
}

#[derive(Clone)]
pub(super) struct Panel {
    selected: Option<Selection>,
    opened: Option<Selection>,
    members: ScrollHandle,
    drag: drag::Gesture,
    scroll: ScrollHandle,
    dependencies: ScrollHandle,
    pub(super) in_turn: ListState,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            selected: None,
            opened: None,
            members: ScrollHandle::default(),
            drag: drag::Gesture::default(),
            scroll: ScrollHandle::default(),
            dependencies: ScrollHandle::default(),
            in_turn: ListState::new(0, ListAlignment::Top, px(120.)),
        }
    }
}

impl Shell {
    fn triage_projects(&self) -> impl Iterator<Item = &crate::model::Checkout> {
        self.model.iter().flat_map(|model| {
            self.picker
                .ordered(model)
                .into_iter()
                .filter(|project| !project.watched() && !model.parked.contains(&project.root))
        })
    }

    pub(super) fn triage_sources(&self) -> impl Iterator<Item = &Repository> {
        self.triage_projects()
            .filter_map(crate::model::Checkout::readable)
    }

    pub(super) fn triage_ticket(&self) -> Option<(&Repository, &Ticket)> {
        self.triage_lookup(self.triage_page.selected.as_ref()?)
    }

    pub(super) fn triage_lookup(&self, target: &Selection) -> Option<(&Repository, &Ticket)> {
        let repo = self
            .triage_sources()
            .find(|repo| repo.root == target.root)?;
        Some((repo, repo.get(&target.id)?))
    }

    pub(super) fn prepare_triage_page(&mut self, cx: &mut Context<Self>) {
        if self.screen == State::Triage && self.model.is_some() && self.triage_ticket().is_none() {
            let selection = Page::read(self, Timestamp::now())
                .default_selection()
                .and_then(Selection::new);
            if let Some(selection) = selection {
                self.select_triage(selection, cx);
            }
        }
    }

    pub(super) fn resume_from_triage(&mut self, root: &Path, id: &str, cx: &mut Context<Self>) {
        self.select_triage(
            Selection {
                root: root.to_owned(),
                id: id.to_owned(),
            },
            cx,
        );
    }

    pub(super) fn triage_child_is_open(&self, repo: &Repository, ticket: &Ticket) -> bool {
        self.triage_page.opened.as_ref().is_some_and(|epic| {
            epic.root == repo.root && ticket.parent.as_deref() == Some(epic.id.as_str())
        })
    }

    pub(super) fn install_triage_snapshot(&mut self, repo: Repository) {
        if let Some(model) = &mut self.model {
            for checkout in &mut model.repos {
                if checkout.root != repo.root
                    && let crate::model::Health::Readable(peer) = &mut checkout.health
                {
                    peer.sync_first_list(repo.first_list());
                }
            }
            if let Some(checkout) = model.repos.iter_mut().find(|row| row.root == repo.root) {
                checkout.health = crate::model::Health::Readable(Box::new(repo));
            }
        }
    }

    fn select_triage(&mut self, selection: Selection, cx: &mut Context<Self>) {
        if self.triage_page.selected.as_ref() != Some(&selection) {
            self.triage_page.selected = Some(selection);
            self.triage_page.dependencies = ScrollHandle::default();
            self.reconcile_first_reader();
            self.reconcile_pause_reader();
            self.popup.dismiss();
        }
        cx.notify();
    }

    fn use_triage_project(&mut self, root: &Path) -> bool {
        if self.target_project(root) {
            return true;
        }
        let Some(index) = self
            .model
            .as_ref()
            .and_then(|model| {
                model
                    .active_projects()
                    .find(|(_, project)| project.root == root && project.readable().is_some())
            })
            .map(|(index, _)| index)
        else {
            return false;
        };
        self.change_repo(index);
        self.transition(Event::Switch, None).is_ok()
    }

    pub(super) fn triage_backlog_reader(&mut self, root: &Path, id: &str, cx: &mut Context<Self>) {
        if self.use_triage_project(root)
            && self.pointer_transition(Event::ShowBacklog, None).is_ok()
        {
            self.activate(Event::Pick, Some(id.to_owned()), cx);
        }
    }

    fn follow_triage(&mut self, link: Link, cx: &mut Context<Self>) {
        match link {
            Link::Select(ticket) => self.select_triage(ticket, cx),
            Link::Ticket(ticket) => {
                if self.use_triage_project(&ticket.root) {
                    self.activate(Event::Pick, Some(ticket.id), cx);
                }
            }
            Link::Question(ask) => {
                if self.all_projects() || self.use_triage_project(&ask.root) {
                    self.ticket_question(&ask.root, &ask.id, cx);
                }
            }
            Link::Steps(ask) => {
                if self.use_triage_project(&ask.root) {
                    self.activate(Event::ShowSteps, Some(ask.id), cx);
                }
            }
            Link::Pull(pull) => {
                if self.use_triage_project(&pull.root)
                    && self.decision_transition(Event::ShowPulls, None).is_ok()
                    && (self.desk.decision == State::Pulls
                        || self.decision_transition(Event::ShowPulls, None).is_ok())
                {
                    self.open_listed_pull(&pull.root, pull.id, cx);
                }
            }
            Link::Approval(ticket) => {
                if self.use_triage_project(&ticket.root) {
                    self.activate(Event::ShowGo, Some(ticket.id), cx);
                }
            }
        }
    }

    pub(super) fn triage_first_waiting(&self, repo: &Repository, ticket: &Ticket) -> Vec<String> {
        let page = Page::read(self, Timestamp::now());
        let key = key(repo, &ticket.id);
        page.first_waiting(key, true)
            .into_iter()
            .filter_map(|first| {
                let place = page.order(first)?.saturating_add(1);
                Some(format!("#{place} · {}", page.title(first)))
            })
            .collect()
    }
}

#[derive(Clone)]
enum Link {
    Select(Selection),
    Ticket(Selection),
    Approval(Selection),
    Question(Selection),
    Steps(Selection),
    Pull(Selection),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lane {
    First,
    InTurn,
    Paused,
}

struct Card<'a> {
    repo: &'a Repository,
    ticket: &'a Ticket,
    project: String,
    answer: Answer<'a>,
    recorded_wait: Option<Wait<'a>>,
}

type Edges<'a> = BTreeMap<TicketRef<'a>, Vec<TicketRef<'a>>>;

struct Page<'a> {
    cards: BTreeMap<TicketRef<'a>, Card<'a>>,
    first: Vec<TicketRef<'a>>,
    in_turn: Vec<TicketRef<'a>>,
    paused: Vec<TicketRef<'a>>,
    children: Edges<'a>,
    waits: Edges<'a>,
    holds: Edges<'a>,
    first_reach: BTreeMap<TicketRef<'a>, BTreeSet<TicketRef<'a>>>,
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
    shell: &'a Shell,
    repos: &[&'a Repository],
    now: Timestamp,
) -> Vec<(TicketRef<'a>, Card<'a>)> {
    let mut cards = Vec::new();
    for &repo in repos {
        let project = crate::model::name(&repo.root);
        let mut tickets = repo.list(None, None);
        tickets.retain(|ticket| {
            ticket.status() != Status::Closed
                || shell
                    .triage_page
                    .selected
                    .as_ref()
                    .is_some_and(|s| s.root == repo.root && s.id == ticket.id)
        });
        tickets.sort_by(|a, b| docket_core::natural_cmp(&a.id, &b.id));
        cards.extend(tickets.into_iter().map(|ticket| {
            let facts = shell.ticket_facts(repo, ticket);
            (
                key(repo, &ticket.id),
                Card {
                    repo,
                    ticket,
                    project: project.clone(),
                    answer: ticket_state::decide(&facts, now),
                    recorded_wait: facts.wait,
                },
            )
        }));
    }
    cards
}

impl<'a> Page<'a> {
    fn read(shell: &'a Shell, now: Timestamp) -> Self {
        let repos: Vec<_> = shell.triage_sources().collect();
        let mut prefixes = Prefixes::new();
        for &repo in &repos {
            if let Some(prefix) = repo.prefix() {
                prefixes
                    .entry(prefix)
                    .and_modify(|root| *root = None)
                    .or_insert(Some(repo.root.as_path()));
            }
        }
        let ordered = catalog(shell, &repos, now);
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
                .find(|(target, card)| {
                    target.id == id
                        && target.project == root
                        && !card.ticket.is_backlogged()
                        && card.ticket.status() != Status::Closed
                })
                .map(|(key, _)| *key)
        }));
        let mut nodes = Vec::new();
        for (target, card) in ordered {
            let ticket = card.ticket;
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
                .chain(card.recorded_wait.map(|wait| wait.cause))
            {
                if let Cause::Ticket { id } = cause {
                    waits.insert(dependency(id));
                }
            }
            let blockers = shell.ticket_blocked_targets(
                card.repo,
                ticket,
                card.recorded_wait,
                card.answer,
                &repos,
            );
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

    fn paused_by(&self, target: TicketRef<'a>) -> Option<TicketRef<'a>> {
        let card = self.cards.get(&target)?;
        let pause = card.repo.pause_for(target.id)?;
        Some(key(card.repo, &pause.ticket))
    }

    fn title(&self, target: TicketRef<'a>) -> &'a str {
        self.cards
            .get(&target)
            .map_or(target.id, |card| card.ticket.title.as_str())
    }

    fn order(&self, target: TicketRef<'_>) -> Option<usize> {
        self.first.iter().position(|candidate| *candidate == target)
    }

    fn default_selection(&self) -> Option<TicketRef<'a>> {
        self.first
            .first()
            .or_else(|| self.in_turn.first())
            .or_else(|| self.paused.first())
            .copied()
    }

    fn descendants(&self, target: TicketRef<'a>) -> BTreeSet<TicketRef<'a>> {
        walk(target, |k| {
            self.children.get(&k).into_iter().flatten().copied()
        })
    }

    fn first_waiting(&self, target: TicketRef<'a>, preview: bool) -> Vec<TicketRef<'a>> {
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

    fn upstream(&self, target: TicketRef<'a>) -> BTreeSet<TicketRef<'a>> {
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

    fn downstream(&self, target: TicketRef<'a>) -> BTreeSet<TicketRef<'a>> {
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

    fn reasons(&self, target: TicketRef<'a>) -> Vec<&Group<'a>> {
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
