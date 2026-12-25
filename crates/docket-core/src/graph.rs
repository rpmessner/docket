//! Repository graph shared by the command line and the window.
pub mod dashboard;
pub use dashboard::dashboard;
mod layout;
mod summary;
pub use crate::herdr::live_tickets;
pub use summary::{EpicGroup, OutsideBlocker, Summary};

use crate::{Repository, Status, Ticket, TicketType};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

#[derive(Debug, Serialize)]
pub struct Graph<'a> {
    pub root: &'a Path,
    pub epics: Vec<Epic<'a>>,
}
#[derive(Debug, Serialize)]
pub struct Epic<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub status: Status,
    pub nodes: Vec<Node<'a>>,
    pub edges: Vec<Edge<'a>>,
}
#[derive(Debug, Serialize)]
pub struct Node<'a> {
    #[serde(flatten)]
    pub ticket: &'a Ticket,
    pub state: State,
    pub layer: usize,
    pub row: usize,
    pub unblocks: usize,
    pub docs: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct Edge<'a> {
    pub from: &'a str,
    pub to: &'a str,
    /// Empty slot rows, one for every intermediate layer in traversal order.
    pub waypoints: Vec<usize>,
    /// Zero-based lane of this line in each gutter, starting at the source layer.
    /// Lanes are never shared. None for a straight hop.
    pub tracks: Vec<Option<usize>>,
    /// Height of the line in the row it runs along at the source layer and at
    /// every layer after, in half-steps below the row's center (negative is
    /// above). Equal for stops joined by a straight hop; lines in one row never
    /// share a height where their stretches overlap.
    pub levels: Vec<i32>,
}
#[derive(Clone, Copy, Debug, Serialize, Eq, PartialEq, Ord, PartialOrd)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Closed,
    Building,
    Ready,
    Blocked,
    Stalled,
}

impl State {
    pub const DISPLAY_ORDER: [Self; 5] = [
        Self::Blocked,
        Self::Ready,
        Self::Building,
        Self::Stalled,
        Self::Closed,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Blocked => "Blocked",
            Self::Ready => "Ready",
            Self::Building => "Building",
            Self::Stalled => "Stalled",
            Self::Closed => "Done",
        }
    }
}

/// The native dependency diagram distinguishes Backlog without changing the
/// serialized Graph or the shared work states used outside the diagram.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagramState {
    Work(State),
    Backlog,
}

impl DiagramState {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Work(state) => state.label(),
            Self::Backlog => "Backlog",
        }
    }

    const fn legacy_state(self) -> State {
        match self {
            Self::Work(state) => state,
            Self::Backlog => State::Blocked,
        }
    }
}

/// The diagram uses the local live/stalled display for work tickets, but the
/// shared work-state precedence for nested epics.
#[must_use]
pub fn diagram_state(
    repo: &Repository,
    ticket: &Ticket,
    live: Option<&BTreeSet<String>>,
) -> DiagramState {
    if ticket.ticket_type != TicketType::Epic
        && let Some(state) = observed_display_state(ticket, live)
    {
        DiagramState::Work(state)
    } else {
        state_with_backlog(repo, ticket, live)
    }
}

/// The local ticket views distinguish a stalled claim from an unclaimed ticket.
/// Without a live observation, retain the legacy projection rather than infer a stall.
/// Keep `state` for eligibility, CLI output and the remote summary contract.
#[must_use]
pub fn display_state(repo: &Repository, ticket: &Ticket, live: Option<&BTreeSet<String>>) -> State {
    observed_display_state(ticket, live).unwrap_or_else(|| state(repo, ticket, live))
}

fn observed_display_state(ticket: &Ticket, live: Option<&BTreeSet<String>>) -> Option<State> {
    match (ticket.status(), live) {
        (Status::Closed, _) => Some(State::Closed),
        (_, Some(ids)) if ids.contains(&ticket.id) => Some(State::Building),
        (Status::InProgress, Some(_)) => Some(State::Stalled),
        _ => None,
    }
}

