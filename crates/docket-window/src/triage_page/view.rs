use super::{
    Lane, Link, Page, Selection,
    drag::{self, Landing},
};
use crate::{Shell, kit, theme::Theme};
use docket_core::{
    Status, TicketType,
    first::{Move, Placement},
    ticket_state::{
        State,
        blocked::{Group, Target, TicketRef},
    },
};
use gpui::{Div, FontWeight, SharedString, Stateful, WeakEntity, div, prelude::*, px, rgb};

mod epic;

const INLINE_CARD_LIMIT: usize = 32;

fn line() -> Div {
    div().flex().items_center().gap_2().min_w_0()
}
fn stack() -> Div {
    div().flex().flex_col().min_w_0()
}
fn small(t: Theme, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(rgb(t.muted))
        .child(text.into())
}
fn title(text: impl Into<SharedString>) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(text.into())
}
fn box_face(t: Theme) -> Div {
    stack()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.surface))
}

fn link(t: Theme, id: String, label: String, target: Option<Link>, cx: &Context<Shell>) -> Div {
    let Some(target) = target else {
        return div().child(label);
    };
    div().min_w_0().child(
        kit::navigation_link(
            t,
            SharedString::from(id),
            label,
            kit::LinkArrow::Forward,
            kit::State::Rest,
        )
        .h(px(24.))
        .min_w_0()
        .on_click(cx.listener(move |s, _, _, cx| {
            cx.stop_propagation();
            s.follow_triage(target.clone(), cx);
        })),
    )
}

pub(crate) fn age(day: &str, now: jiff::civil::Date) -> String {
    let Ok(then) = day.parse::<jiff::civil::Date>() else {
        return String::new();
    };
    match then.until(now).map_or(0, |span| span.get_days().max(0)) {
        0 => "Filed today".into(),
        1 => "1 day old".into(),
        days => format!("{days} days old"),
    }
}

#[derive(Clone, Copy)]
struct Paint {
    t: Theme,
    day: jiff::civil::Date,
    scroll_columns: bool,
}

struct Face {
    target: Selection,
    title: String,
    meta: String,
    order: Option<usize>,
    selected: bool,
    epic: Option<epic::Epic>,
    carrying: bool,
}

impl Face {
    fn render(&self, t: Theme, shell: WeakEntity<Shell>) -> Stateful<Div> {
        let target = self.target.clone();
        let name = &self.title;
        let id = SharedString::from(format!("{}:{}", target.root.display(), target.id));
        #[cfg(test)]
        let hit = format!("Triage card {}", target.id);
        let header = line()
            .items_start()
            .when_some(self.order, |d, n| {
                d.child(
                    t.pill(t.accent)
                        .min_w(px(20.))
                        .justify_center()
                        .map(crate::hit!(format!(
                            "Triage place {}: {}",
                            target.id,
                            n.saturating_add(1)
                        )))
                        .child(n.saturating_add(1).to_string()),
                )
            })
            .child(drag::grip(target.clone(), name.clone(), t, shell.clone()))
            .child(
                stack()
                    .flex_1()
                    .gap_1()
                    .child(title(name.clone()).text_size(px(14.)).line_height(px(19.)))
                    .child(small(t, self.meta.clone())),
            )
            .children(
                self.epic
                    .as_ref()
                    .map(|epic| epic.disclosure(target.clone(), t, shell.clone())),
            );
        let face = box_face(t).gap_2().p_3().when(self.selected, |d| {
            d.border_color(rgb(t.accent)).bg(rgb(t.wash(t.accent, 6)))
        });
        kit::select_card(t, id, format!("Select {name}"), face)
            .when(self.carrying, |d| d.opacity(0.5))
            .on_click(move |_, _, cx| {
                drop(shell.update(cx, |s, cx| s.select_triage(target.clone(), cx)));
                cx.stop_propagation();
            })
            .map(crate::hit!(hit))
            .child(header)
    }
}

impl<'a> Page<'a> {
    fn ticket_link(&self, key: TicketRef<'a>) -> Option<Link> {
        let card = self.cards.get(&key)?;
        let selection = Selection::new(key)?;
        if card.ticket.is_backlogged()
            || card
                .repo
                .pause_for(key.id)
                .is_some_and(|p| p.ticket == key.id)
        {
            Some(Link::Select(selection))
        } else {
            Some(Link::Ticket(selection))
        }
    }

