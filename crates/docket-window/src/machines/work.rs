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
    inline: bool,
}
#[derive(Clone, Default)]
pub(super) struct Tools {
    menu: Option<String>,
    dismissed: Option<String>,
    groups: std::collections::BTreeMap<String, gpui::FocusHandle>,
    hover: Option<String>,
    focus: Option<String>,
    prompt: Option<(Work, Option<gpui::Entity<crate::editor::Editor>>)>,
}
impl Tools {
    pub(super) fn detach(&mut self) {
        self.groups.clear();
        if self
            .prompt
            .as_ref()
            .is_some_and(|(_, editor)| editor.is_some())
        {
            self.prompt = None;
        }
    }
}
impl Work {
    pub(crate) fn prompt(
        &self,
        shell: &mut Shell,
        park: bool,
        t: Theme,
        w: &mut gpui::Window,
        cx: &mut Context<Shell>,
    ) {
        if !self.enabled || shell.machines.current() != Some(&self.target.machine) {
            return;
        }
        let editor = park.then(|| cx.new(|cx| crate::editor::Editor::reason(t, cx)));
        if let Some(e) = &editor {
            e.read(cx).focus.clone().focus(w, cx);
        }
        if let Some(s) = shell.machines.session_mut() {
            s.tools.prompt = Some((self.clone(), editor));
        }
        cx.notify();
    }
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
            b.on_click(cx.listener(move |shell, _, w, cx| {
                if op == "park_ticket" {
                    target.prompt(shell, true, t, w, cx);
                } else {
                    target.send(shell, op, Args::Empty {}, cx);
                }
            }))
        })
    }
    pub(crate) fn row_scope(&self, group: &str) -> String {
        format!("{group}-{:?}-{}", self.target.machine, self.target.project)
    }

    pub(crate) fn park_item(&self, t: Theme) -> crate::menu::row::Item {
        self.row_item(
            "Move to Backlog",
            crate::theme::Icon::Archive,
            move |work, s, w, cx| {
                work.prompt(s, true, t, w, cx);
            },
        )
    }

    pub(crate) fn remove_item(&self) -> crate::menu::row::Item {
        self.row_item("Remove Go", crate::theme::Icon::Error, |work, s, _, cx| {
            work.send(s, "clear_go", Args::Empty {}, cx);
        })
        .danger()
    }

    fn row_item(
        &self,
        label: &'static str,
        icon: crate::theme::Icon,
        run: impl Fn(&Self, &mut Shell, &mut gpui::Window, &mut Context<Shell>) + 'static,
    ) -> crate::menu::row::Item {
        use crate::menu::row::Item;
        if !self.enabled {
            return Item::refused(label, icon, "Check build state and refresh before acting.");
        }
        let work = self.clone();
        Item::action(label, icon, move |s, w, cx| run(&work, s, w, cx))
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
    pub(super) fn prepare_tools(&mut self, w: &gpui::Window, cx: &mut Context<Shell>) -> bool {
        let Some(s) = self.session_mut() else {
            return false;
        };
        let timeline =
            s.showing_tickets() && s.prefs.page.tickets.view == Some(super::Finder::Timeline);
        let tools = &mut s.tools;
        if timeline {
            let rows = s
                .data
                .iter()
                .flat_map(|d| &d.projects)
                .filter(|p| Some(&p.key) == s.prefs.page.project.as_ref())
                .filter_map(|p| p.sections.tickets.as_ref()?.rows.as_ref())
                .flatten();
            tools.focus = None;
            for row in rows {
                let handle = tools
                    .groups
                    .entry(row.id.clone())
                    .or_insert_with(|| cx.focus_handle());
                if handle.contains_focused(w, cx) {
                    tools.focus = Some(row.id.clone());
                }
            }
        }
        tools
            .prompt
            .as_ref()
            .and_then(|(_, e)| e.as_ref())
            .is_some_and(|e| e.read(cx).focus.is_focused(w))
    }
    pub(crate) fn reader_menu(&self, id: &str) -> bool {
        self.session()
            .is_some_and(|s| s.tools.menu.as_deref() == Some(id))
    }
    pub(crate) fn set_reader_menu(&mut self, id: Option<String>) {
        if let Some(s) = self.session_mut() {
            s.tools.menu = id;
        }
    }
    pub(crate) fn tool_focus(&self, id: &str) -> Option<&gpui::FocusHandle> {
        self.session()?.tools.groups.get(id)
    }
    pub(crate) fn show_tools(&self, id: &str) -> bool {
        self.session().is_some_and(|s| {
            s.tools.hover.as_deref() == Some(id) || s.tools.focus.as_deref() == Some(id)
        })
    }
    pub(crate) fn hover_tool(&mut self, id: &str, over: bool) {
        if let Some(s) = self.session_mut() {
            if over {
                s.tools.hover = Some(id.into());
            } else if s.tools.hover.as_deref() == Some(id) {
                s.tools.hover = None;
            }
        }
    }
    fn work_prompt(&self, id: &str, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        let (target, editor) = self.session()?.tools.prompt.as_ref()?;
        let current = self.work_control(id)?;
        if target.target != current.target {
            return None;
        }
        let park = editor.is_some();
        let current_review =
            current.enabled && current.reviewed.version() == target.reviewed.version();
        let mut bar = div()
            .flex()
            .items_center()
            .justify_end()
            .gap_1()
            .text_xs()
            .when(!current_review, |d| {
                d.child("Cancel and review the latest work.")
            });
        if let Some(e) = editor {
            bar = bar
                .child("Reason (optional)")
                .child(div().flex_1().min_w_0().child(e.clone()));
        }
        for (label, save) in [
            ("Cancel", false),
            (if park { "Park" } else { "Confirm close" }, true),
        ] {
            let target = target.clone();
            let enabled = !save || current_review;
            bar = bar.child(
                kit::secondary(
                    t,
                    label,
                    label.into(),
                    if enabled {
                        kit::State::Rest
                    } else {
                        kit::State::Disabled
                    },
                )
                .map(crate::hit!(format!("{id} {label}")))
                .when(enabled, |b| {
                    b.on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        let Some((old, editor)) = shell
                            .machines
                            .session_mut()
                            .and_then(|s| s.tools.prompt.take())
                        else {
                            return;
                        };
                        if save && old.target == target.target {
                            if let Some(editor) = editor {
                                target.send(
                                    shell,
                                    "park_ticket",
                                    Args::Reason {
                                        reason: editor.read(cx).text.clone(),
                                    },
                                    cx,
                                );
                            } else {
                                target.send(shell, "close_stale", Args::Empty {}, cx);
                            }
                        }
                        cx.notify();
                    }))
                }),
            );
        }
        Some(bar)
    }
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
    pub(crate) fn far_row(&self, id: &str) -> Option<&docket_core::remote::Work> {
        let s = self.session()?;
        let key = s.prefs.page.project.as_ref()?;
        s.data
            .as_ref()?
            .projects
            .iter()
            .find(|p| &p.key == key)?
            .sections
            .go
            .rows
            .as_ref()?
            .iter()
            .find(|r| r.id == id)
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
    pub(crate) fn far_allocation(&self) -> Option<&docket_core::slots::reading::Allocation> {
        let session = self.session()?;
        if session.state == super::State::Connected {
            session.allocation.as_ref()
        } else {
            None
        }
    }
    pub(crate) fn far_limits(&self) -> Option<builds::State> {
        Some(self.session()?.limits)
    }
    pub(crate) fn dismiss_limits(&mut self) {
        if let Some(s) = self.session_mut()
            && let Ok(next) = builds::step(s.limits, builds::Event::Dismiss)
        {
            s.limits = next.to;
        }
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
    // Timeline and Work approvals can show the same ticket side by side.
    // Only the pane that opened the prompt may mount its editor.
    pub(crate) fn timeline_control(&self, id: &str) -> Option<Work> {
        let mut work = self.work_control(id)?;
        work.inline = true;
        Some(work)
    }
    pub(crate) fn timeline_prompt(&self, id: &str, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        let (target, _) = self.session()?.tools.prompt.as_ref()?;
        if target.inline {
            self.work_prompt(id, t, cx)
        } else {
            None
        }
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
            inline: false,
            target,
            reviewed: Reviewed::Work {
                work_version: version.clone(),
                store: s.data.as_ref()?.store.clone(),
                here: true,
                was_approved: self.far_row(id).is_some_and(|w| w.approved_by.is_some())
                    || s.data
                        .as_ref()?
                        .projects
                        .iter()
                        .find(|p| Some(&p.key) == s.prefs.page.project.as_ref())
                        .and_then(|p| {
                            p.sections
                                .tickets
                                .as_ref()?
                                .rows
                                .as_ref()?
                                .iter()
                                .find(|t| t.id == id)
                        })
                        .is_some_and(|t| t.approved_by.is_some()),
            },
            enabled,
        })
    }
    pub(super) fn work_feedback(&self, name: &str, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        let s = self.session()?;
        if let Some((target, _)) = &s.tools.prompt
            && !target.inline
            && let Some(id) = target.target.id.strip_prefix("work:")
        {
            return self.work_prompt(id, t, cx);
        }
        self.work_receipt(s, name, t, cx)
    }
    fn work_receipt(
        &self,
        s: &super::Session,
        name: &str,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        let data = s.data.as_ref()?;
        let d = self.answers.rows.iter().rev().find(|d| {
            Some(&d.target.machine) == self.current()
                && d.store == data.store
                && matches!(d.reviewed, Reviewed::Work { .. })
                && (d.pending()
                    || (matches!(d.reviewed, Reviewed::Work { here: true, .. })
                        && Some(&d.target.project) == s.prefs.page.project.as_ref()))
        })?;
        if d.request
            .as_ref()
            .is_some_and(|r| Some(&r.id) == s.tools.dismissed.as_ref())
        {
            return None;
        }
        let message = match (&d.phase, &d.result) {
            (State::Confirmed, Some(Outcome::Confirmed { version, .. })) => {
                let req = d.request.as_ref()?;
                let unapproved = matches!(
                    d.reviewed,
                    Reviewed::Work {
                        was_approved: false,
                        ..
                    }
                );
                let (text, can_undo) = match (req.op.as_str(), &req.args) {
                    ("batch_go", Args::Batch { scope, ids }) => (
                        format!(
                            "Approved {}",
                            ids.len().saturating_add(usize::from(scope == "epic"))
                        ),
                        true,
                    ),
                    ("mark_go", _) => (format!("Approved {}", req.target), unapproved),
                    ("park_ticket", _) => ("Moved to Backlog".into(), unapproved),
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
                            );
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
        let row = div()
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .py_1()
            .bg(rgb(t.surface))
            .map(crate::hit!(message.clone()))
            .child(message);
        Some(row.when(!d.pending(), |row| {
            let id = d.request.as_ref().map(|r| r.id.clone());
            row.child(
                kit::secondary(t, "dismiss-work", "Dismiss".into(), kit::State::Rest).on_click(
                    cx.listener(move |shell, _, _, cx| {
                        if let Some(session) = shell.machines.session_mut() {
                            session.tools.dismissed.clone_from(&id);
                            cx.notify();
                        }
                    }),
                ),
            )
        }))
    }
}
impl Shell {
    pub(super) fn work_footer(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let s = self.machines.session()?;
        let project = s
            .data
            .as_ref()?
            .projects
            .iter()
            .find(|p| Some(&p.key) == s.prefs.page.project.as_ref());
        let status = self.machines.coordinator_line(
            s,
            project,
            self.machines.selected.as_deref()?,
            self.compact_footer(),
            t,
            cx,
        );
        if status.is_none()
            && self
                .machines
                .far_approvals()
                .and_then(|a| a.capacity.as_ref())
                .is_none()
        {
            return None;
        }
        let ledger = || {
            let stuck = project
                .and_then(|p| p.sections.go.rows.as_ref())
                .into_iter()
                .flatten()
                .filter(|r| matches!(r.ledger, Some(docket_core::remote::Ledger::Stuck(_))))
                .count();
            crate::view::FooterLedger::Far(stuck)
        };
        let panel = self
            .footer_panel(t)
            .h_auto()
            .min_h(px(44.))
            .children(status);
        Some(self.finish_footer(panel, ledger, t, cx))
    }
}
