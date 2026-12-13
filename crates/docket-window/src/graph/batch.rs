use super::{Diagram, Repository, Shell, Theme, Viewport};
use crate::model::{Health, cause};
use docket_core::{GoReceipt, Role};
use gpui::{Div, FocusHandle, KeyDownEvent, Window, div, prelude::*, rgb};
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

// The receipt is the state: only a successful write supplies a new one.
// An Undo failure keeps its receipt for retry; any other action supersedes it.
docket_fsm::machine! {
    states { Idle, Offered }
    events { Mark, Undo, Dismiss }
    effects { Forget, Write, Clear }
    refusals { Expired }
    transitions {
        Idle + Mark => Offered / [Write];
        Offered + Mark => Offered / [Forget, Write];
        Offered + Undo => Idle / [Clear, Forget];
        Idle | Offered + Dismiss => Idle / [Forget];
    }
    refuse { Idle + Undo => Expired; }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Action {
    Epic,
    All,
    Undo,
}
impl Action {
    fn id(self) -> &'static str {
        match self {
            Self::Epic => "go-epic",
            Self::All => "go-all",
            Self::Undo => "undo-go",
        }
    }
}

#[derive(Default)]
pub(super) struct Batch {
    pub(super) ready: BTreeSet<String>,
    hover: Option<Action>,
    focus: Option<Action>,
    pub(super) root: Option<FocusHandle>,
    handles: Vec<(Action, FocusHandle)>,
    receipt: Option<(usize, GoReceipt, gpui::Task<()>)>,
    error: Option<String>,
}
impl Batch {
    fn preview(&self) -> Option<Action> {
        self.hover.or(self.focus).filter(|a| *a != Action::Undo)
    }
    pub(super) fn previewing(&self) -> bool {
        self.preview().is_some()
    }
}
impl Viewport {
    #[cfg(test)]
    pub(crate) fn batch_error(&self) -> Option<&str> {
        self.batch.error.as_deref()
    }

    fn batch_state(&self) -> State {
        if self.batch.receipt.is_some() {
            State::Offered
        } else {
            State::Idle
        }
    }
    pub(crate) fn dismiss_batch(&mut self) {
        if let Ok(next) = step(self.batch_state(), Event::Dismiss)
            && next.effects.contains(&Effect::Forget)
        {
            self.batch.receipt = None;
        }
        self.reset_preview();
    }
    fn reset_preview(&mut self) {
        self.batch.error = None;
        self.batch.hover = None;
        self.batch.focus = None;
        self.batch.handles.clear();
    }
    pub(crate) fn prepare_batch(&mut self, window: &mut Window, cx: &mut Context<Shell>) {
        #[cfg(test)]
        self.graph_targets.clear();
        if self.capture_motion.is_some() {
            return;
        }
        let root = self.batch.root.get_or_insert_with(|| cx.focus_handle());
        if window.focused(cx).is_none() {
            root.focus(window, cx);
        }
        if self.batch.handles.is_empty() {
            self.batch.handles = [Action::Epic, Action::All, Action::Undo]
                .into_iter()
                .map(|action| (action, cx.focus_handle().tab_stop(true)))
                .collect();
        }
        self.batch.focus = self
            .batch
            .handles
            .iter()
            .find(|(_, h)| h.is_focused(window))
            .map(|(a, _)| *a);
    }
    fn targets(&self, action: Action, diagram: &Diagram) -> BTreeSet<String> {
        match action {
            Action::Epic => diagram
                .cards
                .iter()
                .filter(|c| self.batch.ready.contains(&c.id))
                .map(|c| c.id.clone())
                .collect(),
            Action::All => self.batch.ready.clone(),
            Action::Undo => BTreeSet::new(),
        }
    }
    pub(super) fn batch_bar(&self, t: Theme, diagram: &Diagram, cx: &Context<Shell>) -> Div {
        let mut row = div().flex().items_center().flex_wrap().gap_2().text_sm();
        for (action, handle) in &self.batch.handles {
            let action = *action;
            let ids = self.targets(action, diagram);
            let label = match action {
                Action::Epic if !ids.is_empty() => format!("This epic · Mark {} go", ids.len()),
                Action::All if !ids.is_empty() && self.diagrams().len() > 1 => {
                    format!("All epics · Mark {} go", ids.len())
                }
                Action::Undo if let Some((count, _, _)) = &self.batch.receipt => {
                    row = row.child(
                        div()
                            .text_color(rgb(t.accent))
                            .child(format!("Marked {count} go")),
                    );
                    "Undo".to_owned()
                }
                Action::Epic | Action::All | Action::Undo => continue,
            };
            #[cfg(test)]
            let test_label = label.clone();
            let key_ids = ids.clone();
            let button = t
                .button(action.id(), label, false)
                .track_focus(handle)
                .focus(|style| style.underline().text_color(rgb(t.accent)))
                .on_hover(cx.listener(move |shell, over: &bool, _, cx| {
                    let hover = &mut shell.graph.batch.hover;
                    if *over {
                        *hover = Some(action);
                    } else if *hover == Some(action) {
                        *hover = None;
                    }
                    cx.notify();
                }))
                .on_key_down(cx.listener(move |shell, e: &KeyDownEvent, _, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space") && !e.is_held {
                        shell.run_batch(action, &key_ids, cx);
                        cx.stop_propagation();
                    }
                }))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.handled_release = true;
                    shell.click(Some(action.id()));
                    shell.run_batch(action, &ids, cx);
                }));
            #[cfg(test)]
            let button = super::measured_target(test_label, button, cx);
            row = row.child(button);
        }
        let mut bar = div()
            .flex()
            .flex_col()
            .flex_none()
            .px_4()
            .pb_2()
            .text_xs()
            .text_color(rgb(t.muted))
            .child(row);
        if let Some(error) = &self.batch.error {
            bar = bar.child(div().text_color(rgb(t.colors[2])).child(error.clone()));
        } else if let Some(action) = self.batch.preview() {
            let ids = self.targets(action, diagram);
            bar = bar.child(
                div()
                    .id("go-targets")
                    .max_h(gpui::px(72.))
                    .overflow_y_scroll()
                    .child(ids.into_iter().collect::<Vec<_>>().join(" · ")),
            );
        }
        bar
    }
}

