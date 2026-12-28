use super::approved::invoke;
use super::view::card;
use super::{Action, GoReceipt, Repository, Role, Shell};
use crate::{
    kit,
    menu::row,
    theme::{Icon, Theme},
};
use docket_core::{RepositoryError, Ticket, TicketType, TriageReceipt, backlog::KeepReceipt};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

docket_fsm::machine! {
    states { Collapsed, Expanded }
    events { Toggle, Removed }
    effects {}
    refusals {}
    transitions {
        Collapsed + Toggle => Expanded / [];
        Expanded + Toggle => Collapsed / [];
        Collapsed + Removed => Collapsed / [];
        Expanded + Removed => Collapsed / [];
    }
    refuse {}
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProposalSurface {
    Backlog,
    Work,
    Review,
}

fn proposal_after(from: State, event: Event, id: &str) -> Option<String> {
    let Ok(next) = step(from, event);
    (next.to == State::Expanded).then(|| id.to_owned())
}

impl super::Panel {
    pub(super) fn reconcile_proposal(&mut self, repo: Option<&Repository>) {
        if let Some(id) = &self.proposal
            && !repo.is_some_and(|repo| {
                repo.new_tickets().into_iter().any(|ticket| {
                    ticket.id == *id && docket_core::work_approval::incomplete(ticket).is_none()
                })
            })
        {
            self.proposal = proposal_after(State::Expanded, Event::Removed, id);
        }
    }
}

pub(super) enum Receipt {
    Batch(GoReceipt),
    Withdrawn(String, String, Box<docket_core::Withdrawal>),
    Approved(String, TriageReceipt),
    Kept(String, KeepReceipt),
}

impl Receipt {
    pub(super) fn approve(repo: &mut Repository, id: &str) -> Result<Self, RepositoryError> {
        let saved = repo.approve_new(id, Some(Role::Owner))?;
        Ok(Self::Approved(id.to_owned(), saved))
    }

    pub(super) fn undo(
        &self,
        repo: &mut Repository,
        live: Option<&std::collections::BTreeSet<String>>,
    ) -> Result<(), RepositoryError> {
        match self {
            Self::Withdrawn(_, _, saved) => saved.restore_approval(repo, live, Role::Owner),
            Self::Batch(saved) => repo.undo_go(saved, Some(Role::Owner)),
            Self::Kept(_, saved) => repo.undo_keep(saved, Some(Role::Owner)),
            Self::Approved(_, saved) => {
                saved.undo(&repo.root, Role::Owner)?;
                *repo = Repository::load(&repo.root)?;
                Ok(())
            }
        }
    }

    pub(super) fn message(&self) -> String {
        match self {
            Self::Withdrawn(_, message, _) => message.clone(),
            Self::Kept(id, _) => format!("Kept {id} in Backlog"),
            Self::Approved(id, _) => format!("Approved {id}"),
            Self::Batch(saved) => {
                let count = saved.ids().len();
                let label = if count == 1 {
                    saved.ids().next().cloned().unwrap_or_default()
                } else {
                    count.to_string()
                };
                format!("Approved {label}")
            }
        }
    }
}

fn descendants(tree: &docket_core::Tree<'_>) -> usize {
    tree.children.iter().fold(0usize, |n, child| {
        n.saturating_add(usize::from(
            child.ticket.status() != docket_core::Status::Closed,
        ))
        .saturating_add(descendants(child))
    })
}

impl Shell {
    pub(super) fn new_action_at(
        &mut self,
        root: &std::path::Path,
        action: &Action,
        backlog: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self
            .model
            .as_ref()
            .and_then(|m| m.repos.iter().position(|r| r.root == root))
        else {
            return;
        };
        self.go_action_at(index, action, cx);
        if backlog {
            self.go.backlog_root = Some(root.to_owned());
        }
    }

    pub(crate) fn backlog_feedback(
        &self,
        repo: &Repository,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let root = repo.root.clone();
        if self.go.backlog_root.as_ref() != Some(&root) {
            return None;
        }
        let receipt = self.go.latest(&root);
        if receipt.is_none() && self.go.error.is_none() {
            return None;
        }
        Some(
            div()
                .flex()
                .min_w_0()
                .gap_2()
                .py_2()
                .flex_col()
                .children(receipt.map(|saved| saved.row(true, t, cx)))
                .when_some(self.go.error.clone(), |d, message| {
                    d.child(div().text_color(rgb(t.colors[2])).child(message))
                }),
        )
    }

    fn proposal_action(
        &self,
        source: super::Source<'_>,
        ticket: &Ticket,
    ) -> (String, Action, Option<String>, Option<usize>) {
        let id = &ticket.id;
        let epic = ticket.ticket_type == TicketType::Epic;
        let mut note = None;
        let mut included = None;
        let (label, approve) = if epic {
            let (ids, excluded) = match source {
                super::Source::Local(repo) => repo.preview_new_epic(id),
                super::Source::Far(row) => (
                    self.machines
                        .far_approvals()
                        .and_then(|a| a.proposals.get(id))
                        .cloned()
                        .unwrap_or_default(),
                    row.excluded.unwrap_or_default(),
                ),
            };
            let count = ids.len();
            included = Some(count);
            if excluded > 0 {
                note = Some(format!(
                    "Staying in Backlog: {excluded} (kept or not eligible)."
                ));
            }
            (
                format!("Approve epic + {count}"),
                Action::Epic(id.clone(), ids),
            )
        } else {
            ("Approve".to_owned(), Action::Approve(id.clone()))
        };
        (label, approve, note, included)
    }
    pub(crate) fn new_actions(
        &self,
        source: super::Source<'_>,
        ticket: &Ticket,
        surface: ProposalSurface,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, Option<String>, Option<usize>) {
        let id = &ticket.id;
        let (label, approve, note, included) = self.proposal_action(source, ticket);
        let eligible = docket_core::work_approval::incomplete(ticket).is_none();
        let backlog = surface == ProposalSurface::Backlog;
        let root = match source {
            super::Source::Local(repo) => Some(repo.root.clone()),
            super::Source::Far(_) => None,
        };
        let remote = self.machines.work_control(id);
        let button = |label: String, action: Action, filled| {
            let disabled =
                !eligible || root.is_none() && remote.as_ref().is_none_or(|w| !w.enabled);
            let state = if disabled {
                kit::State::Disabled
            } else {
                kit::State::Rest
            };
            let name = format!("{label} {id}");
            let key = SharedString::from(format!("{label}-{id}"));
            let button = if filled {
                kit::primary(t, key, label, state)
            } else {
                kit::secondary(t, key, label, state)
            }
            .when(included.is_some(), |b| {
                b.map(crate::hit!(format!("Approve {id}")))
            })
            .map(crate::hit!(name.clone()))
            .aria_label(name);
            let path = root.clone();
            let target = remote.clone();
            button.when(!disabled, |b| {
                invoke(b.key_context("NewApprove"), cx, move |s, cx| {
                    if let Some(path) = &path {
                        s.new_action_at(path, &action, backlog, cx);
                    } else if target.is_some() {
                        s.routed_go(target.as_ref(), &action, cx);
                    }
                })
            })
        };
        let keep = Action::Keep(id.clone());
        let actions = if surface == ProposalSurface::Review {
            let name = format!("Keep in Backlog {id}");
            div()
                .flex()
                .gap_2()
                .items_center()
                .mt(px(2.))
                .flex_wrap()
                .when(eligible, |d| d.child(button(label, approve, true)))
                .when_some(root, |d, path| {
                    d.child(invoke(
                        kit::secondary(
                            t,
                            SharedString::from(name.clone()),
                            "Keep in Backlog".into(),
                            kit::State::Rest,
                        )
                        .map(crate::hit!(name.clone()))
                        .aria_label(name)
                        .key_context("NewKeep"),
                        cx,
                        move |s, cx| s.new_action_at(&path, &keep, false, cx),
                    ))
                })
        } else {
            let primary = div().when(eligible || backlog, |d| {
                d.child(button(label, approve, false))
            });
            let area = if backlog { "new-backlog" } else { "new-work" };
            let scope = root.as_ref().map_or_else(
                || format!("{area}-far"),
                |path| format!("{area}-{}", path.display()),
            );
            let mut items = Vec::new();
            if let Some(path) = root {
                if backlog && !eligible {
                    items.push(Self::ask_for_proposal(&path, id));
                }
                items.push(row::Item::action(
                    "Keep in Backlog",
                    Icon::Archive,
                    move |s, _, cx| {
                        s.new_action_at(&path, &keep, backlog, cx);
                    },
                ));
            } else {
                items.push(row::Item::refused(
                    "Keep in Backlog",
                    Icon::Archive,
                    "Available on the project’s machine",
                ));
            }
            if backlog {
                items.push(row::Item::copy(id));
            }
            row::rail(&scope, id, primary, items, t, cx)
        };
        (actions, note, included)
    }

    pub(super) fn proposal_title(ticket: &Ticket, open: bool, t: Theme, cx: &Context<Self>) -> Div {
        let id = ticket.id.clone();
        let label = if open {
            "Hide proposal"
        } else {
            "Show proposal"
        };
        let name = format!("{label} {id}");
        let icon = if open { Icon::Down } else { Icon::Right };
        let face = div()
            .flex_none()
            .size(px(26.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_sm()
            .child(icon.draw(16., t.accent));
        let toggle = face
            .id(SharedString::from(format!("proposal-{id}")))
            .role(gpui::Role::Button)
            .aria_expanded(open)
            .focusable()
            .tab_stop(true)
            .cursor_pointer()
            .map(crate::hit!(name.clone()))
            .aria_label(name)
            .key_context("ProposalToggle")
            .hover(|d| d.bg(rgb(t.wash(t.accent, 15))))
            .focus_visible(|d| d.bg(rgb(t.wash(t.accent, 15))));
        let title = Self::go_title(ticket, t, cx)
            .flex_1()
            .focusable()
            .tab_stop(true)
            .key_context("ProposalTitle")
            .focus_visible(Styled::underline);
        // Keep the title first in Tab order, with the chevron on its left.
        div()
            .min_w_0()
            .flex()
            .flex_row_reverse()
            .items_center()
            .gap_2()
            .child(title)
            .child(invoke(toggle, cx, move |s, cx| {
                let from = if s.open_proposal() == Some(&id) {
                    State::Expanded
                } else {
                    State::Collapsed
                };
                let proposal = proposal_after(from, Event::Toggle, &id);
                if s.machines.selected.is_some() {
                    s.machines.set_proposal(proposal);
                } else {
                    s.go.proposal = proposal;
                }
                cx.notify();
            }))
    }

    fn open_proposal(&self) -> Option<&String> {
        if self.machines.selected.is_some() {
            self.machines.proposal()
        } else {
            self.go.proposal.as_ref()
        }
    }
    pub(super) fn desk_go_proposal(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let proposal = docket_core::work_approval::check(ticket);
        let (actions, note, _) = self.new_actions(
            super::Source::Local(repo),
            ticket,
            ProposalSurface::Review,
            t,
            cx,
        );
        let content = div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(format!("Go approval · {}", ticket.id)),
            )
            .child(
                Self::go_title(ticket, t, cx)
                    .text_size(px(23.))
                    .line_height(px(29.)),
            )
            .children(self.defect_pictures(ticket, proposal.visual.as_ref(), Some(repo), t, cx))
            .child(card::answers(proposal, true, t, cx))
            .children(note)
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child("Approves work to start, not a pull request."),
            );
        let content = crate::scroll_cue::wrap(
            div()
                .id("review-go-proposal")
                .track_scroll(&self.go.scroll)
                .overflow_y_scroll()
                .min_h_0()
                .flex_1()
                .child(content),
            &self.go.scroll,
            t.background,
            t,
        );
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(content)
            .child(Self::review_action_rail(actions.justify_end(), t))
    }
    pub(super) fn new_row(
        &self,
        source: super::Source<'_>,
        (ticket, facts): (&Ticket, Option<Div>),
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let mut meta = String::from("New");
        if ticket.ticket_type == TicketType::Epic
            && let super::Source::Local(repo) = source
            && let Some(tree) = repo.tree(id)
        {
            let count = descendants(&tree);
            let noun = if count == 1 { "ticket" } else { "tickets" };
            meta = format!("{meta} · {count} open {noun}");
        }
        let proposal = docket_core::work_approval::check(ticket);
        let (actions, note, _) = self.new_actions(source, ticket, ProposalSurface::Work, t, cx);
        let complete = proposal.gaps.is_empty();
        let open = complete && self.open_proposal() == Some(id);
        let has_facts = facts.is_some();
        self.decision_row((ticket, complete.then_some(open)), meta, actions, t, cx)
            .children(note)
            .children(facts)
            .when(open, |d| d.bg(rgb(t.wash(t.accent, 7))))
            .when(open || !complete, |d| {
                d.when(matches!(source, super::Source::Far(_)), |d| {
                    d.children(self.defect_pictures(ticket, proposal.visual.as_ref(), None, t, cx))
                })
                .child(
                    card::answers(proposal, open, t, cx).when(open || has_facts, |a| {
                        a.mt(px(if has_facts { 12. } else { 4. }))
                    }),
                )
            })
    }
}
