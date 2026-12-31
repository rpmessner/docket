//! Design readiness and terminal observations used for admission.
use docket_core::{
    Repository, Ticket,
    column::Column,
    herdr::{Build, Snapshot, Turn},
    question::{Questions, design_wait},
    steps::{State, Steps},
    work_approval::{self, Visual},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

pub(super) fn buildable_card(repo: &Repository, ticket: &Ticket) -> bool {
    ticket.on_board()
        && ticket.schedulable()
        && ticket
            .blocked_by
            .iter()
            .all(|id| repo.blocker_closed(ticket, id))
}

fn ready_card(repo: &Repository, ticket: &Ticket) -> bool {
    ticket.column() == Column::Ready && buildable_card(repo, ticket)
}

pub(crate) fn owner_stop_card(ticket: &Ticket) -> bool {
    ticket.column() == Column::Blocked
        && ticket
            .column_move()
            .and_then(docket_core::column::Move::wait_target)
            .is_some_and(|target| {
                docket_core::instruction::binding_stop_target(ticket, target) == Ok(true)
            })
}

pub(crate) fn legacy_finishing_card(repo: &Repository, ticket: &Ticket) -> bool {
    matches!(
        ticket.column(),
        Column::Ready | Column::InProgress | Column::Review
    ) && buildable_card(repo, ticket)
}

pub(crate) fn foreman_card(repo: &Repository, ticket: &Ticket) -> bool {
    ready_card(repo, ticket)
        && ticket
            .column_move()
            .is_some_and(|moved| moved.cause() != docket_core::column::Event::QueueFix)
}

pub(crate) fn ready_for_foreman(repo: &Repository) -> io::Result<Vec<&Ticket>> {
    let mut ready = repo.list(None, None);
    ready.retain(|ticket| foreman_card(repo, ticket));
    if !ready.is_empty() {
        let facts = Facts::read(repo)?;
        ready.retain(|ticket| facts.design(ticket).is_none() || facts.design_round(ticket));
    }
    Ok(ready)
}

#[derive(Default)]
pub(super) struct Facts {
    designs: BTreeMap<String, &'static str>,
    step_tickets: BTreeSet<String>,
    terminals: BTreeMap<String, Build>,
}

impl Facts {
    pub(super) fn read(repo: &Repository) -> io::Result<Self> {
        let main = Repository::main_checkout(&repo.root).map_err(io::Error::other)?;
        let step_tickets = if Steps::may_have_records(&main) {
            Steps::open(&main)
                .and_then(|steps| steps.list())
                .map_err(io::Error::other)?
                .into_iter()
                .filter(|step| step.state == State::Open)
                .filter_map(|step| step.ticket)
                .collect()
        } else {
            BTreeSet::new()
        };
        let questions = if main.join("docket.toml").is_file() {
            Questions::list_for(repo).map_err(io::Error::other)?
        } else {
            Vec::new()
        };
        let mut designs = BTreeMap::new();
        for ticket in repo.list(None, None) {
            if let Some(wait) = design_wait(ticket, &questions)? {
                designs.insert(ticket.id.clone(), wait);
            }
        }
        Ok(Self {
            designs,
            step_tickets,
            terminals: BTreeMap::new(),
        })
    }

    pub(super) fn observe(&mut self, repo: &Repository, snapshot: &Snapshot) {
        self.terminals = snapshot.terminals_for(repo);
    }

    pub(super) fn ended_or_absent(&self, id: &str) -> bool {
        self.terminals
            .get(id)
            .is_none_or(|build| build.turn == Turn::Ended)
    }

    pub(super) fn terminal(&self, ticket: &Ticket) -> bool {
        self.terminals.contains_key(&ticket.id)
    }

    pub(super) fn design(&self, ticket: &Ticket) -> Option<&'static str> {
        self.designs.get(&ticket.id).copied()
    }

    pub(super) fn design_pick_approved(&self, ticket: &Ticket) -> bool {
        ticket.labels.iter().any(|label| label == "design")
            && self.design(ticket).is_none()
            && !matches!(
                work_approval::check(ticket).visual,
                Some(Visual::Specified(_))
            )
    }

    pub(super) fn design_round(&self, ticket: &Ticket) -> bool {
        matches!(
            self.design(ticket),
            Some("missing" | "incomplete" | "not_approved")
        ) && !self.step_tickets.contains(&ticket.id)
    }
}
