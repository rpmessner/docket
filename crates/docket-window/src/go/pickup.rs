use crate::{Model, Shell, pulls::Feed};
use docket_core::{
    Repository, Ticket,
    capacity::SlotWait,
    graph,
    pickup::{Pickup, dispatch, open_question},
    question::design_wait,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(crate) struct Approved<'a> {
    pub ticket: &'a Ticket,
    pub state: Pickup,
    pub reason: Option<String>,
    pub warning: Option<String>,
    pulls_checked: bool,
}
impl Approved<'_> {
    pub(crate) fn wire(self) -> docket_wire::Pickup {
        docket_wire::Pickup {
            pickup: self.state.key().into(),
            reason: self.reason,
            warning: self.warning,
            pulls_checked: self.pulls_checked,
        }
    }
}

impl Model {
    pub(crate) fn pickup<'a>(
        &self,
        pulls: &Feed,
        root: &Path,
        ticket: &'a Ticket,
        building: bool,
        build: Option<&docket_core::herdr::Build>,
    ) -> Approved<'a> {
        let questions = self.questions.get(root).map_or(&[][..], Vec::as_slice);
        let design =
            if self.incomplete_questions(root) && ticket.labels.iter().any(|l| l == "design") {
                Some("unknown")
            } else {
                design_wait(ticket, questions).unwrap_or(Some("unknown"))
            };
        self.pickup_with_design(pulls, root, ticket, building, build, design)
    }

    pub(crate) fn pickup_with_design<'a>(
        &self,
        pulls: &Feed,
        root: &Path,
        ticket: &'a Ticket,
        building: bool,
        build: Option<&docket_core::herdr::Build>,
        design: Option<&str>,
    ) -> Approved<'a> {
        let id = &ticket.id;
        let repo = self
            .repos
            .iter()
            .find(|repo| repo.root == root)
            .and_then(crate::model::Checkout::readable);
        if build.is_none()
            && !building
            && let Some(pause) = repo.and_then(|repo| repo.pause_for(id))
        {
            return Approved {
                ticket,
                state: Pickup::Paused,
                reason: Some(format!("Paused on {} by you", pause.ticket)),
                warning: None,
                pulls_checked: pulls.checked(root),
            };
        }
        let unreadable_hold = repo.is_some_and(|repo| repo.unreadable_hold(id));
        let unreadable_question = self
            .partial_questions(root)
            .iter()
            .any(|row| row.ticket.as_ref() == Some(id));
        if unreadable_hold || unreadable_question {
            return Approved {
                ticket,
                state: Pickup::Held,
                reason: Some(
                    if unreadable_hold {
                        docket_core::pickup::HOLD_UNREADABLE
                    } else {
                        "Question unreadable"
                    }
                    .into(),
                ),
                warning: None,
                pulls_checked: pulls.checked(root),
            };
        }
        let hold = self.holds.get(root).and_then(|map| map.get(id));
        let question = self
            .questions
            .get(root)
            .and_then(|qs| open_question(qs, id));
        let pull = pulls.branch_pull(root, id);
        let building = docket_core::pickup::building(ticket, hold, building);
        let target = hold.map(|h| h.waits_on.as_str());
        let linked = target.filter(|id| docket_core::pickup::ask_id(id));
        let step = self
            .complete_steps(root)
            .iter()
            .filter(|s| {
                s.state == docket_core::steps::State::Open
                    && linked.map_or(s.ticket.as_ref() == Some(id), |ask| s.id == ask)
            })
            .max_by_key(|s| hold.is_some_and(|h| h.waits_on == "owner" && h.at == s.created));
        let mut state = dispatch(
            build.map(|b| b.turn),
            building,
            target,
            design,
            question.is_some() || step.is_some(),
            pull.is_some()
                || (pulls.read_failed(root) && docket_core::pickup::pull_by_stage(ticket)),
        )
        .for_ticket(ticket);
        if state == Pickup::InReview {
            state = Pickup::WaitingOnYou;
        }
        let reason = if state == Pickup::NeedsDesign {
            design.map(str::to_owned)
        } else if state == Pickup::Building {
            None
        } else {
            hold.map(|h| h.instruction().to_owned())
                .or_else(|| step.map(|s| s.instruction.clone()))
                .or_else(|| question.map(|q| q.header.title.clone()))
                .or_else(|| pull.map(|n| format!("Pull request #{n}")))
        };
        Approved {
            ticket,
            state,
            reason,
            warning: None,
            pulls_checked: pulls.checked(root),
        }
    }
}

impl Shell {
    pub(crate) fn slot_waits(&self, repo: &Repository) -> BTreeMap<String, SlotWait> {
        let Some(model) = &self.model else {
            return BTreeMap::new();
        };
        let capacity =
            model
                .limits
                .capacity(repo.prefix(), repo.repo_limit, self.builds.as_deref());
        // Rank as the CLI does (no pull read), then preserve review precedence.
        let no_pulls = Feed::default();
        let mut waits = capacity.slot_waits(repo, |ticket| {
            let building = graph::building(ticket, self.live.as_ref());
            let row = model.pickup(
                &no_pulls,
                &repo.root,
                ticket,
                building,
                self.terminals.get(&ticket.id),
            );
            row.state == Pickup::Unclaimed
        });
        waits.retain(|id, _| self.pulls.branch_pull(&repo.root, id).is_none());
        waits
    }

    // The live ID set and per-terminal turns come from the same observation. A
    // missing turn must not turn an observed running ID into a stalled ticket.
    pub(crate) fn build_reading(&self, id: &str) -> Option<bool> {
        self.live.as_ref().map(|ids| ids.contains(id))
    }

