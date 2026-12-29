//! Git and forge details for Landed, keyed by project. The window already owns
//! the tickets and the evidence that decides their state.
use crate::Shell;
use docket_core::TicketType;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, Instant},
};

pub(super) type Closures = BTreeMap<String, (i64, usize)>;
pub(super) type Merges = BTreeMap<String, jiff::Timestamp>;

pub(super) struct Reading {
    at: Instant,
    pub(super) closures: Closures,
    pub(super) merged: Merges,
    pub(super) error: Option<&'static str>,
}

impl Reading {
    pub(super) fn merge(&mut self, next: Self) {
        self.at = next.at;
        self.closures = next.closures;
        self.error = next.error;
        if self.error.is_none() {
            self.merged = next.merged;
        }
    }
}

pub(super) struct Request {
    root: PathBuf,
    closed: BTreeMap<String, String>,
}

impl Shell {
    pub(super) fn landed_requests(&self, roots: &[PathBuf], retry: bool) -> Vec<Request> {
        let day = jiff::Zoned::now().date();
        let today = day.to_string();
        let yesterday = day
            .yesterday()
            .into_iter()
            .next()
            .map(|day| day.to_string());
        self.home_status_repos()
            .filter(|repo| roots.contains(&repo.root))
            .filter(|repo| {
                retry
                    || self
                        .home
                        .landed
                        .get(&repo.root)
                        .is_none_or(|reading| reading.at.elapsed() >= Duration::from_secs(15))
            })
            .map(|repo| Request {
                root: repo.root.clone(),
                closed: repo
                    .list(Some("closed"), None)
                    .into_iter()
                    .filter(|ticket| ticket.ticket_type != TicketType::Epic)
                    .filter_map(|ticket| {
                        let date = ticket.closed.as_ref()?;
                        (*date == today || Some(date) == yesterday.as_ref())
                            .then(|| (ticket.id.clone(), date.clone()))
                    })
                    .collect(),
            })
            .collect()
    }

    pub(in crate::home) fn home_closures(&self, root: &std::path::Path) -> Option<&Closures> {
        self.home.landed.get(root).map(|reading| &reading.closures)
    }
}

pub(super) fn read(requests: Vec<Request>) -> Vec<(PathBuf, Reading)> {
    std::thread::scope(|scope| {
        let tasks: Vec<_> = requests
            .into_iter()
            .map(|req| {
                scope.spawn(move || {
                    let root = req.root;
                    let closures = docket_core::ages::closure_order_for(
                        &root,
                        &req.closed
                            .iter()
                            .map(|(id, day)| (id.as_str(), day.as_str()))
                            .collect(),
                    );
                    let (merged, error) = match docket_core::remote::recent_merges(&root) {
                        Ok(merges) => (merges, None),
                        Err(reason) => (Merges::new(), Some(reason)),
                    };
                    (
                        root,
                        Reading {
                            at: Instant::now(),
                            closures,
                            merged,
                            error,
                        },
                    )
                })
            })
            .collect();
        tasks
            .into_iter()
            .flat_map(std::thread::ScopedJoinHandle::join)
            .collect()
    })
}

#[cfg(test)]
impl crate::home::Home {
    pub(crate) fn fixture_landed(&mut self, root: PathBuf, closures: Closures, merged: Merges) {
        self.landed.insert(
            root,
            Reading {
                at: Instant::now(),
                closures,
                merged,
                error: None,
            },
        );
    }
}
