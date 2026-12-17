use super::{Effect, Event, Shell, State, Theme, Wake, step};
use docket_core::{question::delivery::DeliveryError, work_approval::Incomplete};
use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

// A request belongs to a parked row, not the checkout's last Undo receipt.
#[derive(Clone)]
pub(super) struct Request {
    problem: Arc<Incomplete>,
    state: State,
}

impl Shell {
    fn proposal_state(&self, root: &Path, problem: &Incomplete) -> State {
        self.backlog
            .requests
            .get(&(root.to_owned(), problem.id.clone()))
            .filter(|request| request.problem.as_ref() == problem)
            .map_or(State::Locked, |request| request.state)
    }

    fn request_proposal(
        &mut self,
        root: &Path,
        problem: Incomplete,
        event: Event,
        cx: &mut Context<Self>,
    ) {
        let Ok(next) = step(self.proposal_state(root, &problem), event) else {
            return;
        };
        if !next.effects.contains(&Effect::Notify) {
            return;
        }
        let problem = Arc::new(problem);
        self.backlog.requests.insert(
            (root.to_owned(), problem.id.clone()),
            Request {
                problem: Arc::clone(&problem),
                state: next.to,
            },
        );
        let address = self.model.as_ref().and_then(|m| m.coordinator(root));
        Self::wake(root, address, Wake::Proposal(problem), cx);
        cx.notify();
    }

    pub(crate) fn proposal_replayed(
        &mut self,
        root: &Path,
        problem: &Arc<Incomplete>,
        cx: &mut Context<Self>,
    ) {
        let key = (root.to_owned(), problem.id.clone());
        let request = self.backlog.requests.entry(key).or_insert_with(|| Request {
            problem: Arc::clone(problem),
            state: State::Unreachable,
        });
        if request.problem == *problem
            && let Ok(next) = step(request.state, Event::Delivered)
        {
            request.state = next.to;
            cx.notify();
        }
    }

    pub(crate) fn proposal_result(
        &mut self,
        root: PathBuf,
        problem: &Arc<Incomplete>,
        result: &Result<(), DeliveryError>,
        cx: &mut Context<Self>,
    ) {
        let event = match result {
            Ok(()) => Event::Delivered,
            Err(DeliveryError::Uncertain(_)) => Event::Unknown,
            Err(DeliveryError::Invalid(_) | DeliveryError::Refused(_)) => Event::Offline,
        };
        if let Some(request) = self.backlog.requests.get_mut(&(root, problem.id.clone()))
            && Arc::ptr_eq(problem, &request.problem)
            && let Ok(next) = step(request.state, event)
        {
            request.state = next.to;
            cx.notify();
        }
    }

    pub(super) fn proposal_notice(
        &self,
        root: &Path,
        problem: &Incomplete,
        inherit: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let state = self.proposal_state(root, problem);
        let (title, color) = if state == State::Locked {
            ("Proposal incomplete", t.needs_you)
        } else {
            ("Not approved · Proposal incomplete", t.colors[2])
        };
        let status = match state {
            State::Locked if inherit => {
                "Coordinator not notified yet · Click either locked button to ask for a proposal."
            }
            State::Locked => {
                "Coordinator not notified yet · Click the locked button to ask for a proposal."
            }
            State::Asking => "Notifying coordinator…",
            State::Asked => "Coordinator notified",
            State::Uncertain => "Coordinator notification unconfirmed",
            State::Unreachable => "Coordinator unreachable",
            State::Idle
            | State::Reason
            | State::Confirming
            | State::Writing
            | State::Done
            | State::Failed => return div(),
        };
        div()
            .mt_1()
            .rounded_md()
            .px_3()
            .py_2()
            .bg(rgb(t.wash(color, 12)))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_8()
                    .gap_y_1()
                    .mb_1()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(color))
                            .map(crate::hit!(title))
                            .child(title),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .text_xs()
                            .text_color(rgb(if state == State::Locked {
                                color
                            } else {
                                t.foreground
                            }))
                            .map(crate::hit!(status))
                            .child(status),
                    ),
            )
            .child(crate::selection::Pane::Backlog.plain(cx, problem.owner_reason()))
    }

    pub(super) fn locked_button(
        root: &Path,
        id: &str,
        label: &'static str,
        event: Event,
        t: Theme,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let target = id.to_owned();
        let root = root.to_owned();
        let lock: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 16" fill="none" stroke="black" stroke-width="1.5"><rect x="1" y="7" width="12" height="8" rx="2"/><path d="M4 7V4a3 3 0 0 1 6 0v3"/></svg>"#;
        t.button_frame(SharedString::from(format!("{id}-{label}")), false)
            .focusable()
            .tab_stop(true)
            .focus_visible(|s| s.border_color(rgb(t.accent)))
            .bg(rgb(t.background))
            .text_color(rgb(t.needs_you))
            .gap_2()
            .child(
                gpui::svg()
                    .data(lock)
                    .size(px(14.))
                    .flex_none()
                    .text_color(rgb(t.needs_you)),
            )
            .child(label)
            .map(crate::hit!(label))
            .map(crate::hit!(format!("backlog {label} {id}")))
            .on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                // A locked click must never turn into approval after a refresh.
                let problem = s
                    .ticket_repos()
                    .into_iter()
                    .find(|repo| repo.root == root)
                    .and_then(|repo| repo.get(&target))
                    .filter(|ticket| ticket.is_backlogged())
                    .and_then(docket_core::work_approval::incomplete);
                if let Some(problem) = problem {
                    s.request_proposal(&root, problem, event, cx);
                }
            }))
    }
}
