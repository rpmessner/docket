use super::{Pull, Receipt, Shell, Trigger};
use crate::model::Checkout;
use docket_core::{
    Repository,
    coordinator::Config,
    forge,
    owner_ops::{
        notice_book::{self, Subject},
        pull_listing::parse_open_pulls,
        pull_notice::{capped_approval, settle_approval_resend, try_approval_attempt},
    },
    pull::receipt::Store,
    question::delivery::{self, DeliveryError},
};
use gpui::{AppContext, Context};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Key {
    root: PathBuf,
    url: String,
    head: String,
    watched: bool,
}

impl Key {
    fn new(repo: &Checkout, pull: &Pull) -> Self {
        Self {
            root: repo.root.clone(),
            url: pull.url.clone(),
            head: pull.head_ref_oid.clone(),
            watched: repo.watched(),
        }
    }

    fn subject(&self) -> Subject {
        Subject::Approval(self.url.clone(), self.head.clone(), self.watched)
    }
}

docket_fsm::machine! {
    states { Capped, Resending }
    events { Click, Settled }
    effects { Send }
    refusals { Unavailable }
    transitions {
        Capped + Click => Resending / [Send];
        Resending + Settled => Capped;
    }
    refuse {
        Capped + Settled => Unavailable;
        Resending + Click => Unavailable;
    }
}

enum Resend {
    Unavailable,
    Stale,
    Sent(String),
}

fn send(
    root: &Path,
    config: &Config,
    subject: &Subject,
    path: Option<&OsStr>,
) -> Result<Resend, DeliveryError> {
    let Subject::Approval(url, head, watched) = subject else {
        return Ok(Resend::Unavailable);
    };
    let store_error = |e| DeliveryError::Invalid(format!("Could not save notice: {e}"));
    let Some(_attempt) = try_approval_attempt(root, url).map_err(store_error)? else {
        return Ok(Resend::Unavailable);
    };
    let book = notice_book::load(root).map_err(store_error)?;
    let Some(record) = book
        .other
        .iter()
        .find(|r| r.subject == *subject && capped_approval(r))
    else {
        return Ok(Resend::Unavailable);
    };
    let remote = Repository::code_remote(root).unwrap_or_default();
    let Some(repo) = remote.repo() else {
        return Ok(Resend::Stale);
    };
    let bytes = forge::response(docket_platform::checkout::run(
        root,
        path,
        Duration::from_secs(12),
        forge::LIST_LIMIT,
        forge::open_pulls(repo),
    ))
    .map_err(|e| DeliveryError::Refused(e.to_string()))?;
    let rows = parse_open_pulls(&bytes).map_err(|e| DeliveryError::Refused(e.to_string()))?;
    let Some(live) = rows
        .into_iter()
        .map(|r| r.metadata)
        .find(|p| p.url == *url && p.head_ref_oid == *head)
    else {
        return Ok(Resend::Stale);
    };
    let Ok(store) = Store::local(url, root, *watched) else {
        return Ok(Resend::Stale);
    };
    if store
        .provenance_pull(head, &live.head_ref_name, &live.base_ref_name)
        .is_err()
    {
        return Ok(Resend::Stale);
    }
    if docket_core::foreman::owns_pull(root, url, Some(&live.head_ref_name))
        .map_err(|err| DeliveryError::Refused(format!("Cannot check foreman's runs: {err}")))?
    {
        settle_approval_resend(root, record).map_err(store_error)?;
        return Ok(Resend::Unavailable);
    }
    let snapshot = docket_core::herdr::snapshot();
    let route = if *watched {
        config.resolve_pull(root, &snapshot)
    } else {
        config.notices(root, &snapshot).repo
    };
    let Some(address) = route.address() else {
        return Err(DeliveryError::Refused(route.to_string()));
    };
    delivery::watched_pull(&route, url)?;
    settle_approval_resend(root, record).map_err(store_error)?;
    Ok(Resend::Sent(address.to_owned()))
}

pub(crate) struct ApprovalDelivery<'a> {
    pub url: &'a str,
    pub head: &'a str,
    pub title: &'a str,
    pub resending: bool,
}

