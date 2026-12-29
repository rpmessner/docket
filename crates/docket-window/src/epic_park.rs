use crate::{Shell, go::receipts, kit, theme::Theme};
use docket_core::{EpicRestoreReceipt, ParkedEpic, Repository, Role, Triage};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

docket_fsm::machine! {
    states { Idle, BringingBack, BroughtBack, Reparking, Refused }
    events { BringBack, Undo, Saved, Failed, Leave }
    effects { BringBackGroup, ReparkGroup, Clear }
    refusals { Unavailable }
    transitions {
        Idle | BroughtBack | Refused + BringBack => BringingBack / [BringBackGroup];
        BroughtBack + Undo => Reparking / [ReparkGroup];
        BringingBack + Saved => BroughtBack;
        Reparking + Saved => Idle;
        BringingBack | Reparking + Failed => Refused;
        BroughtBack | Refused + Leave => Idle / [Clear];
    }
    refuse {
        BringingBack | Reparking + BringBack => Unavailable;
        Idle | BringingBack | Reparking | Refused + Undo => Unavailable;
        Idle | BroughtBack | Refused + Saved => Unavailable;
        Idle | BroughtBack | Refused + Failed => Unavailable;
        Idle | BringingBack | Reparking + Leave => Unavailable;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Target {
    root: PathBuf,
    id: String,
}

pub(crate) struct Panel {
    state: State,
    target: Option<Target>,
    restore_receipt: Option<Box<EpicRestoreReceipt>>,
    brought: Option<(String, usize)>,
    problem: Option<&'static str>,
    skipped: Vec<String>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            state: State::Idle,
            target: None,
            restore_receipt: None,
            brought: None,
            problem: None,
            skipped: Vec::new(),
        }
    }
}

impl Panel {
    fn advance(&mut self, event: Event) -> Option<&'static [Effect]> {
        let Ok(next) = step(self.state, event) else {
            return None;
        };
        self.state = next.to;
        Some(next.effects)
    }

    pub(crate) fn leave_for(&mut self, event: crate::Event) {
        use crate::Event::{Home, ShowBacklog, ShowGraph, ShowList, ShowTriage, Switch};
        if matches!(
            event,
            Home | ShowBacklog | ShowGraph | ShowList | ShowTriage | Switch
        ) && self
            .advance(Event::Leave)
            .is_some_and(|fx| fx.contains(&Effect::Clear))
        {
            *self = Self::default();
        }
    }
}

impl Shell {
    fn undo_bring_back(&mut self, target: &Target, cx: &mut Context<Self>) {
        let panel = &mut self.epic_park;
        if panel.target.as_ref() != Some(target)
            || panel.restore_receipt.is_none()
            || !panel
                .advance(Event::Undo)
                .is_some_and(|fx| fx.contains(&Effect::ReparkGroup))
        {
            return;
        }
        let Some(receipt) = panel.restore_receipt.take() else {
            return;
        };
        panel.problem = None;
        Self::write_epic_park(
            target.clone(),
            None,
            move |root| receipt.undo(root, Role::Owner).map(|()| Saved::Reparked),
            cx,
        );
        cx.notify();
    }

