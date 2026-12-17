use super::{
    Machines, Shell,
    action::State,
    decisions::{Click, Reviewed, Target},
};
use crate::{builds, kit, theme::Theme};
use docket_core::remote::{Approvals, Args, Outcome};
use gpui::{Div, div, prelude::*, px, rgb};

// Listeners carry the identity, installation and version that were painted.
// Never resolve a click by looking up the newly selected machine's checkout.
#[derive(Clone)]
pub(crate) struct Work {
    target: Target,
    reviewed: Reviewed,
    pub(crate) enabled: bool,
}
impl Work {
    pub(crate) fn button(
        &self,
        label: &'static str,
        op: &'static str,
        t: Theme,
        cx: &Context<Shell>,
    ) -> gpui::Stateful<Div> {
        let id = format!("{label} {}", self.target.id);
        let target = self.clone();
        kit::secondary(
            t,
            gpui::SharedString::from(id.clone()),
            label.into(),
            if self.enabled {
                kit::State::Rest
            } else {
                kit::State::Disabled
            },
        )
        .map(crate::hit!(id.clone()))
        .aria_label(id)
        .when(self.enabled, |b| {
            b.on_click(
                cx.listener(move |shell, _, _, cx| target.send(shell, op, Args::Empty {}, cx)),
            )
        })
    }
    pub(crate) fn send(
        &self,
        shell: &mut Shell,
        op: &'static str,
        args: Args,
        cx: &mut Context<Shell>,
    ) {
        if self.enabled {
            shell.far_click(&self.target, &self.reviewed, Click::Work(op, args), cx);
        }
    }
}
impl Machines {
    pub(crate) fn preview(&self) -> Option<&crate::go::Preview> {
        Some(&self.session()?.preview)
    }
    pub(crate) fn preview_mut(&mut self) -> Option<&mut crate::go::Preview> {
        Some(&mut self.session_mut()?.preview)
    }
    pub(crate) fn proposal(&self) -> Option<&String> {
        self.session()?.proposal.as_ref()
    }
    pub(crate) fn set_proposal(&mut self, proposal: Option<String>) {
        if let Some(s) = self.session_mut() {
            s.proposal = proposal;
        }
    }
    pub(crate) fn expanded(&self) -> Option<&std::collections::BTreeSet<String>> {
        Some(&self.session()?.expanded)
    }
    pub(crate) fn expanded_mut(&mut self) -> Option<&mut std::collections::BTreeSet<String>> {
        Some(&mut self.session_mut()?.expanded)
    }
    pub(crate) fn far_approvals(&self) -> Option<&Approvals> {
        let s = self.session()?;
        let project = s.prefs.page.project.as_ref()?;
        s.data
            .as_ref()?
            .projects
            .iter()
            .find(|p| p.key == *project)?
            .sections
            .approvals
            .as_ref()
    }
    pub(crate) fn far_limits(&self) -> Option<builds::State> {
        Some(self.session()?.limits)
    }
    pub(crate) fn toggle_limits(&mut self) {
        if let Some(s) = self.session_mut()
            && let Ok(next) = builds::step(s.limits, builds::Event::Toggle)
        {
            s.limits = next.to;
        }
    }
    pub(super) fn work_busy(&self) -> bool {
        self.answers.rows.iter().any(|d| {
            Some(&d.target.machine) == self.current()
                && matches!(d.reviewed, Reviewed::Work { .. })
                && d.pending()
        })
    }
    pub(crate) fn work_control(&self, id: &str) -> Option<Work> {
        let s = self.session()?;
        let a = self.far_approvals()?;
        let version = match id {
            "global" => &a.global.as_ref()?.version,
            "limit" => &a.repo.version,
            _ => &a.version,
        };
        let target = Target {
            machine: self.current()?.clone(),
            project: s.prefs.page.project.clone()?,
            id: format!("work:{id}"),
            step: false,
        };
        let enabled = s.fresh(&target, version)
            && !self.work_busy()
            && (matches!(id, "global" | "limit")
                || a.live.as_ref().is_some_and(|ids| !ids.contains(id)));
        Some(Work {
            target,
            reviewed: Reviewed::Work {
                work_version: version.clone(),
                store: s.data.as_ref()?.store.clone(),
                here: true,
            },
            enabled,
        })
    }
    pub(super) fn work_feedback(&self, name: &str, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        let s = self.session()?;
        let data = s.data.as_ref()?;
        let d = self.answers.rows.iter().rev().find(|d| {
            Some(&d.target.machine) == self.current()
                && d.store == data.store
                && matches!(d.reviewed, Reviewed::Work { .. })
                && (d.pending()
                    || (matches!(d.reviewed, Reviewed::Work { here: true, .. })
                        && Some(&d.target.project) == s.prefs.page.project.as_ref()))
        })?;
        let message = match (&d.phase, &d.result) {
            (State::Confirmed, Some(Outcome::Confirmed { version, .. })) => {
                let req = d.request.as_ref()?;
                let (text, can_undo) = match (req.op.as_str(), &req.args) {
                    ("batch_go", Args::Batch { scope, ids }) => (
                        format!(
                            "Approved {}",
                            ids.len().saturating_add(usize::from(scope == "epic"))
                        ),
                        true,
                    ),
                    ("mark_go", _) => (format!("Approved {}", req.target), true),
                    ("close_stale", _) => ("Closed as stale".into(), true),
                    ("still_wanted", _) => ("Still wanted".into(), true),
                    ("bring_back", _) => ("Saved".into(), true),
                    ("undo", _) => ("Undone".into(), false),
                    ("set_limit", _) => ("Build limit saved".into(), false),
                    _ => ("Saved".into(), false),
                };
                let message = format!("{text} on {name}");
                if can_undo
                    && let Some(target) = self.work_control(&req.target)
                    && target.enabled
                    && target.reviewed.version() == version
                {
                    let receipt = req.id.clone();
                    return Some(crate::go::receipts::row(
                        format!("go-undo-{receipt}"),
                        message,
                        t,
                        cx,
                        move |shell, cx| {
                            target.send(
                                shell,
                                "undo",
                                Args::Undo {
                                    receipt: receipt.clone(),
                                },
                                cx,
                            )
                        },
                    ));
                }
                message
            }
            (State::Sent, _) => format!("Saving on {name}…"),
            (_, Some(Outcome::Refused { reason } | Outcome::Changed { reason })) => {
                format!("{name}: {reason}")
            }
            (State::Draft, _) => return None,
            _ => format!("Sent, not confirmed · {name}"),
        };
        let mut row = div()
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .py_1()
            .bg(rgb(t.surface))
            .map(crate::hit!(message.clone()))
            .child(message);
        if d.phase == State::Retryable && s.fresh(&d.target, d.reviewed.version()) {
            let key = d.target.clone();
            let reviewed = d.reviewed.clone();
            row = row.child(
                kit::secondary(t, "retry-work", "Send again".into(), kit::State::Rest).on_click(
                    cx.listener(move |shell, _, _, cx| {
                        shell.far_click(&key, &reviewed, Click::Retry, cx);
                    }),
                ),
            );
        }
        Some(row)
    }
}
impl Shell {
    pub(super) fn work_footer(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        self.machines.far_approvals()?.capacity.as_ref()?;
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_end()
                .h(px(44.))
                .px_3()
                .border_t_1()
                .border_color(rgb(t.border))
                .children(self.build_indicator(t, cx)),
        )
    }
}
