pub(super) mod mode;
mod view;
pub(super) use view::Search;
#[cfg(test)]
mod tests;

use crate::{
    Shell,
    display_state::{Display, ORDER, StatusLabel},
    epic_progress::EpicProgress,
};
use docket_core::ticket_state::State as TicketState;
use docket_core::{TicketType, graph::State};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Priority,
    Age,
    Changed,
}

#[derive(Clone)]
enum Group {
    NoProject,
    Epic(String),
}
impl Group {
    fn id(&self) -> Option<&str> {
        match self {
            Self::NoProject => None,
            Self::Epic(id) => Some(id),
        }
    }
}
#[derive(Clone)]
pub(super) struct Filters {
    pub board: mode::State,
    query: String,
    status: BTreeSet<TicketState>,
    epic: Option<Group>,
    sort: Sort,
}
pub(super) const COLUMNS: [State; 4] =
    [State::Blocked, State::Ready, State::Building, State::Closed];
impl Default for Filters {
    fn default() -> Self {
        Self {
            board: mode::State::Open,
            query: String::new(),
            status: ORDER
                .into_iter()
                .filter(|s| *s != TicketState::Done)
                .collect(),
            epic: None,
            sort: Sort::Priority,
        }
    }
}
#[derive(Clone)]
struct Row {
    id: String,
    title: String,
    priority: u8,
    age: i32,
    changed: i32,
    epic: Option<String>,
    progress: Option<EpicProgress>,
    display: Display,
}
pub(super) fn matches_query(lowercase_query: &str, id: &str, title: &str) -> bool {
    if lowercase_query.is_empty() {
        return true;
    }
    let id = id.to_lowercase();
    let title = title.to_lowercase();
    lowercase_query
        .split_whitespace()
        .all(|word| id.contains(word) || title.contains(word))
}

impl Filters {
    pub(crate) fn select_remote(
        &self,
        items: &mut Vec<&docket_core::remote::TicketRow>,
        state: impl Fn(&docket_core::remote::TicketRow) -> State,
    ) {
        items.retain(|item| self.lane_selected(state(item)));
        match self.sort {
            Sort::Priority => items.sort_by_key(|r| r.priority),
            Sort::Age => items.sort_by_key(|r| Reverse(r.age_days)),
            Sort::Changed => items.sort_by_key(|r| r.effective_idle_days.unwrap_or(i32::MAX)),
        }
    }
    fn lane_selected(&self, lane: State) -> bool {
        self.status
            .iter()
            .any(|&state| StatusLabel(Some(state)).lane() == lane)
    }
    pub(super) fn includes_closed(&self) -> bool {
        self.status.contains(&TicketState::Done)
    }
    fn clear(&mut self) {
        self.status = ORDER.into();
        self.epic = None;
        self.query.clear();
    }
    fn preset(&mut self, epic: Option<&str>, column: State) {
        self.query.clear();
        self.epic = Some(epic.map_or(Group::NoProject, |id| Group::Epic(id.into())));
        self.status = ORDER
            .into_iter()
            .filter(|&state| StatusLabel(Some(state)).lane() == column)
            .collect();
        self.sort = Sort::Priority;
    }
    fn empty(&self, count: usize) -> &'static str {
        if count == 0 {
            "This repo has no tickets yet."
        } else if self.query.is_empty()
            && self.epic.is_none()
            && self.status.len() == 1
            && self.status.contains(&TicketState::Stuck)
        {
            "No stuck tickets."
        } else if self.query.is_empty()
            && self.epic.is_none()
            && self.status == Self::default().status
        {
            "No open tickets. Include Done to see closed tickets."
        } else {
            "No tickets match these filters."
        }
    }
    fn select(&self, rows: &[Row]) -> Vec<usize> {
        let query = self.query.to_lowercase();
        let mut found: Vec<_> = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                self.status
                    .contains(&row.display.status.0.unwrap_or(TicketState::OnDeck))
                    && self.epic.as_ref().is_none_or(|epic| {
                        row.progress.is_none() && epic.id() == row.epic.as_deref()
                    })
                    && matches_query(&query, &row.id, &row.title)
            })
            .collect();
        match self.sort {
            Sort::Priority => found.sort_by_key(|(_, r)| r.priority),
            Sort::Age => found.sort_by_key(|(_, r)| Reverse(r.age)),
            Sort::Changed => found.sort_by_key(|(_, r)| r.changed),
        }
        found.into_iter().map(|(i, _)| i).collect()
    }
}
impl Shell {
    pub(super) fn filters(&self) -> Filters {
        if let crate::scope::Scope::All(all) = &self.scope {
            return all.filters.clone();
        }
        self.repo()
            .and_then(|repo| self.filters.get(&repo.root))
            .cloned()
            .unwrap_or_default()
    }
    fn edit_filters(&mut self, edit: impl FnOnce(&mut Filters)) {
        if let crate::scope::Scope::All(all) = &mut self.scope {
            edit(&mut all.filters);
        } else if let Some(root) = self.repo().map(|repo| repo.root.clone()) {
            edit(self.filters.entry(root).or_default());
        }
    }
    pub(super) fn list_contains(&self, id: &str) -> bool {
        let Some(repo) = self.repo() else {
            return false;
        };
        let rows = self.ticket_rows(repo);
        self.filters()
            .select(&rows)
            .into_iter()
            .any(|i| rows.get(i).is_some_and(|r| r.id == id))
    }
    fn ticket_rows(&self, repo: &docket_core::Repository) -> Vec<Row> {
        let timeline = self
            .model
            .as_ref()
            .and_then(|m| m.timelines.get(&repo.root));
        let mut progress = BTreeMap::<&str, EpicProgress>::new();
        let mut rows: Vec<_> = repo
            .list(None, None)
            .into_iter()
            .map(|ticket| {
                let is_epic = ticket.ticket_type == TicketType::Epic;
                let epic = ticket.parent.as_deref().filter(|id| {
                    repo.get(id)
                        .is_some_and(|t| t.ticket_type == TicketType::Epic)
                });
                let display = self.ticket_display(repo, ticket);
                if let Some(epic) = epic {
                    progress.entry(epic).or_default().add(display.status.lane());
                }
                let (age, changed) = timeline
                    .and_then(|chart| chart.dates.get(&ticket.id))
                    .copied()
                    .unwrap_or_else(|| {
                        let today = docket_core::status::today();
                        let age = docket_core::ages::days_ago(&today, &ticket.created)
                            .unwrap_or_default();
                        (
                            age,
                            ticket
                                .closed
                                .as_deref()
                                .and_then(|date| docket_core::ages::days_ago(&today, date))
                                .unwrap_or(age),
                        )
                    });
                Row {
                    id: ticket.id.clone(),
                    title: ticket.title.clone(),
                    display,
                    priority: ticket.priority,
                    age,
                    changed,
                    epic: epic.map(str::to_owned),
                    progress: is_epic.then(EpicProgress::default),
                }
            })
            .collect();
        for row in &mut rows {
            if let Some(tally) = &mut row.progress {
                *tally = progress.remove(row.id.as_str()).unwrap_or_default();
            }
        }
        rows
    }
}