    fn write_epic_park(
        target: Target,
        action: Option<Triage>,
        write: impl FnOnce(&Path) -> Result<Saved, docket_core::RepositoryError> + Send + 'static,
        cx: &Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let root = target.root.clone();
            let result = cx.background_spawn(async move { write(&root) }).await;
            drop(this.update(cx, |s, cx| {
                let event = if result.is_ok() {
                    Event::Saved
                } else {
                    Event::Failed
                };
                let panel = &mut s.epic_park;
                if panel.advance(event).is_none() {
                    return;
                }
                match result {
                    Ok(saved) => {
                        match saved {
                            Saved::Restored {
                                skipped,
                                restored,
                                receipt,
                            } => {
                                if let Some((_, count)) = panel.brought.as_mut() {
                                    *count = restored;
                                }
                                panel.skipped = skipped;
                                panel.restore_receipt = receipt;
                            }
                            Saved::Reparked => *panel = Panel::default(),
                        }
                        s.last_write = Some(Instant::now());
                        let address = s.model.as_ref().and_then(|m| m.coordinator(&target.root));
                        Self::wake(
                            &target.root,
                            address,
                            docket_core::question::delivery::Wake::Triage(target.id, action),
                            cx,
                        );
                    }
                    Err(_) => {
                        panel.problem = Some(if action.is_none() {
                            "Couldn’t undo. This epic changed after you brought it back."
                        } else {
                            "Couldn’t restore the epic. Review the current Backlog."
                        });
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }

    pub(crate) fn epic_park_backlog_feedback(
        &self,
        root: &Path,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let panel = &self.epic_park;
        let target = panel.target.as_ref().filter(|target| target.root == root)?;
        let (title, count) = panel.brought.as_ref()?;
        match panel.state {
            State::Refused => panel
                .problem
                .map(|problem| feedback_line(problem.to_owned(), t)),
            State::Reparking => Some(
                text_line("Saving…".into())
                    .text_size(px(12.5))
                    .text_color(rgb(t.muted))
                    .my_2(),
            ),
            State::BroughtBack => {
                let noun = if *count == 1 { "ticket" } else { "tickets" };
                let message = format!("Brought back {title} and {count} {noun}.");
                let scope = target.clone();
                let mut list = div().child(
                    receipts::row("undo-epic-restore".into(), message, t, cx, move |s, cx| {
                        s.undo_bring_back(&scope, cx);
                    })
                    .my_2(),
                );
                if !panel.skipped.is_empty() {
                    list = list.child(feedback_line(
                        format!("Skipped: {}.", panel.skipped.join(", ")),
                        t,
                    ));
                }
                Some(list)
            }
            State::Idle | State::BringingBack => None,
        }
    }

    pub(crate) fn bring_back_button(
        &self,
        repo: &Repository,
        group: &ParkedEpic,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        let title = repo.get(&group.id)?.title.clone();
        let target = Target {
            root: repo.root.clone(),
            id: group.id.clone(),
        };
        let busy = match self.epic_park.state {
            State::BringingBack if self.epic_park.target.as_ref() == Some(&target) => {
                kit::State::Busy("Saving…")
            }
            State::BringingBack | State::Reparking => kit::State::Disabled,
            State::Idle | State::BroughtBack | State::Refused => kit::State::Rest,
        };
        let group = group.clone();
        Some(
            kit::secondary(
                t,
                SharedString::from(format!("bring-back-epic-{}", group.id)),
                "Bring back epic".into(),
                busy,
            )
            .aria_label(format!("Bring back {title}"))
            .on_click(
                cx.listener(move |s, _, _, cx| s.bring_back_epic(&target, &title, &group, cx)),
            ),
        )
    }

    fn bring_back_epic(
        &mut self,
        target: &Target,
        title: &str,
        group: &ParkedEpic,
        cx: &mut Context<Self>,
    ) {
        let panel = &mut self.epic_park;
        if !panel
            .advance(Event::BringBack)
            .is_some_and(|fx| fx.contains(&Effect::BringBackGroup))
        {
            return;
        }
        panel.target = Some(target.clone());
        panel.restore_receipt = None;
        panel.brought = Some((title.to_owned(), 0));
        panel.problem = None;
        panel.skipped.clear();
        let group = group.clone();
        Self::write_epic_park(
            target.clone(),
            Some(Triage::BringBack),
            move |root| {
                Repository::bring_back_epic(root, &group.id, Some(&group), Role::Owner).map(
                    |result| Saved::Restored {
                        skipped: result.skipped,
                        restored: result.restored.len(),
                        receipt: result.receipt.map(Box::new),
                    },
                )
            },
            cx,
        );
        cx.notify();
    }
}

enum Saved {
    Restored {
        skipped: Vec<String>,
        restored: usize,
        receipt: Option<Box<EpicRestoreReceipt>>,
    },
    Reparked,
}

fn feedback_line(text: String, t: Theme) -> Div {
    text_line(text).my_2().text_color(rgb(t.needs_you))
}

fn text_line(text: String) -> Div {
    div().map(crate::hit!(text.clone())).child(text)
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, TABLE, step};

    #[test]
    fn only_a_live_restore_receipt_can_return_the_epic_to_backlog() {
        for row in TABLE {
            for &state in row.from {
                let effects = step(state, row.event).map_or(&[][..], |next| next.effects);
                assert_eq!(
                    effects.contains(&Effect::ReparkGroup),
                    state == State::BroughtBack && row.event == Event::Undo
                );
            }
        }
    }
}
