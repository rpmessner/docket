//! The shell is the live entry. Freeze its offsets only when leaving it.
use crate::{Event as Nav, Shell, State as Screen, desk, evidence::Evidence, navigation};
use gpui::{Context, NavigationDirection, Pixels, Point, Window};
use std::{collections::VecDeque, path::PathBuf};

const LIMIT: usize = 200;

docket_fsm::machine! {
    states { AtTip, Back }
    events { SamePlace, Visit, GoBack, GoForward, ToTip }
    effects { Truncate, Append, Earlier, Later }
    refusals { NoForward }
    transitions {
        AtTip + SamePlace => AtTip / [];
        Back + SamePlace => Back / [];
        AtTip + Visit => AtTip / [Append];
        Back + Visit => AtTip / [Truncate, Append];
        AtTip | Back + GoBack => Back / [Earlier];
        Back + GoForward => Back / [Later];
        Back + ToTip => AtTip / [Later];
    }
    refuse {
        AtTip + GoForward => NoForward;
        AtTip + ToTip => NoForward;
    }
}

#[derive(PartialEq)]
struct Place {
    root: PathBuf,
    combined: Option<crate::scope::Row>,
    ticket_root: Option<PathBuf>,
    on_map: bool,
    filter: Option<docket_core::graph::EpicGroup>,
    highlight: Option<String>,
    board: Option<String>,
    step_page: Option<String>,
    step_focus: Option<String>,
    finder: Screen,
    layout: desk::State,
    decision: Screen,
    ledger: crate::view::needs_you::Visit,
    messages: bool,
    answers: crate::answered::State,
    epic: Option<String>,
    ticket: Option<String>,
    document: Option<String>,
    page: Option<String>,
    question: Option<String>,
    engaged: Option<String>,
    preview: Option<String>,
    pull: Option<String>,
}

struct Entry {
    place: Place,
    map: crate::graph::MapPosition,
    filters: crate::list::Filters,
    steps: Point<Pixels>,
    scroll: crate::control::Scroll,
    list: Point<Pixels>,
    answers: crate::answered::Position,
    ledger: crate::view::needs_you::Panel,
    go: Point<Pixels>,
    camera: crate::graph::Framing,
    timeline: crate::timeline::Viewport,
}

#[derive(Default)]
pub(super) struct History {
    entries: VecDeque<Entry>,
    pub position: usize,
    leaving: Option<Entry>,
}

impl History {
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }
    fn state(&self) -> State {
        if self.position.saturating_add(1) < self.len() {
            State::Back
        } else {
            State::AtTip
        }
    }
    fn visit(&mut self, before: Entry, after: Entry) {
        let event = if before.place == after.place {
            Event::SamePlace
        } else {
            Event::Visit
        };
        let Ok(next) = step(self.state(), event) else {
            return;
        };
        if next.effects.is_empty() {
            return;
        }
        if let Some(current) = self.entries.get_mut(self.position) {
            *current = before;
        } else {
            self.entries.push_back(before);
        }
        if next.effects.contains(&Effect::Truncate) {
            self.entries.truncate(self.position.saturating_add(1));
        }
        if next.effects.contains(&Effect::Append) {
            self.entries.push_back(after);
            if self.len() > LIMIT {
                self.entries.pop_front();
            }
            self.position = self.len().saturating_sub(1);
        }
    }
}

struct Destination {
    index: usize,
    page: Evidence,
    preview: Evidence,
    step_page: Evidence,
}

