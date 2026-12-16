use super::approved::invoke;
use super::view::card;
use super::{Action, GoReceipt, Repository, Role, Shell};
use crate::{
    kit,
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

    pub(crate) fn new_actions(
        repo: &Repository,
        ticket: &Ticket,
        backlog: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, Option<String>, Option<usize>) {
        let id = &ticket.id;
        let epic = ticket.ticket_type == TicketType::Epic;
        let mut note = None;
        let mut included = None;
        let (label, approve) = if epic {
            let (ids, excluded) = repo.preview_new_epic(id);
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
        let eligible = docket_core::work_approval::incomplete(ticket).is_none();
        let actions = div()
            .flex()
            .gap_2()
            .items_center()
            .when(!backlog, |d| d.mt(px(2.)).flex_wrap())
            .children(
                [
                    (label, approve, true),
                    ("Keep in Backlog".into(), Action::Keep(id.clone()), false),
                ]
                .into_iter()
                .filter(|(_, _, primary)| !primary || eligible)
                .map(|(label, action, primary)| {
                    let root = repo.root.clone();
                    let active = primary && (!backlog || epic);
                    let key = SharedString::from(format!("{label}-{id}"));
                    let accessible = format!("{label} {id}");
                    #[cfg(test)]
                    let hit = label.clone();
                    let button = if backlog {
                        t.button_frame(key, active).child(label)
                    } else if active {
                        kit::primary(t, key, label, kit::State::Rest)
                    } else {
                        kit::secondary(t, key, label, kit::State::Rest)
                    };
                    button
                        .when(primary && epic, |b| {
                            b.map(crate::hit!(format!("Approve {id}")))
                        })
                        .map(crate::hit!(hit))
                        .map(crate::hit!(accessible.clone()))
                        .aria_label(accessible)
                        .when(backlog, |b| {
                            b.flex_none()
                                .focusable()
                                .tab_stop(true)
                                .focus_visible(|s| s.border_color(rgb(t.accent)))
                                .when(!active, |b| b.border_color(rgb(t.muted)))
                                .when(primary && !epic, |b| b.text_color(rgb(t.accent)))
                        })
                        .when(!backlog, |button| {
                            let keyboard = action.clone();
                            let path = root.clone();
                            button
                                .key_context(if primary { "NewApprove" } else { "NewKeep" })
                                .on_key_down(cx.listener(
                                    move |s, e: &gpui::KeyDownEvent, _, cx| {
                                        if super::approved::activate(e) {
                                            s.new_action_at(&path, &keyboard, false, cx);
                                            cx.stop_propagation();
                                        }
                                    },
                                ))
                        })
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.new_action_at(&root, &action, backlog, cx);
                        }))
                }),
            );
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
            .child(title)
            .child(invoke(toggle, cx, move |s, cx| {
                let from = if s.go.proposal.as_ref() == Some(&id) {
                    State::Expanded
                } else {
                    State::Collapsed
                };
                s.go.proposal = proposal_after(from, Event::Toggle, &id);
                cx.notify();
            }))
    }

    pub(super) fn new_row(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let mut meta = String::from("New");
        if ticket.ticket_type == TicketType::Epic
            && let Some(tree) = repo.tree(id)
        {
            let count = descendants(&tree);
            let noun = if count == 1 { "ticket" } else { "tickets" };
            meta = format!("{meta} · {count} open {noun}");
        }
        let proposal = docket_core::work_approval::check(ticket);
        let (actions, note, _) = Self::new_actions(repo, ticket, false, t, cx);
        let complete = proposal.gaps.is_empty();
        let open = complete && self.go.proposal.as_ref() == Some(id);
        self.decision_row((ticket, complete.then_some(open)), meta, actions, t, cx)
            .children(note)
            .when(open, |d| d.bg(rgb(t.wash(t.accent, 7))))
            .when(open || !complete, |d| {
                d.child(card::answers(proposal, open, t, cx).when(open, |a| a.mt(px(4.))))
            })
    }
}
