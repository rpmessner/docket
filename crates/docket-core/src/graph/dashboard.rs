use super::{Repository, State, Ticket};
use crate::{Status, TicketType};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

#[derive(Debug)]
pub struct Card<'a> {
    pub ticket: &'a Ticket,
    pub parent: Option<&'a str>,
    pub unblocks: usize,
    pub blockers: Vec<&'a str>,
}
#[derive(Debug)]
pub struct Progress<'a> {
    pub epic: &'a Ticket,
    pub states: Vec<State>,
}
#[derive(Debug, Default)]
pub struct Dashboard<'a> {
    pub epics: Vec<Progress<'a>>,
    pub building: Vec<Card<'a>>,
    pub ready: Vec<Card<'a>>,
    pub blocked: Vec<Card<'a>>,
}
#[must_use]
pub fn dashboard<'a>(repo: &'a Repository, live: Option<&BTreeSet<String>>) -> Dashboard<'a> {
    let tickets = repo.list(None, None);
    let counts = super::unblock_counts(&tickets);
    let mut children = BTreeMap::<&str, Vec<State>>::new();
    let mut board = Dashboard::default();
    for ticket in &tickets {
        let state = super::state(repo, ticket, live);
        let parent = ticket.parent.as_deref();
        if let Some(id) = parent {
            children.entry(id).or_default().push(state);
        }
        if ticket.ticket_type == TicketType::Epic {
            continue;
        }
        let column = match state {
            State::Closed => continue,
            State::Building => &mut board.building,
            State::Ready => &mut board.ready,
            State::Blocked => &mut board.blocked,
        };
        column.push(Card {
            ticket,
            parent: parent.and_then(|id| repo.get(id)).map(|t| t.title.as_str()),
            blockers: ticket
                .blocked_by
                .iter()
                .filter(|id| repo.get(id).is_none_or(|t| t.status != Status::Closed))
                .map(String::as_str)
                .collect(),
            unblocks: counts.get(ticket.id.as_str()).copied().unwrap_or_default(),
        });
    }
    board
        .ready
        .sort_by_key(|c| (Reverse(c.unblocks), c.ticket.priority));
    for epic in tickets
        .into_iter()
        .filter(|t| t.ticket_type == TicketType::Epic)
    {
        if let Some(states) = children.remove(epic.id.as_str()) {
            board.epics.push(Progress { epic, states });
        }
    }
    board
        .epics
        .sort_by_key(|p| (p.epic.status == Status::Closed, &p.epic.created));
    board
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parentless_blocker_leads_ready_until_claimed() {
        use std::io::Write;
        let root = tempfile::tempdir().expect("fixture root");
        let dir = root.path().join("tickets");
        fs::create_dir(&dir).expect("tickets");
        let text = include_str!("../../tests/fixtures/canonical.ticket");
        for id in ["test-1", "test-2", "test-3"] {
            let mut ticket = text.replace("test-1", id);
            if id == "test-3" {
                ticket = ticket.replace("blocked_by: []", "blocked_by: [test-2]");
            }
            fs::File::create(dir.join(format!("{id}.md")))
                .expect("ticket")
                .write_all(ticket.as_bytes())
                .expect("fixture");
        }
        let repo = Repository::load(root.path()).expect("repo");
        let board = dashboard(&repo, None);
        assert_eq!(
            board
                .ready
                .first()
                .map(|c| (c.ticket.id.as_str(), c.unblocks)),
            Some(("test-2", 1))
        );
        assert_eq!(board.blocked.len(), 1);
        assert_eq!(board.blocked[0].blockers, ["test-2"]);
        let live = BTreeSet::from([String::from("test-2")]);
        assert_eq!(dashboard(&repo, Some(&live)).building.len(), 1);
    }
}
