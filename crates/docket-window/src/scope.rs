//! Shell.repo owns the parked project. Combined readers bind independently to checkout paths.
use crate::{Shell, desk::Desk, navigation as nav};
use gpui::ScrollHandle;
use std::path::{Path, PathBuf};

use table::{Effect, Event, State, step};
mod table {
    docket_fsm::machine! {
        states { Project, All }
        events { Combine, Choose }
        effects { Park, Restore }
        refusals { }
        transitions {
            Project + Combine => All / [Park];
            All + Combine => All;
            All + Choose => Project / [Restore];
            Project + Choose => Project;
        }
        refuse { }
    }
}

#[cfg(test)]
#[test]
fn park_and_restore_only_when_crossing_scopes() {
    for row in table::TABLE {
        for &from in row.from {
            let Ok(next) = step(from, row.event);
            let expected = match row.event {
                Event::Combine => State::All,
                Event::Choose => State::Project,
            };
            assert_eq!(next.to, expected);
            let effects: &[Effect] = match (from, expected) {
                (State::Project, State::All) => &[Effect::Park],
                (State::All, State::Project) => &[Effect::Restore],
                (State::All, State::All) | (State::Project, State::Project) => &[],
            };
            assert_eq!(next.effects, effects);
        }
    }
}

pub(super) enum Scope {
    Project,
    All(Box<Combined>),
}
pub(super) struct Combined {
    desk: Desk,
    finder: nav::State,
    selected: Option<String>,
    graph: crate::graph::Viewport,
    timeline: crate::timeline::Viewport,
    list: gpui::UniformListScrollHandle,
    tickets: [ScrollHandle; 3],
    target: Option<PathBuf>,
    pub(super) filters: crate::list::Filters,
    scroll: [ScrollHandle; 4],
    row: Row,
}
#[derive(Clone, Default, PartialEq)]
pub(super) enum Row {
    #[default]
    List,
    Question(PathBuf, String),
    Pull(PathBuf, String),
}

