//! Layout is orthogonal to navigation: shrinking never sends a view-change event.
use crate::{Shell, navigation, theme::Theme};
use gpui::px;

docket_fsm::machine! {
    states { SplitTickets, SplitDecisions, Focused, NarrowTickets, NarrowDecisions, NarrowFocused, SplitReading, ReadingFromFocus, NarrowReading, NarrowReadingFromFocus }
    events { Tickets, Decisions, Focus, Narrow, Wide, Read, Return }
    effects { }
    refusals { NotWide }
    transitions {
        SplitTickets | SplitDecisions + Tickets => SplitTickets;
        SplitTickets | SplitDecisions | Focused + Decisions => SplitDecisions;
        SplitTickets | SplitDecisions + Focus => Focused;
        Focused + Focus => SplitTickets;
        Focused + Tickets => Focused;
        NarrowTickets | NarrowDecisions + Tickets => NarrowTickets;
        NarrowFocused + Tickets => NarrowFocused;
        NarrowTickets | NarrowDecisions | NarrowFocused + Decisions => NarrowDecisions;
        SplitTickets | NarrowTickets + Narrow => NarrowTickets;
        SplitDecisions | NarrowDecisions + Narrow => NarrowDecisions;
        Focused | NarrowFocused + Narrow => NarrowFocused;
        SplitTickets | NarrowTickets + Wide => SplitTickets;
        SplitDecisions | NarrowDecisions + Wide => SplitDecisions;
        Focused | NarrowFocused + Wide => Focused;

        SplitTickets | SplitDecisions | SplitReading + Read => SplitReading;
        Focused | ReadingFromFocus + Read => ReadingFromFocus;
        NarrowTickets | NarrowDecisions | NarrowReading + Read => NarrowReading;
        NarrowFocused | NarrowReadingFromFocus + Read => NarrowReadingFromFocus;
        SplitReading | NarrowReading + Narrow => NarrowReading;
        ReadingFromFocus | NarrowReadingFromFocus + Narrow => NarrowReadingFromFocus;
        SplitReading | NarrowReading + Wide => SplitReading;
        ReadingFromFocus | NarrowReadingFromFocus + Wide => ReadingFromFocus;
        SplitTickets | SplitDecisions | SplitReading + Return => SplitTickets;
        Focused | ReadingFromFocus + Return => Focused;
        NarrowTickets | NarrowDecisions | NarrowReading + Return => NarrowTickets;
        NarrowFocused | NarrowReadingFromFocus + Return => NarrowFocused;
        SplitReading | ReadingFromFocus + Tickets => SplitTickets;
        SplitReading | ReadingFromFocus + Decisions => SplitDecisions;
        SplitReading | ReadingFromFocus + Focus => Focused;
        NarrowReading | NarrowReadingFromFocus + Tickets => NarrowTickets;
        NarrowReading | NarrowReadingFromFocus + Decisions => NarrowDecisions;
    }
    refuse { NarrowTickets | NarrowDecisions | NarrowFocused | NarrowReading | NarrowReadingFromFocus + Focus => NotWide; }
}

impl State {
    pub(super) fn split(self) -> bool {
        matches!(
            self,
            Self::SplitTickets | Self::SplitDecisions | Self::SplitReading | Self::ReadingFromFocus
        )
    }
    pub(super) fn reading(self) -> bool {
        matches!(
            self,
            Self::SplitReading
                | Self::ReadingFromFocus
                | Self::NarrowReading
                | Self::NarrowReadingFromFocus
        )
    }
    pub(super) fn decisions(self) -> bool {
        matches!(self, Self::SplitDecisions | Self::NarrowDecisions)
    }
    pub(super) fn narrow(self) -> bool {
        matches!(
            self,
            Self::NarrowTickets
                | Self::NarrowDecisions
                | Self::NarrowFocused
                | Self::NarrowReading
                | Self::NarrowReadingFromFocus
        )
    }
}

// Only inactive checkouts live here. The ticket reader closes on switch;
// the finder and the decision beneath the reader keep their places.
pub(super) struct RepoView {
    finder: navigation::State,
    epic: Option<String>,
    graph: crate::graph::Viewport,
    list: gpui::UniformListScrollHandle,
    scroll: crate::control::Scroll,
    desk: Desk,
    pub(super) go: crate::go::Panel,
}

