use super::{State, Theme, View, row, stack};
use crate::kit;
use docket_core::remote::TriageCard;
use gpui::{Div, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb};
use std::time::SystemTime;

fn title(label: impl Into<SharedString>, size: f32) -> Div {
    div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(size))
        .child(label.into())
}

fn small(t: Theme, label: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(rgb(t.muted))
        .child(label.into())
}

#[derive(Clone, Copy)]
enum Lane {
    First,
    InTurn,
    Paused,
}

impl Lane {
    fn labels(self, machine: &str) -> (&'static str, String, &'static str) {
        match self {
            Self::First => (
                "First",
                format!("Order chosen on {machine}"),
                "Nothing is first.",
            ),
            Self::InTurn => (
                "In turn",
                "In project order".into(),
                "No work in this lane.",
            ),
            Self::Paused => ("Paused", "Nothing new starts".into(), "Nothing is paused."),
        }
    }
}

impl View<'_> {
    fn triage_status(&self, disconnected: bool, old: bool) -> Div {
        let reader = &self.s.triage;
        let machine = self.machine;
        let t = self.t;
        let missing = reader.missing_projects();
        let warning = old || disconnected || reader.failed || !missing.is_empty();
        let ink = if warning { t.needs_you } else { t.identity };
        let label = if disconnected {
            format!("Not connected to {machine} · Read only")
        } else if old {
            "Triage needs a newer docket".into()
        } else if reader.failed {
            format!("Couldn’t read Triage on {machine}")
        } else if !missing.is_empty() {
            "Some Triage projects couldn’t be read".into()
        } else {
            format!("{machine} · Read only")
        };
        let freshness = (warning && (!old || disconnected)).then(|| {
            reader.last_read().map_or_else(
                || {
                    if reader.page().is_some() {
                        "No complete Triage read yet".into()
                    } else {
                        "No saved Triage yet".into()
                    }
                },
                |at| {
                    let elapsed = SystemTime::now()
                        .duration_since(at)
                        .map_or(0, |elapsed| elapsed.as_secs());
                    format!("Last read {} ago", crate::view::elapsed_label(elapsed))
                },
            )
        });
        let detail = (!disconnected && !reader.failed).then_some(if old {
            "Board, List, Graph, Timeline and Backlog still work."
        } else {
            "Changes can only be made on that machine."
        });
        super::super::reader_status(t, ink, label, freshness, detail, true)
    }

    pub(super) fn triage(&self, page: Div) -> Div {
        let reader = &self.s.triage;
        let machine = self.machine;
        let t = self.t;
        let old = self
            .s
            .data
            .as_ref()
            .is_some_and(|d| d.triage_version != Some(1));
        let disconnected = matches!(self.s.state, State::Offline | State::Stale | State::Missing);
        let missing = reader.missing_projects();
        let page = page.child(self.triage_status(disconnected, old));
        let mut body = stack()
            .gap_4()
            .p_4()
            .child(title("Triage", 22.).line_height(px(26.)));
        if old && !disconnected {
            return page.child(body.child(small(
                t,
                format!("Update docket on {machine} to see its First, In turn and Paused lists."),
            )));
        }
        if !missing.is_empty() {
            let detail = if reader.last_read().is_some() {
                "Showing the last complete Triage page."
            } else {
                "Showing the projects that were read."
            };
            body = body.child(small(
                t,
                format!("Couldn’t read {}. {detail}", missing.join(", ")),
            ));
        }
        let Some(snapshot) = reader.page() else {
            let detail = if disconnected {
                "Reconnect to read this machine’s Triage."
            } else if reader.failed {
                "Use Retry to read this machine’s Triage."
            } else {
                "Reading this machine’s Triage…"
            };
            return page.child(body.child(small(t, detail)));
        };
        let lanes = [
            (Lane::First, snapshot.first.as_slice()),
            (Lane::InTurn, snapshot.in_turn.as_slice()),
            (Lane::Paused, snapshot.paused.as_slice()),
        ];
        let selected = lanes
            .iter()
            .flat_map(|(_, cards)| cards.iter())
            .find(|card| {
                reader
                    .selection
                    .as_ref()
                    .is_some_and(|(project, id)| *project == card.project && *id == card.id)
            })
            .or_else(|| lanes.iter().find_map(|(_, cards)| cards.first()));
        page.child(
            div()
                .id("far-triage-lanes")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(body.child(self.triage_columns(lanes, selected, snapshot.day))),
        )
        .children(selected.map(|card| self.triage_footer(card)))
    }

    fn triage_columns(
        &self,
        lanes: [(Lane, &[TriageCard]); 3],
        selected: Option<&TriageCard>,
        day: jiff::civil::Date,
    ) -> Div {
        let t = self.t;
        row()
            .items_start()
            .gap_3()
            .when(self.shell.ticket_width() < 810, |d| {
                d.flex_col().items_stretch()
            })
            .children(lanes.into_iter().map(|(lane, cards)| {
                let (name, hint, empty) = lane.labels(self.machine);
                stack()
                    .min_w_0()
                    .flex_1()
                    .flex_basis(px(0.))
                    .gap_3()
                    .when(matches!(lane, Lane::First), |d| d.flex_grow(1.65))
                    .child(
                        stack()
                            .gap_1()
                            .pb_2()
                            .border_b_1()
                            .border_color(rgb(t.border))
                            .child(
                                row()
                                    .child(title(name, 16.))
                                    .child(t.pill(t.muted).child(cards.len().to_string())),
                            )
                            .child(small(t, hint)),
                    )
                    .child(
                        stack()
                            .gap_2()
                            .when(cards.is_empty(), |d| d.child(small(t, empty).p_2()))
                            .children(cards.iter().enumerate().map(|(i, card)| {
                                let active = selected.is_some_and(|sel| std::ptr::eq(sel, card));
                                self.triage_card(lane, i, card, day, active)
                            })),
                    )
            }))
    }

    fn triage_card(
        &self,
        lane: Lane,
        index: usize,
        card: &TriageCard,
        day: jiff::civil::Date,
        active: bool,
    ) -> Stateful<Div> {
        let t = self.t;
        let name = &card.title;
        let kind = if card.epic { "Epic" } else { "Ticket" };
        let age = crate::triage_page::age(&card.created, day);
        let header = row()
            .items_start()
            .when(matches!(lane, Lane::First), |d| {
                d.child(
                    t.pill(t.accent)
                        .min_w(px(20.))
                        .justify_center()
                        .child(index.saturating_add(1).to_string()),
                )
            })
            .child(
                stack()
                    .min_w_0()
                    .gap_1()
                    .child(title(name.clone(), 14.).line_height(px(19.)))
                    .child(small(t, format!("{} · {kind} · {age}", card.project_name))),
            );
        let detail = match lane {
            Lane::First => Some(
                card.first_summary
                    .as_ref()
                    .or_else(|| card.waits_for.first())
                    .cloned()
                    .unwrap_or_else(|| "Nothing is holding this up.".into()),
            ),
            Lane::Paused => Some(card.pause_until.as_ref().map_or_else(
                || format!("Until resumed on {}", self.machine),
                |name| format!("Until {name} is done"),
            )),
            Lane::InTurn if card.building => Some("Building".into()),
            Lane::InTurn => None,
        };
        let face = stack()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.surface))
            .p_3()
            .when(active, |d| {
                d.border_color(rgb(t.accent)).bg(rgb(t.wash(t.accent, 6)))
            })
            .child(header)
            .when_some(detail, |d, detail| {
                #[cfg(test)]
                let hit = format!("Triage card note {detail}");
                d.child(
                    small(t, detail)
                        .map(crate::hit!(hit))
                        .pt_2()
                        .border_t_1()
                        .border_color(rgb(t.border)),
                )
            });
        let target = (card.project.clone(), card.id.clone());
        let machine = self.machine.to_owned();
        kit::select_card(
            t,
            SharedString::from(format!("far-triage-{}-{}-{index}", card.project, card.id)),
            format!("Read {name}"),
            face,
        )
        .on_click(self.cx.listener(move |shell, _, _, cx| {
            if shell.machines.selected.as_ref() == Some(&machine)
                && let Some(session) = shell.machines.session_mut()
            {
                session.triage.selection = Some(target.clone());
                cx.notify();
            }
        }))
    }

    fn triage_footer(&self, card: &TriageCard) -> Div {
        let t = self.t;
        let details = |label, entries: &[String]| {
            stack()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(title(label, 13.))
                .when(entries.is_empty(), |d| {
                    d.child(small(t, "Nothing to show."))
                })
                .children(entries.iter().map(|item| {
                    small(t, item.clone()).map(crate::hit!(format!("Triage footer row {item}")))
                }))
        };
        stack()
            .flex_none()
            .gap_3()
            .p_3()
            .border_t_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.surface))
            .child(
                stack()
                    .gap_1()
                    .child(small(t, format!("{} / {}", card.project_name, card.id)))
                    .child(title(card.title.clone(), 16.)),
            )
            .child(
                div()
                    .id("far-triage-dependencies")
                    .max_h(px(160.))
                    .overflow_y_scroll()
                    .child(
                        row()
                            .items_start()
                            .child(details("Waits for", &card.waits_for))
                            .child(details("Holds up", &card.holds_up)),
                    ),
            )
    }
}
