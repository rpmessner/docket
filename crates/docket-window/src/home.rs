//! Home. Supplemental reads are passive and run only while Home is open.
mod board;
mod landed;
mod status;
#[cfg(test)]
mod tests;
mod view;
mod work;

pub(crate) use board::{COLUMNS as BOARD_COLUMNS, board_control, column_ink};
pub(crate) use view::{lane_heading, panel};

use crate::{Event, Shell, State};
use docket_core::{
    Repository, TicketType,
    ticket_state::{Deck, State as TicketState, blocked::Category},
};
use gpui::{AppContext as _, Context, KeyDownEvent, ScrollHandle, Window};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    time::Duration,
};

#[derive(Default)]
struct Lanes {
    cards: Vec<Card>,
    blocked: Vec<Group>,
    order_pending: bool,
    free_slots: Option<usize>,
    has_tickets: bool,
    scope_stuck: usize,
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
    board: board::Board,
    landed: BTreeMap<PathBuf, landed::Reading>,
    scope: Vec<PathBuf>,
    pub(super) clock: Option<jiff::Timestamp>,
    frame_lanes: Option<Lanes>,
    retry: bool,
    read_details: bool,
    read_details_scroll: ScrollHandle,
    folds: BTreeSet<Fold>,
    scroll: ScrollHandle,
    pub(super) epic: Option<EpicFilter>,
}

impl Home {
    pub(super) fn board_snapshot(&self) -> Self {
        Self {
            board: self.board.snapshot(),
            epic: self.epic.as_ref().map(|epic| EpicFilter {
                root: epic.root.clone(),
                id: epic.id.clone(),
                scroll: ScrollHandle::new(),
                board_scroll: epic.board_scroll.each_ref().map(snapshot_scroll),
                folds: BTreeSet::new(),
            }),
            ..Self::default()
        }
    }
}

fn snapshot_scroll(handle: &ScrollHandle) -> ScrollHandle {
    let snapshot = ScrollHandle::new();
    snapshot.set_offset(handle.offset());
    snapshot
}

pub(super) struct EpicFilter {
    root: PathBuf,
    id: String,
    board_scroll: [ScrollHandle; 6],
    // The shorter filtered page must not clamp Home's scroll offset.
    scroll: ScrollHandle,
    folds: BTreeSet<Fold>,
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

    fn deck_by_project(&self, scope: &[PathBuf]) -> Vec<&Card> {
        let mut cards: Vec<_> = self
            .cards
            .iter()
            .filter(|card| card.state == TicketState::OnDeck)
            .collect();
        cards.sort_by_key(|c| {
            let project = scope
                .iter()
                .position(|root| c.ticket.root.as_ref() == Some(root))
                .unwrap_or(scope.len());
            (project, &c.ticket.id)
        });
        cards
    }
}

impl Shell {
    pub(crate) fn home_finder(&self) -> bool {
        self.finder() == State::Dashboard
    }

    pub(super) fn select_home(&mut self) -> Result<(), String> {
        if self.machines.selected.is_some() {
            return Err("Home is available on this machine only.".into());
        }
        let epic = self.home.epic.take();
        let result = self.transition(Event::Home, None);
        self.home.epic = epic;
        result?;
        self.pane(crate::desk::Event::Tickets)?;
        Ok(())
    }

    pub(super) fn home_from_footer(&mut self, cx: &mut Context<Self>) {
        self.begin_visit();
        self.home.epic = None;
        self.home.scroll.set_offset(gpui::Point::default());
        if self.select_home().is_ok() {
            cx.notify();
        }
    }

    fn open_home_epic(&mut self, root: PathBuf, id: String, cx: &mut Context<Self>) {
        self.flush_wheel();
        if self.uncover().is_err() {
            return;
        }
        self.begin_visit();
        self.restore_home_epic(Some(&(root, id)));
        cx.notify();
    }

    pub(super) fn restore_home_epic(&mut self, epic: Option<&(PathBuf, String)>) {
        self.home.epic = epic.map(|(root, id)| EpicFilter {
            root: root.clone(),
            id: id.clone(),
            board_scroll: Default::default(),
            scroll: ScrollHandle::new(),
            folds: BTreeSet::new(),
        });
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
        self.begin_visit();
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

    pub(super) fn begin_home_frame(&mut self) {
        self.home.clock = Some(jiff::Timestamp::now());
        self.home.frame_lanes = None;
        if self.home_finder() && self.finder_visible() {
            let scope = self.home_scope();
            if self.home.scope != scope {
                self.home.scope = scope;
                self.home.folds.clear();
                self.home.read_details = false;
                self.home.scroll = ScrollHandle::new();
            }
            if !self.board_page() && self.model.is_some() && !self.desk.step_preview.is_open() {
                if self.home.read_details && self.home_problems(&self.home.scope).is_empty() {
                    self.home.read_details = false;
                }
                self.home.frame_lanes = Some(self.home_lanes(&self.home.scope, self.home_epic()));
            }
        }
    }

    fn retry_home_reads(&mut self, cx: &mut Context<Self>) {
        self.home.retry = true;
        self.retry_home_pulls(&self.home.scope.clone(), cx);
        cx.notify();
    }

    pub(super) fn poll_home(cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                let Ok(request) = this.update(cx, |shell, _| {
                    if !shell.home_finder()
                        || shell.machines.selected.is_some()
                        || !shell.finder_visible()
                    {
                        return None;
                    }
                    let retry = std::mem::take(&mut shell.home.retry);
                    Some(shell.landed_requests(&shell.home.scope, retry))
                }) else {
                    break;
                };
                let Some(requests) = request.filter(|requests| !requests.is_empty()) else {
                    continue;
                };
                let readings = cx
                    .background_spawn(async move { landed::read(requests) })
                    .await;
                if this
                    .update(cx, |shell, cx| {
                        use std::collections::btree_map::Entry;
                        for (root, reading) in readings {
                            match shell.home.landed.entry(root) {
                                Entry::Occupied(mut entry) => entry.get_mut().merge(reading),
                                Entry::Vacant(entry) => {
                                    entry.insert(reading);
                                }
                            }
                        }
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
