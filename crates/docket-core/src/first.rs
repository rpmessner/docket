//! Owner order on this machine. Eligibility and approval are separate facts.
use crate::{Repository, Status, Ticket, TicketType, valid_id};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

#[must_use]
pub fn path(data: &Path) -> PathBuf {
    data.join(crate::store_paths::FIRST)
}

#[derive(Clone, Debug)]
pub enum Move {
    Add,
    Earlier,
    Later,
    Remove,
    Place(Placement),
}

#[derive(Clone, Debug)]
pub enum Placement {
    Before(String),
    After(String),
    End,
}

impl Move {
    pub(crate) fn puts_first(&self) -> bool {
        matches!(self, Self::Add | Self::Place(_))
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct List(Vec<String>);

impl List {
    /// # Errors
    /// Returns an error for unreadable or malformed machine data.
    pub fn read(data: &Path) -> io::Result<Self> {
        let path = path(data);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        let ids: Vec<String> = serde_json::from_str(&text)?;
        let mut unique = BTreeSet::new();
        if !ids.iter().all(|id| valid_id(id) && unique.insert(id)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid First list",
            ));
        }
        Ok(Self(ids))
    }

    /// Caller holds the machine slot lock.
    pub(crate) fn save(&self, data: &Path) -> io::Result<()> {
        docket_platform::write_private_atomic(data, &path(data), &serde_json::to_vec(&self.0)?)
    }

    #[must_use]
    pub fn ids(&self) -> &[String] {
        &self.0
    }

    #[must_use]
    pub fn index(&self, id: &str) -> Option<usize> {
        self.0.iter().position(|entry| entry == id)
    }

    pub(crate) fn remove(&mut self, id: &str) {
        self.0.retain(|entry| entry != id);
    }

    /// Absence is not closure: retain entries for unavailable projects.
    pub(crate) fn prune(&mut self, repos: &[&Repository]) {
        self.0.retain(|id| {
            repos
                .iter()
                .find_map(|repo| repo.get(id).map(|ticket| (*repo, ticket)))
                .is_none_or(|(repo, ticket)| {
                    active(ticket)
                        || !Repository::is_main_checkout(&repo.root).is_ok_and(|main| main)
                })
        });
    }

    /// Forget confirmed closed or parked entries using the slot reader's snapshots.
    /// Call with the machine slot lock held.
    /// # Errors
    /// Fails if the list cannot be read or saved.
    pub fn read_settled(data: &Path, repos: &[&Repository]) -> io::Result<Self> {
        let before = Self::read(data)?;
        let mut list = before.clone();
        list.prune(repos);
        if list != before {
            list.save(data)?;
        }
        Ok(list)
    }

    pub(crate) fn change(&mut self, id: &str, movement: &Move) -> Option<()> {
        let at = self.index(id);
        match movement {
            Move::Add if at.is_none() => self.0.push(id.to_owned()),
            Move::Remove => {
                self.0.remove(at?);
            }
            Move::Earlier => {
                let at = at?;
                self.0.swap(at, at.checked_sub(1)?);
            }
            Move::Later => {
                let at = at?;
                let next = at.saturating_add(1);
                if next >= self.0.len() {
                    return None;
                }
                self.0.swap(at, next);
            }
            Move::Place(placement) => {
                let edge = match placement {
                    Placement::Before(anchor) if anchor != id => self.index(anchor)?,
                    Placement::After(anchor) if anchor != id => {
                        self.index(anchor)?.saturating_add(1)
                    }
                    Placement::End => self.0.len(),
                    Placement::Before(_) | Placement::After(_) => return None,
                };
                let index = if let Some(at) = at {
                    let index = edge.saturating_sub(usize::from(at < edge));
                    if at == index {
                        return None;
                    }
                    self.0.remove(at);
                    index
                } else {
                    edge
                };
                self.0.insert(index, id.to_owned());
            }
            Move::Add => return None,
        }
        Some(())
    }

    /// Each choice covers its epic's open descendants and the transitive
    /// blockers of covered work. An earlier choice owns any shared blocker.
    #[must_use]
    pub fn places(&self, repos: &[&Repository]) -> BTreeMap<String, usize> {
        if self.0.is_empty() {
            return BTreeMap::new();
        }
        Self::expand(repos, self.0.iter().map(String::as_str))
    }

    /// Work covered by a single choice regardless of earlier choices on the list.
    #[must_use]
    pub fn coverage(repos: &[&Repository], id: &str) -> BTreeSet<String> {
        Self::expand(repos, std::iter::once(id))
            .into_keys()
            .collect()
    }

    fn expand<'a>(
        repos: &[&Repository],
        choices: impl Iterator<Item = &'a str>,
    ) -> BTreeMap<String, usize> {
        let tickets: BTreeMap<_, _> = repos
            .iter()
            .flat_map(|repo| repo.list(None, None))
            .filter(|ticket| ticket.status() != Status::Closed)
            .map(|ticket| (ticket.id.as_str(), ticket))
            .collect();
        let mut children = BTreeMap::<&str, Vec<&str>>::new();
        for ticket in tickets.values().filter(|ticket| !ticket.is_backlogged()) {
            if let Some(parent) = &ticket.parent {
                children.entry(parent).or_default().push(&ticket.id);
            }
        }
        let mut held_by = BTreeMap::<&str, Vec<&str>>::new();
        for (holder, blocker) in repos.iter().flat_map(|repo| repo.ticket_holds()) {
            held_by.entry(holder).or_default().push(blocker);
        }
        let mut places = BTreeMap::new();
        for (index, id) in choices.enumerate() {
            if !tickets.get(id).is_some_and(|ticket| active(ticket)) {
                continue;
            }
            let mut work = vec![id];
            while let Some(id) = work.pop() {
                let Some(ticket) = tickets.get(id) else {
                    continue;
                };
                if places.contains_key(id) {
                    continue;
                }
                places.insert(id.to_owned(), index.saturating_add(1));
                work.extend(ticket.blocked_by.iter().map(String::as_str));
                work.extend(held_by.get(id).into_iter().flatten().copied());
                if ticket.ticket_type == TicketType::Epic
                    && let Some(members) = children.get(id)
                {
                    work.extend(members);
                }
            }
        }
        places
    }
}

pub(crate) fn active(ticket: &Ticket) -> bool {
    ticket.status() != Status::Closed && !ticket.is_backlogged()
}

#[cfg(test)]
mod tests {
    use super::{List, Move, Placement};

    #[test]
    fn placement_resolves_edges_against_the_whole_machine_order() {
        let mut list = List(vec!["app-1".into(), "other-1".into(), "app-2".into()]);
        list.change("app-3", &Move::Place(Placement::Before("app-2".into())))
            .unwrap();
        assert_eq!(list.ids(), ["app-1", "other-1", "app-3", "app-2"]);
        list.change("app-1", &Move::Place(Placement::After("app-2".into())))
            .unwrap();
        assert_eq!(list.ids(), ["other-1", "app-3", "app-2", "app-1"]);
        list.change("app-1", &Move::Place(Placement::Before("app-3".into())))
            .unwrap();
        assert_eq!(list.ids(), ["other-1", "app-1", "app-3", "app-2"]);
        assert_eq!(
            list.change("app-1", &Move::Place(Placement::Before("missing-1".into()))),
            None
        );
        assert_eq!(list.ids(), ["other-1", "app-1", "app-3", "app-2"]);
    }
}
