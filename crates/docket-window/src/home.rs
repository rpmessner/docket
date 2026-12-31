//! Home. Supplemental reads are passive and run only while Home is open.
mod board;
mod epics;
mod landed;
mod status;
mod work;

pub(crate) use board::{COLUMNS as BOARD_COLUMNS, board_control, column_ink};

use crate::{Event, Shell, State};
use docket_core::{Repository, TicketType};
use gpui::{AppContext as _, Context, KeyDownEvent, ScrollHandle, Window};
use std::{collections::BTreeMap, path::PathBuf, time::Duration};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Ticket {
    pub root: Option<PathBuf>,
    pub id: String,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Link {
    Ticket(Ticket),
    Question(Ticket),
    Step(Ticket),
    Pull(Ticket),
}

#[derive(Default)]
pub(super) struct Home {
    board: board::Board,
    picker: epics::Picker,
    landed: BTreeMap<PathBuf, landed::Reading>,
    scope: Vec<PathBuf>,
    pub(super) clock: Option<jiff::Timestamp>,
    pub(super) epic: Option<EpicFilter>,
}

impl Home {
    pub(super) fn board_snapshot(&self) -> Self {
        Self {
            board: self.board.snapshot(),
            picker: self.picker.snapshot(),
            epic: self.epic.as_ref().map(|epic| EpicFilter {
                root: epic.root.clone(),
                id: epic.id.clone(),
                board_scroll: epic.board_scroll.each_ref().map(snapshot_scroll),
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
}

impl Shell {
    pub(crate) fn home_finder(&self) -> bool {
        self.finder() == State::Dashboard
    }

    pub(super) fn select_home(&mut self) -> Result<(), String> {
        self.transition(Event::Home, None)?;
        self.pane(crate::desk::Event::Tickets)?;
        Ok(())
    }

    pub(super) fn home_from_footer(&mut self, cx: &mut Context<Self>) {
        self.begin_visit();
        self.dismiss_epics(cx);
        self.home.board.reset_scroll();
        if self.select_home().is_ok() {
            cx.notify();
        }
    }

    fn open_home_epic(&mut self, root: PathBuf, id: String, cx: &mut Context<Self>) {
        self.change_epic(Some((root, id)), cx);
    }

    pub(super) fn restore_home_epic(&mut self, epic: Option<&(PathBuf, String)>) {
        if self.home.epic.as_ref().map(|e| (&e.root, &e.id)) == epic.map(|(root, id)| (root, id)) {
            return;
        }
        self.graph.invalidate();
        self.home.epic = epic.map(|(root, id)| EpicFilter {
            root: root.clone(),
            id: id.clone(),
            board_scroll: Default::default(),
        });
    }

    pub(super) fn home_epic(&self) -> Option<(&Repository, &docket_core::Ticket)> {
        let epic = self.home.epic.as_ref()?;
        if !self.all_projects() && self.checkout_root() != Some(&epic.root) {
            return None;
        }
        let repo = self
            .home_status_repos()
            .find(|repo| repo.root == epic.root)?;
        let ticket = repo.get(&epic.id)?;
        (ticket.ticket_type == TicketType::Epic).then_some((repo, ticket))
    }

    pub(super) fn epic_includes(
        filter: Option<(&Repository, &docket_core::Ticket)>,
        repo: &Repository,
        ticket: &docket_core::Ticket,
    ) -> bool {
        filter.is_none_or(|(project, epic)| {
            project.root == repo.root && work::parents(repo, ticket).any(|p| p.id == epic.id)
        })
    }

    fn return_home_epic(&mut self, cx: &mut Context<Self>) {
        self.change_epic(None, cx);
    }

    fn change_epic(&mut self, choice: Option<(PathBuf, String)>, cx: &mut Context<Self>) {
        if self.home.epic.as_ref().map(|e| (&e.root, &e.id))
            == choice.as_ref().map(|(root, id)| (root, id))
        {
            return;
        }
        self.flush_wheel();
        if self.uncover().is_err() {
            return;
        }
        self.begin_visit();
        self.restore_home_epic(choice.as_ref());
        self.list_scroll = gpui::UniformListScrollHandle::default();
        self.graph.reset_epic_filter(choice.is_some());
        if self.screen.graph() {
            if let Some((root, id)) = choice {
                self.target_project(&root);
                self.selected = Some(id);
            } else {
                self.selected = None;
            }
            self.prepare();
        }
        cx.notify();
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
        if self.home_finder() && self.finder_visible() {
            self.home.scope = self.home_scope();
        }
    }

    pub(super) fn poll_home(cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                let Ok(request) = this.update(cx, |shell, _| {
                    if !shell.home_finder() || !shell.finder_visible() {
                        return None;
                    }
                    Some(shell.landed_requests(&shell.home.scope))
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
