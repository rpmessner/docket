//! Phone Approve: the window's shared operation, pinned to the head the owner reviewed.
use super::{
    data::{Details, picture},
    write::Boundary,
};
use docket_core::{
    coordinator::Config,
    evidence::{self, Source},
    forge,
    owner_ops::pull::{Approval, ApprovalError, Pictures},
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
    match approval.live().publish(root, false, path, &Shown) {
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
