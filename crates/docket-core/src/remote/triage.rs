use crate::{
    ticket_state::{
        State,
        blocked::{Group, Target, TicketRef},
    },
    triage::Page,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TriageSnapshot {
    pub store: String,
    pub page: Option<TriagePage>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TriagePage {
    pub day: jiff::civil::Date,
    pub first: Vec<TriageCard>,
    pub in_turn: Vec<TriageCard>,
    pub paused: Vec<TriageCard>,
    pub unreadable: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TriageCard {
    pub project: String,
    pub project_name: String,
    pub id: String,
    pub title: String,
    pub epic: bool,
    pub created: String,
    pub building: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_summary: Option<String>,
    pub waits_for: Vec<String>,
    pub holds_up: Vec<String>,
    pub pause_until: Option<String>,
}

impl TriagePage {
    #[must_use]
    pub fn read<'a>(
        page: &Page<'a>,
        day: jiff::civil::Date,
        unreadable: Vec<String>,
        ask_title: impl Fn(TicketRef<'a>) -> Option<&'a str>,
    ) -> Self {
        let rows = |keys: &[TicketRef<'a>]| {
            keys.iter()
                .filter_map(|&key| {
                    let card = page.cards.get(&key)?;
                    let mut upstream = page.upstream(key);
                    let mut waits_for = Vec::new();
                    let mut first_summary = None;
                    if card.answer.state == Some(State::NeedsApproval) {
                        waits_for.push("Needs approval".into());
                    }
                    for reason in page.reasons(key) {
                        if let Target::Ticket { ticket } = reason.target {
                            upstream.remove(&ticket);
                        }
                        for member in &reason.cycle_members {
                            upstream.remove(member);
                        }
                        let detail = label(page, reason, &ask_title);
                        if waits_for.is_empty()
                            && matches!(reason.target, Target::Ticket { ticket } if page.paused_by(ticket).is_some())
                        {
                            first_summary = Some(format!("Waits for {detail}"));
                        }
                        waits_for.push(detail);
                    }
                    waits_for.extend(upstream.into_iter().map(|k| page.title(k).to_owned()));
                    let downstream = page.downstream(key);
                    let first_waiting = page.first.iter().copied().filter(|first| {
                        *first != key
                            && (downstream.contains(first)
                                || page
                                    .first_reach
                                    .get(first)
                                    .is_some_and(|keys| keys.contains(&key)))
                    });
                    let holds_up = first_waiting
                        .chain(
                            downstream
                                .iter()
                                .copied()
                                .filter(|k| !page.first.contains(k)),
                        )
                        .map(|k| page.title(k).to_owned())
                        .collect();
                    Some(TriageCard {
                        project: key.project?.to_string_lossy().into_owned(),
                        project_name: card.project.clone(),
                        id: key.id.to_owned(),
                        title: card.ticket.title.clone(),
                        epic: card.ticket.ticket_type == crate::TicketType::Epic,
                        created: card.ticket.created.clone(),
                        building: card.answer.state == Some(State::Building),
                        first_summary,
                        waits_for,
                        holds_up,
                        pause_until: card
                            .repo
                            .pause_for(key.id)
                            .and_then(|pause| pause.until.as_ref())
                            .map(|id| {
                                page.cards
                                    .values()
                                    .find(|card| card.ticket.id == *id)
                                    .map_or_else(|| id.clone(), |card| card.ticket.title.clone())
                            }),
                    })
                })
                .collect()
        };
        Self {
            day,
            first: rows(&page.first),
            in_turn: rows(&page.in_turn),
            paused: rows(&page.paused),
            unreadable,
        }
    }
}

fn label<'a>(
    page: &Page<'a>,
    group: &Group<'a>,
    ask_title: &impl Fn(TicketRef<'a>) -> Option<&'a str>,
) -> String {
    match group.target {
        Target::Ticket { ticket } => {
            let title = page.title(ticket);
            if page.paused_by(ticket).is_some() {
                format!("{title} · Paused")
            } else if group.backlog {
                format!("In Backlog · {title}")
            } else {
                format!(
                    "{} · {title}",
                    group
                        .state
                        .map_or("Waiting for another ticket", State::label)
                )
            }
        }
        Target::Cycle { .. } => format!(
            "Waiting for each other · {}",
            group
                .cycle_members
                .iter()
                .map(|k| page.title(*k))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Target::Question { ask } => {
            format!("Question · {}", ask_title(ask).unwrap_or(&group.label))
        }
        Target::Step { ask } => format!("Owner step · {}", ask_title(ask).unwrap_or(&group.label)),
        Target::Pull { .. } => format!("Pull request · {}", group.label),
        Target::Planning { .. } => format!("Planning · {}", group.label),
        Target::Owner { .. }
        | Target::Date { .. }
        | Target::Machine { .. }
        | Target::Other { .. } => group.label.clone(),
    }
}