#[must_use]
pub fn building(ticket: &Ticket, live: Option<&BTreeSet<String>>) -> bool {
    ticket.status() != Status::Closed
        && live.map_or(ticket.status() == Status::InProgress, |ids| {
            ids.contains(&ticket.id)
        })
}

#[must_use]
pub fn stale_claim(ticket: &Ticket, live: Option<&BTreeSet<String>>) -> bool {
    ticket.status() == Status::InProgress && !building(ticket, live)
}

/// The same work state used for graph nodes, Board cells and List filters.
#[must_use]
pub fn state(repo: &Repository, ticket: &Ticket, live: Option<&BTreeSet<String>>) -> State {
    state_with_backlog(repo, ticket, live).legacy_state()
}

fn state_with_backlog(
    repo: &Repository,
    ticket: &Ticket,
    live: Option<&BTreeSet<String>>,
) -> DiagramState {
    if (ticket.status() != Status::Closed && repo.unreadable_hold(&ticket.id))
        || repo.owner_hold(&ticket.id, live).is_some()
    {
        DiagramState::Work(State::Blocked)
    } else {
        eligibility_with_parent(repo, ticket, live, ClosedParent::Blocks)
    }
}

#[derive(Clone, Copy)]
enum ClosedParent {
    Blocks,
    BlocksEpicsOnly,
}

// The approved queue includes owner waits so pickup can explain them.
pub(crate) fn eligibility(
    repo: &Repository,
    ticket: &Ticket,
    live: Option<&BTreeSet<String>>,
) -> State {
    eligibility_with_parent(repo, ticket, live, ClosedParent::BlocksEpicsOnly).legacy_state()
}

/// The state an unapproved ticket would have the moment it is approved: a
/// ticket kept in the Backlog counts as ready when only its Backlog mark holds it.
pub(crate) fn state_if_approved(
    repo: &Repository,
    ticket: &Ticket,
    live: Option<&BTreeSet<String>>,
) -> State {
    match eligibility_with_parent(repo, ticket, live, ClosedParent::BlocksEpicsOnly) {
        DiagramState::Backlog => State::Ready,
        DiagramState::Work(state) => state,
    }
}

fn eligibility_with_parent(
    repo: &Repository,
    ticket: &Ticket,
    live: Option<&BTreeSet<String>>,
    closed_parent: ClosedParent,
) -> DiagramState {
    if ticket.status() == Status::Closed {
        DiagramState::Work(State::Closed)
    } else if building(ticket, live) && repo.owner_hold(&ticket.id, live).is_none() {
        DiagramState::Work(State::Building)
    } else if ticket.parent.as_deref().is_none_or(|id| {
        repo.get(id).is_some_and(|parent| {
            parent.status() != Status::Closed
                || (matches!(closed_parent, ClosedParent::BlocksEpicsOnly)
                    && parent.ticket_type != TicketType::Epic)
        })
    }) && ticket
        .blocked_by
        .iter()
        .all(|id| repo.blocker_closed(ticket, id))
    {
        if ticket.is_backlogged() {
            DiagramState::Backlog
        } else {
            DiagramState::Work(State::Ready)
        }
    } else {
        DiagramState::Work(State::Blocked)
    }
}

fn documents(root: &Path, id: &str) -> io::Result<Vec<String>> {
    let mut path = root.join("builds");
    for directory in [&path, &path.join(id)] {
        match directory.symlink_metadata() {
            Ok(meta) if !meta.is_dir() => return Ok(Vec::new()),
            Ok(_) => (),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        }
    }
    path.push(id);
    let mut names = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_file() || kind.is_dir() {
            names.push(entry.file_name().into_string().map_err(|name| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid document name: {}", name.display()),
                )
            })?);
        }
    }
    names.sort();
    Ok(names)
}

