//! Read-only board. Counts include hidden completions and finished projects.
use super::{Repository, State, Summary, Ticket};
use crate::{Status, TicketType};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

const RECENT: usize = 3;

#[derive(Debug)]
pub struct Card<'a> {
    pub ticket: &'a Ticket,
    pub detail: String,
    pub compact: Option<String>,
    pub waiting: bool,
    pub unreadable: Option<Unreadable>,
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
pub struct Row<'a, const LANES: usize = 4> {
    pub title: &'a str,
    pub epic_id: Option<&'a str>,
    pub progress: String,
    pub done: usize,
    pub total: usize,
    pub cells: [Cell<'a>; LANES],
}

/// Board placement is separate from ticket state: waiting for capacity is still Ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Tickets(State),
    SlotWait,
}

impl Lane {
    #[must_use]
    pub const fn state(self) -> State {
        match self {
            Self::Tickets(state) => state,
            Self::SlotWait => State::Ready,
        }
    }

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Tickets(state) => state.label(),
            Self::SlotWait => "Slot wait",
        }
    }
}

#[derive(Debug)]
pub struct Header {
    pub lane: Lane,
    pub count: usize,
}

#[derive(Debug)]
pub struct Dashboard<'a, const LANES: usize = 4> {
    pub headers: [Header; LANES],
    pub rows: Vec<Row<'a, LANES>>,
    pub finished: Option<String>,
    pub empty: Option<&'static str>,
}

impl<const LANES: usize> Dashboard<'_, LANES> {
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
        State::Ready | State::Building | State::Stalled if unblocks > 0 => {
            (format!("{id} · unblocks {unblocks}"), None)
        }
        State::Ready | State::Building | State::Stalled => (id.clone(), None),
    }
}

#[must_use]
pub fn dashboard<'a>(repo: &'a Repository, live: Option<&BTreeSet<String>>) -> Dashboard<'a> {
    project_board(repo, live, Scope::All)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope<'a> {
    All,
    Project(Option<&'a str>),
}

#[derive(Debug)]
pub struct Project {
    pub id: Option<String>,
    pub title: String,
    pub summary: Summary,
    pub counts: [usize; 4],
}

fn parent<'a>(repo: &Repository, ticket: &'a Ticket) -> Option<&'a str> {
    ticket.parent.as_deref().filter(|id| {
        repo.get(id)
            .is_some_and(|t| t.ticket_type == TicketType::Epic && !t.is_backlogged())
    })
}

/// Group like Graph, including pages with only parked children. Lane counts
/// include only Board cards. Don't load documents or lay out edges for tiles.
#[must_use]
pub fn projects(repo: &Repository, live: Option<&BTreeSet<String>>) -> Vec<Project> {
    projects_with_waits(repo, live, &BoardWaits::default())
}

#[derive(Clone, Copy, Debug)]
pub enum Unreadable {
    Hold,
    Question,
}

impl Unreadable {
    pub const STATUS: &str = "Held · state unknown";

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hold => crate::pickup::HOLD_UNREADABLE,
            Self::Question => "Question unreadable",
        }
    }

    #[must_use]
    pub fn for_ticket(repo: &Repository, ticket: &Ticket, question: bool) -> Option<Self> {
        if ticket.status() == Status::Closed {
            None
        } else if repo.unreadable_hold(&ticket.id) {
            Some(Self::Hold)
        } else {
            question.then_some(Self::Question)
        }
    }
}

#[derive(Debug, Default)]
pub struct BoardWaits {
    pub slots: BTreeMap<String, crate::capacity::SlotWait>,
    pub unreadable_questions: BTreeSet<String>,
}

impl BoardWaits {
    fn unreadable(&self, repo: &Repository, ticket: &Ticket) -> Option<Unreadable> {
        Unreadable::for_ticket(repo, ticket, self.unreadable_questions.contains(&ticket.id))
    }
}

fn lane(
    repo: &Repository,
    ticket: &Ticket,
    live: Option<&BTreeSet<String>>,
    waits: &BoardWaits,
) -> State {
    if waits.slots.contains_key(&ticket.id) || waits.unreadable(repo, ticket).is_some() {
        State::Blocked
    } else {
        super::state(repo, ticket, live)
    }
}

