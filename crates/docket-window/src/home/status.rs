//! Project Home from the same observed facts as the ticket List and reader.
use super::{Card, Group, Lanes, Link, Ticket, TicketState};
use crate::{Shell, model::Checkout};
use docket_core::{
    Repository, TicketType, pickup,
    ticket_state::{
        self, Answer, Cause, Pull, Stage, Wait,
        blocked::{self, Target, TicketRef},
    },
};
use std::path::{Path, PathBuf};

impl Shell {
    pub(crate) fn home_status_repos(&self) -> impl Iterator<Item = &Repository> {
        self.model
            .iter()
            .flat_map(crate::model::Model::active_projects)
            .filter(|(_, checkout)| !checkout.watched())
            .filter_map(|(_, checkout)| Checkout::readable(checkout))
    }

    pub(crate) fn home_frame_stuck(&self) -> Option<usize> {
        self.home
            .frame_lanes
            .as_ref()
            .map(|lanes| lanes.scope_stuck)
    }

    pub(crate) fn home_merged_at(&self, root: &Path, id: &str) -> Option<jiff::Timestamp> {
        self.home.landed.get(root)?.merged.get(id).copied()
    }

    pub(super) fn home_problems(&self, scope: &[PathBuf]) -> Vec<String> {
        let mut problems = Vec::new();
        if self.live.is_none() {
            let last = self
                .last_status_builds
                .as_ref()
                .map(|(at, _)| self.ticket_clock().duration_since(*at).as_secs());
            problems.push(with_last("Can't see which builds are running. Herdr isn't answering, so Building and On deck may be wrong.", last));
        }
        if let Some(crate::SlotReading::Paused(reason)) = self.ranked_slots() {
            problems.push(format!("Can't read the start order: {reason}."));
        }
        let mut failures = scope
            .iter()
            .filter_map(|root| self.pulls.home_pull_outage(root));
        if let Some(first) = failures.next() {
            let last = first
                .age
                .and_then(|age| failures.try_fold(age, |last, next| Some(last.max(next.age?))));
            problems.push(with_last(
                "Can't read pull requests. Approvals and merges may be out of date.",
                last,
            ));
        }
        if let Some(model) = &self.model {
            problems.extend(
                model
                    .repos
                    .iter()
                    .filter(|r| scope.contains(&r.root))
                    .filter_map(|repo| {
                        let crate::model::Health::Unreadable { reason, .. } = &repo.health else {
                            return None;
                        };
                        Some(format!(
                            "Can't read {}: {reason}.",
                            crate::model::name(&repo.root)
                        ))
                    }),
            );
        }
        for root in scope {
            if let Some(reason) = self.home.landed.get(root).and_then(|reading| reading.error) {
                problems.push(format!(
                    "Can't read recent merges for {}: {reason}.",
                    crate::model::name(root)
                ));
            }
        }
        problems
    }

