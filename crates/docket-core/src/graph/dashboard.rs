//! Read-only board. Counts include hidden completions and finished projects.
use super::{Repository, State, Ticket};
use crate::{Status, TicketType};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

const RECENT: usize = 3;
pub const COLUMN_GAP: f32 = 12.;
pub const CARD_GAP: f32 = 8.;
pub const LINE_HEIGHT: f32 = 19.;
pub const STRIPE_WIDTH: f32 = 3.;
pub const DOT_SIZE: f32 = 8.;
pub const BAR_MAX_FRACTION: f32 = 0.3;
pub const BAR_WIDTH: f32 = 160.;
pub const BAR_HEIGHT: f32 = 6.;

#[derive(Debug)]
pub struct Card<'a> {
    pub ticket: &'a Ticket,
    pub detail: String,
    pub compact: Option<String>,
    blockers: Vec<&'a str>,
    unblocks: usize,
}

#[derive(Debug, Default)]
pub struct Cell<'a> {
    pub cards: Vec<Card<'a>>,
    pub count: usize,
    pub note: Option<String>,
}

#[derive(Debug)]
pub struct Row<'a> {
    pub title: &'a str,
    pub epic_id: Option<&'a str>,
    pub progress: String,
    pub cells: [Cell<'a>; 4],
}

#[derive(Debug)]
pub struct Header {
    pub state: State,
    pub title: &'static str,
    pub count: usize,
}

#[derive(Debug)]
pub struct Dashboard<'a> {
    pub headers: [Header; 4],
    pub rows: Vec<Row<'a>>,
    pub finished: Option<String>,
    pub empty: Option<&'static str>,
}

impl Dashboard<'_> {
    #[must_use]
    pub fn blockers(&self, id: &str) -> Option<String> {
        self.rows
            .iter()
            .flat_map(|row| &row.cells)
            .flat_map(|cell| &cell.cards)
            .find(|card| card.ticket.id == id)
            .filter(|card| !card.blockers.is_empty())
            .map(|card| format!("Blocked by {}", card.blockers.join(", ")))
    }
}

fn detail(
    ticket: &Ticket,
    state: State,
    blockers: &[&str],
    unblocks: usize,
) -> (String, Option<String>) {
    let id = &ticket.id;
    match state {
        State::Closed => match &ticket.closed {
            Some(date) => (
                format!("{id} · closed {date}"),
                date.split_once('-')
                    .map(|(_, day)| format!("{id} · closed {day}")),
            ),
            None => (format!("{id} · closed"), None),
        },
        State::Blocked => match blockers {
            [one] => (
                format!("{id} · blocked by {one}"),
                Some(format!("{id} · blocked by 1")),
            ),
            many => (format!("{id} · blocked by {}", many.len()), None),
        },
        State::Ready | State::Building if unblocks > 0 => {
            (format!("{id} · unblocks {unblocks}"), None)
        }
        State::Ready | State::Building => (id.clone(), None),
    }
}

#[must_use]
pub fn dashboard<'a>(repo: &'a Repository, live: Option<&BTreeSet<String>>) -> Dashboard<'a> {
    let tickets = repo.list(None, None);
    let counts = super::unblock_counts(&tickets);
    let mut groups = BTreeMap::<Option<&str>, [Cell<'_>; 4]>::new();
    for ticket in &tickets {
        if ticket.ticket_type == TicketType::Epic {
            continue;
        }
        let parent = ticket.parent.as_deref().filter(|id| {
            repo.get(id)
                .is_some_and(|t| t.ticket_type == TicketType::Epic)
        });
        let [blocked, ready, building, done] = groups.entry(parent).or_default();
        let state = super::state(repo, ticket, live);
        let cell = match state {
            State::Closed => done,
            State::Building => building,
            State::Ready => ready,
            State::Blocked => blocked,
        };
        let blockers: Vec<_> = ticket
            .blocked_by
            .iter()
            .filter(|id| repo.get(id).is_none_or(|t| t.status != Status::Closed))
            .map(String::as_str)
            .collect();
        let unblocks = counts.get(ticket.id.as_str()).copied().unwrap_or_default();
        let (detail, compact) = detail(ticket, state, &blockers, unblocks);
        cell.cards.push(Card {
            ticket,
            detail,
            compact,
            blockers,
            unblocks,
        });
    }
    let mut headers = [
        (State::Blocked, "Blocked"),
        (State::Ready, "Ready"),
        (State::Building, "Building"),
        (State::Closed, "Done"),
    ]
    .map(|(state, title)| Header {
        state,
        title,
        count: 0,
    });
    let mut rows = Vec::new();
    let mut finished = Vec::new();
    let mut epics: Vec<_> = tickets
        .into_iter()
        .filter(|t| t.ticket_type == TicketType::Epic)
        .collect();
    epics.sort_by_key(|t| (t.status == Status::Closed, &t.created));
    for epic in epics.into_iter().map(Some).chain([None]) {
        let parent = epic.map(|t| t.id.as_str());
        let Some(mut cells) = groups.remove(&parent) else {
            continue;
        };
        let title = epic.map_or("No project", |t| t.title.as_str());
        let mut total = 0_usize;
        for (header, cell) in headers.iter_mut().zip(&mut cells) {
            cell.count = cell.cards.len();
            header.count = header.count.saturating_add(cell.count);
            total = total.saturating_add(cell.count);
            if cell.count == 0 {
                cell.note = Some(String::from("—"));
            }
        }
        let [_, ready, _, done] = &mut cells;
        if done.count == total {
            finished.push(format!("{title} ({total})"));
            continue;
        }
        ready
            .cards
            .sort_by_key(|c| (Reverse(c.unblocks), c.ticket.priority));
        done.cards.sort_by_key(|c| Reverse(&c.ticket.closed));
        if done.count > RECENT {
            done.note = Some(format!("+{} more", done.count.saturating_sub(RECENT)));
            done.cards.truncate(RECENT);
        }
        rows.push(Row {
            title,
            epic_id: parent,
            progress: format!("{} of {total} done", done.count),
            cells,
        });
    }
    let empty = rows.is_empty().then_some("No open work.");
    let finished =
        (!finished.is_empty()).then(|| format!("Finished projects: {}", finished.join(" · ")));
    Dashboard {
        headers,
        rows,
        finished,
        empty,
    }
}

#[cfg(test)]
mod tests;
