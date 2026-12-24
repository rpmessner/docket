//! Phone Approve: the window's shared operation, pinned to the head the owner reviewed.
use super::data::{Details, picture};
use docket_core::{
    Repository,
    coordinator::Config,
    evidence::{self, Source},
    forge,
    owner_ops::pull::{Approval, ApprovalError, Pictures},
};
use docket_platform::owner_boundary::{self, Verdict};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

/// Whether this process may write as the owner. Checked when a pull is opened,
/// when Approve is prepared, again on confirmation, and again before saving.
pub(super) trait Owner: Send + Sync {
    fn proved(&self, root: &Path) -> bool;
}

/// The enrolled deployment check; no label, process name or flag grants it.
pub(super) struct Deployment;
impl Owner for Deployment {
    fn proved(&self, root: &Path) -> bool {
        Repository::git_dir(root)
            .is_ok_and(|common| owner_boundary::check(root, &common) == Verdict::Proved)
    }
}

/// The displayed pull and its checkout, held from review until the write ends.
#[derive(Clone, Debug)]
pub(super) struct Pin {
    pub(super) root: PathBuf,
    pub(super) details: Details,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// The receipt is saved. A notice failure never undoes it.
    Saved { notice_failure: Option<String> },
    /// The live pull no longer matches what was shown.
    Moved,
    /// Nothing was approved, for a reason that does not claim movement.
    Refused(String),
}

impl Outcome {
    pub(super) fn text(&self) -> String {
        match self {
            Self::Saved {
                notice_failure: None,
            } => "Approved for this head".into(),
            Self::Saved {
                notice_failure: Some(reason),
            } => format!("Approved for this head. Notice not delivered: {reason}"),
            Self::Moved => "Pull request changed. Nothing approved. Review the new head.".into(),
            Self::Refused(reason) => format!("Nothing approved. {reason}"),
        }
    }

    pub(super) const fn saved(&self) -> bool {
        matches!(self, Self::Saved { .. })
    }
}

struct Shown;
impl Pictures for Shown {
    fn visible(&self, body: &str, source: Source) -> Vec<String> {
        let links = pulldown_cmark::Parser::new_ext(body, pulldown_cmark::Options::ENABLE_TABLES)
            .filter_map(|event| {
                if let pulldown_cmark::Event::Start(
                    pulldown_cmark::Tag::Link { dest_url, .. }
                    | pulldown_cmark::Tag::Image { dest_url, .. },
                ) = event
                {
                    Some(dest_url.into_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        evidence::picture_order(links.iter().map(String::as_str), source)
    }

    fn readable(&self, root: &Path, url: &str, source: Source) -> bool {
        picture(root, url, source).unwrap_or(false)
    }
}

/// Publish an approval for exactly `pin.details.head`. At most one write; the shared
/// operation rereads the live pull under its locks and refuses anything that moved.
pub(super) fn save(pin: &Pin, owner: &dyn Owner, path: Option<&OsStr>) -> Outcome {
    if !owner.proved(&pin.root) {
        return Outcome::Refused("Owner access required.".into());
    }
    let d = &pin.details;
    let Some(approval) = Approval::reviewed(&d.metadata, &d.body, &d.review, d.evidence, d.state)
    else {
        return Outcome::Refused("Approve is not available for this pull request.".into());
    };
    match approval.live().publish(&pin.root, false, path, &Shown) {
        Ok(notice) => {
            let ticket = single(forge::review_tickets(&d.metadata.head_ref_name, &d.body));
            Outcome::Saved {
                notice_failure: tell(&notice, &pin.root, ticket.as_deref()),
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