    fn reason_text(
        &self,
        group: &Group<'a>,
        shell: &Shell,
    ) -> (&'static str, String, Option<Link>) {
        match group.target {
            Target::Ticket { ticket } => {
                let target = self.ticket_link(ticket);
                let label = if self.paused_by(ticket).is_some() {
                    "You paused this"
                } else if group.backlog {
                    "In Backlog"
                } else if group.state == Some(State::NeedsApproval) {
                    "Needs your approval"
                } else {
                    group
                        .state
                        .map_or("Waiting for another ticket", State::label)
                };
                let target = if label == "Needs your approval" {
                    Selection::new(ticket).map(Link::Approval)
                } else {
                    target
                };
                (label, self.title(ticket).to_owned(), target)
            }
            Target::Cycle { .. } => (
                "Waiting for each other",
                group
                    .cycle_members
                    .iter()
                    .map(|key| self.title(*key))
                    .collect::<Vec<_>>()
                    .join(", "),
                None,
            ),
            Target::Question { ask } => {
                let title = ask
                    .project
                    .and_then(|root| {
                        shell
                            .checkout_questions(root)
                            .iter()
                            .find(|q| q.header.id == ask.id)
                    })
                    .map_or_else(|| group.label.clone(), |q| q.header.title.clone());
                ("Question", title, Selection::new(ask).map(Link::Question))
            }
            Target::Step { ask } => {
                let title = shell
                    .model
                    .as_ref()
                    .and_then(|m| {
                        m.steps
                            .get(ask.project?)?
                            .iter()
                            .find(|step| step.id == ask.id)
                    })
                    .map_or_else(|| group.label.clone(), |step| step.instruction.clone());
                ("Your step", title, Selection::new(ask).map(Link::Steps))
            }
            Target::Pull { project, url } => (
                "Pull request",
                group.label.clone(),
                Selection::new(TicketRef { project, id: url }).map(Link::Pull),
            ),
            Target::Owner { ticket, .. } => (
                "Waiting for you",
                group.label.clone(),
                self.ticket_link(ticket),
            ),
            Target::Planning { map } => ("Planning", group.label.clone(), self.ticket_link(map)),
            Target::Date { .. } => ("Waiting until", group.label.clone(), None),
            Target::Machine { .. } => ("Waiting for a machine", group.label.clone(), None),
            Target::Other { .. } => ("Waiting", group.label.clone(), None),
        }
    }

    fn reason(
        &self,
        group: &Group<'a>,
        id: String,
        expanded: bool,
        t: Theme,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        let (kind, name, target) = self.reason_text(group, shell);
        let tooltip = format!(
            "Holds up {} {}",
            group.holds_up,
            if group.holds_up == 1 {
                "ticket"
            } else {
                "tickets"
            }
        );
        let count = t
            .pill(t.muted)
            .child(group.holds_up.to_string())
            .id(SharedString::from(format!("count-{id}")))
            .aria_label(tooltip.clone())
            .map(crate::hit!(tooltip.clone()))
            .tooltip(move |_, cx| {
                cx.new(|_| crate::connection::Tip(tooltip.clone(), t))
                    .into()
            });
        let resume = if let Target::Ticket { ticket } = group.target
            && kind == "You paused this"
        {
            self.cards
                .get(&ticket)
                .map(|card| shell.triage_resume(card.repo, card.ticket, true, t, cx))
        } else {
            None
        };
        let label = if expanded {
            name
        } else {
            format!("{kind} · {name}")
        };
        stack()
            .when(expanded, |d| {
                d.px_2().py_1().bg(rgb(t.background)).rounded(px(4.)).child(
                    title(kind).text_size(px(11.5)).text_color(rgb(
                        if matches!(kind, "You paused this" | "Needs your approval") {
                            t.needs_you
                        } else {
                            t.muted
                        },
                    )),
                )
            })
            .child(
                line()
                    .child(link(t, id, label, target, cx))
                    .child(count)
                    .child(div().flex_1())
                    .children(resume),
            )
    }

