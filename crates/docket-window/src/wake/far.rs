use super::{Action, Entry, Notice, Response};
use docket_core::remote::{Args, Outcome, Overview, Receipt, Request, random_id};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Clone, Default)]
struct Project {
    last: Option<BTreeSet<String>>,
    destinations: BTreeMap<String, BTreeMap<String, Entry>>,
}
#[derive(Clone, Default)]
pub(crate) struct Track {
    projects: BTreeMap<(String, String), Project>,
    pending: BTreeMap<String, (String, Arc<()>)>,
}

impl Project {
    fn settle(
        &mut self,
        queue: &BTreeSet<String>,
        address: Option<&str>,
        batch: &Arc<()>,
    ) -> Vec<String> {
        let previous = self.last.replace(queue.clone());
        for entries in self.destinations.values_mut() {
            entries.retain(|id, _| queue.contains(id));
        }
        let Some(address) = address else {
            return vec![];
        };
        let entries = self.destinations.entry(address.into()).or_default();
        let mut ids = vec![];
        for id in queue {
            let startup = previous.is_none();
            let confirmed = previous.as_ref().is_some_and(|set| set.contains(id));
            let entry = entries.entry(id.clone()).or_insert_with(|| {
                Entry::new(
                    docket_core::Status::Open,
                    batch,
                    startup,
                    startup || confirmed,
                )
            });
            if confirmed
                && ids.len() < 64
                && entry.advance(Notice::Refresh)
                && entry.apply(Response::Reachable) == Some(Action::Send)
            {
                entry.advance(Notice::Dispatch);
                entry.batch = Arc::clone(batch);
                ids.push(id.clone());
            }
        }
        ids
    }
}

impl Track {
    pub(crate) fn lookup(&self) -> impl Iterator<Item = String> + '_ {
        self.pending.keys().cloned()
    }
    pub(crate) fn finish(&mut self, receipt: &Receipt) {
        if self
            .pending
            .get(&receipt.id)
            .is_none_or(|(store, _)| store != &receipt.store)
        {
            return;
        }
        let outcome = if let Outcome::Duplicate { original } = &receipt.outcome {
            &original.outcome
        } else {
            &receipt.outcome
        };
        let Some((_, token)) = self.pending.remove(&receipt.id) else {
            return;
        };
        // A changed review proves the guard stopped before delivery. Only a new
        // pair of full reads can offer it again. Ambiguous pastes are terminal.
        for project in self.projects.values_mut() {
            for entry in project
                .destinations
                .values_mut()
                .flat_map(|m| m.values_mut())
                .filter(|e| Arc::ptr_eq(&e.batch, &token))
            {
                match outcome {
                    Outcome::Changed { .. } => {
                        *entry = Entry::new(docket_core::Status::Open, &Arc::new(()), false, false);
                    }
                    Outcome::Confirmed {
                        notice: docket_core::remote::Notice::Delivered,
                        ..
                    } => {
                        entry.apply(Response::Success);
                    }
                    Outcome::Confirmed { .. }
                    | Outcome::Pending
                    | Outcome::Absent
                    | Outcome::Refused { .. }
                    | Outcome::Duplicate { .. } => {
                        entry.apply(Response::Ambiguous);
                    }
                }
            }
        }
    }
    pub(crate) fn observe(&mut self, data: &Overview) -> Vec<Request> {
        for receipt in &data.receipts {
            self.finish(receipt);
        }
        let mut sends = vec![];
        for p in &data.projects {
            let Some(a) = &p.sections.approvals else {
                continue;
            };
            let Some(queue) = &a.pickup else {
                continue;
            };
            let Some(c) = &p.coordinator else {
                continue;
            };
            if p.sections.go.error.is_some()
                || p.sections.steps.error.is_some()
                || p.sections.questions.error.is_some()
                || p.sections.pulls.error.is_some()
                || matches!(c.presence, docket_core::remote::Presence::Offline)
            {
                continue;
            }
            let Ok(id) = random_id() else {
                continue;
            };
            let batch = Arc::new(());
            let project = self
                .projects
                .entry((data.store.clone(), p.key.clone()))
                .or_default();
            let ids = project.settle(queue, c.destination(), &batch);
            if !ids.is_empty()
                && let Some(version) = c.ready_version(a)
            {
                self.pending.insert(id.clone(), (data.store.clone(), batch));
                sends.push(Request {
                    v: 1,
                    id,
                    project: p.key.clone(),
                    store: data.store.clone(),
                    version,
                    target: "ready".into(),
                    op: "ready".into(),
                    args: Args::Ready { ids },
                });
            }
        }
        sends
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consecutive_reads_and_catch_up_are_per_interval_and_destination() {
        let mut project = Project::default();
        let mut read = |ids: &[&str], address: Option<&str>| {
            project.settle(
                &ids.iter().map(|s| (*s).to_owned()).collect(),
                address,
                &Arc::new(()),
            )
        };
        let a = Some("t1");
        let b = Some("t2");
        let none = Vec::<String>::new();
        assert_eq!(read(&["app-1"], a), none);
        assert_eq!(read(&["app-1", "app-2"], a), none);
        assert_eq!(read(&["app-1", "app-2"], a), ["app-2"]);
        assert_eq!(read(&["app-1", "app-2"], None), none);
        assert_eq!(read(&["app-1", "app-2"], a), none);
        assert_eq!(read(&["app-1", "app-2"], b), ["app-1", "app-2"]);
        assert_eq!(read(&["app-1", "app-2"], a), none);
        assert_eq!(read(&[], a), none);
        assert_eq!(read(&["app-1"], a), none);
        assert_eq!(read(&["app-1"], a), ["app-1"]);
    }
}
