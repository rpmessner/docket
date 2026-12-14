//! The shell is the live entry. Freeze its offsets only when leaving it.
use crate::{Event as Nav, Shell, State as Screen, desk, evidence::Evidence, navigation};
use gpui::{Context, NavigationDirection, Pixels, Point, Window};
use std::{collections::VecDeque, path::PathBuf};

const LIMIT: usize = 200;

docket_fsm::machine! {
    states { AtTip, Back }
    events { Visit, GoBack, GoForward, ToTip }
    effects { Truncate, Append, Earlier, Later }
    refusals { NoForward }
    transitions {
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
    finder: Screen,
    layout: desk::State,
    decision: Screen,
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
    scroll: crate::control::Scroll,
    list: Point<Pixels>,
    answers: crate::answered::Position,
    go: Point<Pixels>,
    camera: Option<crate::graph::Camera>,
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
        if before.place == after.place {
            return;
        }
        if let Some(current) = self.entries.get_mut(self.position) {
            *current = before;
        } else {
            self.entries.push_back(before);
        }
        let Ok(next) = step(self.state(), Event::Visit) else {
            return;
        };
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
}

impl Shell {
    fn entry(&self) -> Option<Entry> {
        if self.all_projects() {
            return None;
        }
        let place = Place {
            root: self.checkout_root()?.to_owned(),
            finder: self.finder(),
            // Width is a property of the current window, not a visit.
            layout: desk::step(self.desk.layout, desk::Event::Wide)
                .map_or(self.desk.layout, |s| s.to),
            decision: self.desk.decision,
            answers: self.desk.answers,
            epic: self.screen.graph().then(|| self.selected.clone()).flatten(),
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
            scroll: self.scroll.copy(),
            list: self.list_scroll.0.borrow().base_handle.offset(),
            answers: self.inbox.answers.position(),
            go: self.go.scroll.offset(),
            camera: self.graph.manual,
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
    fn destination(&self, p: &Place) -> Option<Destination> {
        let index = self
            .model
            .as_ref()?
            .repos
            .iter()
            .position(|r| r.root == p.root)?;
        let checkout = self.model.as_ref()?.repos.get(index)?;
        if checkout.watched() && (!p.decision.pulls() || !p.layout.decisions()) {
            return None;
        }
        if !checkout.lists_pulls() {
            return None;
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
                let filters = self.filters.get(&p.root).cloned().unwrap_or_default();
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
        let questions = self.repo_questions(index);
        if let Some(id) = p.engaged.as_ref().or(p.question.as_ref())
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
            && p.decision.pulls()
        {
            self.pulls
                .waiting(&p.root, questions)?
                .find(|(u, _, _)| u == url)?;
        }
        Some(Destination {
            index,
            page: self.history_page(index, p.page.as_deref(), false)?,
            preview: self.history_page(index, p.preview.as_deref(), true)?,
        })
    }
    fn restore_entry(&mut self, entry: &Entry, dest: Destination) -> Result<(), String> {
        use desk::Event as Pane;
        self.selection.clear();
        let p = &entry.place;
        self.leave_all();
        if self.repo != dest.index {
            self.save_view();
            self.repo = dest.index;
            self.apply_transition(Nav::Switch, None)?;
        }
        let finder = match p.finder {
            Screen::Backlog => Nav::ShowBacklog,
            Screen::Graph => Nav::ShowGraph,
            Screen::List => Nav::ShowList,
            Screen::Timeline => Nav::ShowTimeline,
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
        self.desk.answers = p.answers;
        self.inbox.answers = crate::answered::Panel::restore(&entry.answers);
        self.desk.question.clone_from(&p.question);
        self.desk.engaged.clone_from(&p.engaged);
        self.desk.pull.clone_from(&p.pull);
        self.desk.preview = dest.preview;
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
        self.resize_desk();
        self.evidence = dest.page;
        self.scroll = entry.scroll.copy();
        self.list_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(entry.list);
        self.go.scroll.set_offset(entry.go);
        self.graph.manual = entry.camera;
        self.time_view = entry.timeline;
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
                .find_map(|i| Some((i, self.destination(&history.entries.get(i)?.place)?))),
            NavigationDirection::Forward => (current.saturating_add(1)..history.len())
                .find_map(|i| Some((i, self.destination(&history.entries.get(i)?.place)?))),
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
    pub(super) fn history_button(
        &mut self,
        e: &gpui::MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let gpui::MouseButton::Navigate(direction) = e.button {
            cx.stop_propagation();
            self.travel(direction, cx);
        }
    }
    pub(super) fn history_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if e.keystroke.modifiers
            != (gpui::Modifiers {
                alt: true,
                ..Default::default()
            })
        {
            return;
        }
        let direction = match e.keystroke.key.as_str() {
            "left" => NavigationDirection::Back,
            "right" => NavigationDirection::Forward,
            _ => return,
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