/// Regular build files and evidence names relative to this ticket's build directory.
/// # Errors
/// Returns an error for invalid IDs or unreadable directory entries.
pub fn drawer_documents(root: &Path, id: &str) -> io::Result<Vec<String>> {
    if !crate::valid_id(id) {
        return Err(io::Error::other("invalid ticket id"));
    }
    let dir = root.join("builds").join(id);
    let mut files = Vec::new();
    for name in documents(root, id)? {
        let path = dir.join(&name);
        let meta = path.symlink_metadata()?;
        if meta.is_file() {
            files.push(name);
        } else if meta.is_dir() && name == "evidence" {
            for item in fs::read_dir(path)? {
                let item = item?;
                if item.file_type()?.is_file()
                    && let Some(file) = item.file_name().to_str()
                {
                    files.push(format!("evidence/{file}"));
                }
            }
        }
    }
    files.sort_by(|a, b| crate::natural_cmp(a, b));
    Ok(files)
}

fn unblock_counts<'a>(tickets: &[&'a Ticket]) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::<&str, usize>::new();
    for t in tickets.iter().filter(|t| t.status() != Status::Closed) {
        for id in t.blocked_by.iter().collect::<BTreeSet<_>>() {
            let count = counts.entry(id).or_default();
            *count = count.saturating_add(1);
        }
    }
    counts
}

/// Build the selected nonempty epic graphs. `None` for live labels means Herdr is unavailable.
///
/// # Errors
/// Reports unknown epic ids, inaccessible documents or inconsistent dependencies.
pub fn build<'a>(
    repo: &'a Repository,
    selected: Option<&str>,
    live: Option<&BTreeSet<String>>,
) -> io::Result<Graph<'a>> {
    if let Some(id) = selected
        && !repo
            .get(id)
            .is_some_and(|t| t.ticket_type == TicketType::Epic)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("epic not found: {id}"),
        ));
    }
    let tickets = repo.list(None, None);
    let counts = unblock_counts(&tickets);
    let mut children = BTreeMap::<&str, Vec<&Ticket>>::new();
    for t in &tickets {
        if let Some(parent) = t.parent.as_deref() {
            children.entry(parent).or_default().push(t);
        }
    }
    let mut epics = Vec::new();
    for t in tickets
        .into_iter()
        .filter(|t| t.ticket_type == TicketType::Epic && selected.is_none_or(|id| id == t.id))
    {
        let Some(kids) = children.get(t.id.as_str()) else {
            continue;
        };
        let ids: BTreeSet<_> = kids.iter().map(|k| k.id.as_str()).collect();
        let mut links = Vec::new();
        let mut nodes = Vec::new();
        for ticket in kids {
            let id = ticket.id.as_str();
            for blocker in &ticket.blocked_by {
                if ids.contains(blocker.as_str()) {
                    links.push((blocker.as_str(), id));
                }
            }
            nodes.push(Node {
                ticket,
                state: state(repo, ticket, live),
                layer: 0,
                row: 0,
                unblocks: counts.get(id).copied().unwrap_or(0),
                docs: documents(&repo.root, id)?,
            });
        }
        let layout = layout::arrange(nodes.iter().map(|n| n.ticket.id.as_str()).collect(), &links)
            .ok_or_else(|| io::Error::other("invalid epic layout"))?;
        for node in &mut nodes {
            (node.layer, node.row) = *layout
                .cards
                .get(node.ticket.id.as_str())
                .ok_or_else(|| io::Error::other("missing card"))?;
        }
        epics.push((
            t.created.as_str(),
            Epic {
                id: &t.id,
                title: &t.title,
                status: t.status(),
                nodes,
                edges: layout.edges,
            },
        ));
    }
    epics.sort_by_key(|(created, e)| {
        (
            e.status == Status::Closed,
            std::cmp::Reverse(e.edges.len()),
            *created,
        )
    });
    Ok(Graph {
        root: &repo.root,
        epics: epics.into_iter().map(|(_, e)| e).collect(),
    })
}

#[cfg(test)]
mod tests;
