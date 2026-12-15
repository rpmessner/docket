//! Presentation only. The question on disk has already changed by Recorded.
use super::{Inbox, Question, Shell};
use gpui::{Context, Pixels};
use std::time::{Duration, Instant};

pub(super) const COLLAPSE: Duration = Duration::from_millis(200);
const HOLD: Duration = Duration::from_millis(1200);

docket_fsm::machine! {
    states { Open, Receipt, Leaving, Gone }
    events { Recorded, Elapsed, Reduced, Finished }
    effects { Hold, Collapse, Remove }
    refusals { OutOfOrder }
    transitions {
        Open + Recorded => Receipt / [Hold];
        Receipt + Elapsed => Leaving / [Collapse];
        Receipt + Reduced => Gone / [Remove];
        Leaving + Finished => Gone / [Remove];
    }
    refuse {
        Receipt | Leaving | Gone + Recorded => OutOfOrder;
        Open | Leaving | Gone + Elapsed => OutOfOrder;
        Open | Leaving | Gone + Reduced => OutOfOrder;
        Open | Receipt | Gone + Finished => OutOfOrder;
    }
}

pub(super) struct Exit {
    pub original: Question,
    pub label: String,
    pub height: Pixels,
    pub phase: State,
    pub remaining: f32,
    recorded: Instant,
}

impl Inbox {
    #[cfg(test)]
    pub(crate) fn remaining(&self, id: &str) -> Option<f32> {
        self.exits.get(id).map(|exit| exit.remaining)
    }
    pub(crate) fn phases(&self) -> std::collections::BTreeMap<String, String> {
        self.exits
            .iter()
            .map(|(id, exit)| (id.clone(), format!("{:?}", exit.phase)))
            .collect()
    }
    pub(super) fn recorded(&mut self, original: Question, label: String) {
        let id = original.header.id.clone();
        let exit = Exit {
            original,
            label,
            height: self.exits.get(&id).map_or_else(
                || self.heights.remove(&id).unwrap_or_default(),
                |previous| previous.height,
            ),
            phase: State::Open,
            remaining: 1.,
            recorded: Instant::now(),
        };
        self.exits.insert(id.clone(), exit);
        self.start = self.advance(&id, Event::Recorded).map(|delay| (id, delay));
    }
    fn advance(&mut self, id: &str, event: Event) -> Option<Duration> {
        let exit = self.exits.get_mut(id)?;
        let Ok(next) = step(exit.phase, event) else {
            return None;
        };
        exit.phase = next.to;
        match next.effects.first()? {
            Effect::Hold => Some(HOLD),
            Effect::Collapse => Some(COLLAPSE),
            Effect::Remove => {
                self.exits.remove(id);
                None
            }
        }
    }
}

impl Shell {
    pub(super) fn schedule_feedback(&mut self, cx: &mut Context<Self>) {
        let Some((id, mut delay)) = self.inbox.start.take() else {
            return;
        };
        let Some(exit) = self.inbox.exits.get(&id) else {
            return;
        };
        let token = exit.recorded;
        let Some(root) = self.inbox_root().map(std::path::Path::to_owned) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(delay).await;
                let Ok(Some(next)) = this.update(cx, |shell, cx| {
                    let (inbox, desk) = shell.question_view_mut(&root)?;
                    let exit = inbox.exits.get(&id)?;
                    if token != exit.recorded {
                        return None;
                    }
                    let event = if exit.phase == State::Leaving {
                        Event::Finished
                    } else if cx.reduce_motion() {
                        Event::Reduced
                    } else {
                        Event::Elapsed
                    };
                    if event != Event::Finished {
                        inbox.highlight = Some(token);
                    }
                    let next = inbox.advance(&id, event);
                    cx.notify();
                    let Some(desk) = desk else { return next };
                    if next.is_none() && desk.engaged.as_ref() == Some(&id) {
                        desk.engaged = None;
                    }
                    if next.is_none()
                        && desk.question.as_ref() == Some(&id)
                        && desk.decision == crate::State::Questions
                    {
                        desk.question = None;
                    }
                    next
                }) else {
                    break;
                };
                delay = next;
            }
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            drop(this.update(cx, |shell, cx| {
                if let Some((inbox, _)) = shell.question_view_mut(&root)
                    && inbox.highlight == Some(token)
                {
                    inbox.highlight = None;
                    cx.notify();
                }
            }));
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_recorded_answers_leave_and_reduced_motion_skips_collapse() {
        for row in TABLE {
            for &from in row.from {
                let expected = match (from, row.event) {
                    (State::Open, Event::Recorded) => Some(State::Receipt),
                    (State::Receipt, Event::Elapsed) => Some(State::Leaving),
                    (State::Receipt, Event::Reduced) | (State::Leaving, Event::Finished) => {
                        Some(State::Gone)
                    }
                    _ => None,
                };
                assert_eq!(
                    step(from, row.event).map(|s| s.to),
                    expected.ok_or(Refused::OutOfOrder)
                );
            }
        }
    }
}
