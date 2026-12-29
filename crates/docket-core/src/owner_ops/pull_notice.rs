use super::notice_book::{self as store, Outcome, Record, Subject};
use crate::{
    coordinator::{Config, Route},
    question::delivery::{self, DeliveryError},
};
use std::{
    fs::{self, File, TryLockError},
    io,
    path::Path,
};

/// The initial notice for a saved approval; resolving or notifying never republishes it.
#[derive(Debug)]
pub struct ApprovalNotice {
    pub(super) url: String,
    pub(super) head: String,
    pub(super) branch: String,
    pub(super) watched: bool,
    pub(super) foreman: bool,
}

#[derive(Debug)]
pub struct ApprovalTarget {
    route: Route,
    copy: Option<Route>,
    legacy_merge: bool,
}

impl ApprovalTarget {
    #[must_use]
    pub fn address(&self) -> Option<&str> {
        self.route.address()
    }

    #[must_use]
    pub const fn legacy_merge(&self) -> bool {
        self.legacy_merge
    }
}

#[derive(Debug)]
pub struct ApprovalDelivery {
    pub sent: bool,
    pub retry: bool,
    pub copy_failure: Option<String>,
    pub failure: Option<String>,
}

impl ApprovalNotice {
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    #[must_use]
    pub fn head(&self) -> &str {
        &self.head
    }

    #[must_use]
    pub const fn watched(&self) -> bool {
        self.watched
    }

    #[must_use]
    pub fn key(&self) -> (String, String) {
        (self.url.to_ascii_lowercase(), self.head.clone())
    }

    #[must_use]
    pub fn resolve(
        &self,
        config: &Config,
        root: &Path,
        ticket: Option<&str>,
    ) -> Option<ApprovalTarget> {
        if self.foreman {
            return None;
        }
        let snapshot = crate::herdr::snapshot();
        let routes = config.notices(root, &snapshot);
        let owner = routes.ticket(ticket);
        let route = if self.watched {
            config.resolve_pull(root, &snapshot)
        } else {
            routes.repo.clone()
        };
        let address = route.address()?;
        let copy =
            (!self.watched && owner.own_address().is_some() && owner.address() != Some(address))
                .then(|| owner.clone());
        Some(ApprovalTarget {
            route,
            copy,
            legacy_merge: self.watched || !routes.scoped(),
        })
    }

    #[must_use]
    pub fn deliver(
        &self,
        config: &Config,
        root: &Path,
        target: Option<ApprovalTarget>,
    ) -> ApprovalDelivery {
        let record = |result| {
            record_approval(root, &self.url, &self.head, self.watched, result)
                .map_err(|e| format!("Could not save notice: {e}"))
        };
        let mut outcome = ApprovalDelivery {
            sent: false,
            retry: false,
            copy_failure: None,
            failure: None,
        };
        let held = if self.foreman {
            Ok(true)
        } else {
            crate::foreman::owns_pull(root, &self.url, Some(&self.branch))
        };
        match held {
            Ok(true) => {
                outcome.failure = record(&Ok(())).err();
                return outcome;
            }
            Err(error) => {
                outcome.failure = Some(format!("Cannot check foreman's runs: {error}"));
                return outcome;
            }
            Ok(false) => {}
        }
        if let Some(ApprovalTarget { route, copy, .. }) = target {
            let result = delivery::watched_pull(&route, &self.url);
            let saved = record(&result);
            match result {
                Ok(()) => {
                    outcome.sent = true;
                    if let Some(owner) = copy {
                        outcome.copy_failure = delivery::approval_copy(&owner, &self.url).err();
                    }
                    outcome.failure = saved.err();
                }
                Err(err) => {
                    outcome.failure = Some(err.reason());
                    outcome.retry = true;
                }
            }
        } else {
            let snapshot = crate::herdr::snapshot();
            let route = if self.watched {
                config.resolve_pull(root, &snapshot)
            } else {
                config.notices(root, &snapshot).repo
            };
            if !matches!(route, Route::Parked | Route::NotConfigured) {
                let reason = route.to_string();
                let saved = record(&Err(DeliveryError::Refused(reason.clone())));
                outcome.failure = Some(saved.err().unwrap_or(reason));
            }
        }
        outcome
    }
}

/// Maximum number of resends after an uncertain approval paste.
pub const MAX_RESENDS: u8 = 3;