impl Shell {
    pub(super) fn parked(&self, root: &Path) -> bool {
        self.model.as_ref().is_some_and(|m| m.parked.contains(root))
    }
    pub(super) fn refresh_scope(&mut self) {
        if matches!(self.combined_row(), Row::Question(root, _) if self.parked(root)) {
            drop(self.decision_transition(nav::Event::ShowQuestions, None));
        }
    }
    pub(super) fn all_projects(&self) -> bool {
        matches!(self.scope, Scope::All(_))
    }
    pub(super) fn ticket_repos(&self) -> Vec<&docket_core::Repository> {
        if !self.all_projects() {
            return self.repo().into_iter().collect();
        }
        let Some(model) = &self.model else {
            return Vec::new();
        };
        self.picker
            .ordered(model)
            .into_iter()
            .filter(|r| !model.parked.contains(&r.root))
            .filter_map(crate::model::Checkout::readable)
            .collect()
    }
    pub(super) fn ticket_index(&self) -> Option<usize> {
        if let Scope::All(all) = &self.scope {
            let root = all.target.as_ref()?;
            return self
                .model
                .as_ref()?
                .active_projects()
                .find(|(_, r)| &r.root == root)
                .map(|(i, _)| i);
        }
        Some(self.repo)
    }
    pub(super) fn target_project(&mut self, root: &Path) -> bool {
        if self.repo().is_some_and(|r| r.root == root) {
            return true;
        }
        if !self.all_projects() || !self.ticket_repos().iter().any(|r| r.root == root) {
            return false;
        }
        self.begin_visit();
        if let Scope::All(all) = &mut self.scope {
            all.target = Some(root.to_owned());
        }
        let map = std::mem::take(&mut self.graph.map);
        self.graph = crate::graph::Viewport::default();
        self.graph.map = map;
        true
    }
    pub(super) fn combined_row(&self) -> &Row {
        match &self.scope {
            Scope::Project => &Row::List,
            Scope::All(all) => &all.row,
        }
    }
    pub(super) fn decision_root(&self) -> Option<&Path> {
        if let Some(root) = self.ledger_work_root() {
            return Some(root);
        }
        match self.combined_row() {
            Row::List => self.checkout_root(),
            Row::Question(root, _) | Row::Pull(root, _) => Some(root),
        }
    }
    pub(super) fn decision_checkout(&self) -> Option<&crate::model::Checkout> {
        let root = self.decision_root()?;
        self.model.as_ref()?.repos.iter().find(|r| r.root == root)
    }
    pub(super) fn inbox_root(&self) -> Option<&Path> {
        match self.combined_row() {
            Row::Question(root, _) => Some(root),
            Row::List | Row::Pull(..) => self.checkout_root(),
        }
    }
    pub(super) fn set_row(&mut self, row: Row) {
        self.begin_visit();
        self.apply_row(row);
    }
    fn apply_row(&mut self, row: Row) {
        let old = self.inbox_root().map(Path::to_owned);
        let Scope::All(all) = &mut self.scope else {
            return;
        };
        all.row = row;
        let new = self.inbox_root().map(Path::to_owned);
        if old != new {
            if let Some(root) = old {
                self.inboxes.insert(root, std::mem::take(&mut self.inbox));
            }
            self.inbox = new
                .and_then(|r| self.inboxes.remove(&r))
                .unwrap_or_default();
        }
    }
    fn scope_event(&mut self, event: Event) {
        let state = if self.all_projects() {
            State::All
        } else {
            State::Project
        };
        let Ok(next) = step(state, event);
        for effect in next.effects {
            match effect {
                Effect::Park => {
                    use std::mem::take;
                    let desk = take(&mut self.desk);
                    self.desk.layout = desk.layout;
                    self.search = None;
                    let finder = self.finder();
                    self.screen = finder;
                    self.scope = Scope::All(Box::new(Combined {
                        desk,
                        finder,
                        selected: self.selected.take(),
                        graph: std::mem::replace(&mut self.graph, crate::graph::Viewport::at_map()),
                        timeline: take(&mut self.time_view),
                        list: take(&mut self.list_scroll),
                        tickets: [
                            take(&mut self.scroll.board),
                            take(&mut self.scroll.timeline),
                            take(&mut self.scroll.backlog),
                        ],
                        target: self
                            .repo()
                            .filter(|r| !self.parked(&r.root))
                            .or_else(|| {
                                self.model
                                    .as_ref()?
                                    .active_projects()
                                    .find_map(|(_, r)| r.readable())
                            })
                            .map(|r| r.root.clone()),
                        filters: crate::list::Filters::default(),
                        scroll: [
                            take(&mut self.scroll.questions),
                            take(&mut self.scroll.pulls),
                            take(&mut self.scroll.pull_card),
                            take(&mut self.scroll.preview),
                        ],
                        row: Row::List,
                    }));
                }
                Effect::Restore => {
                    self.apply_row(Row::List);
                    if let Scope::All(mut saved) =
                        std::mem::replace(&mut self.scope, Scope::Project)
                    {
                        saved.desk.layout = self.desk.layout;
                        self.desk = saved.desk;
                        self.screen = saved.finder;
                        self.selected = saved.selected;
                        self.graph = saved.graph;
                        self.graph.invalidate();
                        self.time_view = saved.timeline;
                        self.list_scroll = saved.list;
                        self.search = None;
                        [self.scroll.board, self.scroll.timeline, self.scroll.backlog] =
                            saved.tickets;
                        [
                            self.scroll.questions,
                            self.scroll.pulls,
                            self.scroll.pull_card,
                            self.scroll.preview,
                        ] = saved.scroll;
                    }
                }
            }
        }
    }
    pub(super) fn restore_scope(&mut self, row: Option<&Row>) {
        if let Some(row) = row {
            self.scope_event(Event::Combine);
            self.apply_row(row.clone());
            self.refresh_scope();
        } else {
            self.scope_event(Event::Choose);
        }
    }
    pub(super) fn leave_all(&mut self) {
        if self.all_projects() {
            self.begin_visit();
            self.scope_event(Event::Choose);
        }
    }
    pub(super) fn show_all(&mut self) -> Result<(), String> {
        self.checkout_root().ok_or("No project selected")?;
        if self.all_projects() {
            return Ok(());
        }
        self.begin_visit();
        let decision = self.desk.decision;
        let ledger = self.ledger_listing();
        let answered = matches!(decision, nav::State::Questions | nav::State::Evidence)
            && self.desk.answers != crate::answered::State::Waiting;
        self.uncover()?;
        self.viewer = None;
        self.scope_event(Event::Combine);
        self.home.epic = None;
        if ledger {
            self.layout(crate::desk::Event::Decisions);
            return Ok(());
        }
        let tab = if decision.pulls() {
            nav::Event::ShowPulls
        } else if decision == nav::State::Steps {
            nav::Event::ShowSteps
        } else if matches!(decision, nav::State::Go | nav::State::GoReading) {
            nav::Event::ShowGo
        } else {
            nav::Event::ShowQuestions
        };
        self.decision_transition(tab, None)?;
        if answered {
            self.answer_view(crate::answered::Event::Answers);
        }
        Ok(())
    }
    pub(super) fn queue_count(&self, pulls: bool) -> usize {
        let count = |i| {
            if pulls {
                self.pull_count(i).unwrap_or_default()
            } else {
                self.waiting_count(i)
            }
        };
        if self.all_projects() {
            self.model
                .iter()
                .flat_map(|m| {
                    m.repos
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| pulls || !m.parked.contains(&r.root))
                })
                .map(|(i, _)| count(i))
                .fold(0, usize::saturating_add)
        } else {
            count(self.repo)
        }
    }
}
