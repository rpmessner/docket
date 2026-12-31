//! Phone Approve: the window's shared operation, pinned to the head the owner reviewed.
use super::{data::Details, write::Boundary};
use docket_core::{
    coordinator::Config,
    forge,
    owner_ops::pull::{Approval, ApprovalError},
};
use std::{ffi::OsStr, path::Path};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// The receipt is saved. A notice failure never undoes it.
    Saved { notice_failure: Option<String> },
    /// The live pull no longer matches what was shown.
    Moved,
    /// Nothing was approved, for a reason that does not claim movement.
    Refused(String),
}

/// Publish an approval for exactly `d.head`. At most one write; the shared operation
/// rereads the live pull under its locks and refuses anything that moved.
pub(super) fn save(
    root: &Path,
    d: &Details,
    boundary: &dyn Boundary,
    path: Option<&OsStr>,
) -> Outcome {
    if !boundary.proved(root) {
        return Outcome::Refused("Owner access required.".into());
    }
    let Some(approval) = Approval::reviewed(&d.metadata, &d.body, &d.review, d.evidence, d.state)
    else {
        return Outcome::Refused("Approve is not available for this pull request.".into());
    };
    match approval.live().publish(root, false, path) {
        Ok(notice) => {
            let ticket = single(forge::review_tickets(&d.metadata.head_ref_name, &d.body));
            Outcome::Saved {
                notice_failure: tell(&notice, root, ticket.as_deref()),
            }
        }
        Err(error) if error.moved() => Outcome::Moved,
        Err(ApprovalError::Unavailable) => Outcome::Refused("Cannot verify saved approval.".into()),
        Err(ApprovalError::WorkBranchUnknown) => {
            Outcome::Refused("Work branch unknown: run docket branch.".into())
        }
        Err(ApprovalError::Save { error, .. }) => Outcome::Refused(format!("{error}")),
    }
}

fn single(mut tickets: Vec<String>) -> Option<String> {
    (tickets.len() == 1).then(|| tickets.remove(0))
}

/// Tell the coordinator after the receipt is durable; returns why not, if it failed.
fn tell(
    notice: &docket_core::owner_ops::pull_notice::ApprovalNotice,
    root: &Path,
    ticket: Option<&str>,
) -> Option<String> {
    let Ok(config) = Config::read() else {
        return Some("Docket configuration is unreadable".into());
    };
    let target = notice.resolve(&config, root, ticket);
    let sent = notice.deliver(&config, root, target);
    sent.failure.or(sent.copy_failure)
}

#[cfg(test)]
mod tests;
