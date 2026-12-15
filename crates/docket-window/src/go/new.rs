use super::{Action, GoReceipt, Repository, Role, Shell};
use crate::{selection::Pane::Go as GoText, theme::Theme};
use docket_core::{RepositoryError, Ticket, TicketType, TriageReceipt, backlog::KeepReceipt};
use gpui::{Div, SharedString, div, prelude::*, rgb};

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
        let why = ticket
            .body
            .lines()
            .map(str::trim)
            .take_while(|l| *l != "## Notes")
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .unwrap_or_default();
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap_1()
            .p_3()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(GoText.plain(cx, meta)),
            )
            .child(Self::go_title(ticket, t, cx))
            .when(!why.is_empty(), |row| {
                row.child(
                    div()
                        .truncate()
                        .text_color(rgb(t.muted))
                        .child(GoText.plain(cx, why.to_owned())),
                )
            })
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [
                        ("Approve", Action::Approve(id.clone()), true),
                        ("Keep in Backlog", Action::Keep(id.clone()), false),
                    ]
                    .into_iter()
                    .map(|(label, action, primary)| {
                        t.button(
                            SharedString::from(format!("{label}-{id}")),
                            label.into(),
                            primary,
                        )
                        .map(crate::hit!(format!("{label} {id}")))
                        .on_click(cx.listener(move |s, _, _, cx| s.go_action(&action, cx)))
                    }),
                ),
            )
    }
}
