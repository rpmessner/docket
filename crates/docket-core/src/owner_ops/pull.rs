//! Publish a local or watched Approve for the exact displayed pull inputs.
use super::{
    pull_listing::{PullMetadata, Readiness, parse_open_pulls},
    pull_notice::ApprovalNotice,
};
use crate::{
    Repository, RepositoryError,
    design_review::{Designs, Review},
    evidence::Source,
    forge::{self, Repo},
    pull::{
        receipt::{Store, Verdict},
        recorded::Recorded,
        rules::Rules,
    },
};
use docket_platform::checkout;
use std::{ffi::OsStr, io, path::Path, time::Duration};

docket_fsm::machine! {
    states { Mergeable, Pending, Draft, Failing, Conflicts, MissingEvidence, Checking, SentBack, Approved, OtherTarget, Release, Unrecorded, Stacked }
    events { Approve, SendBack, Retry }
    effects { SaveApproval, RequestFix }
    refusals { Unavailable }
    transitions {
        Mergeable | Pending | Draft + Approve => Approved / [SaveApproval];
        Failing | Conflicts | MissingEvidence + SendBack => SentBack / [RequestFix];
        SentBack + Retry => SentBack / [RequestFix];
    }
    refuse {
        Failing | Conflicts | MissingEvidence | Checking | SentBack | Approved | OtherTarget | Release | Unrecorded | Stacked + Approve => Unavailable;
        Mergeable | Pending | Draft | Checking | SentBack | Approved | OtherTarget | Release | Unrecorded | Stacked + SendBack => Unavailable;
        Mergeable | Pending | Draft | Failing | Conflicts | MissingEvidence | Checking | Approved | OtherTarget | Release | Unrecorded | Stacked + Retry => Unavailable;
    }
}

impl Readiness {
    #[must_use]
    pub const fn decision(self) -> State {
        match self {
            Self::Conflicts => State::Conflicts,
            Self::Failing => State::Failing,
            Self::CheckingChecks | Self::CheckingMergeability => State::Pending,
            Self::Draft => State::Draft,
            Self::Mergeable => State::Mergeable,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayedEvidence {
    Unmarked,
    Checked,
}

#[derive(Debug)]
pub struct Approval<'a> {
    pull: &'a PullMetadata,
    body: &'a str,
    review: &'a Review,
    evidence: DisplayedEvidence,
    live: bool,
}

/// The reader's picture I/O. The operation decides which pictures must be readable.
pub trait Pictures {
    fn visible(&self, body: &str, source: Source) -> Vec<String>;
    fn readable(&self, root: &Path, url: &str, source: Source) -> bool;
}

#[derive(Debug)]
pub enum ApprovalError {
    Unavailable,
    WorkBranchUnknown,
    Save {
        error: RepositoryError,
        refresh: bool,
    },
}

#[derive(Debug)]
pub enum DesignEvidence {
    Unmarked,
    Unreadable(Review),
    WrongOrigin(Review),
    NeedsPictures(Review),
    Checked(Review),
}

/// Derive the same review and picture requirements for the display and the locked check.
#[must_use]
pub fn design_evidence(
    pull: &PullMetadata,
    body: &str,
    designs: &Designs,
    repo: &Repo,
) -> DesignEvidence {
    let review = designs.check(
        body,
        &pull.head_ref_name,
        repo.slug(),
        &pull.base_ref_oid,
        &pull.head_ref_oid,
    );
    if review.tickets.is_empty() && review.gaps.is_empty() {
        DesignEvidence::Unmarked
    } else if review.unreadable {
        DesignEvidence::Unreadable(review)
    } else if !pull.url.eq_ignore_ascii_case(&repo.pull(pull.number)) {
        DesignEvidence::WrongOrigin(review)
    } else if review.images.is_empty() {
        DesignEvidence::Checked(review)
    } else {
        DesignEvidence::NeedsPictures(review)
    }
}

/// The live pull or its design evidence no longer matches what was displayed.
#[derive(Debug)]
struct Moved;
impl std::fmt::Display for Moved {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("Pull or design changed. Review it again.")
    }
}
impl std::error::Error for Moved {}

fn changed() -> io::Error {
    io::Error::other(Moved)
}

impl ApprovalError {
    /// Whether the live recheck found the displayed pull or design changed.
    #[must_use]
    pub fn moved(&self) -> bool {
        matches!(self, Self::Save { error: RepositoryError::Io { source, .. }, .. }
            if source.get_ref().and_then(|inner| inner.downcast_ref::<Moved>()).is_some())
    }
}

impl<'a> Approval<'a> {
    /// Pin the reviewed inputs only after the current listing permits Approve.
    /// The caller supplies the state from its listing for these exact inputs,
    /// including its scope, prior receipt and evidence status.
    #[must_use]
    pub fn reviewed(
        pull: &'a PullMetadata,
        body: &'a str,
        review: &'a Review,
        evidence: DisplayedEvidence,
        state: State,
    ) -> Option<Self> {
        step(state, Event::Approve).is_ok().then_some(Self {
            pull,
            body,
            review,
            evidence,
            live: false,
        })
    }