impl Shell {
    pub(crate) fn approval_deliveries<'a>(
        &'a self,
        repo: &'a Checkout,
    ) -> impl Iterator<Item = ApprovalDelivery<'a>> {
        self.pulls
            .listings
            .get(&repo.root)
            .into_iter()
            .flat_map(move |cache| {
                cache.rows.iter().flatten().filter_map(move |pull| {
                    if !repo.lists_pulls()
                        || cache.decision(pull) != super::decision::State::Approved
                    {
                        return None;
                    }
                    Some(ApprovalDelivery {
                        url: &pull.url,
                        head: &pull.head_ref_oid,
                        title: &pull.title,
                        resending: self.approval_notice(repo, pull)? == State::Resending,
                    })
                })
            })
    }

    pub(crate) fn resend_desk_approval(
        &mut self,
        root: &Path,
        url: &str,
        head: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self.model.as_ref().and_then(|model| {
            model
                .active_projects()
                .find(|(_, repo)| repo.root == root)
                .map(|(_, repo)| repo)
        }) else {
            return;
        };
        if self
            .approval_deliveries(repo)
            .any(|notice| notice.url == url && notice.head == head)
            && let Some(pull) = self.pull_in(root, url)
            && let Some(state) = self.approval_notice(repo, pull)
        {
            self.start_resend_approval(Key::new(repo, pull), state, cx);
        }
    }

    pub(super) fn approval_notice(&self, repo: &Checkout, pull: &Pull) -> Option<State> {
        let key = Key::new(repo, pull);
        if self.pulls.resending.contains(&key) {
            return Some(State::Resending);
        }
        self.wakes
            .get(&repo.root)
            .filter(|receipts| receipts.approval_capped(&key.subject()))
            .map(|_| State::Capped)
    }

    pub(super) fn resend_approval(&mut self, root: &Path, pull: &Pull, cx: &mut Context<Self>) {
        let Some(repo) = self.pull_action_checkout(root, &pull.url) else {
            return;
        };
        if !self.decisions_visible()
            || !self.desk.decision.pulls()
            || !self.pulls.listings.get(root).is_some_and(|cache| {
                cache.rows.iter().flatten().any(|row| {
                    row.same_inputs(pull) && cache.decision(row) == super::decision::State::Approved
                })
            })
        {
            return;
        }
        let Some(state) = self.approval_notice(repo, pull) else {
            return;
        };
        let pending = Key::new(repo, pull);
        self.start_resend_approval(pending, state, cx);
    }

    fn start_resend_approval(&mut self, pending: Key, state: State, cx: &mut Context<Self>) {
        if !self.advance_resend(&pending, state, Event::Click) {
            return;
        }
        let root = pending.root.clone();
        let key = pending.clone();
        let url = pending.url.clone();
        let config = self.model.as_ref().map_or_default(|m| m.routing.clone());
        let path = self.pulls.path.clone();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    send(&key.root, &config, &key.subject(), path.as_deref())
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.advance_resend(&pending, State::Resending, Event::Settled);
                if let Some(receipts) = shell.wakes.get_mut(&root) {
                    receipts.reload_other(&root);
                }
                match result {
                    Ok(Resend::Sent(address)) => {
                        shell.pulls.resent.insert(pending, Receipt::Sent(address));
                        if let Some(log) = &shell.journal {
                            log.record(
                                "window",
                                Some(crate::model::name(&root)),
                                None,
                                docket_wire::Detail::NoticeSent {
                                    subject: format!("pull {url}"),
                                },
                            );
                        }
                    }
                    Ok(Resend::Stale) => shell.fetch_pulls(Trigger::Manual, cx),
                    Ok(Resend::Unavailable) => {}
                    Err(error) => shell.wake_failed(&root, url, error.reason()),
                }
                cx.notify();
            }));
        })
        .detach();
    }

    fn advance_resend(&mut self, key: &Key, state: State, event: Event) -> bool {
        let Ok(next) = step(state, event) else {
            return false;
        };
        match next.to {
            State::Capped => {
                self.pulls.resending.remove(key);
            }
            State::Resending => {
                self.pulls.resending.insert(key.clone());
            }
        }
        next.effects.contains(&Effect::Send)
    }

    pub(super) fn resent_approval(&self, repo: &Checkout, pull: &Pull) -> Option<&Receipt> {
        self.pulls.resent.get(&Key::new(repo, pull))
    }
}