impl Shell {
    fn entry(&self) -> Option<Entry> {
        let place = Place {
            combined: self.all_projects().then(|| self.combined_row().clone()),
            ticket_root: self
                .repo()
                .filter(|_| {
                    self.all_projects()
                        && (self.screen.drawer()
                            || (self.screen.graph() && !self.graph.on_map())
                            || self.graph.board_epic().is_some())
                })
                .map(|r| r.root.clone()),
            on_map: self.graph.on_map(),
            filter: self.graph.map.filter,
            highlight: self.graph.highlighted_epic(),
            board: self.graph.board_epic().map(str::to_owned),
            step_page: self.desk.step_preview.name().map(str::to_owned),
            step_focus: self.steps.focus.clone(),
            root: self.checkout_root()?.to_owned(),
            finder: self.finder(),
            // Width is a property of the current window, not a visit.
            layout: desk::step(self.desk.layout, desk::Event::Wide)
                .map_or(self.desk.layout, |s| s.to),
            decision: self.desk.decision,
            ledger: self.desk.needs_you.visit(),
            messages: self.desk.mail.active,
            answers: self.desk.answers,
            epic: (self.screen.graph() && !self.graph.on_map())
                .then(|| self.selected.clone())
                .flatten(),
            ticket: self
                .screen
                .drawer()
                .then(|| self.ticket_id().map(str::to_owned))
                .flatten(),
            document: self.document.clone(),
            page: self.evidence.name().map(str::to_owned),
            // The pinned question controls ordering; the engaged card can be
            // different. Promoting it to pinned would move the scrolled rows.
            question: self.desk.question.clone(),
            engaged: self
                .desk
                .engaged
                .clone()
                .filter(|id| Some(id) != self.desk.question.as_ref()),
            preview: self.desk.preview.name().map(str::to_owned),
            pull: self.desk.pull.clone(),
        };
        Some(Entry {
            place,
            map: self.graph.map_position(),
            filters: self.filters(),
            steps: self.steps.scroll.offset(),
            scroll: self.scroll.copy(),
            list: self.list_scroll.0.borrow().base_handle.offset(),
            answers: self.inbox.answers.position(),
            ledger: self.desk.needs_you.position(),
            go: self.go.scroll.offset(),
            camera: self.graph.framing,
            timeline: self.time_view.resting(),
        })
    }
    // A badge can switch repo, tab and selection in one input. Commit the
    // resulting place once at the render (or synchronous wire reply) boundary.
    pub(super) fn begin_visit(&mut self) {
        if self.history.leaving.is_none() {
            self.history.leaving = self.entry();
        }
    }
    pub(super) fn finish_visit(&mut self) {
        if let Some(before) = self.history.leaving.take() {
            if let Some(after) = self.entry() {
                if before.place != after.place {
                    self.selection.clear();
                }
                self.history.visit(before, after);
            }
        } else if self.history.entries.is_empty()
            && let Some(first) = self.entry()
        {
            self.history.entries.push_back(first);
        }
    }
    fn destination(&self, entry: &Entry) -> Option<Destination> {
        use crate::scope::Row;
        let p = &entry.place;
        let repos = &self.model.as_ref()?.repos;
        let locate = |root: &PathBuf| repos.iter().position(|r| &r.root == root);
        let index = locate(&p.root)?;
        let checkout = repos.get(index)?;
        if p.combined.is_none()
            && checkout.watched()
            && (!p.decision.pulls() || !p.layout.decisions())
        {
            return None;
        }
        if !checkout.lists_pulls() {
            return None;
        }
        let ticket_index = match &p.ticket_root {
            Some(root) => locate(root)?,
            None => index,
        };
        let checkout = self.model.as_ref()?.repos.get(ticket_index)?;
        if let Some(board) = &p.board
            && p.finder == Screen::Dashboard
        {
            use crate::overview::Item;
            let projects = crate::board::projects(checkout.readable()?, self.live.as_ref());
            if !projects.iter().any(|project| project.id() == board) {
                return None;
            }
        }
        if let Some(epic) = &p.epic {
            let repo = checkout.readable()?;
            if repo.get(epic)?.ticket_type != docket_core::TicketType::Epic
                || !repo
                    .list(None, None)
                    .iter()
                    .any(|t| t.parent.as_ref() == Some(epic))
            {
                return None;
            }
        }
        if let Some(id) = &p.ticket {
            let repo = checkout.readable()?;
            let ticket = repo.get(id)?;
            // A Go reader can cover any finder, including an empty Backlog.
            if p.finder.backlog() && p.decision != Screen::GoReading && !ticket.is_backlogged() {
                return None;
            }
            if ticket.status() == docket_core::Status::Closed && p.decision != Screen::GoReading {
                let filters = &entry.filters;
                if (p.finder.list() && !filters.includes_closed())
                    || (p.finder == Screen::Dashboard
                        && !filters.board.visible(docket_core::graph::State::Closed))
                {
                    return None;
                }
            }
            if p.page.is_none()
                && let Some(name) = &p.document
                && !docket_core::graph::drawer_documents(&repo.root, id)
                    .is_ok_and(|files| files.contains(name))
            {
                return None;
            }
        }
        let decision = match &p.combined {
            Some(Row::Question(root, _) | Row::Pull(root, _)) => locate(root)?,
            Some(Row::List) | None => index,
        };
        let ledger_index = self.ledger_destination(&p.ledger, index)?;
        let questions = self.repo_questions(decision);
        let question = match &p.combined {
            Some(Row::Question(_, id)) => Some(id),
            _ => p.engaged.as_ref().or(p.question.as_ref()),
        };
        if let Some(id) = question
            && !p.ledger.listing()
            && matches!(p.decision, Screen::Questions | Screen::Evidence)
        {
            questions.iter().find(|q| {
                q.header.id == *id
                    && if p.answers == crate::answered::State::Detail {
                        q.header.status == docket_core::question::State::Answered
                    } else {
                        crate::questions::waiting(q)
                    }
            })?;
        }
        if let Some(url) = &p.pull
            && !p.ledger.listing()
            && p.decision.pulls()
        {
            self.pulls
                .waiting(&self.model.as_ref()?.repos.get(decision)?.root, questions)?
                .find(|(u, _, _, _)| u == url)?;
        }
        Some(Destination {
            index,
            page: self.history_page(ticket_index, p.page.as_deref(), false)?,
            preview: self.history_page(decision, p.preview.as_deref(), true)?,
            step_page: self.history_page(ledger_index, p.step_page.as_deref(), true)?,
        })
    }
    fn ledger_destination(
        &self,
        visit: &crate::view::needs_you::Visit,
        fallback: usize,
    ) -> Option<usize> {
        let Some(root) = crate::view::needs_you::Panel::visit_root(visit) else {
            return Some(fallback);
        };
        self.model
            .as_ref()?
            .active_projects()
            .find(|(_, project)| project.root == root)
            .map(|(index, _)| index)
    }
    fn restore_entry(&mut self, entry: &Entry, dest: Destination) -> Result<(), String> {
        self.selection.clear();
        let p = &entry.place;
        if self.repo != dest.index {
            self.save_view();
            self.repo = dest.index;
            self.apply_transition(Nav::Switch, None)?;
        }
        self.restore_scope(p.combined.as_ref());
        if let crate::scope::Scope::All(all) = &mut self.scope {
            all.filters = entry.filters.clone();
            if let Some(root) = &p.ticket_root
                && !self.target_project(root)
            {
                return Err("Ticket project unavailable".into());
            }
        } else {
            self.filters.insert(p.root.clone(), entry.filters.clone());
        }
        self.search = None;
        self.restore_finder(p)?;
        self.graph.restore_map(&entry.map);
        if p.finder.graph() {
            self.selected = self.graph.current_epic();
        }
        self.restore_decision(p)?;
        self.desk.needs_you = entry.ledger.position();
        self.restore_ledger_mail();
        self.inbox.answers = crate::answered::Panel::restore(&entry.answers);
        self.desk.preview = dest.preview;
        self.restore_reader(p)?;
        self.desk.step_preview = dest.step_page;
        self.steps.focus.clone_from(&p.step_focus);
        self.resize_desk();
        self.evidence = dest.page;
        self.scroll = entry.scroll.copy();
        self.list_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(entry.list);
        self.go.scroll.set_offset(entry.go);
        self.steps.scroll.set_offset(entry.steps);
        self.graph.framing = entry.camera;
        self.time_view = entry.timeline;
        Ok(())
    }
    fn restore_finder(&mut self, p: &Place) -> Result<(), String> {
        let finder = match p.finder {
            Screen::Backlog => Nav::ShowBacklog,
            Screen::Graph => Nav::ShowGraph,
            Screen::List => Nav::ShowList,
            Screen::Timeline => Nav::ShowTimeline,
            Screen::Triage => Nav::ShowTriage,
            Screen::Dashboard => Nav::Home,
            Screen::BacklogReading
            | Screen::BacklogDocument
            | Screen::Reading
            | Screen::Document
            | Screen::GraphReading
            | Screen::GraphDocument
            | Screen::Questions
            | Screen::Steps
            | Screen::Evidence
            | Screen::TimelineReading
            | Screen::TimelineDocument
            | Screen::TriageReading
            | Screen::TriageDocument
            | Screen::Pulls
            | Screen::PullReading
            | Screen::Go
            | Screen::GoReading
            | Screen::ListReading
            | Screen::ListDocument => return Err("Not a ticket view".into()),
        };
        if !self.watched() {
            self.apply_transition(finder, p.epic.as_deref())?;
        }
        Ok(())
    }
    fn restore_decision(&mut self, p: &Place) -> Result<(), String> {
        use desk::Event as Pane;
        self.viewer = None;
        self.desk.image_question = None;
        // Rebuild the return destination before covering it with a reader.
        self.layout(Pane::Wide);
        self.layout(Pane::Decisions);
        if matches!(
            p.layout,
            desk::State::Focused | desk::State::ReadingFromFocus
        ) {
            self.layout(Pane::Focus);
        } else if !p.layout.decisions() {
            self.layout(Pane::Tickets);
        }
        let tab = if p.decision.pulls() {
            Nav::ShowPulls
        } else if matches!(p.decision, Screen::Go | Screen::GoReading) {
            Nav::ShowGo
        } else if p.decision == Screen::Steps {
            Nav::ShowSteps
        } else {
            Nav::ShowQuestions
        };
        let mut decision = navigation::step(self.desk.decision, tab)
            .map_err(|e| format!("{e:?}"))?
            .to;
        if p.decision != decision {
            let select = if p.decision == Screen::Evidence {
                Nav::Inspect
            } else {
                Nav::Pick
            };
            decision = navigation::step(decision, select)
                .map_err(|e| format!("{e:?}"))?
                .to;
        }
        self.desk.decision = decision;
        self.desk.mail.active = p.messages;
        self.desk.answers = p.answers;
        self.desk.question.clone_from(&p.question);
        self.desk.engaged.clone_from(&p.engaged);
        self.desk.pull.clone_from(&p.pull);
        Ok(())
    }
    fn restore_reader(&mut self, p: &Place) -> Result<(), String> {
        if let Some(ticket) = &p.ticket {
            let select = if p.finder.graph() {
                Nav::Toggle
            } else {
                Nav::Pick
            };
            self.apply_transition(select, Some(ticket))?;
            if let Some(name) = &p.document {
                self.apply_transition(Nav::OpenDocument, Some(name))?;
            }
        }
        Ok(())
    }
    pub(super) fn back_to_answers(&mut self, cx: &mut Context<Self>) {
        let previous = self
            .history
            .position
            .checked_sub(1)
            .and_then(|i| self.history.entries.get(i));
        if previous.is_some_and(|e| {
            e.place.answers == crate::answered::State::List
                && e.place.decision == Screen::Questions
                && self.checkout_root() == Some(&e.place.root)
        }) {
            self.travel(NavigationDirection::Back, cx);
        } else {
            self.show_answers(cx);
        }
    }
    pub(super) fn travel(&mut self, direction: NavigationDirection, cx: &mut Context<Self>) {
        self.flush_wheel();
        self.finish_visit();
        let mut history = std::mem::take(&mut self.history);
        let current = history.position;
        let target = match direction {
            NavigationDirection::Back => (0..current)
                .rev()
                .find_map(|i| Some((i, self.destination(history.entries.get(i)?)?))),
            NavigationDirection::Forward => (current.saturating_add(1)..history.len())
                .find_map(|i| Some((i, self.destination(history.entries.get(i)?)?))),
        };
        if let Some((position, dest)) = target {
            let event = if position < current {
                Event::GoBack
            } else if position.saturating_add(1) == history.len() {
                Event::ToTip
            } else {
                Event::GoForward
            };
            let from = self.current();
            if let Ok(next) = step(history.state(), event)
                && let Some(old) = history.entries.get_mut(current)
                && let Some(snapshot) = self.entry()
            {
                *old = snapshot;
                if let Some(entry) = history.entries.get(position)
                    && self.restore_entry(entry, dest).is_ok()
                {
                    self.picker.dismiss();
                    history.position = position;
                    self.record(docket_wire::Detail::Navigation(docket_wire::Transition {
                        state: format!("{from:?}"),
                        event: if next.effects.contains(&Effect::Earlier) {
                            "GoBack"
                        } else {
                            "GoForward"
                        }
                        .into(),
                        next: format!("{:?}", self.current()),
                        refused: None,
                        target: Some(crate::model::name(&entry.place.root)),
                    }));
                    cx.notify();
                }
            }
        }
        self.history = history;
    }
    pub(super) fn history_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(docket_platform::Shortcut::History(direction)) =
            docket_platform::shortcut(cx, &e.keystroke)
        else {
            return;
        };
        cx.stop_propagation();
        w.prevent_default();
        self.travel(direction, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reselecting_after_back_preserves_the_forward_branch() {
        let next = step(State::Back, Event::SamePlace).expect("no change");
        assert_eq!(next.to, State::Back);
        assert_eq!(next.effects, []);
        assert!(step(next.to, Event::ToTip).is_ok());
    }

    #[test]
    fn only_a_new_visit_off_the_tip_discards_forward_places() {
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                assert_eq!(result, row.result);
                assert_eq!(
                    result.is_ok_and(|s| s.effects.contains(&Effect::Truncate)),
                    from == State::Back && row.event == Event::Visit
                );
                assert_eq!(
                    result.is_err(),
                    from == State::AtTip && matches!(row.event, Event::GoForward | Event::ToTip)
                );
            }
        }
    }
}
