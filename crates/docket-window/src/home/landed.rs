//! Git and forge details for Landed, keyed by project. The window already owns
//! the tickets and the evidence that decides their state.
use crate::Shell;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, Instant},
};

pub(super) type Merges = BTreeMap<String, jiff::Timestamp>;

/// Merge times only order Done, so a slow read is enough. Retry reads at once.
const REFRESH: Duration = Duration::from_secs(300);

pub(super) struct Reading {
    at: Instant,
    pub(super) merged: Merges,
    pub(super) error: Option<&'static str>,
}

impl Reading {
    pub(super) fn merge(&mut self, next: Self) {
        self.at = next.at;
        self.error = next.error;
        if self.error.is_none() {
            self.merged = next.merged;
        }
    }
}

pub(super) struct Request {
    root: PathBuf,
}

impl Shell {
    pub(super) fn landed_requests(&self, roots: &[PathBuf]) -> Vec<Request> {
        self.home_status_repos()
            .filter(|repo| roots.contains(&repo.root))
            .filter(|repo| {
                self.home
                    .landed
                    .get(&repo.root)
                    .is_none_or(|reading| reading.at.elapsed() >= REFRESH)
            })
            .map(|repo| Request {
                root: repo.root.clone(),
            })
            .collect()
    }
}

pub(super) fn read(requests: Vec<Request>) -> Vec<(PathBuf, Reading)> {
    std::thread::scope(|scope| {
        let tasks: Vec<_> = requests
            .into_iter()
            .map(|req| {
                scope.spawn(move || {
                    let root = req.root;
                    let (merged, error) = match docket_core::pull::recent_merges(&root) {
                        Ok(merges) => (merges, None),
                        Err(reason) => (Merges::new(), Some(reason)),
                    };
                    (
                        root,
                        Reading {
                            at: Instant::now(),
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
