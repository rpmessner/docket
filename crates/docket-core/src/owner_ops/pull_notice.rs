use super::notice_book::{self as store, Outcome, Record, Subject};
use crate::{
    coordinator::{Config, Route},
    question::delivery::{self, DeliveryError},
};
use std::{io, path::Path};

/// The initial notice for a saved approval; resolving or notifying never republishes it.
#[derive(Debug)]
pub struct ApprovalNotice {
    pub(super) url: String,
    pub(super) head: String,
    pub(super) watched: bool,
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

fn is_approval(row: &Record, url: &str, head: &str, watched: bool) -> bool {
    matches!(&row.subject, Subject::Approval(u, h, w) if u == url && h == head && *w == watched)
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