#[must_use]
pub fn projects_with_waits(
    repo: &Repository,
    live: Option<&BTreeSet<String>>,
    waits: &BoardWaits,
) -> Vec<Project> {
    let tickets = repo.list(None, None);
    let mut groups = BTreeMap::<Option<&str>, Vec<_>>::new();
    for &ticket in &tickets {
        let epic = ticket.parent.as_deref().filter(|id| {
            repo.get(id)
                .is_some_and(|t| t.ticket_type == TicketType::Epic)
        });
        let card = !ticket.is_backlogged() && ticket.ticket_type != TicketType::Epic;
        let state = lane(repo, ticket, live, waits);
        if epic.is_some() {
            groups.entry(epic).or_default().push((ticket, state));
        }
        if card && parent(repo, ticket).is_none() {
            groups.entry(None).or_default().push((ticket, state));
        }
    }
    tickets
        .into_iter()
        .filter(|t| t.ticket_type == TicketType::Epic)
        .map(Some)
        .chain([None])
        .filter_map(|epic| {
            let id = epic.map(|t| t.id.as_str());
            let kids = groups.remove(&id)?;
            let summary = Summary::of(repo, id, &kids.iter().copied());
            let counts = headers().map(|h| {
                kids.iter()
                    .filter(|(t, s)| {
                        *s == h.lane.state()
                            && t.ticket_type != TicketType::Epic
                            && !t.is_backlogged()
                            && parent(repo, t) == id
                    })
                    .count()
            });
            Some(Project {
                id: id.map(str::to_owned),
                title: epic.map_or("No project", |t| t.title.as_str()).to_owned(),
                summary,
                counts,
            })
        })
        .collect()
}

fn headers() -> [Header; 4] {
    [State::Blocked, State::Ready, State::Building, State::Closed]
        .map(|state| header(Lane::Tickets(state)))
}

fn header(lane: Lane) -> Header {
    Header { lane, count: 0 }
}

fn order_cards(lane: Lane, cell: &mut Cell<'_>) {
    if lane == Lane::Tickets(State::Ready) {
        cell.cards
            .sort_by_key(|c| (Reverse(c.unblocks), c.ticket.priority));
    } else if lane == Lane::Tickets(State::Closed) {
        cell.cards.sort_by_key(|c| Reverse(&c.ticket.closed));
        if cell.count > RECENT {
            cell.note = Some(format!("+{} more", cell.count.saturating_sub(RECENT)));
            cell.cards.truncate(RECENT);
        }
    }
}

#[must_use]
pub fn project_board<'a>(
    repo: &'a Repository,
    live: Option<&BTreeSet<String>>,
    scope: Scope<'_>,
) -> Dashboard<'a> {
    project_board_with_waits(repo, live, scope, &BoardWaits::default())
}

fn wait_detail(
    id: &str,
    owner: bool,
    slot: Option<&crate::capacity::SlotWait>,
) -> Option<(String, Option<String>)> {
    let label = match slot {
        Some(crate::capacity::SlotWait::LimitUnset) => "Builds: set limit",
        Some(crate::capacity::SlotWait::LimitReached | crate::capacity::SlotWait::InLine) => {
            "Waiting for a slot"
        }
        None if owner => return Some((format!("{id} · Waiting on you"), None)),
        None => return None,
    };
    Some((format!("{id} · {label}"), Some(label.into())))
}

fn card<'a>(
    repo: &Repository,
    ticket: &'a Ticket,
    state: State,
    live: Option<&BTreeSet<String>>,
    waits: &BoardWaits,
    unblocks: usize,
) -> Card<'a> {
    let blockers: Vec<_> = ticket
        .blocked_by
        .iter()
        .filter(|id| !repo.blocker_closed(ticket, id))
        .map(|id| ticket.blocker_label(id))
        .collect();
    let owner_wait = repo.owner_hold(&ticket.id, live).is_some();
    let slot_wait = waits.slots.get(&ticket.id);
    let unreadable = waits.unreadable(repo, ticket);
    let (detail, compact) = if unreadable.is_some() {
        (format!("{} · {}", ticket.id, Unreadable::STATUS), None)
    } else {
        wait_detail(&ticket.id, owner_wait, slot_wait)
            .unwrap_or_else(|| detail(ticket, state, &blockers, unblocks))
    };
    Card {
        ticket,
        waiting: owner_wait || slot_wait.is_some() || unreadable.is_some(),
        unreadable,
        detail,
        compact,
        blockers,
        unblocks,
    }
}

#[must_use]
pub fn project_board_with_waits<'a>(
    repo: &'a Repository,
    live: Option<&BTreeSet<String>>,
    scope: Scope<'_>,
    waits: &BoardWaits,
) -> Dashboard<'a> {
    build_board(repo, live, scope, waits, headers(), |ticket| {
        Lane::Tickets(lane(repo, ticket, live, waits))
    })
}