    pub(super) fn home_lanes(
        &self,
        scope: &[PathBuf],
        epic: Option<(&Repository, &docket_core::Ticket)>,
    ) -> Lanes {
        let now = self.ticket_clock();
        let repos: Vec<_> = self.home_status_repos().collect();
        let slots = self.ranked_slots();
        let mut lanes = Lanes {
            order_pending: slots
                .is_some_and(|slots| !matches!(slots, crate::SlotReading::Ranked(_))),
            free_slots: slots.and_then(|slots| match slots {
                crate::SlotReading::Ranked(reading) => Some(reading.free),
                crate::SlotReading::Loading | crate::SlotReading::Paused(_) => None,
            }),
            ..Lanes::default()
        };
        let mut nodes = Vec::new();
        let mut included = std::collections::BTreeSet::new();
        for repo in &repos {
            let project = scope.contains(&repo.root);
            for ticket in repo.list(None, None) {
                let in_scope = project
                    && epic.is_none_or(|(filtered, parent)| {
                        repo.root == filtered.root
                            && super::work::parents(repo, ticket).any(|row| row.id == parent.id)
                    });
                lanes.has_tickets |=
                    in_scope && (epic.is_none() || ticket.ticket_type != TicketType::Epic);
                let key = reference(Some(&repo.root), &ticket.id);
                if in_scope && epic.is_some() {
                    included.insert(key);
                }
                let facts = self.ticket_facts(repo, ticket);
                let answer = ticket_state::decide(&facts, now);
                if project && answer.state == Some(TicketState::Stuck) {
                    lanes.scope_stuck = lanes.scope_stuck.saturating_add(1);
                }
                if in_scope && let Some(state) = answer.state.filter(|s| *s != TicketState::Done) {
                    lanes.cards.push(Card {
                        ticket: owned(key),
                        title: ticket.title.clone(),
                        state,
                        reason: answer.reason.map(str::to_owned),
                        age: answer.age_seconds(now),
                        round: answer.round,
                        conflict: answer.conflict,
                        deck: answer.deck,
                        finishing_order: finishing_order(facts.pull, facts.stage),
                        terminal: self.open_build.home_terminal(&ticket.id).cloned(),
                    });
                }
                let blockers =
                    self.ticket_blocked_targets(repo, ticket, facts.wait, answer, &repos);
                nodes.push(blocked::Ticket {
                    key,
                    title: &ticket.title,
                    answer,
                    blockers,
                });
            }
        }
        lanes.blocked = blocked::resolve(
            &nodes,
            |key| {
                if epic.is_some() {
                    included.contains(&key)
                } else {
                    key.project
                        .is_some_and(|root| scope.iter().any(|path| path == root))
                }
            },
            now,
        )
        .into_iter()
        .map(|group| self.home_group(group))
        .collect();
        lanes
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
                    Some(pickup::HoldKind::Owner) => Target::Owner {
                        ticket: key,
                        reason,
                    },
                    Some(pickup::HoldKind::Instruction) => Target::Other { project, reason },
                    _ => pickup::map_epic(repo, ticket).map_or(
                        Target::Owner {
                            ticket: key,
                            reason,
                        },
                        |id| Target::Planning {
                            map: reference(project, id),
                        },
                    ),
                }
            }
        }
    }

    fn home_group(&self, group: blocked::Group<'_>) -> Group {
        let mut label = group.label;
        let link = match group.target {
            Target::Ticket { ticket } | Target::Owner { ticket, .. } => {
                Some(Link::Ticket(owned(ticket)))
            }
            Target::Planning { map } => Some(Link::Ticket(owned(map))),
            Target::Question { ask } => {
                if let Some(question) = ask.project.and_then(|root| {
                    self.checkout_questions(root)
                        .iter()
                        .find(|row| row.header.id == ask.id)
                }) {
                    label.clone_from(&question.header.title);
                }
                Some(Link::Question(owned(ask)))
            }
            Target::Step { ask } => {
                if let Some(step) = self.model.as_ref().and_then(|m| {
                    m.steps
                        .get(ask.project?)?
                        .iter()
                        .find(|row| row.id == ask.id)
                }) {
                    label.clone_from(&step.instruction);
                }
                Some(Link::Step(owned(ask)))
            }
            Target::Pull { project, url } => Some(Link::Pull(owned(reference(project, url)))),
            Target::Cycle { .. }
            | Target::Date { .. }
            | Target::Machine { .. }
            | Target::Other { .. } => None,
        };
        Group {
            category: group.category,
            label,
            link,
            state: group.state,
            tickets: group.tickets.into_iter().map(owned).collect(),
        }
    }
}

fn with_last(message: &str, age_seconds: Option<i64>) -> String {
    match age_seconds {
        Some(age) if age < 60 => format!("{message} Last read just now."),
        Some(age) if age < 3600 => format!("{message} Last read {} min ago.", age / 60),
        Some(age) => format!("{message} Last read {} h ago.", age / 3600),
        None => message.to_owned(),
    }
}

fn finishing_order(pull: Pull<'_>, stage: Option<Stage>) -> u8 {
    if matches!(pull, Pull::Ready { .. } | Pull::Merged { .. }) {
        return 0;
    }
    match stage {
        Some(Stage::End) => 1,
        Some(Stage::Integrate) => 2,
        Some(Stage::MergeApproval) => 3,
        Some(Stage::Publish) => 4,
        Some(Stage::TryIt) => 5,
        Some(Stage::Review) => 6,
        _ => 7,
    }
}

fn reference<'a>(project: Option<&'a Path>, id: &'a str) -> TicketRef<'a> {
    TicketRef { project, id }
}

fn owned(key: TicketRef<'_>) -> Ticket {
    Ticket {
        root: key.project.map(Path::to_owned),
        id: key.id.to_owned(),
    }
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
