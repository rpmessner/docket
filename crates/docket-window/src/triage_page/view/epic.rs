use super::{Page, Selection, line, small, stack, title};
use crate::{Shell, kit, theme::Theme};
use docket_core::{TicketType, first::Move, ticket_state::blocked::TicketRef};
use gpui::{Div, ScrollHandle, Stateful, WeakEntity, prelude::*, px, rgb};

pub(super) struct Epic {
    count: usize,
    open: Option<Open>,
}

struct Open {
    members: Vec<Member>,
    scroll: ScrollHandle,
}

struct Member {
    target: Selection,
    name: String,
    status: String,
    first: bool,
    can_first: bool,
    can_pause: bool,
}

impl<'a> Page<'a> {
    pub(super) fn epic(&self, key: TicketRef<'a>, shell: &Shell) -> Option<Epic> {
        let card = self.cards.get(&key)?;
        if card.ticket.ticket_type != TicketType::Epic {
            return None;
        }
        let members = self.children.get(&key)?;
        let open =
            (shell.triage_page.opened.as_ref().map(Selection::key) == Some(key)).then(|| {
                let parent_paused = self.paused_by(key).is_some();
                let members = members
                    .iter()
                    .filter_map(|&member| {
                        let card = self.cards.get(&member)?;
                        let first = self.order(member);
                        let paused = self.paused_by(member);
                        let status = if let Some(index) = first {
                            let rank = index.saturating_add(1);
                            if parent_paused {
                                format!("First #{rank} · Epic stays paused")
                            } else {
                                format!("First #{rank}")
                            }
                        } else if paused == Some(member) {
                            "Paused on its own".into()
                        } else if paused.is_some() {
                            "Paused with epic".into()
                        } else {
                            "In turn".into()
                        };
                        Some(Member {
                            target: Selection::new(member)?,
                            name: card.ticket.title.clone(),
                            status,
                            first: first.is_some(),
                            can_first: shell.triage_first_available(),
                            can_pause: paused.is_none()
                                && shell.pause_action(card.repo, card.ticket).is_some(),
                        })
                    })
                    .collect();
                Open {
                    members,
                    scroll: shell.triage_page.members.clone(),
                }
            });
        Some(Epic {
            count: members.len(),
            open,
        })
    }
}

impl Epic {
    pub(super) fn disclosure(
        &self,
        target: Selection,
        t: Theme,
        shell: WeakEntity<Shell>,
    ) -> Stateful<Div> {
        let open = self.open.is_some();
        let noun = if self.count == 1 { "ticket" } else { "tickets" };
        let label = format!("{} {noun}", self.count);
        let mark = if open { '▾' } else { '▸' };
        kit::secondary(
            t,
            "triage-epic-disclosure",
            format!("{mark} {label}"),
            kit::State::Rest,
        )
        .flex_none()
        .h(px(25.))
        .px_2()
        .aria_label(label)
        .aria_expanded(open)
        .map(crate::hit!(format!("Open tickets {}", target.id)))
        .on_click(move |_, _, cx| {
            drop(shell.update(cx, |s, cx| {
                s.select_triage(target.clone(), cx);
                s.triage_page.opened = (!open).then(|| target.clone());
                s.triage_page.members = ScrollHandle::default();
            }));
            cx.stop_propagation();
        })
    }

    pub(super) fn tickets(&self, t: Theme, shell: &WeakEntity<Shell>) -> Option<Div> {
        let open = self.open.as_ref()?;
        let scroll = &open.scroll;
        Some(
            stack()
                .gap_2()
                .pt_2()
                .border_t_1()
                .border_color(rgb(t.border))
                .child(title(format!("Tickets · {}", self.count)).text_size(px(13.)))
                .child(
                    kit::scroll_pane(t, "triage-epic-members", "Epic tickets", scroll.clone())
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .tab_stop(false)
                        .max_h(px(245.))
                        .map(crate::hit!("Triage epic tickets"))
                        .children(open.members.iter().enumerate().map(|(i, member)| {
                            member
                                .render(t, shell.clone(), scroll, i, open.members.len())
                                .flex_none()
                        })),
                ),
        )
    }
}

impl Member {
    fn render(
        &self,
        t: Theme,
        shell: WeakEntity<Shell>,
        scroll: &ScrollHandle,
        index: usize,
        count: usize,
    ) -> Stateful<Div> {
        let label = if self.first { "Not first" } else { "Do first" };
        let write = if self.first { Move::Remove } else { Move::Add };
        let target = self.target.clone();
        let first_shell = shell.clone();
        let first = kit::secondary(
            t,
            "member-first",
            label.into(),
            if self.can_first {
                kit::State::Rest
            } else {
                kit::State::Disabled
            },
        )
        .h(px(25.))
        .aria_label(format!("{label}: {}", self.name))
        .map(crate::hit!(format!("{label} {}", self.target.id)))
        .when(self.can_first, |d| {
            reveal_on_tab(
                d,
                scroll,
                index.checked_sub(1),
                (!self.can_pause)
                    .then_some(index.saturating_add(1))
                    .filter(|&i| i < count),
            )
            .on_click(move |_, _, cx| {
                drop(first_shell.update(cx, |s, cx| {
                    s.triage_move_first(target.clone(), write.clone(), cx);
                }));
                cx.stop_propagation();
            })
        });
        line()
            .id(format!("triage-member-{}", self.target.id))
            .flex_wrap()
            .justify_between()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(t.background))
            .child(
                stack()
                    .flex_1()
                    .flex_basis(px(130.))
                    .child(title(self.name.clone()))
                    .child(
                        small(t, self.status.clone())
                            .map(crate::hit!(format!("{} {}", self.target.id, self.status))),
                    ),
            )
            .child(line().flex_none().child(first).when(self.can_pause, |d| {
                let target = self.target.clone();
                d.child(
                    reveal_on_tab(
                        kit::secondary(t, "member-pause", "Pause".into(), kit::State::Rest)
                            .h(px(25.))
                            .aria_label(format!("Pause: {}", self.name))
                            .map(crate::hit!(format!("Pause {}", self.target.id))),
                        scroll,
                        None,
                        Some(index.saturating_add(1)).filter(|&i| i < count),
                    )
                    .on_click(move |_, w, cx| {
                        drop(shell.update(cx, |s, cx| s.triage_pause_for(&target, w, cx)));
                        cx.stop_propagation();
                    }),
                )
            }))
    }
}

fn reveal_on_tab(
    button: Stateful<Div>,
    scroll: &ScrollHandle,
    previous: Option<usize>,
    next: Option<usize>,
) -> Stateful<Div> {
    let scroll = scroll.clone();
    button.on_key_down(move |key, w, _| {
        if key.keystroke.key == "tab" {
            let row = if key.keystroke.modifiers.shift {
                previous
            } else {
                next
            };
            if let Some(row) = row {
                scroll.scroll_to_item(row);
                w.refresh();
            }
        }
    })
}