    pub(crate) fn work_evidence(
        &self,
        repo: &Repository,
    ) -> Option<docket_core::stalled::Evidence<'_>> {
        let model = self.model.as_ref()?;
        Some(docket_core::stalled::Evidence {
            terminals: self.live.as_ref().map(|_| self.terminals.clone()),
            capacity: Some(model.limits.capacity(
                repo.prefix(),
                repo.repo_limit,
                self.builds.as_deref(),
            )),
            questions: model.questions.get(&repo.root).map_or(&[], Vec::as_slice),
            steps: model.complete_steps(&repo.root),
            holds: model.holds.get(&repo.root),
            pulls: self.pulls.ticket_reviews(&repo.root),
            pulls_unknown: self.pulls.read_failed(&repo.root),
            foreign_asks: Self::foreign_asks(repo, model).into(),
        })
    }

    /// Open asks of the repos holding Backlog blockers, from what the window already read.
    fn foreign_asks(repo: &Repository, model: &Model) -> Vec<docket_core::stalled::ForeignAsk> {
        use docket_core::stalled::ForeignAsk;
        let mut asks = Vec::new();
        for root in docket_core::stalled::foreign_ask_roots(repo) {
            if !model.incomplete_questions(&root) {
                asks.extend(
                    model
                        .questions
                        .get(&root)
                        .into_iter()
                        .flatten()
                        .filter(|q| q.header.status == docket_core::question::State::Open)
                        .map(|q| ForeignAsk {
                            repo: root.clone(),
                            id: q.header.id.clone(),
                            ticket: q.header.ticket.clone(),
                            evidence: q.evidence.clone(),
                        }),
                );
            }
            asks.extend(
                model
                    .complete_steps(&root)
                    .iter()
                    .filter(|s| s.state == docket_core::steps::State::Open)
                    .map(|s| ForeignAsk {
                        repo: root.clone(),
                        id: s.id.clone(),
                        ticket: s.ticket.clone(),
                        evidence: s.evidence.clone(),
                    }),
            );
        }
        asks
    }

    pub(crate) fn stalled(&self, repo: &Repository) -> Vec<docket_wire::StalledTicket> {
        if self
            .model
            .as_ref()
            .is_some_and(|m| m.parked.contains(&repo.root))
        {
            return Vec::new();
        }
        let Some(evidence) = self.work_evidence(repo) else {
            return Vec::new();
        };
        let mut rows: Vec<_> = docket_core::stalled::account(repo, &evidence)
            .into_iter()
            .filter_map(|(id, value)| {
                if repo.pause_for(&id).is_some() {
                    return None;
                }
                let (root, why) = value.problem_with_live(&id, self.live.as_ref())?;
                let root = root.to_owned();
                let title = repo.get(&id)?.title.clone();
                Some(docket_wire::StalledTicket {
                    id,
                    title,
                    why,
                    root,
                })
            })
            .collect();
        rows.sort_by(|a, b| {
            a.root
                .cmp(&b.root)
                .then_with(|| (a.id != a.root).cmp(&(b.id != b.root)))
        });
        rows
    }

    pub(crate) fn pickup_by_repo(
        &self,
    ) -> BTreeMap<PathBuf, BTreeMap<String, docket_wire::Pickup>> {
        self.model
            .iter()
            .flat_map(|m| &m.repos)
            .filter_map(crate::model::Checkout::readable)
            .map(|repo| {
                let rows = self
                    .approved(repo)
                    .into_iter()
                    .map(|r| (r.ticket.id.clone(), r.wire()))
                    .collect();
                (repo.root.clone(), rows)
            })
            .collect()
    }
    pub(crate) fn approved<'a>(&self, repo: &'a Repository) -> Vec<Approved<'a>> {
        let Some(model) = &self.model else {
            return Vec::new();
        };
        let Some(queue) = model.queue.get(&repo.root) else {
            return Vec::new();
        };
        let waits = if self.ranked_slots().is_some() {
            BTreeMap::new()
        } else {
            self.slot_waits(repo)
        };
        // A new blocker removes a ready edge, not a live build terminal.
        let running = self.terminals.keys().filter(|id| !queue.contains(*id));
        queue
            .iter()
            .chain(running)
            .filter_map(|id| {
                let ticket = repo.get(id)?;
                repo.go_source(id)?;
                let mut row = model.pickup(
                    &self.pulls,
                    &repo.root,
                    ticket,
                    graph::building(ticket, self.live.as_ref())
                        && repo.owner_hold(id, self.live.as_ref()).is_none()
                        && !(self.live.is_none()
                            && model
                                .holds
                                .get(&repo.root)
                                .and_then(|rows| rows.get(id))
                                .is_some_and(|h| {
                                    h.kind().is_some_and(|k| !k.preserves_claim_fallback())
                                })),
                    self.terminals.get(id),
                );
                if let Some(slot) = self.slot_detail(repo, ticket) {
                    row.state = slot.state;
                    row.reason = None;
                    if matches!(slot.tone, super::slots::Tone::Warning) {
                        row.warning = Some(slot.text);
                    } else {
                        row.reason = Some(slot.text);
                    }
                } else if let Some(why) = waits.get(id) {
                    row.state = Pickup::WaitingForSlot;
                    if *why == SlotWait::LimitUnset {
                        row.reason = Some("Set the build limit in Builds.".into());
                    }
                } else if row.state == Pickup::Unclaimed {
                    row.warning = self.pickup_warning(&repo.root, id);
                }
                Some(row)
            })
            .collect()
    }
}