/// The cap uses the same outcome as a paste in progress. Inspect only a snapshot
/// outside the final automatic paste or an explicit resend.
#[must_use]
pub fn capped_approval(record: &Record) -> bool {
    matches!(record.subject, Subject::Approval(..))
        && record.outcome == Outcome::Uncertain
        && record.resends >= MAX_RESENDS
}

fn attempt_lock(root: &Path, url: &str, create: bool) -> io::Result<File> {
    let (_, number) = crate::forge::pull_identity(url)
        .ok_or_else(|| io::Error::other("expected an approval pull URL"))?;
    let dir = store::directory(root)?.join(format!("approval-notice-attempt-{number}"));
    if create {
        match fs::create_dir(&dir) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    if !dir.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("expected a real notice attempt directory"));
    }
    File::open(dir)
}

/// Reserve a final automatic attempt or a manual resend across windows. This
/// does not hold the notice-book lock during network or terminal I/O.
/// # Errors
/// Refuses an inaccessible or redirected lock directory.
pub fn try_approval_attempt(root: &Path, url: &str) -> io::Result<Option<File>> {
    let lock = attempt_lock(root, url, true)?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// Inspect a candidate from the notice-book snapshot. `None` means an attempt
/// is in progress: keep the previous observation for this subject.
/// # Errors
/// Refuses an inaccessible notice book or lock directory.
pub fn stable_cap(root: &Path, record: &Record) -> io::Result<Option<bool>> {
    let Subject::Approval(url, ..) = &record.subject else {
        return Ok(Some(false));
    };
    if !capped_approval(record) {
        return Ok(Some(false));
    }
    let lock = match attempt_lock(root, url, false) {
        Ok(lock) => lock,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Some(true)),
        Err(e) => return Err(e),
    };
    match lock.try_lock_shared() {
        Ok(()) => Ok(Some(store::load(root)?.other.contains(record))),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

fn is_approval(row: &Record, url: &str, head: &str, watched: bool) -> bool {
    matches!(&row.subject, Subject::Approval(u, h, w) if u == url && h == head && *w == watched)
}

/// Remove the exact previously capped record after a confirmed manual paste.
/// # Errors
/// Refuses an unreadable or unwritable notice store.
pub fn settle_approval_resend(root: &Path, record: &Record) -> io::Result<()> {
    if !capped_approval(record) {
        return Err(io::Error::other("expected a capped approval notice"));
    }
    store::update(root, |book| book.other.retain(|row| row != record))
}

/// Keep a failed approval until a paste is confirmed. Returns whether the uncertain resend cap
/// was reached. A confirmed paste drops any kept copy; a clean approval never touches local state.
/// # Errors
/// Refuses an unreadable or unwritable notice store.
pub fn record_approval(
    root: &Path,
    url: &str,
    head: &str,
    watched: bool,
    result: &Result<(), DeliveryError>,
) -> io::Result<bool> {
    let book = store::load(root)?;
    let prior = book
        .other
        .iter()
        .find(|r| is_approval(r, url, head, watched))
        .map(|r| r.resends);
    let (next, resends, exhausted) = match result {
        Ok(()) => (None, 0, false),
        Err(DeliveryError::Refused(_)) => (Some(Outcome::Waiting), prior.unwrap_or(0), false),
        Err(DeliveryError::Uncertain(_)) => match prior.unwrap_or(0) {
            resends if resends < MAX_RESENDS => {
                (Some(Outcome::Waiting), resends.saturating_add(1), false)
            }
            resends => (Some(Outcome::Uncertain), resends, true),
        },
        Err(DeliveryError::Invalid(reason)) => (
            Some(Outcome::Dropped(reason.clone())),
            prior.unwrap_or(0),
            false,
        ),
    };
    let stored = prior.is_some();
    match next {
        None if !stored => {}
        None => store::update(root, |book| {
            book.other.retain(|r| !is_approval(r, url, head, watched));
        })?,
        Some(outcome) => store::update(root, |book| {
            if let Some(row) = book
                .other
                .iter_mut()
                .find(|r| is_approval(r, url, head, watched))
            {
                row.outcome = outcome;
                row.resends = resends;
            } else {
                book.other.push(Record {
                    subject: Subject::Approval(url.to_owned(), head.to_owned(), watched),
                    outcome,
                    resends,
                });
            }
        })?,
    }
    Ok(exhausted)
}
