use super::{
    Approvals, Args, Coordinator, Kind, Notice, Outcome, Presence, Pull, Request, digest, now,
    pulls,
};
use crate::{
    Repository, Ticket,
    coordinator::Config,
    herdr,
    question::{
        Question, Questions,
        delivery::{DeliveryError, Wake},
    },
    steps::{OwnerStep, Steps},
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[must_use]
pub fn notifications() -> bool {
    #[derive(serde::Deserialize)]
    struct Settings {
        notifications: Option<bool>,
    }
    docket_platform::window_config()
        .and_then(std::fs::read_to_string)
        .is_ok_and(|text| {
            toml::from_str::<Settings>(&text).is_ok_and(|s| s.notifications != Some(false))
        })
}

/// Project the deliverable queue only from complete reads, never the approval preview.
#[must_use]
pub fn pickup(
    repo: &Repository,
    roots: &[PathBuf],
    a: &Approvals,
    questions: &[Question],
    steps: &[OwnerStep],
    pulls: &[Pull],
) -> Option<BTreeSet<String>> {
    let live = a.live.as_ref()?;
    let capacity = a.capacity.as_ref()?;
    capacity.running?;
    let holds = repo.observed_holds(roots);
    let unclaimed = |ticket: &Ticket| {
        let id = &ticket.id;
        !live.contains(id)
            && !crate::pickup::map_work(ticket)
            && !repo.unreadable_hold(id)
            && !holds.contains_key(id)
            && crate::pickup::open_question(questions, id).is_none()
            && matches!(crate::question::design_wait(ticket, questions), Ok(None))
            && !steps
                .iter()
                .any(|s| s.state == crate::steps::State::Open && s.ticket.as_ref() == Some(id))
    };
    let waits = capacity.slot_waits(repo, unclaimed);
    Some(
        repo.ready_go_with_live(None, None, Some(live))
            .into_iter()
            .filter(|t| {
                t.status() == crate::Status::Open
                    && unclaimed(t)
                    && !waits.contains_key(&t.id)
                    && !pulls
                        .iter()
                        .any(|p| crate::forge::mentions(&p.head).contains(&t.id))
            })
            .map(|t| t.id.clone())
            .collect(),
    )
}
impl Coordinator {
    #[must_use]
    pub fn destination(&self) -> Option<&str> {
        if let Presence::Live { address } = &self.presence {
            Some(address)
        } else {
            self.covered.as_deref()
        }
    }
    #[must_use]
    pub fn ready_version(&self, a: &Approvals) -> Option<String> {
        digest(&(&self.version, self.destination()?, &a.version, &a.pickup))
            .into_iter()
            .next()
    }
}

fn recheck(r: &Request, ids: &[String]) -> std::io::Result<crate::coordinator::Route> {
    use std::io::Error;
    let root = Path::new(&r.project);
    let config = Config::read()?;
    let roots: Vec<_> = config
        .repos
        .iter()
        .cloned()
        .map(docket_platform::expand_home)
        .collect();
    if !root.is_absolute() || !roots.iter().any(|p| p == root) {
        return Err(Error::other("Project changed"));
    }
    let rows = pulls(root, Kind::Repos).map_err(Error::other)?;
    let snapshot = herdr::snapshot()?;
    let limits = crate::capacity::Limits::read(&docket_platform::window_config()?)?;
    let repo = Repository::load_with(root, Some(&roots)).map_err(Error::other)?;
    let live = snapshot.building_ids_for(&repo);
    let mut a = repo.remote_approvals(Some(&live), Some(&snapshot.builds), Some(&limits))?;
    let questions = Questions::open(root)
        .and_then(|s| s.list())
        .map_err(Error::other)?;
    let steps = Steps::open(root)
        .and_then(|s| s.list())
        .map_err(Error::other)?;
    a.pickup = pickup(&repo, &roots, &a, &questions, &steps, &rows);
    let queue = a
        .pickup
        .as_ref()
        .ok_or_else(|| Error::other("Incomplete read"))?;
    if !ids.iter().all(|id| queue.contains(id)) {
        return Err(Error::other("Queue changed"));
    }
    let fresh = Config::read()?;
    let snapshot = herdr::coordinator_snapshot();
    let c = Coordinator::observe(&fresh, &snapshot, &r.project)
        .ok_or_else(|| Error::other("No coordinator"))?;
    let route = fresh.resolve(root, &snapshot);
    if c.ready_version(&a).as_ref() != Some(&r.version) || c.destination() != route.address() {
        return Err(Error::other("Route changed"));
    }
    Ok(route)
}

pub(super) fn execute(r: &Request) -> Outcome {
    let (route, result) = match (r.op.as_str(), &r.args) {
        ("merged" | "closed", Args::OutcomeUrl { url }) if r.target == *url => {
            let Ok(route) = super::outcomes::recheck(r, url) else {
                return Outcome::Changed {
                    reason: "Refresh pull and coordinator".into(),
                };
            };
            let result = crate::question::delivery::pull_outcome(&route, &r.op, url);
            (route, result)
        }
        ("ready", Args::Ready { ids })
            if r.target == "ready"
                && !ids.is_empty()
                && ids.len() <= 64
                && ids.iter().all(|id| crate::valid_id(id))
                && ids.windows(2).all(|pair| pair.first() < pair.last()) =>
        {
            let Ok(route) = recheck(r, ids) else {
                return Outcome::Changed {
                    reason: "Refresh work and coordinator".into(),
                };
            };
            let result = Wake::Ready(ids.clone()).attempt(&route);
            (route, result)
        }
        _ => {
            return Outcome::Refused {
                reason: "Invalid notice".into(),
            };
        }
    };
    let notice = match result {
        Ok(()) => Notice::Delivered,
        Err(DeliveryError::Uncertain(_)) => Notice::Unknown,
        Err(DeliveryError::Refused(_) | DeliveryError::Invalid(_)) => Notice::Failed,
    };
    Outcome::Confirmed {
        address: route.address().map(str::to_owned),
        at: now(),
        version: r.version.clone(),
        notice,
    }
}