    /// Always reread the live pull at publication, even for an unmarked project.
    /// The phone uses this; the window keeps its unmarked shortcut.
    #[must_use]
    pub const fn live(mut self) -> Self {
        self.live = true;
        self
    }

    /// Publish the displayed head under the existing checkout and per-pull locks.
    /// Watched approvals and ordinary unmarked window approvals retain their
    /// existing behavior; a project with marked work requires the live listing.
    /// # Errors
    /// Refuses store, policy and live review failures.
    pub fn publish(
        &self,
        root: &Path,
        watched: bool,
        path: Option<&OsStr>,
        pictures: &impl Pictures,
    ) -> Result<ApprovalNotice, ApprovalError> {
        let store = Store::local(&self.pull.url, root, watched)
            .map_err(|_verdict| ApprovalError::Unavailable)?;
        // Foreman can finish as soon as the receipt is visible. Capture its
        // ownership before publishing so a late legacy paste cannot follow it.
        let foreman =
            crate::foreman::owns_pull(root, &self.pull.url, Some(&self.pull.head_ref_name))
                .is_ok_and(|held| held);
        let mut refresh = false;
        store
            .publish_checked(&self.pull.head_ref_oid, || {
                if store.rules().is_release_target(&self.pull.base_ref_name) {
                    refresh = true;
                    return Err(io::Error::other("Release branch"));
                }
                if let Err(reason) =
                    store.allows_pull(&self.pull.head_ref_name, &self.pull.base_ref_name)
                {
                    return Err(io::Error::other(if reason == Verdict::Unrecorded {
                        "Pull request is not recorded in Docket"
                    } else {
                        "Target branch is not the work branch"
                    }));
                }
                if watched {
                    return Ok(());
                }
                let result = self.recheck(root, path, pictures);
                refresh = result.is_err();
                result
            })
            .map_err(|error| {
                if store.rules().error().is_some() {
                    ApprovalError::WorkBranchUnknown
                } else {
                    ApprovalError::Save { error, refresh }
                }
            })?;
        Ok(ApprovalNotice {
            url: self.pull.url.clone(),
            head: self.pull.head_ref_oid.clone(),
            branch: self.pull.head_ref_name.clone(),
            watched,
            foreman,
        })
    }

    /// The local window's live evidence check. Publication calls this under both locks.
    /// # Errors
    /// Refuses changed inputs, missing evidence and unreadable live data.
    pub fn recheck(
        &self,
        root: &Path,
        path: Option<&OsStr>,
        pictures: &impl Pictures,
    ) -> io::Result<()> {
        let designs = Designs::load(root).map_err(io::Error::other)?;
        let rules = Rules::resolve(root);
        if rules.error().is_some() {
            return Err(io::Error::other("Work branch unknown: run docket branch"));
        }
        if let Some(branch) = rules.work_branch() {
            let recorded = Recorded::load(root)
                .map_err(|_verdict| io::Error::other("Cannot read recorded pull requests"))?;
            if branch != self.pull.base_ref_name
                || !recorded.recognizes_pull(&self.pull.url, &self.pull.head_ref_name)
            {
                return Err(changed());
            }
        }
        // A body edit cannot associate a design when the project has no marked work.
        if !self.live && designs.is_empty() && self.evidence == DisplayedEvidence::Unmarked {
            return Ok(());
        }
        let remote = Repository::code_remote(root).unwrap_or_default();
        let repo = remote.repo().ok_or_else(changed)?;
        let bytes = forge::response(checkout::run(
            root,
            path,
            Duration::from_secs(12),
            forge::LIST_LIMIT,
            forge::open_pulls(repo),
        ))
        .map_err(io::Error::other)?;
        let rows = parse_open_pulls(&bytes).map_err(io::Error::other)?;
        let advisory = forge::advisory_checks(root);
        let mut live = rows
            .into_iter()
            .find(|row| row.metadata.url == self.pull.url)
            .ok_or_else(changed)?;
        live.metadata.classify(&advisory);
        if !self.pull.same_review_refs(&live.metadata) || self.body != live.body {
            return Err(changed());
        }
        let (review, check_pictures) =
            match design_evidence(&live.metadata, &live.body, &designs, repo) {
                DesignEvidence::Unmarked => (Review::default(), false),
                DesignEvidence::Checked(review) => (review, false),
                DesignEvidence::NeedsPictures(review) => (review, true),
                DesignEvidence::Unreadable(_) | DesignEvidence::WrongOrigin(_) => {
                    return Err(changed());
                }
            };
        if *self.review != review || !review.gaps.is_empty() {
            return Err(changed());
        }
        if check_pictures {
            let visible = pictures.visible(&live.body, review.source);
            let mut passed = true;
            for capture in &review.images {
                passed &= visible.contains(&capture.url)
                    && pictures.readable(root, &capture.url, review.source);
            }
            if !passed {
                return Err(changed());
            }
        }
        if step(live.metadata.readiness().decision(), Event::Approve).is_err() {
            return Err(changed());
        }
        Ok(())
    }
}