impl Shell {
    fn run_batch(&mut self, action: Action, ids: &BTreeSet<String>, cx: &mut Context<Self>) {
        match self.write_batch(action, ids) {
            Ok(receipt) => {
                self.last_batch = Some(Instant::now());
                self.graph.reset_preview();
                self.graph.invalidate();
                self.refresh_drawer();
                if let Some(receipt) = receipt {
                    let timer = cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(Duration::from_secs(8)).await;
                        drop(this.update(cx, |shell, cx| {
                            shell.graph.dismiss_batch();
                            cx.notify();
                        }));
                    });
                    self.graph.batch.receipt = Some((ids.len(), receipt, timer));
                }
            }
            Err(error) => {
                self.graph.batch.error = Some(format!("Go not saved. {error}. Try again."));
            }
        }
        cx.notify();
    }
    fn write_batch(
        &mut self,
        action: Action,
        ids: &BTreeSet<String>,
    ) -> Result<Option<GoReceipt>, String> {
        let event = if action == Action::Undo {
            Event::Undo
        } else {
            Event::Mark
        };
        let next = step(self.graph.batch_state(), event).map_err(|_expired| "Undo expired")?;
        let mut saved = None;
        for effect in next.effects {
            match effect {
                Effect::Forget => self.graph.batch.receipt = None,
                Effect::Write | Effect::Clear => saved = self.persist_batch(*effect, ids)?,
            }
        }
        Ok(saved)
    }
    fn persist_batch(
        &mut self,
        effect: Effect,
        ids: &BTreeSet<String>,
    ) -> Result<Option<GoReceipt>, String> {
        let checkout = self
            .model
            .as_mut()
            .and_then(|model| model.repos.get_mut(self.repo))
            .ok_or("Repository unavailable")?;
        let Health::Readable(repo) = &mut checkout.health else {
            return Err("Repository unavailable".into());
        };
        Repository::discover(&repo.root).map_err(|e| cause(&e))?;
        let owner = Some(Role::Owner);
        if effect == Effect::Clear {
            let (_, receipt, _) = self.graph.batch.receipt.as_ref().ok_or("Undo expired")?;
            repo.undo_go(receipt, owner).map_err(|e| cause(&e))?;
            Ok(None)
        } else {
            repo.mark_ready(ids, self.live.as_ref(), owner)
                .map(Some)
                .map_err(|e| cause(&e))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_offered_receipt_allows_clearing() {
        for row in TABLE {
            for &from in row.from {
                let next = step(from, row.event);
                assert_eq!(
                    next.is_err(),
                    from == State::Idle && row.event == Event::Undo
                );
                if let Ok(next) = next {
                    assert_eq!(next.to == State::Offered, row.event == Event::Mark);
                    assert_eq!(
                        next.effects.contains(&Effect::Clear),
                        row.event == Event::Undo
                    );
                }
            }
        }
    }
}