/// The local Board adds Stalled and Slot wait lanes without changing the CLI projection.
#[must_use]
pub fn display_board<'a>(
    repo: &'a Repository,
    live: Option<&BTreeSet<String>>,
    scope: Scope<'_>,
    waits: &BoardWaits,
) -> Dashboard<'a, 6> {
    use crate::capacity::SlotWait;
    use Lane::{SlotWait as CapacityLane, Tickets};
    let lanes = [
        Tickets(State::Blocked),
        Tickets(State::Ready),
        CapacityLane,
        Tickets(State::Building),
        Tickets(State::Stalled),
        Tickets(State::Closed),
    ];
    build_board(repo, live, scope, waits, lanes.map(header), |ticket| {
        let state = super::display_state(repo, ticket, live);
        if waits.unreadable(repo, ticket).is_some() {
            return Tickets(State::Blocked);
        }
        match (state, waits.slots.get(&ticket.id)) {
            (State::Ready, Some(SlotWait::LimitReached | SlotWait::InLine)) => CapacityLane,
            (State::Ready, Some(SlotWait::LimitUnset)) => Tickets(State::Blocked),
            _ => Tickets(state),
        }
    })
}

fn count_cells(headers: &mut [Header], cells: &mut [Cell<'_>]) -> (usize, usize) {
    let mut done = 0_usize;
    let mut total = 0_usize;
    for (header, cell) in headers.iter_mut().zip(cells) {
        cell.count = cell.cards.len();
        header.count = header.count.saturating_add(cell.count);
        total = total.saturating_add(cell.count);
        if header.lane == Lane::Tickets(State::Closed) {
            done = cell.count;
        }
        if cell.count == 0 {
            cell.note = Some(String::from("—"));
        }
        order_cards(header.lane, cell);
    }
    (done, total)
}

fn build_board<'a, const LANES: usize>(
    repo: &'a Repository,
    live: Option<&BTreeSet<String>>,
    scope: Scope<'_>,
    waits: &BoardWaits,
    mut headers: [Header; LANES],
    placement: impl Fn(&Ticket) -> Lane,
) -> Dashboard<'a, LANES> {
    let mut tickets = repo.list(None, None);
    tickets.retain(|t| !t.is_backlogged());
    let counts = super::unblock_counts(&tickets);
    let mut groups = BTreeMap::<Option<&str>, [Cell<'_>; LANES]>::new();
    let empty_cells = || std::array::from_fn(|_| Cell::default());
    for ticket in &tickets {
        if ticket.ticket_type == TicketType::Epic {
            continue;
        }
        let parent = parent(repo, ticket);
        if matches!(scope, Scope::Project(id) if id != parent) {
            continue;
        }
        let lane = placement(ticket);
        let cells = groups.entry(parent).or_insert_with(empty_cells);
        let Some(cell) = headers
            .iter()
            .zip(cells)
            .find_map(|(h, cell)| (h.lane == lane).then_some(cell))
        else {
            continue;
        };
        let unblocks = counts.get(ticket.id.as_str()).copied().unwrap_or_default();
        cell.cards
            .push(card(repo, ticket, lane.state(), live, waits, unblocks));
    }
    let mut rows = Vec::new();
    let mut finished = Vec::new();
    let mut epics: Vec<_> = tickets
        .into_iter()
        .filter(|t| t.ticket_type == TicketType::Epic)
        .collect();
    epics.sort_by_key(|t| (t.status() == Status::Closed, &t.created));
    for epic in epics.into_iter().map(Some).chain([None]) {
        let parent = epic.map(|t| t.id.as_str());
        let awaiting = parent.and_then(|id| repo.finished_epic(id));
        if awaiting.is_some() && (scope == Scope::All || scope == Scope::Project(parent)) {
            // An epic with only sub-epics has no lane cards of its own.
            groups.entry(parent).or_insert_with(empty_cells);
        }
        let Some(mut cells) = groups.remove(&parent) else {
            continue;
        };
        let title = epic.map_or("No project", |t| t.title.as_str());
        let (done, total) = count_cells(&mut headers, &mut cells);
        if scope == Scope::All
            && done == total
            && awaiting.is_none()
            && !parent.is_some_and(|id| repo.open_below(id))
        {
            finished.push(format!("{title} ({total})"));
            continue;
        }
        let (done, total) = parent
            .and_then(|id| repo.epic_counts(id))
            .unwrap_or((done, total));
        rows.push(Row {
            title,
            epic_id: parent,
            done,
            total,
            progress: format!("{done} of {total} done"),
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
