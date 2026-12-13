//! Layout is orthogonal to navigation: shrinking never sends a view-change event.
use crate::{Shell, navigation};
use gpui::px;

docket_fsm::machine! {
    states { SplitTickets, SplitDecisions, Focused, NarrowTickets, NarrowDecisions, NarrowFocused }
    events { Tickets, Decisions, Focus, Narrow, Wide }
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
    }
    refuse { NarrowTickets | NarrowDecisions | NarrowFocused + Focus => NotWide; }
}

impl State {
    pub(super) fn split(self) -> bool {
        matches!(self, Self::SplitTickets | Self::SplitDecisions)
    }
    pub(super) fn decisions(self) -> bool {
        matches!(self, Self::SplitDecisions | Self::NarrowDecisions)
    }
    pub(super) fn narrow(self) -> bool {
        matches!(
            self,
            Self::NarrowTickets | Self::NarrowDecisions | Self::NarrowFocused
        )
    }
}

#[derive(Clone)]
pub(super) struct Reading {
    pub repo: String,
    pub title: String,
    pub body: String,
}

#[derive(Clone)]
pub(super) struct Desk {
    pub layout: State,
    pub pinned: Option<Reading>,
    pub decision: navigation::State,
    pub question: Option<String>,
    pub engaged: Option<String>,
    pub preview: crate::evidence::Evidence,
    pub image_question: Option<String>,
    pub parked: Option<(navigation::State, Option<String>, Option<String>)>,
}
impl Default for Desk {
    fn default() -> Self {
        Self {
            pinned: None,
            layout: State::SplitTickets,
            decision: navigation::State::Questions,
            question: None,
            engaged: None,
            preview: crate::evidence::Evidence::default(),
            image_question: None,
            parked: None,
        }
    }
}
impl Shell {
    pub(super) fn pane(&mut self, event: Event) -> Result<(), String> {
        let next = step(self.desk.layout, event)
            .map_err(|_reason| "Use Tickets or Decisions in a narrow window.")?;
        if self.desk.layout.narrow()
            && ((event == Event::Tickets && self.screen.pulls())
                || (event == Event::Decisions && self.parked_pull().is_some()))
        {
            let parked = (self.screen, self.selected.clone(), self.document.clone());
            self.restore_parked();
            self.desk.parked = Some(parked);
        } else if event != Event::Decisions && self.screen.pulls() {
            self.restore_parked();
        }
        self.desk.layout = next.to;
        Ok(())
    }
    pub(super) fn change_repo(&mut self, index: usize) {
        if index != self.repo
            && self.desk.pinned.is_none()
            && let Some(root) = self.repo().map(|r| crate::model::name(&r.root))
        {
            // Freeze text, not executable controls: never route an old card's actions to the new checkout.
            let question = self.desk.engaged.as_ref().or(self.desk.question.as_ref());
            self.desk.pinned = if self.screen == navigation::State::PullReading
                || self.parked_pull() == Some(navigation::State::PullReading)
            {
                self.pull_reading(root)
            } else {
                self.repo_questions(self.repo)
                    .iter()
                    .find(|q| Some(&q.header.id) == question)
                    .map(|q| Reading {
                        repo: root,
                        title: q.header.title.clone(),
                        body: [
                            q.ask.clone(),
                            q.header.options.join(" · "),
                            q.header
                                .recommendation
                                .as_ref()
                                .map_or_else(String::new, |r| format!("Recommendation: {r}")),
                            if self.desk.decision == navigation::State::Evidence {
                                String::new()
                            } else {
                                q.evidence.join("\n")
                            },
                        ]
                        .into_iter()
                        .filter(|line| !line.is_empty())
                        .collect::<Vec<_>>()
                        .join("\n"),
                    })
            };
        }
        self.repo = index;
    }
    pub(super) fn dismiss_decision(&mut self) {
        self.desk.pinned = None;
        self.desk.question = None;
        self.desk.engaged = None;
        self.desk.decision = navigation::State::Questions;
        self.desk.preview.clear();
        if self.desk.image_question.take().is_some() || self.screen.pulls() {
            self.viewer = None;
        }
    }
    pub(super) fn decision_transition(
        &mut self,
        event: navigation::Event,
        target: Option<String>,
    ) -> Result<(), String> {
        use navigation::{Effect, Event as Nav};
        if self.desk.pinned.is_some() {
            return Err("Dismiss the previous repository’s decision first.".into());
        }
        let from = self.current();
        let next = navigation::step(self.desk.decision, event).map_err(|e| format!("{e:?}"))?;
        if self.screen.pulls() {
            self.restore_parked();
        }
        self.desk.parked = None;
        self.layout(Event::Decisions);
        self.desk.decision = next.to;
        if next.effects.contains(&Effect::Clear) || next.effects.contains(&Effect::Preview) {
            self.desk.engaged = None;
            self.desk.question.clone_from(&target);
            if event == Nav::ShowQuestions && target.is_some() {
                self.scroll.questions = gpui::ScrollHandle::default();
            }
        }
        if !next.effects.contains(&Effect::Respond) {
            self.desk.preview.clear();
        }
        let hit = target.or_else(|| crate::control::control(event).map(str::to_owned));
        if self.source == "click" {
            self.click(hit.as_deref());
        }
        self.log_transition(from, event, hit, None);
        Ok(())
    }
    pub(super) fn layout(&mut self, event: Event) {
        if let Ok(next) = step(self.desk.layout, event) {
            self.desk.layout = next.to;
        }
    }
    pub(super) fn resize_desk(&mut self) {
        if self.size.width >= px(860.) && self.parked_pull().is_some() {
            self.desk.parked = None;
        }
        self.layout(if self.size.width < px(860.) {
            Event::Narrow
        } else {
            Event::Wide
        });
    }
    pub(super) fn questions_visible(&self) -> bool {
        !self.screen.pulls() && (self.desk.layout.split() || self.desk.layout.decisions())
    }
    pub(super) fn tickets_visible(&self) -> bool {
        !self.screen.pulls() && self.desk.layout != State::NarrowDecisions
    }
    pub(super) fn current(&self) -> navigation::State {
        if self.questions_visible() && self.desk.layout.decisions() {
            self.desk.decision
        } else {
            self.screen
        }
    }
    pub(super) fn ticket_width(&self) -> u32 {
        let width = u32::from(self.size.width);
        if self.desk.layout.split() && !self.screen.pulls() {
            width.saturating_mul(65) / 100
        } else {
            width
        }
    }
    pub(super) fn parked_pull(&self) -> Option<navigation::State> {
        self.desk.parked.as_ref().map(|p| p.0).filter(|s| s.pulls())
    }
    pub(super) fn restore_parked(&mut self) {
        if let Some((screen, selected, document)) = self.desk.parked.take() {
            self.screen = screen;
            self.selected = selected;
            self.document = document;
            self.refresh_drawer();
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
