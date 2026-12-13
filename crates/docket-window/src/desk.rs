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
    pub content: Snapshot,
}
#[derive(Clone)]
pub(super) enum Snapshot {
    Pull(String),
    Question {
        id: String,
        blocks: std::sync::Arc<[crate::markdown::Block]>,
        preview: std::sync::Arc<[crate::markdown::Block]>,
    },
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
    pub pull: Option<String>,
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
            pull: None,
        }
    }
}
impl Shell {
    pub(super) fn pane(&mut self, event: Event) -> Result<(), String> {
        let next = step(self.desk.layout, event)
            .map_err(|_reason| "Use Tickets or Decisions in a narrow window.")?;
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
            self.desk.pinned = if self.desk.decision.pulls() {
                self.pull_reading(root)
            } else {
                self.repo_questions(self.repo)
                    .iter()
                    .find(|q| Some(&q.header.id) == question)
                    .map(|q| Reading {
                        repo: root,
                        title: q.header.title.clone(),
                        content: Snapshot::Question {
                            id: q.header.id.clone(),
                            preview: self.desk.preview.snapshot(),
                            blocks: crate::markdown::parse(
                                &[
                                    q.ask.clone(),
                                    q.header.options.join(" · "),
                                    q.header
                                        .recommendation
                                        .as_ref()
                                        .map_or_else(String::new, |r| {
                                            format!("Recommendation: {r}")
                                        }),
                                    if self.desk.decision == navigation::State::Evidence {
                                        String::new()
                                    } else {
                                        q.evidence.join("\n")
                                    },
                                ]
                                .into_iter()
                                .filter(|line| !line.is_empty())
                                .collect::<Vec<_>>()
                                .join("\n\n"),
                            )
                            .into(),
                        },
                    })
            };
        }
        self.repo = index;
    }
    pub(super) fn dismiss_decision(&mut self) {
        self.desk.pinned = None;
    }
    pub(super) fn reset_decisions(&mut self) -> Result<(), String> {
        let event = navigation::Event::Switch;
        self.desk.decision = navigation::step(self.desk.decision, event)
            .map_err(|e| format!("{e:?}"))?
            .to;
        self.desk.question = None;
        self.desk.engaged = None;
        self.desk.pull = None;
        self.desk.preview.clear();
        self.desk.image_question = None;
        self.viewer = None;
        self.scroll.questions = gpui::ScrollHandle::default();
        self.scroll.pulls = gpui::ScrollHandle::default();
        if self.desk.decision.pulls() {
            self.pulls.navigate(event);
        }
        Ok(())
    }
    pub(super) fn decision_transition(
        &mut self,
        event: navigation::Event,
        target: Option<String>,
    ) -> Result<(), String> {
        use navigation::{Effect, Event as Nav};
        let from = self.current();
        let previous = self.desk.decision;
        let next = navigation::step(previous, event).map_err(|e| format!("{e:?}"))?;
        self.layout(Event::Decisions);
        self.desk.decision = next.to;
        // Switching tabs resumes the other tab's selection; reselecting Pull requests returns to its list.
        if next.to.pulls() {
            self.pulls.navigate(event);
            if next.effects.contains(&Effect::Select) {
                self.desk.pull.clone_from(&target);
                self.scroll.pull_card = gpui::ScrollHandle::default();
            } else if previous.pulls() {
                self.desk.pull = None;
            } else if self.desk.pull.is_some() {
                self.desk.decision = navigation::step(next.to, Nav::Pick)
                    .map_err(|e| format!("{e:?}"))?
                    .to;
            }
        } else if event == Nav::ShowQuestions && target.is_none() && previous.pulls() {
            if self.desk.preview.is_open() {
                self.desk.decision = navigation::step(next.to, Nav::Inspect)
                    .map_err(|e| format!("{e:?}"))?
                    .to;
            }
        } else {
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
            if !next.to.split() {
                self.cancel_divider();
            }
        }
    }
    pub(super) fn resize_desk(&mut self) {
        self.layout(if self.size.width < px(860.) {
            Event::Narrow
        } else {
            Event::Wide
        });
    }
    pub(super) fn decisions_visible(&self) -> bool {
        self.desk.layout.split() || self.desk.layout.decisions()
    }
    pub(super) fn questions_visible(&self) -> bool {
        self.decisions_visible() && !self.desk.decision.pulls()
    }
    pub(super) fn tickets_visible(&self) -> bool {
        self.desk.layout != State::NarrowDecisions
    }
    pub(super) fn current(&self) -> navigation::State {
        if self.desk.layout.decisions() {
            self.desk.decision
        } else {
            self.screen
        }
    }
    pub(super) fn ticket_width(&self) -> u32 {
        let width = u32::from(self.size.width);
        if self.desk.layout.split() {
            self.divider.width(width)
        } else {
            width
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