#[derive(Clone)]
pub(super) struct Desk {
    pub layout: State,
    pub decision: navigation::State,
    pub question: Option<String>,
    pub mail: crate::view::messages::Panel,
    pub needs_you: crate::view::needs_you::Panel,
    /// Results is selected: a view of Questions.
    pub results: bool,
    pub answers: crate::answered::State,
    pub engaged: Option<String>,
    pub preview: crate::evidence::Evidence,
    pub step_preview: crate::evidence::Evidence,
    return_to_decisions: bool,
    pub image_question: Option<String>,
    covered_image: Option<(crate::viewer::Viewer, Option<String>)>,
    pub pull: Option<String>,
}
impl Default for Desk {
    fn default() -> Self {
        Self {
            layout: State::SplitTickets,
            decision: navigation::State::Questions,
            question: None,
            mail: crate::view::messages::Panel::default(),
            needs_you: crate::view::needs_you::Panel::default(),
            results: false,
            answers: crate::answered::State::Waiting,
            engaged: None,
            preview: crate::evidence::Evidence::default(),
            step_preview: crate::evidence::Evidence::default(),
            return_to_decisions: false,
            image_question: None,
            covered_image: None,
            pull: None,
        }
    }
}
impl Shell {
    pub(super) fn pane(&mut self, event: Event) -> Result<(), String> {
        if self.watched() && event != Event::Decisions {
            return Err("Watched for pull requests only.".into());
        }
        let next = step(self.desk.layout, event)
            .map_err(|_reason| "Use Tickets or Decisions in a narrow window.")?;
        self.begin_visit();
        self.uncover()?;
        self.desk.step_preview.clear();
        self.set_layout(next.to);
        Ok(())
    }
    pub(super) fn uncover(&mut self) -> Result<(), String> {
        if self.desk.layout.reading() {
            if self.screen.document() {
                self.apply_transition(navigation::Event::Back, None)?;
            }
            self.apply_transition(navigation::Event::Close, None)?;
        }
        Ok(())
    }
    pub(super) fn open_decision_ticket(&mut self, id: &str) -> Result<(), String> {
        let event = if self.screen.graph() {
            navigation::Event::Toggle
        } else {
            navigation::Event::Pick
        };
        self.pointer_transition(event, Some(id.to_owned()))?;
        self.desk.return_to_decisions = true;
        Ok(())
    }
    pub(super) fn route_reader(&mut self, event: navigation::Event, next: navigation::State) {
        use navigation::Event as Nav;
        self.desk.step_preview.clear();
        let reading = self.desk.layout.reading();
        let from_go = self.desk.decision == navigation::State::GoReading;
        if from_go
            && !next.drawer()
            && let Ok(closed) = navigation::step(self.desk.decision, Nav::Close)
        {
            self.desk.decision = closed.to;
        }
        let from_card = !next.drawer() && std::mem::take(&mut self.desk.return_to_decisions);
        let pane = if (from_go || from_card) && event == Nav::Close && !next.drawer() {
            Event::Decisions
        } else if event == Nav::Switch {
            if !reading {
                return;
            }
            Event::Decisions
        } else if next.drawer() {
            Event::Read
        } else if reading {
            Event::Return
        } else {
            Event::Tickets
        };
        if !reading && pane == Event::Read {
            self.desk.covered_image = self
                .viewer
                .take()
                .map(|viewer| (viewer, self.desk.image_question.take()));
        } else if reading && pane != Event::Read {
            (self.viewer, self.desk.image_question) = self
                .desk
                .covered_image
                .take()
                .map_or((None, None), |(viewer, question)| (Some(viewer), question));
        } else if reading && matches!(event, Nav::Pick | Nav::Toggle) {
            self.viewer = None;
        }
        self.layout(pane);
    }
    pub(super) fn finder(&self) -> navigation::State {
        // The navigation table already maps every ticket and document back to its finder.
        navigation::step(self.screen, navigation::Event::Switch).map_or(self.screen, |step| step.to)
    }
    pub(super) fn finder_visible(&self) -> bool {
        self.tickets_visible()
            && !self.desk.step_preview.is_open()
            && !(self.desk.layout.narrow() && self.desk.layout.reading())
    }
    pub(super) fn reader_return(&self) -> Option<String> {
        let layout = self.desk.layout;
        if !layout.reading() {
            return None;
        }
        if self.screen.document() {
            return Some("Ticket".into());
        }
        if self.desk.decision == navigation::State::GoReading {
            return Some("Go".into());
        }
        let destination = step(layout, Event::Return).map_or(layout, |next| next.to);
        Some(if destination.narrow() {
            format!("{:?}", self.finder())
        } else if destination == State::Focused {
            "Focused".into()
        } else {
            format!("{:?}", self.desk.decision)
        })
    }
    pub(super) fn watched(&self) -> bool {
        !self.all_projects()
            && self
                .model
                .as_ref()
                .and_then(|m| m.repos.get(self.repo))
                .is_some_and(crate::model::Checkout::watched)
    }
    pub(super) fn checkout_root(&self) -> Option<&std::path::Path> {
        Some(&self.model.as_ref()?.repos.get(self.repo)?.root)
    }
    pub(super) fn question_view(&self, root: &std::path::Path) -> Option<&crate::questions::Inbox> {
        if self.inbox_root() == Some(root) {
            return Some(&self.inbox);
        }
        self.inboxes.get(root)
    }
    pub(super) fn question_view_mut(
        &mut self,
        root: &std::path::Path,
    ) -> Option<(&mut crate::questions::Inbox, Option<&mut Desk>)> {
        if self.inbox_root() == Some(root) {
            return Some((&mut self.inbox, Some(&mut self.desk)));
        }
        Some((
            self.inboxes.get_mut(root)?,
            self.views.get_mut(root).map(|view| &mut view.desk),
        ))
    }
    pub(super) fn change_repo(&mut self, index: usize) {
        self.begin_visit();
        self.save_view();
        self.repo = index;
    }
    pub(super) fn save_view(&mut self) {
        use std::mem::take;
        self.restore_scope(None);
        let Some(root) = self.checkout_root().map(std::path::Path::to_owned) else {
            return;
        };
        let finder = self.finder();
        if finder.graph() {
            self.cancel_gesture();
            self.graph.dismiss_batch();
            self.graph
                .apply(navigation::Event::Close, None, &mut self.selected);
            self.graph.invalidate();
        }
        self.search = None;
        let mut desk = take(&mut self.desk);
        if desk.decision == navigation::State::GoReading
            && let Ok(next) = navigation::step(desk.decision, navigation::Event::Switch)
        {
            desk.decision = next.to;
        }
        self.desk.layout = desk.layout;
        self.desk.decision = desk.decision;
        desk.covered_image = None;
        desk.image_question = None;
        let mut scroll = take(&mut self.scroll);
        self.scroll.notices = take(&mut scroll.notices);
        self.inboxes.insert(root.clone(), take(&mut self.inbox));
        self.views.insert(
            root,
            RepoView {
                finder,
                epic: finder.graph().then(|| self.selected.clone()).flatten(),
                graph: take(&mut self.graph),
                list: take(&mut self.list_scroll),
                scroll,
                desk,
                go: take(&mut self.go),
            },
        );
    }
    pub(super) fn restore_view(&mut self) -> Result<(), String> {
        let event = navigation::Event::Switch;
        self.viewer = None;
        let root = self.checkout_root().map(std::path::Path::to_owned);
        self.inbox = root
            .as_ref()
            .and_then(|r| self.inboxes.remove(r))
            .unwrap_or_default();
        if let Some(mut view) = root.and_then(|root| self.views.remove(&root)) {
            view.desk.layout = self.desk.layout;
            view.scroll.notices = std::mem::take(&mut self.scroll.notices);
            self.screen = view.finder;
            self.selected = view.epic;
            self.graph = view.graph;
            self.list_scroll = view.list;
            self.scroll = view.scroll;
            self.desk = view.desk;
            self.go = view.go;
            self.refresh_evidence();
        } else {
            self.desk.decision = navigation::step(self.desk.decision, event)
                .map_err(|e| format!("{e:?}"))?
                .to;
        }
        if self.watched() {
            self.layout(Event::Decisions);
            if !self.desk.decision.pulls() {
                self.desk.decision =
                    navigation::step(self.desk.decision, navigation::Event::ShowPulls)
                        .map_err(|e| format!("{e:?}"))?
                        .to;
            }
        }
        if self.desk.decision.pulls() {
            self.pulls.navigate(event);
        }
        Ok(())
    }
    fn route_scope(
        &mut self,
        event: navigation::Event,
        target: Option<&str>,
    ) -> Result<(), String> {
        use navigation::Event as Nav;
        if self.all_projects()
            && matches!(
                event,
                Nav::ShowQuestions | Nav::ShowPulls | Nav::ShowSteps | Nav::ShowGo
            )
        {
            if let Some(id) = target {
                if matches!(event, Nav::ShowQuestions | Nav::ShowPulls) {
                    self.leave_all();
                    return Ok(());
                }
                // IDs are checkout-local. A missing or ambiguous target needs the chooser.
                if let Some(index) = self.decision_owner(event, id) {
                    self.change_repo(index);
                    return self.transition(Nav::Switch, None);
                }
            }
            self.set_row(crate::scope::Row::List);
            self.desk.pull = None;
            self.desk.preview.clear();
            self.desk.question = None;
            self.desk.engaged = None;
        }
        Ok(())
    }
    fn decision_owner(&self, event: navigation::Event, id: &str) -> Option<usize> {
        let mut hits = self
            .model
            .as_ref()?
            .active_projects()
            .filter_map(|(i, checkout)| {
                let repo = checkout.readable()?;
                let found = (event == navigation::Event::ShowSteps
                    && self.owner_rows(i).iter().any(|step| step.id == id))
                    || (event == navigation::Event::ShowGo && repo.get(id).is_some());
                found.then_some(i)
            });
        hits.next().filter(|_| hits.next().is_none())
    }
    pub(super) fn decision_transition(
        &mut self,
        event: navigation::Event,
        target: Option<String>,
    ) -> Result<(), String> {
        use navigation::{Effect, Event as Nav};
        self.route_scope(event, target.as_deref())?;
        let from = self.current();
        let previous = self.desk.decision;
        let next = navigation::step(previous, event).map_err(|e| format!("{e:?}"))?;
        if !self.all_projects() && self.watched() && !next.to.pulls() {
            return Err("Watched for pull requests only.".into());
        }
        if !next.effects.contains(&Effect::Respond) {
            self.begin_visit();
        }
        self.uncover()?;
        if self.decision_image()
            && matches!(
                event,
                Nav::ShowQuestions | Nav::ShowSteps | Nav::ShowPulls | Nav::ShowGo
            )
        {
            self.viewer = None;
            self.desk.image_question = None;
        }
        self.show_decision_state(event, next.to);
        if event == Nav::ShowSteps && !self.all_projects() {
            self.steps.focus(target.clone());
        } else if event == Nav::ShowQuestions {
            let answered = target.as_ref().filter(|id| {
                self.questions().iter().any(|q| {
                    &q.header.id == *id && q.header.status == docket_core::question::State::Answered
                })
            });
            if self.desk.answers != crate::answered::State::Waiting {
                self.desk.question = None;
                self.desk.engaged = None;
                self.desk.preview.clear();
            }
            if let Some(id) = answered {
                self.inbox.finish_receipt(id);
                self.answer_view(crate::answered::Event::Open);
            } else {
                self.answer_view(crate::answered::Event::Questions);
            }
        }
        // Switching tabs resumes the other tab's selection; reselecting Pull requests returns to its list.
        if next.to.pulls() {
            self.pulls.navigate(event);
            if next.effects.contains(&Effect::Select) {
                self.desk.pull.clone_from(&target);
                self.scroll.pull_card = gpui::ScrollHandle::default();
            } else if previous.pulls() {
                self.set_row(crate::scope::Row::List);
                self.desk.pull = None;
            } else if self.desk.pull.is_some() {
                self.desk.decision = navigation::step(next.to, Nav::Pick)
                    .map_err(|e| format!("{e:?}"))?
                    .to;
            }
        } else if next.to == navigation::State::GoReading {
            let pick = if self.screen.graph() {
                Nav::Toggle
            } else {
                Nav::Pick
            };
            self.apply_transition(pick, target.as_deref())?;
        } else if event == Nav::ShowQuestions
            && target.is_none()
            && (previous.pulls()
                || matches!(
                    previous,
                    navigation::State::Go | navigation::State::GoReading | navigation::State::Steps
                ))
        {
            if self.desk.preview.is_open() {
                self.desk.decision = navigation::step(next.to, Nav::Inspect)
                    .map_err(|e| format!("{e:?}"))?
                    .to;
            }
        } else if !matches!(next.to, navigation::State::Go | navigation::State::Steps) {
            if next.effects.contains(&Effect::Clear) || next.effects.contains(&Effect::Preview) {
                self.desk.engaged = None;
                self.desk.question.clone_from(&target);
                if event == Nav::ShowQuestions
                    && target.is_some()
                    && self.desk.answers == crate::answered::State::Waiting
                {
                    self.scroll.questions = gpui::ScrollHandle::default();
                }
            }
            if !next.effects.contains(&Effect::Respond) {
                self.desk.preview.clear();
            }
        }
        let hit = target.or_else(|| crate::control::control(event).map(str::to_owned));
        if self.source == "click" {
            self.click(hit.as_deref());
        }
        self.log_transition(from, event, hit, None);
        Ok(())
    }
    fn show_decision_state(&mut self, event: navigation::Event, screen: navigation::State) {
        use navigation::Event as Nav;
        self.layout(Event::Decisions);
        self.desk.step_preview.clear();
        self.desk.mail.active = false;
        self.desk.results = false;
        self.desk.decision = screen;
        if matches!(
            event,
            Nav::ShowQuestions | Nav::ShowSteps | Nav::ShowPulls | Nav::ShowGo
        ) {
            self.desk.needs_you.inspect();
        }
    }
    pub(super) fn layout(&mut self, event: Event) {
        if let Ok(next) = step(self.desk.layout, event) {
            self.set_layout(next.to);
        }
    }
    fn set_layout(&mut self, layout: State) {
        self.desk.layout = layout;
        if !self.split_visible() {
            self.cancel_divider();
        }
    }
    pub(super) fn resize_desk(&mut self) {
        self.layout(if self.narrow_window() {
            Event::Narrow
        } else {
            Event::Wide
        });
    }
    pub(super) fn saved_columns_view(&self) -> bool {
        let repos = self.ticket_repos();
        (self.saved_board || (!repos.is_empty() && repos.iter().all(|repo| repo.board_active())))
            && self.machines.selected.is_none()
            && !self.watched()
            && (self.home_finder() || self.screen.list() || self.screen.graph())
    }
    pub(super) fn board_page(&self) -> bool {
        self.saved_columns_view() && self.settings.is_none() && self.home_finder()
    }
    pub(super) fn decisions_visible(&self) -> bool {
        !self.desk.layout.reading()
            && (self.desk.layout.decisions() || (self.desk.layout.split() && !self.board_page()))
    }
    pub(super) fn questions_visible(&self) -> bool {
        self.decisions_visible()
            && matches!(
                self.desk.decision,
                navigation::State::Questions | navigation::State::Evidence
            )
    }
    pub(super) fn tickets_visible(&self) -> bool {
        !self.watched() && self.desk.layout != State::NarrowDecisions
    }
    pub(super) fn narrow_window(&self) -> bool {
        self.size.width < px(860.)
    }
    pub(super) fn split_visible(&self) -> bool {
        if self.machines.selected.is_some() {
            return !self.narrow_window() && self.machines.split();
        }
        !self.watched() && !self.board_page() && self.desk.layout.split()
    }
    pub(super) fn current(&self) -> navigation::State {
        if self.desk.layout.decisions() {
            self.desk.decision
        } else {
            self.screen
        }
    }
    /// Window-relative drag coordinate, independent of panel decoration.
    pub(super) fn split_x(&self) -> u32 {
        self.divider.width(u32::from(self.size.width))
    }
    pub(super) fn single_width(&self) -> u32 {
        u32::from(self.size.width).saturating_sub(Theme::SINGLE_TRIM)
    }
    pub(super) fn ticket_frame_width(&self) -> u32 {
        self.split_x().saturating_sub(Theme::SPLIT_TRIM)
    }
    pub(super) fn ticket_width(&self) -> u32 {
        if self.split_visible() {
            self.ticket_frame_width().saturating_sub(Theme::BORDERS)
        } else {
            self.single_width()
        }
    }
    pub(super) fn decision_width(&self) -> u32 {
        if self.board_page() {
            self.single_width().min(638)
        } else if self.split_visible() {
            u32::from(self.size.width)
                .saturating_sub(self.split_x())
                .saturating_sub(Theme::SPLIT_TRIM + Theme::BORDERS)
        } else {
            self.single_width()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resize_round_trip_preserves_focus_and_active_side() {
        for row in TABLE {
            for &from in row.from {
                assert_eq!(
                    step(from, row.event).is_err(),
                    from.narrow() && row.event == Event::Focus
                );
                if !from.narrow() {
                    let small = step(from, Event::Narrow).expect("shrink").to;
                    assert_eq!(step(small, Event::Wide).expect("grow").to, from);
                }
            }
        }
    }
}
