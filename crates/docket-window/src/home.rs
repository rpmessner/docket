//! The opt-in Home finder. Reads are passive and run only while Home is open.
mod status;
#[cfg(test)]
mod tests;
mod view;
mod work;

pub(crate) use view::{lane_heading, panel};

use crate::{Event, Shell, State};
use docket_core::{
    Repository, TicketType,
    coordinator::Config,
    ticket_state::{Deck, State as TicketState, blocked::Category},
};
use gpui::{AppContext as _, Context, KeyDownEvent, ScrollHandle, Window};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::PathBuf,
    time::{Duration, Instant},
};

pub type Reader = Box<dyn FnMut(&Config, &[PathBuf]) -> io::Result<Page> + Send>;

#[derive(Debug, Default)]
pub struct Page {
    pub problems: Vec<String>,
    pub terminals: BTreeMap<String, docket_core::herdr::LocalBuild>,
    pub free_slots: Option<usize>,
    pub order_pending: bool,
    pub has_readable_project: bool,
    pub closures: BTreeMap<PathBuf, BTreeMap<String, (i64, usize)>>,
    pub merged: BTreeMap<PathBuf, BTreeMap<String, jiff::Timestamp>>,
}

#[derive(Default)]
struct Lanes {
    cards: Vec<Card>,
    blocked: Vec<Group>,
    order_pending: bool,
    has_tickets: bool,
}

