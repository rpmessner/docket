use super::{Diagram, Repository, Shell, Theme, Viewport};
use crate::model::{Health, cause};
use docket_core::{GoReceipt, RepositoryError, Role};
use docket_wire::{BatchScope, Detail};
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
    fn detail(self, ids: Vec<String>, reason: Option<String>) -> Detail {
        let count = ids.len();
        let scope = match self {
            Self::Undo => return Detail::BatchUndo { count, ids, reason },
            Self::Epic => BatchScope::Epic,
            Self::All => BatchScope::All,
        };
        Detail::BatchGo {
            scope,
            count,
            ids,
            reason,
        }
    }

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
    receipt: Option<(GoReceipt, gpui::Task<()>)>,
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
    pub(crate) fn prepare_batch(
        &mut self,
        window: &mut Window,
        desk_focused: bool,
        cx: &mut Context<Shell>,
    ) {
        #[cfg(test)]
        self.graph_targets.clear();
        if self.capture_motion.is_some() {
            return;
        }
        let root = self.batch.root.get_or_insert_with(|| cx.focus_handle());
        if desk_focused || window.focused(cx).is_none() {
            root.focus(window, cx);
        }
        if self.batch.handles.is_empty() {
            self.batch.handles = [Action::Epic, Action::All]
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
        if self.on_map() {
            let ready: usize = self.diagrams().iter().map(|d| d.summary.ready).sum();
            row = row.child(format!(
                "All epics · {ready} ready · {} unmarked",
                self.batch.ready.len()
            ));
        }
        for (action, handle) in &self.batch.handles {
            let action = *action;
            let ids = self.targets(action, diagram);
            let label = match action {
                Action::Epic if !self.on_map() && !ids.is_empty() => {
                    format!("This epic · Approve {}", ids.len())
                }
                Action::All if self.on_map() && !ids.is_empty() => format!("Approve {}", ids.len()),
                Action::All if !ids.is_empty() && self.diagrams().len() > 1 => {
                    format!("All epics · Approve {}", ids.len())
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
        if let Some((receipt, _)) = &self.batch.receipt {
            row = row.child(crate::go::receipts::row(
                Action::Undo.id().into(),
                format!("Approved {}", receipt.ids().len()),
                t,
                cx,
                |shell, cx| {
                    shell.handled_release = true;
                    shell.click(Some(Action::Undo.id()));
                    shell.run_batch(Action::Undo, &BTreeSet::new(), cx);
                },
            ));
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

struct BatchError {
    message: String,
    reason: String,
}

impl From<&'static str> for BatchError {
    fn from(message: &'static str) -> Self {
        Self {
            message: message.into(),
            reason: message.into(),
        }
    }
}

impl From<RepositoryError> for BatchError {
    fn from(error: RepositoryError) -> Self {
        // Keep paths and arbitrary parser diagnostics out of the journal.
        let reason = match &error {
            RepositoryError::Io { path, source }
                if path.ends_with(".foreman-write-lock")
                    && source.kind() == std::io::ErrorKind::AlreadyExists =>
            {
                cause(&error)
            }
            RepositoryError::Io { source, .. } => source.kind().to_string(),
            RepositoryError::Parse { .. } => "Could not parse ticket".into(),
            RepositoryError::Invalid { reason, .. } => match reason.as_str() {
                "Ready work changed. Review the graph"
                | "Ticket removed"
                | "Go mark changed. Review the ticket"
                | "Ticket changed. Review it before changing go"
                | "tickets changed since read" => reason.clone(),
                _ => "Invalid repository data".into(),
            },
        };
        Self {
            message: crate::go::approval_error(&error),
            reason,
        }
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
                    self.graph.batch.receipt = Some((receipt, timer));
                }
            }
            Err(error) => {
                self.record(action.detail(Vec::new(), Some(error.reason)));
                self.graph.batch.error =
                    Some(format!("Approval not saved. {}. Try again.", error.message));
            }
        }
        cx.notify();
    }
    fn write_batch(
        &mut self,
        action: Action,
        ids: &BTreeSet<String>,
    ) -> Result<Option<GoReceipt>, BatchError> {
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
                Effect::Write | Effect::Clear => {
                    saved = self.persist_batch(*effect, ids)?;
                    // A write creates a receipt; a clear uses the old one before Forget.
                    let receipt = saved
                        .as_ref()
                        .or_else(|| self.graph.batch.receipt.as_ref().map(|(r, _)| r));
                    if let Some(receipt) = receipt {
                        self.record(action.detail(receipt.ids().cloned().collect(), None));
                    }
                }
            }
        }
        Ok(saved)
    }
    fn persist_batch(
        &mut self,
        effect: Effect,
        ids: &BTreeSet<String>,
    ) -> Result<Option<GoReceipt>, BatchError> {
        let index = self.ticket_index().ok_or("Repository unavailable")?;
        let checkout = self
            .model
            .as_mut()
            .and_then(|model| model.repos.get_mut(index))
            .ok_or("Repository unavailable")?;
        let Health::Readable(repo) = &mut checkout.health else {
            return Err("Repository unavailable".into());
        };
        Repository::discover(&repo.root)?;
        let owner = Some(Role::Owner);
        if effect == Effect::Clear {
            let (receipt, _) = self.graph.batch.receipt.as_ref().ok_or("Undo expired")?;
            repo.undo_go(receipt, owner)?;
            Ok(None)
        } else {
            let saved = repo.mark_ready(ids, self.live.as_ref(), owner)?;
            crate::jev::after_go(&repo.root);
            Ok(Some(saved))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_reason_excludes_arbitrary_repository_text() {
        let error = BatchError::from(RepositoryError::Invalid {
            path: "private.md".into(),
            reason: "unrecognized: private text".into(),
        });
        assert!(error.message.contains("private text"));
        assert_eq!(error.reason, "Invalid repository data");
    }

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
