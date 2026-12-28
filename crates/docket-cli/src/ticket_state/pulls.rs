use crate::stalled::{self, PullIndex};
use docket_core::{
    Repository,
    coordinator::Config,
    forge,
    owner_ops::pull_listing::{OpenPull, Readiness, parse_open_pulls},
    pull::receipt::{Allowed, Refused, Verdict},
    ticket_state::{MergeClock, Pull},
};
use jiff::Timestamp;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use super::Observation;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Decision {
    Waiting,
    Blocked(String),
    Ready(MergeClock),
    Other,
}

#[derive(Debug)]
struct Row {
    decision: Decision,
    conflict: bool,
}

#[derive(Debug, Default)]
pub(super) struct Rows {
    by_url: BTreeMap<String, Row>,
    by_ticket: BTreeMap<String, String>,
}

impl Rows {
    fn add(&mut self, opened: &OpenPull, result: Result<Allowed, Refused>) -> Result<(), ()> {
        let p = &opened.metadata;
        let decision = match result {
            Ok(Allowed::Owner(at) | Allowed::Carried { at, .. }) => {
                Decision::Ready(MergeClock::Owner(at))
            }
            Ok(
                Allowed::Records | Allowed::Personal | Allowed::Prototyping | Allowed::Settings(_),
            ) => Decision::Ready(MergeClock::Exempt(p.created_at.parse().into_iter().next())),
            Err(Refused::Blocked(blockers)) => blockers
                .into_iter()
                .next()
                .map_or(Decision::Other, Decision::Blocked),
            Err(Refused::Verdict(Verdict::Missing | Verdict::Stale)) => Decision::Waiting,
            Err(Refused::Verdict(Verdict::Unavailable)) => return Err(()),
            Err(Refused::Verdict(_)) => Decision::Other,
        };
        self.by_url.insert(
            p.url.clone(),
            Row {
                decision,
                conflict: p.readiness() == Readiness::Conflicts,
            },
        );
        Ok(())
    }

    pub(super) fn ticket(&self, id: &str, hold: Option<&str>) -> Pull<'_> {
        let Some(url) = hold
            .filter(|url| self.by_url.contains_key(*url))
            .or_else(|| self.by_ticket.get(id).map(String::as_str))
        else {
            return Pull::None;
        };
        let Some((url, row)) = self.by_url.get_key_value(url) else {
            return Pull::None;
        };
        match &row.decision {
            Decision::Waiting => Pull::Waiting { url },
            Decision::Blocked(ticket) => Pull::Blocked { ticket },
            Decision::Ready(clock) => Pull::Ready {
                clock: *clock,
                conflict: row.conflict,
            },
            Decision::Other => Pull::None,
        }
    }
}

#[derive(Default)]
pub(super) struct Reader {
    last: Option<(Timestamp, Rows)>,
}

pub(super) enum Current<'a> {
    NotConfigured,
    Fresh(Timestamp, &'a Rows),
    Last(Timestamp, &'a Rows),
    Unavailable,
}

impl Reader {
    /// Own the refresh history, not its source, so a long-lived consumer can
    /// retain the answer without ever writing a cache or rechecking an old head.
    pub(super) fn refresh(
        &mut self,
        at: Timestamp,
        read: impl FnOnce() -> Result<Option<Rows>, ()>,
    ) -> Current<'_> {
        match read() {
            Ok(None) => {
                self.last = None;
                Current::NotConfigured
            }
            Ok(Some(rows)) => {
                let (at, rows) = self.last.insert((at, rows));
                Current::Fresh(*at, rows)
            }
            Err(()) => match &self.last {
                Some((at, rows)) => Current::Last(*at, rows),
                None => Current::Unavailable,
            },
        }
    }
}

impl<'a> Current<'a> {
    pub(super) fn facts(&self, id: &str, hold: Option<&str>) -> (Pull<'a>, Option<Timestamp>) {
        match self {
            Self::Fresh(_, rows) => (rows.ticket(id, hold), None),
            Self::Last(at, rows) => (rows.ticket(id, hold), Some(*at)),
            Self::NotConfigured | Self::Unavailable => (Pull::None, None),
        }
    }

    pub(super) fn observation(&self, now: Timestamp) -> Observation {
        let (status, last_observed_at) = match self {
            Self::NotConfigured => ("not_configured", None),
            Self::Fresh(at, _) => ("fresh", Some(*at)),
            Self::Last(at, _) => ("last", Some(*at)),
            Self::Unavailable => ("unavailable", None),
        };
        Observation {
            status,
            last_observed_at,
            age_seconds: last_observed_at.map(|at| now.duration_since(at).as_secs().max(0)),
        }
    }
}

pub(super) enum Index {
    NoRemote,
    Listed(PullIndex),
    Unavailable,
}

impl Index {
    fn read(root: &Path) -> Self {
        if Repository::code_remote(root)
            .and_then(|remote| remote.repo().map(|_| ()))
            .is_none()
        {
            return Self::NoRemote;
        }
        stalled::pull_index(root).map_or(Self::Unavailable, Self::Listed)
    }

    pub(super) fn slot_pulls(&self) -> crate::slots::Pulls {
        match self {
            Self::Listed(pulls) => crate::slots::Pulls {
                reviews: Some(pulls.mentions.clone()),
                roster: pulls.roster.clone(),
            },
            Self::NoRemote | Self::Unavailable => crate::slots::Pulls::default(),
        }
    }

    pub(super) fn observations(
        &self,
        config: &Config,
        root: &Path,
        holds: &BTreeSet<&str>,
    ) -> Result<Option<Rows>, ()> {
        match self {
            Self::NoRemote => Ok(None),
            Self::Unavailable => Err(()),
            Self::Listed(index) => {
                let remote = Repository::code_remote(root).ok_or(())?;
                let repo = remote.repo().ok_or(())?;
                let listed = parse_open_pulls(&index.listed).map_err(|_invalid_listing| ())?;
                if listed.len() >= forge::MAX_ROWS {
                    return Err(());
                }
                let mut rows = Rows::default();
                for pr in &listed {
                    let p = &pr.metadata;
                    if !repo.pull(p.number).eq_ignore_ascii_case(&p.url) {
                        return Err(());
                    }
                    let mut tickets = index
                        .mentions
                        .iter()
                        .filter(|(_, number)| **number == p.number)
                        .peekable();
                    if tickets.peek().is_none() && !holds.contains(p.url.as_str()) {
                        continue;
                    }
                    rows.add(pr, crate::pull::listed_verdict(config, pr))?;
                    rows.by_ticket
                        .extend(tickets.map(|(id, _)| (id.clone(), p.url.clone())));
                }
                Ok(Some(rows))
            }
        }
    }
}

pub(super) fn indexes(roots: &BTreeSet<PathBuf>) -> BTreeMap<PathBuf, Index> {
    std::thread::scope(|scope| {
        let threads: Vec<_> = roots
            .iter()
            .map(|root| (root, scope.spawn(|| Index::read(root))))
            .collect();
        threads
            .into_iter()
            .map(|(root, thread)| (root.clone(), thread.join().unwrap_or(Index::Unavailable)))
            .collect()
    })
}

#[cfg(test)]
mod tests;
