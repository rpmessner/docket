use super::{Args, Kind, Notice, Outcome, Pull, PullCheck, Request, digest, now};
use crate::{
    coordinator::Config,
    forge, herdr,
    pull::{
        receipt::{Store, Verdict},
        sent_back::{self, Attempt, Delivery, Record},
    },
    question::delivery,
};
use docket_platform::{checkout, expand_home};
use std::{path::Path, time::Duration};

/// Read the same open rows for both the snapshot and the last check before Send back.
/// # Errors
/// Returns a display-safe error on an incomplete or inconsistent listing.
pub fn pulls(root: &Path, kind: Kind) -> Result<Vec<Pull>, &'static str> {
    let remote = crate::Repository::code_remote(root).ok_or("No GitHub remote")?;
    let repo = remote.repo().ok_or("Not a GitHub checkout")?;
    let bytes = forge::response(checkout::run(
        root,
        None,
        Duration::from_secs(8),
        forge::LIST_LIMIT,
        forge::open_pulls(repo),
    ))?;
    let mut rows: Vec<Pull> =
        serde_json::from_slice(&bytes).map_err(|_error| "Invalid GitHub reply")?;
    if rows.len() >= forge::MAX_ROWS {
        return Err("Too many open pull requests");
    }
    let mut seen = std::collections::BTreeSet::new();
    let rules = crate::pull::rules::Rules::resolve(root);
    for p in &mut rows {
        if !repo.pull(p.number).eq_ignore_ascii_case(&p.url) || !seen.insert(p.number) {
            return Err("Unexpected GitHub pull URL");
        }
        p.details.image_version = Some(p.image_version().map_err(|_error| "Cannot version pull")?);
        p.details.approval_version = Some(1);
        let provenance = Store::local(&p.url, root, kind == Kind::Watch).and_then(|store| {
            store
                .with_rules(&rules)
                .provenance_pull(&p.oid, &p.head, &p.base)
        });
        p.details.approved_from = None;
        p.details.approved_at = None;
        p.approved = match provenance {
            Ok(prov) => {
                p.details.approved_from = prov.paired_window().map(str::to_owned);
                p.details.approved_at = Some(prov.at().to_string());
                Some(true)
            }
            Err(
                Verdict::Missing
                | Verdict::Stale
                | Verdict::WrongTarget
                | Verdict::Unrecorded
                | Verdict::WorkBranchUnresolved,
            ) => Some(false),
            Err(
                Verdict::OwnerApproved
                | Verdict::RecordsOnly
                | Verdict::ApprovalCarried
                | Verdict::TypePersonal
                | Verdict::TypePrototyping
                | Verdict::SettingsAllowed
                | Verdict::Blocked
                | Verdict::ReviewSkipped
                | Verdict::ReleaseBranch
                | Verdict::Malformed
                | Verdict::UnsupportedVersion
                | Verdict::WrongPull
                | Verdict::ChecksMissing
                | Verdict::ChecksPending
                | Verdict::ChecksFailed
                | Verdict::BaseBehind
                | Verdict::NotOwner
                | Verdict::NotWindow
                | Verdict::Ambiguous
                | Verdict::Unavailable
                | Verdict::Closed
                | Verdict::Unconfigured,
            ) => None,
        };
        p.details.fix_version = None;
        p.details.sent_back = None;
        p.details.sent_back_receipt = None;
        if let Ok(previous) = sent_back::read(&p.url, &p.oid) {
            p.details.sent_back_receipt = previous.as_ref().and_then(sent_back::read_receipt);
            p.details.sent_back = previous;
            p.details.fix_version =
                Some(digest(&(kind, &p)).map_err(|_error| "Cannot version pull")?);
        }
    }
    Ok(rows)
}

