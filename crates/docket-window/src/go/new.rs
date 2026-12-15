use super::view::card;
use super::{Action, GoReceipt, Repository, Role, Shell};
use crate::{selection::Pane::Go as GoText, theme::Theme};
use docket_core::{RepositoryError, Ticket, TicketType, TriageReceipt, backlog::KeepReceipt};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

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
    fn new_action_at(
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
        let receipt = self
            .go
            .receipt
            .as_ref()
            .filter(|_| self.go.receipt_root.as_ref() == Some(&root));
        if receipt.is_none() && self.go.error.is_none() {
            return None;
        }
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .py_2()
                .when_some(receipt, |d, saved| {
                    d.child(saved.message()).child(
                        t.button("undo-new", "Undo".into(), false)
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.new_action_at(&root, &Action::Undo, true, cx);
                            })),
                    )
                })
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
                    t.button_frame(SharedString::from(format!("{label}-{id}")), active)
                        .when(primary && epic, |b| {
                            b.map(crate::hit!(format!("Approve {id}")))
                        })
                        .map(crate::hit!(label.clone()))
                        .map(crate::hit!(format!("{label} {id}")))
                        .child(label)
                        .when(backlog, |b| {
                            b.flex_none()
                                .focusable()
                                .tab_stop(true)
                                .focus_visible(|s| s.border_color(rgb(t.accent)))
                                .when(!active, |b| b.border_color(rgb(t.muted)))
                                .when(primary && !epic, |b| b.text_color(rgb(t.accent)))
                        })
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.new_action_at(&root, &action, backlog, cx);
                        }))
                }),
            );
        (actions, note, included)
    }

    pub(super) fn new_row(repo: &Repository, ticket: &Ticket, t: Theme, cx: &Context<Self>) -> Div {
        let id = &ticket.id;
        let mut meta = format!("{id} · {}", ticket.ticket_type.as_str());
        if ticket.ticket_type == TicketType::Epic
            && let Some(tree) = repo.tree(id)
        {
            let count = descendants(&tree);
            let noun = if count == 1 { "ticket" } else { "tickets" };
            meta = format!("{meta} · {count} open {noun}");
        }
        let proposal = docket_core::work_approval::check(ticket);
        let (actions, note, _) = Self::new_actions(repo, ticket, false, t, cx);
        let meta = div()
            .font_family(crate::theme::mono(cx))
            .text_size(px(11.5))
            .text_color(rgb(t.accent))
            .child(GoText.plain(cx, meta));
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(6.))
            .p_3()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(card::header(meta, &proposal, t))
            .child(Self::go_title(ticket, t, cx))
            .child(card::answers(proposal, t, cx))
            .children(note)
            .child(actions)
    }
}
