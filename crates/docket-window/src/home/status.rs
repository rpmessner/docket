//! Project Home from the same observed facts as the ticket List and reader.
use crate::{Shell, model::Checkout};
use docket_core::{
    Repository, pickup,
    ticket_state::{
        Answer, Cause, State as TicketState, Wait,
        blocked::{Target, TicketRef},
    },
};
use std::path::Path;

impl Shell {
    pub(crate) fn home_status_repos(&self) -> impl Iterator<Item = &Repository> {
        self.model
            .iter()
            .flat_map(crate::model::Model::active_projects)
            .filter(|(_, checkout)| !checkout.watched())
            .filter_map(|(_, checkout)| Checkout::readable(checkout))
    }

    pub(crate) fn home_merged_at(&self, root: &Path, id: &str) -> Option<jiff::Timestamp> {
        self.home.landed.get(root)?.merged.get(id).copied()
    }

    pub(crate) fn ticket_blocked_targets<'a>(
        &'a self,
        repo: &'a Repository,
        ticket: &'a docket_core::Ticket,
        recorded_wait: Option<Wait<'a>>,
        answer: Answer<'a>,
        repos: &[&'a Repository],
    ) -> Vec<Target<'a>> {
        let Some(cause) = answer
            .cause
            .filter(|_| answer.state == Some(TicketState::Blocked))
        else {
            return Vec::new();
        };
        let key = reference(Some(&repo.root), &ticket.id);
        recorded_wait
            .into_iter()
            .chain(self.status_asks(repo, ticket))
            .chain(self.status_blockers(repo, ticket))
            .chain([Wait {
                explanation: answer.reason.unwrap_or("No recorded reason"),
                cause,
                since: answer.started_at,
            }])
            .map(|wait| self.blocked_target(repo, ticket, key, wait, repos))
            .collect()
    }

    fn blocked_target<'a>(
        &'a self,
        repo: &'a Repository,
        ticket: &'a docket_core::Ticket,
        key: TicketRef<'a>,
        wait: Wait<'a>,
        repos: &[&'a Repository],
    ) -> Target<'a> {
        let project = key.project;
        let reason = wait.explanation;
        match wait.cause {
            Cause::Ticket { id } => Target::Ticket {
                ticket: blocker_ref(repo, ticket, id, repos),
            },
            Cause::Date { at } => Target::Date { project, at },
            Cause::Machine { name } => Target::Machine { name },
            Cause::Other => Target::Other { project, reason },
            Cause::Pull { url } => Target::Pull { project, url },
            Cause::Question { id } => Target::Question {
                ask: reference(project, id),
            },
            Cause::Step { id } => Target::Step {
                ask: reference(project, id),
            },
            Cause::Owner => {
                let hold = self
                    .model
                    .as_ref()
                    .and_then(|m| m.status_holds.get(&repo.root)?.get(&ticket.id));
                match hold.and_then(pickup::Hold::kind) {
                    Some(pickup::HoldKind::Instruction) => Target::Other { project, reason },
                    _ => Target::Owner {
                        ticket: key,
                        reason,
                    },
                }
            }
        }
    }
}

fn reference<'a>(project: Option<&'a Path>, id: &'a str) -> TicketRef<'a> {
    TicketRef { project, id }
}

fn blocker_ref<'a>(
    repo: &'a Repository,
    ticket: &'a docket_core::Ticket,
    id: &'a str,
    repos: &[&'a Repository],
) -> TicketRef<'a> {
    let project = if repo.get(id).is_some() {
        Some(repo.root.as_path())
    } else if let Some(edge) = ticket.foreign_blockers.get(id) {
        edge.repo.as_deref()
    } else {
        let mut projects = repos.iter().filter(|repo| repo.get(id).is_some());
        let root = projects.next().map(|repo| repo.root.as_path());
        root.filter(|_| projects.next().is_none())
    };
    reference(project, id)
}