impl PullCheck {
    #[must_use]
    pub fn result(&self) -> Option<&str> {
        // GitHub can publish a conclusion before the check status catches up.
        self.conclusion
            .as_deref()
            .filter(|value| !value.is_empty())
            .or(self.state.as_deref())
    }
    #[must_use]
    pub fn failure(&self) -> Option<&str> {
        self.result().filter(|v| {
            matches!(
                *v,
                "ERROR"
                    | "FAILURE"
                    | "TIMED_OUT"
                    | "CANCELLED"
                    | "ACTION_REQUIRED"
                    | "STARTUP_FAILURE"
                    | "STALE"
            )
        })
    }
}
impl Pull {
    #[must_use]
    pub fn fix_op(&self) -> Option<&'static str> {
        self.details.fix_version.as_ref()?;
        self.approval()?;
        if self.details.mergeable.as_deref() != Some("CONFLICTING")
            && !self
                .details
                .checks
                .iter()
                .flatten()
                .any(|c| c.failure().is_some())
        {
            return None;
        }
        match &self.details.sent_back {
            None => Some("send_back"),
            Some(record) if matches!(record.delivery, Delivery::Sent(_)) => None,
            Some(_) => Some("retry_send_back"),
        }
    }
    fn fix(&self) -> Record {
        let checks = self
            .details
            .checks
            .iter()
            .flatten()
            .filter_map(|c| {
                Some(sent_back::Check {
                    conclusion: c.failure()?.into(),
                    name: c
                        .name
                        .clone()
                        .or_else(|| c.context.clone())
                        .unwrap_or_else(|| "unnamed check".into()),
                    link: c.details_url.clone().or_else(|| c.target_url.clone()),
                })
            })
            .collect();
        Record {
            pull: self.url.clone(),
            head: self.oid.clone(),
            at: now(),
            conflicts_with: (self.details.mergeable.as_deref() == Some("CONFLICTING"))
                .then(|| self.base.clone()),
            checks,
            // A send-back asked for from another machine carries no design checklist yet.
            design_gaps: Vec::new(),
            delivery: Delivery::Unknown,
        }
    }
}

pub(super) fn execute(config: &Config, r: &Request) -> Outcome {
    let refuse = |reason: &str| Outcome::Refused {
        reason: reason.into(),
    };
    let Args::Pull { url, head } = &r.args else {
        return refuse("Expected a pull and head");
    };
    let root = Path::new(&r.project);
    let kind = if config
        .repos
        .iter()
        .cloned()
        .map(expand_home)
        .any(|p| p.to_str() == Some(&r.project))
    {
        Kind::Repos
    } else if config
        .watched_roots()
        .iter()
        .any(|p| p.to_str() == Some(&r.project))
    {
        Kind::Watch
    } else {
        return refuse("Project not configured");
    };
    if !root.is_absolute() || url != &r.target || !crate::pull::valid_head(head) {
        return refuse("Invalid pull target");
    }
    let Ok(rows) = pulls(root, kind) else {
        return refuse("Cannot verify open pulls");
    };
    let Some(mut p) = rows.into_iter().find(|p| {
        &p.url == url && &p.oid == head && p.details.fix_version.as_ref() == Some(&r.version)
    }) else {
        return Outcome::Changed {
            reason: "Pull changed. Review it again.".into(),
        };
    };
    if p.fix_op() != Some(r.op.as_str()) {
        return refuse("Send back is not available for this head");
    }
    let mut record = p.fix();
    if let Some(previous) = &p.details.sent_back
        && p.details.sent_back_receipt.is_some()
    {
        record.at.clone_from(&previous.at);
    }
    let Ok(attempt) = Attempt::publish(root, &record, p.details.sent_back.as_ref()) else {
        return Outcome::Pending;
    };
    if kind == Kind::Repos {
        let _cleanup =
            crate::Repository::retire_pull_holds(root, &record.pull, std::time::SystemTime::now());
    }
    let snapshot = herdr::snapshot();
    let route = if kind == Kind::Watch {
        config.resolve_pull(root, &snapshot)
    } else {
        config.notices(root, &snapshot).repair(&p).clone()
    };
    let (delivery, notice) = match route.address() {
        None => (Delivery::Local, Notice::None),
        Some(address) if delivery::sent_back(&route, &record).is_ok() => {
            (Delivery::Sent(address.into()), Notice::Delivered)
        }
        Some(address) => (Delivery::Failed(address.into()), Notice::Failed),
    };
    record.delivery = delivery;
    if attempt.save(&record).is_err() {
        return Outcome::Pending;
    }
    let at = record.at.clone();
    p.details.sent_back = Some(record);
    p.details.fix_version = None;
    let Ok(version) = digest(&(kind, &p)) else {
        return Outcome::Pending;
    };
    Outcome::Confirmed {
        at,
        version,
        notice,
        address: None,
    }
}