    fn own_approval(&self, target: TicketRef<'a>, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        self.cards
            .get(&target)
            .filter(|card| card.answer.state == Some(State::NeedsApproval))?;
        Some(link(
            t,
            format!("triage-approval-{}", target.id),
            "Needs your approval".into(),
            Selection::new(target).map(Link::Approval),
            cx,
        ))
    }

    fn card(
        &self,
        key: TicketRef<'a>,
        lane: Lane,
        selected: Option<TicketRef<'_>>,
        Paint { day, t, .. }: Paint,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Option<Stateful<Div>> {
        let card = self.cards.get(&key)?;
        let face = self.face(key, selected, day, shell, cx.has_active_drag())?;
        let target = face.target.clone();
        let tickets = face
            .epic
            .as_ref()
            .and_then(|epic| epic.tickets(t, &cx.weak_entity()));
        let gesture = &shell.triage_page.drag;
        let active = cx.has_active_drag();
        let body = face.render(t, cx.weak_entity()).relative();
        let body = match lane {
            Lane::First => body.child(self.first_card_details(key, t, shell, cx)),
            Lane::Paused => body.children(
                card.repo
                    .pause_for(key.id)
                    .map(|pause| self.paused_card_details(key, pause.until.as_deref(), t)),
            ),
            Lane::InTurn => body,
        }
        .children(tickets);
        if lane != Lane::First {
            return Some(body);
        }
        let edge = |after| Landing::FirstEdge {
            anchor: target.clone(),
            after,
        };
        let mut body = body;
        for after in [false, true] {
            if active && gesture.at(&edge(after)) {
                body = body.child(
                    div()
                        .absolute()
                        .left_2()
                        .right_2()
                        .when(after, |d| d.bottom(px(-4.)))
                        .when(!after, |d| d.top(px(-4.)))
                        .child(drag::marker(t, "")),
                );
            }
        }
        Some(drag::zone(body, edge(false), cx))
    }

    fn face(
        &self,
        key: TicketRef<'a>,
        selected: Option<TicketRef<'_>>,
        day: jiff::civil::Date,
        shell: &Shell,
        dragging: bool,
    ) -> Option<Face> {
        let card = self.cards.get(&key)?;
        let kind = if card.ticket.ticket_type == TicketType::Epic {
            "Epic"
        } else {
            "Ticket"
        };
        let target = Selection::new(key)?;
        Some(Face {
            carrying: dragging && shell.triage_page.drag.carrying(&target),
            target,
            title: card.ticket.title.clone(),
            meta: format!(
                "{}  ·  {kind}  ·  {}",
                card.project,
                age(&card.ticket.created, day)
            ),
            order: self.order(key),
            selected: selected == Some(key),
            epic: self.epic(key, shell),
        })
    }

    fn first_card_details(
        &self,
        key: TicketRef<'a>,
        t: Theme,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        let reasons = self.reasons(key);
        let own = self.own_approval(key, t, cx);
        if reasons.is_empty() && own.is_none() {
            return small(t, "Nothing is holding this up.")
                .map(crate::hit!("Nothing is holding this up."));
        }
        let shown = if own.is_some() { 1 } else { 2 };
        stack()
            .pt_2()
            .gap(px(5.))
            .border_t_1()
            .border_color(rgb(t.border))
            .children(own)
            .children(reasons.iter().take(shown).enumerate().map(|(i, reason)| {
                self.reason(reason, format!("card-{}-{i}", key.id), true, t, shell, cx)
            }))
            .when(reasons.len() > shown, |d| {
                d.child(link(
                    t,
                    "more-reasons".into(),
                    format!("and {} more", reasons.len().saturating_sub(shown)),
                    Selection::new(key).map(Link::Select),
                    cx,
                ))
            })
    }

    fn paused_card_details(&self, key: TicketRef<'a>, until: Option<&str>, t: Theme) -> Div {
        let until = until.map_or_else(
            || "Until you resume".to_owned(),
            |id| {
                let name = self
                    .cards
                    .values()
                    .find(|card| card.ticket.id == id)
                    .map_or(id, |card| &card.ticket.title);
                format!("Until {name} is done")
            },
        );
        let waiting = self.first_waiting(key, false);
        stack().gap_2().child(small(t, until)).when_some(
            waiting.first().and_then(|first| self.first_label(*first)),
            |d, label| {
                let extra = waiting.len().saturating_sub(1);
                let label = if extra > 0 {
                    format!("{label} and {extra} more")
                } else {
                    label
                };
                d.child(
                    t.pill(t.needs_you)
                        .self_start()
                        .whitespace_normal()
                        .child(format!("Holds up {label}")),
                )
            },
        )
    }

    fn first_label(&self, key: TicketRef<'a>) -> Option<String> {
        Some(format!(
            "#{} · {}",
            self.order(key)?.saturating_add(1),
            self.title(key)
        ))
    }

    fn lane(
        &self,
        lane: Lane,
        narrow: bool,
        selected: Option<TicketRef<'_>>,
        paint: Paint,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Stateful<Div> {
        let t = paint.t;
        let (name, hint, empty, cards) = match lane {
            Lane::First => (
                "First",
                "In the order you chose",
                "Nothing is first, so docket picks the order. Drag work here, or select it and choose Do first.",
                &self.lanes.first,
            ),
            Lane::InTurn => (
                "In turn",
                "In project order",
                "No work in this lane.",
                &self.lanes.in_turn,
            ),
            Lane::Paused => (
                "Paused",
                "Nothing new starts",
                "Nothing is paused.",
                &self.lanes.paused,
            ),
        };
        let tail = Landing::Lane(lane);
        let targeted = cx.has_active_drag() && shell.triage_page.drag.at(&tail);
        let marker = || {
            drag::marker(
                t,
                match lane {
                    Lane::First => "Drop at end of First",
                    Lane::InTurn => "Drop in project order",
                    Lane::Paused => "Drop to review pause",
                },
            )
        };
        let body = if paint.scroll_columns && lane == Lane::InTurn {
            self.in_turn_list(selected, paint, shell, cx)
        } else {
            let end = div()
                .id("triage-drop-end")
                .min_h(px(48.))
                .p_2()
                .rounded_md()
                .when(targeted, |d| d.bg(rgb(t.wash(t.accent, 9))).child(marker()));
            let cards = stack()
                .gap_2()
                .when(cards.is_empty(), |d| {
                    d.child(small(t, empty).p_2().map(crate::hit!(empty)))
                })
                .children(
                    cards
                        .iter()
                        .filter_map(|&key| self.card(key, lane, selected, paint, shell, cx)),
                )
                .child(if lane == Lane::First && !cards.is_empty() {
                    drag::zone(end, tail.clone(), cx)
                } else {
                    end
                });
            if paint.scroll_columns {
                div()
                    .id(name)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(cards)
                    .into_any_element()
            } else {
                cards.into_any_element()
            }
        };
        let column = stack()
            .id(name)
            .when(!narrow, |d| {
                d.flex_1()
                    .flex_basis(px(0.))
                    .when(paint.scroll_columns, Styled::h_full)
                    .when(lane == Lane::First, |d| d.flex_grow(1.65))
            })
            .gap_3()
            .map(crate::hit!(format!("Triage lane {name}")))
            .child(lane_heading(t, name, hint, cards.len()))
            .child(body);
        if lane == Lane::First && !cards.is_empty() {
            column
        } else {
            // Keep the drop target around the virtual list as well as inline rows.
            drag::zone(
                column.when(
                    paint.scroll_columns && lane == Lane::InTurn && targeted,
                    |d| d.child(marker()),
                ),
                tail,
                cx,
            )
        }
    }

    fn in_turn_list(
        &self,
        selected: Option<TicketRef<'_>>,
        paint: Paint,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> gpui::AnyElement {
        let rows: Vec<_> = self
            .lanes
            .in_turn
            .iter()
            .filter_map(|&key| self.face(key, selected, paint.day, shell, cx.has_active_drag()))
            .collect();
        let state = &shell.triage_page.in_turn;
        if state.item_count() != rows.len() {
            let position = state.logical_scroll_top();
            state.reset(rows.len());
            state.scroll_to(position);
        }
        let t = paint.t;
        let weak = cx.weak_entity();
        let scroll = state.clone();
        div()
            .id("triage-in-turn-scroll")
            .flex_1()
            .min_h_0()
            .on_key_down(move |event, window, cx| {
                let delta = match event.keystroke.key.as_str() {
                    "pageup" => px(-350.),
                    "pagedown" => px(350.),
                    _ => return,
                };
                scroll.scroll_by(delta);
                window.refresh();
                cx.stop_propagation();
            })
            .child(
                gpui::list(state.clone(), move |index, _, _| {
                    div()
                        .pb_2()
                        .children(rows.get(index).map(|row| {
                            let tickets = row.epic.as_ref().and_then(|epic| epic.tickets(t, &weak));
                            row.render(t, weak.clone()).children(tickets)
                        }))
                        .into_any_element()
                })
                .size_full(),
            )
            .into_any_element()
    }

    fn waits_for(&self, key: TicketRef<'a>, t: Theme, shell: &Shell, cx: &Context<Shell>) -> Div {
        let mut upstream = self.upstream(key);
        let reasons = self.reasons(key);
        let waits_for = count_label("Waits for", upstream.len());
        for reason in &reasons {
            if let Target::Ticket { ticket } = reason.target {
                upstream.remove(&ticket);
            }
            for member in &reason.cycle_members {
                upstream.remove(member);
            }
        }
        let own_approval = self.own_approval(key, t, cx);
        let no_waits = upstream.is_empty() && reasons.is_empty() && own_approval.is_none();
        stack()
            .flex_1()
            .gap_1()
            .child(
                stack()
                    .map(crate::hit!(waits_for.as_str()))
                    .child(title(waits_for).text_size(px(13.))),
            )
            .children(own_approval)
            .children(
                reasons.iter().enumerate().map(|(i, group)| {
                    self.reason(group, format!("strip-{i}"), false, t, shell, cx)
                }),
            )
            .when(reasons.is_empty(), |d| {
                d.when(no_waits, |d| d.child(small(t, "Nothing to show.")))
                    .children(upstream.iter().map(|k| {
                        link(
                            t,
                            format!("wait-{}", k.id),
                            self.title(*k).to_owned(),
                            self.ticket_link(*k),
                            cx,
                        )
                    }))
            })
            .when(!reasons.is_empty() && !upstream.is_empty(), |d| {
                let count = upstream.len();
                let more = format!(
                    "and {count} other {}",
                    if count == 1 { "ticket" } else { "tickets" }
                );
                d.child(
                    stack()
                        .map(crate::hit!(more.as_str()))
                        .child(small(t, more)),
                )
            })
    }

    fn dependencies(
        &self,
        key: TicketRef<'a>,
        t: Theme,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        let downstream = self.downstream(key);
        let mut listed: Vec<_> = self
            .first
            .iter()
            .filter(|&&first| {
                downstream.contains(&first)
                    || self
                        .first_reach
                        .get(&first)
                        .is_some_and(|keys| keys.contains(&key))
            })
            .copied()
            .collect();
        if listed.is_empty() {
            listed.extend(downstream.iter().take(1).copied());
        }
        let more = downstream
            .len()
            .saturating_sub(listed.iter().filter(|k| downstream.contains(k)).count());
        let holds = stack()
            .flex_1()
            .gap_1()
            .child(title(count_label("Holds up", downstream.len())).text_size(px(13.)))
            .when(listed.is_empty(), |d| d.child(small(t, "Nothing to show.")))
            .children(listed.iter().map(|&k| {
                link(
                    t,
                    format!("holds-{}", k.id),
                    self.title(k).to_owned(),
                    Selection::new(k)
                        .filter(|_| self.order(k).is_some())
                        .map(Link::Select)
                        .or_else(|| self.ticket_link(k)),
                    cx,
                )
            }))
            .when(more > 0, |d| {
                d.child(small(
                    t,
                    format!(
                        "and {more} other {}",
                        if more == 1 { "ticket" } else { "tickets" }
                    ),
                ))
            });
        line()
            .items_start()
            .gap(px(20.))
            .pt_2()
            .border_t_1()
            .border_color(rgb(t.border))
            .child(self.waits_for(key, t, shell, cx))
            .child(holds)
    }

    fn first_moves(&self, key: TicketRef<'a>, all_projects: bool) -> Option<[Option<Move>; 2]> {
        if all_projects {
            let index = self.order(key)?;
            return Some([
                (index > 0).then_some(Move::Earlier),
                (index.saturating_add(1) < self.first.len()).then_some(Move::Later),
            ]);
        }
        let visible = &self.lanes.first;
        let index = visible.iter().position(|&card| card == key)?;
        let earlier = index
            .checked_sub(1)
            .and_then(|index| visible.get(index))
            .map(|card| Move::Place(Placement::Before(card.id.to_owned())));
        let later = visible
            .get(index.saturating_add(1))
            .map(|card| Move::Place(Placement::After(card.id.to_owned())));
        Some([earlier, later])
    }

    fn strip(
        &self,
        key: TicketRef<'a>,
        narrow: bool,
        t: Theme,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        let card = self.cards.get(&key)?;
        let (repo, ticket) = (card.repo, card.ticket);
        let order = self.order(key);
        let paused = self.paused_by(key);
        let item = if let Some(index) = order {
            format!(
                "First · {} of {}",
                index.saturating_add(1),
                self.first.len()
            )
        } else if ticket.is_backlogged() {
            "Backlog".into()
        } else if paused.is_some() {
            "Paused".into()
        } else if ticket.status() == Status::Closed {
            "Closed".into()
        } else {
            "In turn".into()
        };
        let asking = shell.pause_question_open(repo, ticket);
        let mut controls = line().flex_wrap();
        if !asking && !ticket.is_backlogged() && ticket.status() != Status::Closed {
            let mut first = shell
                .triage_first_controls(
                    (repo, ticket),
                    self.first_moves(key, shell.all_projects()),
                    t,
                    cx,
                )
                .into_iter();
            let pause = if paused == Some(key) {
                Some(shell.triage_resume(repo, ticket, false, t, cx))
            } else if paused.is_none() {
                shell.triage_pause_button(repo, ticket, t, cx)
            } else {
                None
            };
            controls = controls
                .children(first.next())
                .children(pause)
                .children(first);
        }
        let (warning, child_notice, pause) = selection_pause_notices(shell, card, asking, t, cx);
        Some(
            stack()
                .flex_none()
                .gap_2()
                .p_3()
                .bg(rgb(t.surface))
                .border_t_1()
                .border_color(rgb(t.border))
                .map(crate::hit!("Triage selection strip"))
                .children(shell.triage_board_move_notice(t, cx))
                .children(child_notice)
                .child(
                    line()
                        .justify_between()
                        .flex_wrap()
                        .child(
                            stack()
                                .flex_1()
                                .gap_1()
                                .child(small(
                                    t,
                                    format!("{item}  /  {}  /  {}", card.project, key.id),
                                ))
                                .child(
                                    title(ticket.title.clone())
                                        .text_size(px(16.))
                                        .map(crate::hit!(format!("Triage selected {}", key.id))),
                                ),
                        )
                        .when(!asking, |d| {
                            d.child(
                                controls
                                    .children(shell.triage_backlog_actions(repo, ticket, t, cx)),
                            )
                        }),
                )
                .child(
                    div()
                        .id("triage-dependencies")
                        .track_scroll(&shell.triage_page.dependencies)
                        .overflow_y_scroll()
                        .max_h(px(if narrow && !asking { 122. } else { 244. }))
                        .child(
                            stack()
                                .gap_2()
                                .children(warning)
                                .child(self.dependencies(key, t, shell, cx)),
                        ),
                )
                .children(pause)
                .when(!shell.triage_board_move_active(), |d| {
                    d.children(shell.first_notice(repo, ticket, t, cx))
                })
                .children(shell.triage_backlog_notice(repo, ticket, t, cx)),
        )
    }
}

fn lane_heading(t: Theme, name: &'static str, hint: &'static str, count: usize) -> Div {
    stack()
        .flex_none()
        .gap_1()
        .pb_2()
        .border_b_1()
        .border_color(rgb(t.border))
        .child(
            line().child(title(name).text_size(px(16.))).child(
                t.pill(t.muted)
                    .map(crate::hit!(format!("Triage {name} count {count}")))
                    .child(count.to_string()),
            ),
        )
        .child(small(t, hint))
}

fn selection_pause_notices(
    shell: &Shell,
    card: &docket_core::triage::Card<'_>,
    asking: bool,
    t: Theme,
    cx: &Context<Shell>,
) -> (Option<Div>, Option<Div>, Option<Div>) {
    let notice = shell.pause_notice(card.repo, card.ticket, t, cx);
    if asking {
        (notice, None, None)
    } else if shell.triage_child_is_open(card.repo, card.ticket) {
        (None, notice, None)
    } else {
        (None, None, notice)
    }
}

fn count_label(heading: &str, count: usize) -> String {
    format!(
        "{heading} · {count} {}",
        if count == 1 { "ticket" } else { "tickets" }
    )
}

impl Shell {
    pub(crate) fn triage_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let narrow = self.ticket_width() < 810;
        let now = self.ticket_clock();
        let day = now.to_zoned(jiff::tz::TimeZone::system()).date();
        let page = Page::read(self, now);
        let scroll_columns = !narrow && page.lanes.in_turn.len() > INLINE_CARD_LIMIT;
        let unreadable: Vec<_> = self
            .triage_projects()
            .filter(|project| project.readable().is_none())
            .map(|project| crate::model::name(&project.root))
            .collect();
        let selected = self
            .triage_page
            .selected
            .as_ref()
            .filter(|selected| self.triage_in_scope(&selected.root))
            .map(Selection::key)
            .filter(|k| page.cards.contains_key(k))
            .or_else(|| page.lanes.default_selection());
        let header = stack()
            .flex_none()
            .gap_1()
            .child(title("Triage").text_size(px(22.)).line_height(px(26.)))
            .child(small(
                t,
                "Choose what goes first and see what’s holding it up.",
            ));
        let body = if self.model.is_none() {
            box_face(t)
                .p_4()
                .gap_3()
                .child("Reading tickets and builds…")
                .children([140., 210., 175.].into_iter().map(|width| {
                    div()
                        .w(px(width))
                        .h(px(8.))
                        .rounded_full()
                        .bg(rgb(t.border))
                }))
        } else if page.lanes.default_selection().is_none() && unreadable.is_empty() {
            box_face(t)
                .p_4()
                .child("No open work. New tickets show here once they’re filed.")
        } else {
            let lanes = line()
                .items_start()
                .gap_3()
                .when(narrow, |d| d.flex_col().items_stretch())
                .when(scroll_columns, |d| d.flex_1().min_h_0())
                .children(
                    [Lane::First, Lane::InTurn, Lane::Paused]
                        .into_iter()
                        .map(|lane| {
                            page.lane(
                                lane,
                                narrow,
                                selected,
                                Paint {
                                    t,
                                    day,
                                    scroll_columns,
                                },
                                self,
                                cx,
                            )
                        }),
                );
            stack().gap_3().when(scroll_columns, |d| d.flex_1().min_h_0()).when(!unreadable.is_empty(), |d| {
                let projects = unreadable.join(", ");
                d.child(line().justify_between().px_3().py_2().rounded(px(5.)).bg(rgb(t.wash(t.needs_you, 10)))
                    .child(div().child(format!("Can’t read {projects}’s tickets, so work that waits for them may be missing here. Do first and Pause still work for other projects.")))
                    .child(kit::secondary(t, "triage-retry-read", "Try again".into(), kit::State::Rest).on_click(cx.listener(|_, _, _, cx| Self::retry_triage_read(cx)))))
            }).child(lanes)
        };
        drag::track(stack(), &self.triage_page.drag, cx)
            .w_full()
            .min_h_0()
            .flex_1()
            .text_size(px(13.))
            .line_height(px(19.))
            .child(
                div()
                    .id("triage-lanes")
                    .min_h_0()
                    .flex_1()
                    .when(!scroll_columns, |d| {
                        d.overflow_y_scroll().track_scroll(&self.triage_page.scroll)
                    })
                    .when(scroll_columns, Styled::overflow_hidden)
                    .child(
                        stack()
                            .gap_4()
                            .p_4()
                            .when(scroll_columns, Styled::h_full)
                            .child(header)
                            .child(body),
                    ),
            )
            .children(selected.and_then(|id| page.strip(id, narrow, t, self, cx)))
            .on_key_down(kit::tab_key)
    }

    fn retry_triage_read(cx: &mut Context<Self>) {
        let Ok(path) = docket_platform::window_config() else {
            return;
        };
        let started = std::time::Instant::now();
        cx.spawn(async move |this, cx| {
            let model = cx
                .background_spawn(async move { crate::model::Model::read(&path) })
                .await;
            drop(this.update(cx, |shell, cx| shell.install(model, started, cx)));
        })
        .detach();
    }
}