#[derive(Debug)]
struct Card {
    pub ticket: Ticket,
    pub title: String,
    pub state: TicketState,
    pub reason: Option<String>,
    pub age: Option<i64>,
    pub round: Option<u64>,
    pub conflict: bool,
    pub deck: Option<Deck>,
    pub finishing_order: u8,
    pub terminal: Option<docket_core::herdr::LocalBuild>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Ticket {
    pub root: Option<PathBuf>,
    pub id: String,
}

#[derive(Debug)]
struct Group {
    pub category: Category,
    pub label: String,
    pub link: Option<Link>,
    pub state: Option<TicketState>,
    pub tickets: Vec<Ticket>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Link {
    Ticket(Ticket),
    Question(Ticket),
    Step(Ticket),
    Pull(Ticket),
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Lane {
    Building,
    Finishing,
    Deck,
}

impl Lane {
    fn state(self) -> TicketState {
        match self {
            Self::Building => TicketState::Building,
            Self::Finishing => TicketState::FinishingUp,
            Self::Deck => TicketState::OnDeck,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Day {
    Today,
    Yesterday,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Fold {
    Lane(Lane),
    Group(Vec<Ticket>),
    Landed(Day),
}

#[derive(Default)]
pub(super) struct Home {
    pub(super) selected: bool,
    enabled: bool,
    reading: Option<(Vec<PathBuf>, Page)>,
    scope: Vec<PathBuf>,
    refreshed: Option<Instant>,
    retry: bool,
    folds: BTreeSet<Fold>,
    scroll: ScrollHandle,
    pub(super) epic: Option<EpicFilter>,
}

pub(super) struct EpicFilter {
    root: PathBuf,
    id: String,
    // The shorter filtered page must not clamp Home's scroll offset.
    scroll: ScrollHandle,
    folds: BTreeSet<Fold>,
}

impl Home {
    pub(super) fn enable(&mut self) {
        self.enabled = true;
    }

    #[cfg(test)]
    pub(crate) fn fixture(&mut self, roots: Vec<PathBuf>, page: Page) {
        self.enable();
        self.reading = Some((roots, page));
    }
}

impl Lanes {
    fn cards(&self, state: TicketState) -> Vec<&Card> {
        let mut cards: Vec<_> = self
            .cards
            .iter()
            .filter(|card| card.state == state)
            .collect();
        cards.sort_by_key(|c| {
            let priority = if state == TicketState::FinishingUp {
                c.finishing_order
            } else {
                0
            };
            (c.deck, priority, std::cmp::Reverse(c.age), &c.ticket)
        });
        cards
    }
}

impl Shell {
    pub(crate) fn home_finder(&self) -> bool {
        self.home.selected && self.finder() == State::Dashboard
    }

    pub(super) fn select_home(&mut self) -> Result<(), String> {
        if !self.home.enabled || self.machines.selected.is_some() {
            return Err("Home is available on this machine only.".into());
        }
        let epic = self.home.epic.take();
        let result = self.transition(Event::Home, None);
        self.home.epic = epic;
        result?;
        self.pane(crate::desk::Event::Tickets)?;
        self.home.selected = true;
        self.home.retry = true;
        Ok(())
    }

    fn open_home_epic(&mut self, root: PathBuf, id: String, cx: &mut Context<Self>) {
        self.flush_wheel();
        if self.uncover().is_err() {
            return;
        }
        self.home.epic = Some(EpicFilter {
            root,
            id,
            scroll: ScrollHandle::new(),
            folds: BTreeSet::new(),
        });
        cx.notify();
    }

    pub(super) fn home_epic(&self) -> Option<(&Repository, &docket_core::Ticket)> {
        let epic = self.home.epic.as_ref()?;
        if self.machines.selected.is_some()
            || (!self.all_projects() && self.checkout_root() != Some(&epic.root))
        {
            return None;
        }
        let repo = self
            .home_status_repos()
            .find(|repo| repo.root == epic.root)?;
        let ticket = repo.get(&epic.id)?;
        (ticket.ticket_type == TicketType::Epic).then_some((repo, ticket))
    }

    fn return_home_epic(&mut self, cx: &mut Context<Self>) {
        if self.uncover().is_err() {
            return;
        }
        self.home.epic = None;
        cx.notify();
    }

    pub(super) fn home_epic_tab(&mut self, cx: &mut Context<Self>) {
        if self.home_finder() {
            self.return_home_epic(cx);
        } else if self.select_home().is_ok() {
            cx.notify();
        }
    }

    pub(super) fn home_epic_escape(
        &mut self,
        event: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.key == "escape"
            && !event.is_held
            && !event.keystroke.modifiers.modified()
            && !self.divider.dragging()
            && !self.desk.layout.reading()
            && self.home_finder()
            && self.finder_visible()
            && self.home_epic().is_some()
        {
            self.return_home_epic(cx);
            cx.stop_propagation();
            w.prevent_default();
        }
    }

    fn home_scope(&self) -> Vec<PathBuf> {
        if self.all_projects() {
            self.model
                .iter()
                .flat_map(crate::model::Model::active_projects)
                .filter(|(_, checkout)| !checkout.watched())
                .map(|(_, checkout)| checkout.root.clone())
                .collect()
        } else {
            self.checkout_root()
                .map(std::path::Path::to_owned)
                .into_iter()
                .collect()
        }
    }

    pub(super) fn poll_home(mut reader: Reader, cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                let Ok(request) = this.update(cx, |shell, cx| {
                    if !shell.home_finder()
                        || shell.machines.selected.is_some()
                        || !shell.finder_visible()
                    {
                        return None;
                    }
                    let config = shell.model.as_ref()?.routing.clone();
                    let roots = shell.home_scope();
                    if shell.home.scope != roots {
                        shell.home.scope.clone_from(&roots);
                        shell.home.folds.clear();
                        shell.home.scroll = ScrollHandle::new();
                        shell.home.retry = true;
                        cx.notify();
                    }
                    let due = shell
                        .home
                        .refreshed
                        .is_none_or(|last| last.elapsed() >= Duration::from_secs(15));
                    (std::mem::take(&mut shell.home.retry) || due).then_some((config, roots))
                }) else {
                    break;
                };
                let Some((config, roots)) = request else {
                    continue;
                };
                let (roots, result, next_reader) = cx
                    .background_spawn(async move {
                        let page = reader(&config, &roots);
                        (roots, page, reader)
                    })
                    .await;
                reader = next_reader;
                if this
                    .update(cx, |shell, cx| {
                        if roots != shell.home_scope() {
                            return;
                        }
                        shell.home.refreshed = Some(Instant::now());
                        let page = result.unwrap_or_else(|error| Page {
                            problems: vec![format!("Can't read tickets and builds: {error}.")],
                            ..Page::default()
                        });
                        shell.home.reading = Some((roots, page));
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    fn select_home_project(&mut self, root: &std::path::Path) -> bool {
        if self.checkout_root() == Some(root) && !self.all_projects() {
            return true;
        }
        let Some((index, _)) = self.model.as_ref().and_then(|model| {
            model
                .active_projects()
                .find(|(_, project)| project.root == root && project.readable().is_some())
        }) else {
            return false;
        };
        self.change_repo(index);
        self.transition(Event::Switch, None).is_ok()
    }

    fn home_ticket(&mut self, ticket: &Ticket, cx: &mut Context<Self>) {
        if let Some(root) = &ticket.root
            && (self.target_project(root) || self.select_home_project(root))
        {
            self.activate(Event::Pick, Some(ticket.id.clone()), cx);
        }
    }

    fn home_link(&mut self, link: &Link, cx: &mut Context<Self>) {
        let target = match link {
            Link::Ticket(ticket) => return self.home_ticket(ticket, cx),
            Link::Question(target) | Link::Step(target) | Link::Pull(target) => target,
        };
        let Some(root) = &target.root else { return };
        if !self.all_projects() && !self.select_home_project(root) {
            return;
        }
        match link {
            Link::Question(_) => self.ticket_question(root, &target.id, cx),
            Link::Step(_) => self.activate(Event::ShowSteps, Some(target.id.clone()), cx),
            Link::Pull(_) => {
                if self.decision_transition(Event::ShowPulls, None).is_ok()
                    && (self.desk.decision == State::Pulls
                        || self.decision_transition(Event::ShowPulls, None).is_ok())
                {
                    self.open_listed_pull(root, target.id.clone(), cx);
                }
            }
            Link::Ticket(_) => (),
        }
    }
}
