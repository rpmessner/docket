//! The local machine's First list, read from the same ticket evidence as the other views.
mod drag;
mod view;
pub(super) use view::age;

use crate::{Event, Shell, State};
use docket_core::{
    Repository, Ticket,
    ticket_state::{self, blocked::TicketRef},
};
use gpui::{Context, ListAlignment, ListState, ScrollHandle, px};
use jiff::Timestamp;
use std::path::{Path, PathBuf};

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

    fn triage_in_scope(&self, root: &Path) -> bool {
        self.all_projects() || self.checkout_root() == Some(root)
    }

    #[cfg(test)]
    pub(crate) fn parity_triage(
        &self,
    ) -> std::collections::BTreeMap<(PathBuf, String), crate::display_state::ParityStatus> {
        Page::read(self, self.ticket_clock())
            .cards
            .iter()
            .map(|(key, card)| {
                let source = (card.repo.root.clone(), key.id.to_owned());
                (
                    source,
                    (card.answer.state, card.answer.reason.map(str::to_owned)),
                )
            })
            .collect()
    }

    pub(super) fn triage_ticket(&self) -> Option<(&Repository, &Ticket)> {
        let selected = self
            .triage_page
            .selected
            .as_ref()
            .filter(|selected| self.triage_in_scope(&selected.root))?;
        self.triage_lookup(selected)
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
                .lanes
                .default_selection()
                .and_then(Selection::new);
            if self.set_triage_selection(selection) {
                cx.notify();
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
        if !self.triage_in_scope(&selection.root) {
            if !self.use_triage_project(&selection.root) {
                return;
            }
            if self.screen != State::Triage && self.transition(Event::ShowTriage, None).is_err() {
                return;
            }
        }
        self.set_triage_selection(Some(selection));
        cx.notify();
    }

    fn set_triage_selection(&mut self, selection: Option<Selection>) -> bool {
        if self.triage_page.selected == selection {
            return false;
        }
        self.triage_page.selected = selection;
        self.triage_page.dependencies = ScrollHandle::default();
        self.reconcile_first_reader();
        self.reconcile_pause_reader();
        self.popup.dismiss();
        true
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

struct Lanes<'a> {
    first: Vec<TicketRef<'a>>,
    in_turn: Vec<TicketRef<'a>>,
    paused: Vec<TicketRef<'a>>,
}

impl<'a> Lanes<'a> {
    fn default_selection(&self) -> Option<TicketRef<'a>> {
        self.first
            .first()
            .or_else(|| self.in_turn.first())
            .or_else(|| self.paused.first())
            .copied()
    }
}

struct Page<'a> {
    machine: docket_core::triage::Page<'a>,
    lanes: Lanes<'a>,
}

impl<'a> std::ops::Deref for Page<'a> {
    type Target = docket_core::triage::Page<'a>;

    fn deref(&self) -> &Self::Target {
        &self.machine
    }
}

impl<'a> Page<'a> {
    fn read(shell: &'a Shell, now: Timestamp) -> Self {
        let repos: Vec<_> = shell.triage_sources().collect();
        let selected = shell.triage_page.selected.as_ref().map(Selection::key);
        let machine = docket_core::triage::Page::read(&repos, selected, now, |repo, ticket| {
            let facts = shell.ticket_facts(repo, ticket);
            let answer = ticket_state::decide(&facts, now);
            let blockers = shell.ticket_blocked_targets(repo, ticket, facts.wait, answer, &repos);
            (answer, facts.wait, blockers)
        });
        // Only the columns are scoped. Places and dependencies use the full machine read.
        let visible = |cards: &[TicketRef<'a>]| {
            cards
                .iter()
                .copied()
                .filter(|key| key.project.is_some_and(|root| shell.triage_in_scope(root)))
                .collect()
        };
        let lanes = Lanes {
            first: visible(&machine.first),
            in_turn: visible(&machine.in_turn),
            paused: visible(&machine.paused),
        };
        Self { machine, lanes }
    }
}

fn key<'a>(repo: &'a Repository, id: &'a str) -> TicketRef<'a> {
    TicketRef {
        project: Some(&repo.root),
        id,
    }
}
