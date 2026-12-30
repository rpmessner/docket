mod approval;
mod checklist;
mod decision;
mod design;
mod send_back;
use send_back::Notice;
mod forge;
use forge::Pull;
pub(crate) use forge::checkout;
pub(super) mod images;
pub(crate) use images::load as load_image;
mod notice;
mod order;
mod refresh;
mod throttle;
use refresh::Cache;
pub(super) use refresh::Trigger;
#[cfg(test)]
pub(super) mod tests;
mod view;

use crate::{Model, Shell, wake::PullSubject};
use docket_core::{
    Repository,
    question::{Question, delivery},
};
use docket_core::{
    coordinator::{Config, Route},
    forge::Remote,
    owner_ops::{
        pull::ApprovalError,
        pull_notice::{ApprovalNotice, ApprovalTarget},
    },
    pull::{recorded::Recorded, rules::Rules},
};
use gpui::prelude::*;
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

impl Pull {
    fn ticket_hint(&self, repo: &Repository) -> Option<&str> {
        for source in &self.sources.ordered {
            let mut matches = source.iter().filter(|id| {
                repo.open_ticket(id).is_some()
                    || (self.sources.added.contains(*id)
                        && id.split_once('-').map(|(prefix, _)| prefix) == repo.prefix())
            });
            if let Some(first) = matches.next() {
                return matches.all(|id| id == first).then_some(first.as_str());
            }
        }
        None
    }
}

struct Contact {
    route: NoticeRoute,
    name: String,
    subject: PullSubject,
}

enum NoticeRoute {
    Approval(ApprovalTarget),
    Fix(Route),
}

enum ContactChoice {
    Ready(Contact),
    Missing,
    Conflict(Vec<String>),
}

impl Contact {
    fn resolve(
        config: &Config,
        root: &Path,
        ticket: Option<String>,
        notice: &Notice,
    ) -> ContactChoice {
        if let Notice::Approval(approval) = notice {
            let Some(target) = approval.resolve(config, root, ticket.as_deref()) else {
                return ContactChoice::Missing;
            };
            let Some(name) = target.address().map(str::to_owned) else {
                return ContactChoice::Missing;
            };
            let subject = PullSubject {
                ticket,
                legacy_merge: target.legacy_merge(),
            };
            return ContactChoice::Ready(Self {
                route: NoticeRoute::Approval(target),
                name,
                subject,
            });
        }
        if let Notice::Fix { record, branch, .. } = notice
            && !matches!(
                docket_core::foreman::owns_pull(root, &record.pull, Some(branch)),
                Ok(false)
            )
        {
            return ContactChoice::Missing;
        }
        let (route, name) = config.resolve_send_back(root, ticket.as_deref(), notice.watched());
        match route {
            Route::Ambiguous { addresses, .. } => ContactChoice::Conflict(addresses),
            Route::Parked
            | Route::NotConfigured
            | Route::Label { .. }
            | Route::Repo { .. }
            | Route::Covered { .. }
            | Route::Conflict { .. }
            | Route::Unreachable { .. } => name.map_or(ContactChoice::Missing, |name| {
                ContactChoice::Ready(Self {
                    route: NoticeRoute::Fix(route),
                    name,
                    subject: PullSubject::new(ticket),
                })
            }),
        }
    }
}

#[derive(Default)]
struct Sources {
    ordered: [Vec<String>; 4],
    added: std::collections::BTreeSet<String>,
}

struct RowDetails {
    approvals: BTreeMap<String, approval::Saved>,
    recorded: Option<Recorded>,
    rules: Rules,
}

struct FixOutcome {
    request: send_back::SavedFix,
    saved: bool,
    conflict: Option<Vec<String>>,
    deferred: bool,
}

struct PullNoticeOutcome {
    receipt: Receipt,
    fix: Option<FixOutcome>,
    key: Option<(String, String)>,
    copy_failure: Option<String>,
    // Journaled for every failed attempt, with the reason it did not reach the coordinator.
    failure: Option<String>,
    // A failed approval stays queued; the window retries it on the next refresh.
    retry: bool,
}

#[derive(Clone)]
enum Receipt {
    Saving,
    Unsaved(String),
    // The full error is long; `docket branch` and `docket pull show` print it.
    WorkBranchUnknown,
    Local,
    Telling(String),
    Sent(String),
    Failed(String),
}

#[derive(Default, Clone)]
pub(super) struct Feed {
    listings: BTreeMap<PathBuf, Cache>,
    unavailable: BTreeMap<PathBuf, Cache>,
    // Parked repos are never read in the background, so they count as settled.
    parked: std::collections::BTreeSet<PathBuf>,
    limit: Arc<throttle::RateLimit>,
    order: order::Order,
    comparisons: BTreeMap<approval::Comparison, Option<u64>>,
    description: images::Description,
    picture_browser: Option<images::browser::Browser>,
    disclosures: BTreeMap<String, checklist::State>,
    requested: Option<Trigger>,
    receipts: BTreeMap<String, Receipt>,
    approved_notices: BTreeMap<(String, String), Receipt>,
    resending: std::collections::BTreeSet<notice::Key>,
    resent: BTreeMap<notice::Key, Receipt>,
    subjects: BTreeMap<String, PullSubject>,
    sending: BTreeMap<(String, String), Receipt>,
    fix_errors: BTreeMap<(String, String), String>,
    fixes: BTreeMap<(String, String), send_back::SavedFix>,
    recording: std::collections::BTreeSet<String>,
    record_errors: BTreeMap<String, String>,
    // Preserve the matching holder if the merge check beats the approval paste.
    merged: BTreeMap<String, Option<String>>,
    // Reserve before dispatch; only a confirmed paste earns the card's receipt.
    advisory: BTreeMap<(String, String, String), bool>,
    pub(super) path: Option<OsString>,
}
pub(super) struct PullOutage {
    pub(super) age: Option<i64>,
}

impl Feed {
    pub(super) fn finished(&mut self, url: &str) {
        for cache in self
            .listings
            .values_mut()
            .chain(self.unavailable.values_mut())
        {
            cache.retire(url);
        }
    }
    pub(super) fn current_advisory(&self, root: &Path, url: &str, head: &str, check: &str) -> bool {
        self.listings
            .get(root)
            .and_then(|c| c.rows.as_ref())
            .is_some_and(|rows| {
                rows.iter().any(|p| {
                    p.url == url && {
                        p.head_ref_oid == head
                            && p.issues()
                                .any(|c| c.advisory && c.failure().is_some() && c.label() == check)
                    }
                })
            })
    }
    pub(super) fn advisory_sent(&mut self, key: (String, String, String)) {
        self.advisory.insert(key, true);
    }
    pub(super) fn failure(&self, url: &str) -> Option<String> {
        match self.receipts.get(url)? {
            Receipt::Unsaved(reason) => Some(format!("Approval not saved. {reason}. Try again.")),
            Receipt::WorkBranchUnknown => Some("Work branch unknown: run docket branch.".into()),
            Receipt::Saving
            | Receipt::Local
            | Receipt::Telling(_)
            | Receipt::Sent(_)
            | Receipt::Failed(_) => None,
        }
    }
    pub(super) fn snapshot(&self) -> Self {
        Self {
            requested: None,
            order: order::Order::default(),
            ..self.clone()
        }
    }
    pub(super) fn configure(&mut self, model: &Model) {
        let configured: BTreeMap<_, _> = model
            .repos
            .iter()
            .map(|repo| (&repo.root, repo.lists_pulls()))
            .collect();
        self.parked.clone_from(&model.parked);
        self.unavailable
            .retain(|root, _| configured.contains_key(root));
        for (root, cache) in self
            .unavailable
            .extract_if(.., |root, _| configured.get(root) == Some(&true))
        {
            self.listings.insert(root, cache);
        }
        // A transient store read failure is not a reason to re-poll the forge.
        // Hide settled listings until recovery; retarget still invalidates a changed upstream.
        let hidden = self.listings.extract_if(.., |root, cache| {
            if configured.get(root) == Some(&true) {
                return false;
            }
            // Keep the single-flight guard while a read is in progress.
            if cache.busy() {
                cache.rows = None;
                return false;
            }
            true
        });
        for (root, cache) in hidden {
            if configured.contains_key(&root) {
                self.unavailable.insert(root, cache);
            }
        }
    }
    pub(super) fn navigate(&mut self, event: crate::Event) {
        if event == crate::Event::ShowPulls {
            self.requested = Some(Trigger::Enter);
        } else if event == crate::Event::Switch {
            self.requested = Some(Trigger::Switch);
        }
    }
    pub(super) fn head_branch(&self, root: &Path, url: &str, head: &str) -> Option<&str> {
        self.listings
            .get(root)?
            .rows
            .as_ref()?
            .iter()
            .find(|row| row.url == url && row.head_ref_oid == head)
            .map(|row| row.head_ref_name.as_str())
    }

    pub(super) fn checked(&self, root: &Path) -> bool {
        self.listings
            .get(root)
            .is_some_and(|cache| cache.rows.is_some() && cache.error.is_none())
    }
    /// The listing was tried and failed: open pulls are unknown, not absent.
    pub(super) fn read_failed(&self, root: &Path) -> bool {
        self.listings
            .get(root)
            .is_some_and(|cache| cache.error.is_some())
    }
    pub(super) fn collision_roster(
        &self,
        root: &Path,
    ) -> Option<docket_core::slots::collision::PullRoster> {
        self.listings.get(root)?.collision_roster.clone()
    }

    pub(super) fn ticket_reviews(&self, root: &Path) -> BTreeMap<String, u64> {
        let mut reviews = BTreeMap::new();
        if self.checked(root)
            && let Some(rows) = self.listings.get(root).and_then(|c| c.rows.as_ref())
        {
            for pull in rows {
                if pull.is_sent_back_at_head() {
                    continue;
                }
                // Branch, title and changed ticket files; the body (slot 2) never reviews.
                let [branch, title, _body, files] = &pull.sources.ordered;
                for id in branch.iter().chain(title).chain(files) {
                    reviews.entry(id.clone()).or_insert(pull.number);
                }
            }
        }
        reviews
    }
    pub(super) fn ticket_status_pull<'a>(
        &'a self,
        repo: &Repository,
        id: &str,
        url: Option<&str>,
    ) -> (
        docket_core::board_evidence::Pull<'a>,
        Option<jiff::Timestamp>,
    ) {
        use docket_core::board_evidence::{MergeClock, Pull as Evidence};
        use forge::merge_info::TicketDecision;
        let Some(cache) = self.listings.get(&repo.root) else {
            return (Evidence::None, None);
        };
        let Some(rows) = cache.rows.as_deref() else {
            return (Evidence::None, None);
        };
        let Some(row) = url
            .and_then(|url| rows.iter().find(|row| row.url == url))
            .or_else(|| {
                rows.iter().find(|row| {
                    let [branch, title, _, files] = &row.sources.ordered;
                    branch
                        .iter()
                        .chain(title)
                        .chain(files)
                        .any(|ticket| ticket == id)
                })
            })
        else {
            return (Evidence::None, None);
        };
        let evidence = match row.current_merge_info().map(|info| &info.status) {
            Some(TicketDecision::Waiting) => Evidence::Waiting { url: &row.url },
            Some(TicketDecision::Blocked(ticket)) => Evidence::Blocked { ticket },
            Some(TicketDecision::Approved(at)) => Evidence::Ready {
                clock: MergeClock::Owner(*at),
                conflict: row.readiness()
                    == docket_core::owner_ops::pull_listing::Readiness::Conflicts,
            },
            Some(TicketDecision::Exempt) => Evidence::Ready {
                clock: MergeClock::Exempt(row.created_at.parse().into_iter().next()),
                conflict: row.readiness()
                    == docket_core::owner_ops::pull_listing::Readiness::Conflicts,
            },
            None | Some(TicketDecision::Other) => Evidence::None,
        };
        let as_of = cache.error.as_ref().and_then(|_| {
            let age = jiff::SignedDuration::try_from(cache.last_read()?.elapsed())
                .into_iter()
                .next()?;
            jiff::Timestamp::now().checked_sub(age).into_iter().next()
        });
        (evidence, as_of)
    }
    pub(super) fn branch_pull(&self, root: &Path, id: &str) -> Option<u64> {
        let rows = self.listings.get(root)?.rows.as_ref()?;
        rows.iter()
            .find(|p| {
                !p.is_sent_back_at_head()
                    && p.sources
                        .ordered
                        .first()
                        .is_some_and(|ids| ids.iter().any(|s| s == id))
            })
            .map(|p| p.number)
    }
    pub(super) fn has_open_head(&self, root: &Path, url: &str, head: &str) -> bool {
        self.listings
            .get(root)
            .and_then(|c| c.rows.as_ref())
            .is_some_and(|rows| rows.iter().any(|p| p.url == url && p.head_ref_oid == head))
    }
    pub(super) fn settled(&self, root: &Path) -> bool {
        self.parked.contains(root)
            || self.listings.get(root).is_some_and(|cache| {
                cache.remote.repo().is_none() || cache.rows.is_some() || cache.error.is_some()
            })
    }
    pub(super) fn waiting<'a>(
        &'a self,
        root: &Path,
        questions: &'a [Question],
    ) -> Option<impl Iterator<Item = (&'a str, u64, &'a str, String)>> {
        let cache = self.listings.get(root)?;
        let rows = cache.rows.as_ref()?;
        Some(rows.iter().filter(|p| cache.waiting(p)).map(|p| {
            // Notify once per invalidated approval, not on every subsequent push.
            let key = match cache.stale(p, questions) {
                Some(approval::Earlier::Known(old)) => format!("{}@{}", p.url, old.from),
                _ => p.url.clone(),
            };
            (p.url.as_str(), p.number, p.title.as_str(), key)
        }))
    }
    pub(super) fn home_pull_outage(&self, root: &Path) -> Option<PullOutage> {
        let cache = self.listings.get(root)?;
        cache.error.as_ref()?;
        let age = cache
            .last_read()
            .and_then(|last| i64::try_from(last.elapsed().as_secs()).into_iter().next());
        Some(PullOutage { age })
    }
    pub(crate) fn ledger_pull_error(&self, root: &Path) -> Option<&str> {
        self.listings.get(root)?.error.as_deref()
    }
    pub(crate) fn ledger_pulls<'a>(
        &'a self,
        root: &Path,
    ) -> impl Iterator<Item = (&'a str, &'a str, u64, &'a str)> {
        self.listings.get(root).into_iter().flat_map(|cache| {
            cache
                .rows
                .iter()
                .flatten()
                .filter(|pull| cache.waiting(pull))
                .map(|pull| {
                    (
                        pull.url.as_str(),
                        pull.title.as_str(),
                        pull.number,
                        pull.created_at.as_str(),
                    )
                })
        })
    }
    /// An approved pull request is open here and its merge is not yet seen:
    /// the wake check needs the next listing on time.
    fn merge_pending(&self, root: &Path) -> bool {
        self.listings
            .get(root)
            .and_then(|cache| cache.rows.as_ref())
            .is_some_and(|rows| {
                rows.iter().any(|p| {
                    self.receipts.contains_key(&p.url) && !self.merged.contains_key(&p.url)
                })
            })
    }
    pub(super) fn numbers(&self) -> BTreeMap<PathBuf, Vec<u64>> {
        self.listings
            .iter()
            .filter_map(|(root, cache)| {
                let rows = cache.rows.as_ref()?;
                Some((root.clone(), rows.iter().map(|p| p.number).collect()))
            })
            .collect()
    }
}
impl Shell {
    fn pull(&self, url: &str) -> Option<&Pull> {
        self.pull_in(self.decision_root()?, url)
    }
    fn pull_in(&self, root: &Path, url: &str) -> Option<&Pull> {
        self.pulls
            .listings
            .get(root)?
            .rows
            .as_ref()?
            .iter()
            .find(|p| p.url == url)
    }
    pub(super) fn ticket_merge_exceptions<'a>(
        &'a self,
        repo: &'a Repository,
        ticket: &'a str,
        rules: &'a [docket_core::rules::exception::Exception],
    ) -> impl Iterator<Item = (u64, docket_core::rules::exception::Exception)> + 'a {
        self.pulls
            .listings
            .get(&repo.root)
            .and_then(|cache| cache.rows.as_ref())
            .into_iter()
            .flatten()
            .filter_map(move |pull| {
                let related = docket_core::pull::recorded::branch_ticket_id(
                    &pull.head_ref_name,
                    repo.prefix()?,
                )?;
                let checked = pull.current_merge_info()?.ticket_rule.as_ref()?;
                (related == ticket && checked.snapshot == rules)
                    .then_some((pull.number, checked.exception))
            })
    }

    pub(super) fn refresh_ticket_merge(&mut self, root: &Path, cx: &mut Context<Self>) {
        if let Some(cache) = self.pulls.listings.get_mut(root)
            && cache.remote.repo().is_some()
            && cache.request(Trigger::Approved, cx.background_executor().now())
        {
            Self::read_pulls(root.to_owned(), cache, self.pulls.path.clone(), cx);
        }
    }

    pub(super) fn pull_title(&self, url: &str) -> Option<&str> {
        self.pull(url).map(|p| p.title.as_str())
    }
    pub(super) fn selectable_pull(&self, url: &str) -> bool {
        self.decisions_visible() && self.desk.decision.pulls() && self.pull(url).is_some()
    }
    pub(super) fn pull_count(&self, index: usize) -> Option<usize> {
        let repo = self.model.as_ref()?.repos.get(index)?;
        let questions = self.repo_questions(index);
        Some(self.pulls.waiting(&repo.root, questions)?.count())
    }
    pub(super) fn poll_pulls(cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this
                    .update(cx, |shell, cx| {
                        shell.fetch_pulls(Trigger::Tick, cx);
                        if shell.decisions_visible() && shell.desk.decision.pulls() {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }
    pub(super) fn refresh_pulls(&mut self, cx: &mut Context<Self>) {
        self.prepare_description(cx);
        if let Some(trigger) = self.pulls.requested.take() {
            self.fetch_pulls(trigger, cx);
        }
    }
    /// A project's merge type changed: re-evaluate the open pull requests it shows.
    pub(super) fn refresh_after_type_change(&mut self, cx: &mut Context<Self>) {
        self.fetch_pulls(Trigger::Manual, cx);
    }
    pub(super) fn start_pulls(&mut self, cx: &mut Context<Self>) {
        self.fetch_pulls(Trigger::Startup, cx);
    }
    pub(super) fn activate_pulls(&mut self, cx: &mut Context<Self>) {
        self.fetch_pulls(Trigger::Activate, cx);
    }
    fn combined_pull_queue(&self) -> bool {
        self.all_projects() && self.desk.decision == crate::State::Pulls && self.decisions_visible()
    }

    pub(super) fn fetch_pulls(&mut self, trigger: Trigger, cx: &mut Context<Self>) {
        self.fetch_pulls_in(trigger, None, cx);
    }

    pub(super) fn retry_home_pulls(&mut self, scope: &[PathBuf], cx: &mut Context<Self>) {
        self.fetch_pulls_in(Trigger::Manual, Some(scope), cx);
    }

    fn fetch_pulls_in(
        &mut self,
        trigger: Trigger,
        home_scope: Option<&[PathBuf]>,
        cx: &mut Context<Self>,
    ) {
        let Some(model) = &self.model else { return };
        let desk_all = self.all_projects() && self.desk_open_pulls();
        let all = self.combined_pull_queue() || desk_all;
        let now = cx.background_executor().now();
        for (index, repo) in model.repos.iter().enumerate() {
            let background = matches!(trigger, Trigger::Tick | Trigger::Startup);
            if background && model.parked.contains(&repo.root) {
                continue;
            }
            let trigger = if trigger == Trigger::Tick && !all && !self.pulls_wanted(index, repo) {
                Trigger::Idle
            } else {
                trigger
            };
            if !repo.lists_pulls()
                || (trigger == Trigger::Switch && index != self.repo)
                || (trigger == Trigger::Manual
                    && !home_scope.map_or_else(
                        || {
                            (!desk_all || !model.parked.contains(&repo.root))
                                && (all || self.decision_root() == Some(repo.root.as_path()))
                        },
                        |scope| scope.contains(&repo.root) && !model.parked.contains(&repo.root),
                    ))
            {
                continue;
            }
            let cache = self
                .pulls
                .listings
                .entry(repo.root.clone())
                .or_insert_with(|| Cache::with_limit(now, Arc::clone(&self.pulls.limit)));
            let remote = model.remotes.get(&repo.root).unwrap_or(&Remote::Missing);
            cache.retarget(remote, repo.watched(), model.links.get(&repo.root));
            if cache.remote.repo().is_some() && cache.request(trigger, now) {
                Self::read_pulls(repo.root.clone(), cache, self.pulls.path.clone(), cx);
                cx.notify();
            }
        }
    }
    /// Whether something needs this repo's pull listing at the regular period:
    /// the screen shows it, Go may pick a ticket up, a build is live, or a
    /// notice or merge is waiting on a read. Anything else reads slowly.
    fn pulls_wanted(&self, index: usize, repo: &crate::model::Checkout) -> bool {
        let root = repo.root.as_path();
        if (!self.all_projects() && index == self.repo)
            || (self.decisions_visible()
                && self.desk.decision.pulls()
                && self.decision_root() == Some(root))
            || self.pulls.merge_pending(root)
            || self
                .wakes
                .get(root)
                .is_some_and(crate::wake::Receipts::awaits_pulls)
        {
            return true;
        }
        repo.readable().is_some_and(|tickets| {
            !tickets
                .ready_go_with_live(None, None, self.live.as_ref())
                .is_empty()
                || self
                    .live
                    .iter()
                    .flatten()
                    .any(|id| tickets.get(id).is_some())
        })
    }
    fn read_row_details(
        root: &Path,
        watched: bool,
        repo: &docket_core::forge::Repo,
        rules: Rules,
        rows: &mut [Pull],
        path: Option<&OsStr>,
    ) -> Result<RowDetails, &'static str> {
        let mut approvals = BTreeMap::new();
        let route = match (!watched).then(Config::read) {
            Some(Ok(config)) if config.contains(root) => Some(config),
            _ => None,
        };
        let merge_info = forge::merge_info::Reader::new(path);
        for row in rows {
            if !repo.pull(row.number).eq_ignore_ascii_case(&row.url) {
                return Err("Pull request does not match this remote");
            }
            let store = docket_core::pull::receipt::Store::local(&row.metadata.url, root, watched)
                .map_err(|_error| "Cannot verify saved approval")?
                .with_rules(&rules);
            row.explanation = store.row_explanation(docket_core::pull::receipt::PullHead::new(
                &row.head_ref_oid,
                &row.head_ref_name,
                &row.base_ref_name,
            ));
            if let Some(head) = store
                .for_display(&row.head_ref_oid)
                .map_err(|_error| "Cannot verify saved approval")?
            {
                if head != row.head_ref_oid && !watched && !row.explanation.release_target {
                    row.carried_from = forge::carried_head(&store, row, path);
                }
                approvals.insert(row.url.clone(), approval::Saved::Receipt(head));
            } else if watched
                && let Some(record) =
                    docket_core::pull::Approval::for_display(&row.url, &row.head_ref_oid)
                        .map_err(|_error| "Cannot verify saved approval")?
            {
                approvals.insert(row.url.clone(), approval::Saved::History(record.head));
            }
            if !watched {
                let store = match &route {
                    Some(config) => store.with_repos(config.repos.clone()),
                    None => store,
                };
                row.merge_info = Some(merge_info.evaluate(&store, row));
            }
        }
        let recorded = Self::load_recorded(root, rules.work_branch().is_some())?;
        Ok(RowDetails {
            approvals,
            recorded,
            rules,
        })
    }
    fn merge_holder(
        pull: &Pull,
        repo: &Repository,
        holds: &BTreeMap<String, docket_core::pickup::Hold>,
        previous: Option<&String>,
    ) -> Option<String> {
        let mut linked = holds
            .iter()
            .filter(|(_, hold)| hold.waits_on.eq_ignore_ascii_case(&pull.url));
        // Close-out can remove both the hold and the open ticket before the
        // merge is visible. Never override a current link, even an ambiguous one.
        let Some((id, hold)) = linked.next() else {
            return previous.cloned();
        };
        (id == pull.ticket_hint(repo)? && linked.next().is_none()).then(|| hold.by.clone())
    }

    fn notice_tickets(
        dir: &Path,
        watched: bool,
        result: &forge::Listing,
        merged: bool,
    ) -> Option<Repository> {
        if !watched
            && (merged || result.as_ref().is_ok_and(|rows| !rows.is_empty()))
            && let Ok(repo) = Repository::load(dir)
        {
            Some(repo)
        } else {
            None
        }
    }

    fn listing_holders(rows: &[Pull], tickets: Option<&Repository>) -> BTreeMap<String, String> {
        let Some(repo) = tickets else {
            return BTreeMap::new();
        };
        let holds = repo.observed_holds(&[]);
        rows.iter()
            .filter_map(|pull| {
                let by = Self::merge_holder(pull, repo, &holds, None)?;
                Some((pull.url.clone(), by))
            })
            .collect()
    }

    fn pull_ticket(&self, root: &Path, pull: &Pull) -> Option<String> {
        let repo = self
            .model
            .as_ref()?
            .repos
            .iter()
            .find(|r| r.root == root)?
            .readable()?;
        pull.ticket_hint(repo).map(str::to_owned)
    }

    fn listed_ticket(&self, root: &Path, url: &str) -> Option<String> {
        let pull = self
            .pulls
            .listings
            .get(root)?
            .previous()
            .find(|row| row.url == url)?;
        self.pull_ticket(root, pull)
    }

    fn merged_notice(
        &self,
        root: &Path,
        url: &str,
        target: &str,
        holder: Option<&str>,
        cx: &Context<Self>,
    ) {
        let Some((slug, number)) = docket_core::forge::pull_identity(url) else {
            return;
        };
        let Some((_, repo)) = slug.split_once('/') else {
            return;
        };
        let wake = delivery::Wake::Merged(repo.to_owned(), number);
        if let Some(mut subject) = self.pulls.subjects.get(url).cloned() {
            subject.legacy_merge &= holder != Some(target);
            Self::wake_pull(root, Some(target), wake, subject, cx);
        }
    }

    fn confirmed_merge(
        &mut self,
        root: &Path,
        url: String,
        tickets: Option<&Repository>,
        cx: &Context<Self>,
    ) {
        // The approval paste and the forced listing race. The second
        // completion sends; a repeated disappearance never does.
        if !self.pulls.receipts.contains_key(&url) || self.pulls.merged.contains_key(&url) {
            return;
        }
        let holder = tickets.and_then(|repo| {
            let cache = self.pulls.listings.get(root)?;
            let pull = cache.previous().find(|p| p.url == url)?;
            Self::merge_holder(
                pull,
                repo,
                &repo.observed_holds(&[]),
                cache.holders.get(&url),
            )
        });
        if let Some(Receipt::Sent(target)) = self.pulls.receipts.get(&url) {
            self.merged_notice(root, &url, target, holder.as_deref(), cx);
        }
        self.pulls.merged.insert(url, holder);
    }

    fn previous_pulls(cache: &Cache) -> Vec<(String, u64)> {
        cache
            .previous()
            .map(|p| (p.url.clone(), p.number))
            .collect()
    }
    fn load_recorded(dir: &Path, restricted: bool) -> Result<Option<Recorded>, &'static str> {
        if !restricted {
            return Ok(None);
        }
        Recorded::load(dir)
            .map(Some)
            .map_err(|_error| "Cannot read recorded pull requests")
    }
    fn apply_outcomes(
        &mut self,
        root: &Path,
        outcomes: Vec<(String, String, u64, Result<forge::Outcome, &'static str>)>,
        tickets: Option<&Repository>,
        cx: &Context<Self>,
    ) {
        for (repo, url, n, state) in outcomes {
            let notice = match state {
                Ok(forge::Outcome::Open) => continue,
                Ok(forge::Outcome::Merged) => {
                    self.confirmed_merge(root, url, tickets, cx);
                    continue;
                }
                Ok(forge::Outcome::Closed) => delivery::Wake::Closed(repo, n),
                Err(reason) => {
                    self.wake_failed(root, format!("#{n}"), reason.into());
                    continue;
                }
            };
            let address = self.model.as_ref().and_then(|m| m.pull_coordinator(root));
            let ticket = self.listed_ticket(root, &url);
            Self::wake_pull(root, address, notice, PullSubject::new(ticket), cx);
        }
    }
    fn read_pulls(root: PathBuf, cache: &Cache, path: Option<OsString>, cx: &Context<Self>) {
        let Some(repo) = cache.remote.repo().cloned() else {
            return;
        };
        let watched = cache.watched;
        // A link fixes the rules; otherwise resolve them fresh with each read.
        let is_linked = cache.rules.is_linked();
        let linked = is_linked.then(|| cache.rules.clone());
        let limit = Arc::clone(&cache.limit);
        let generation = Arc::clone(&cache.generation);
        let manual = cache.manual;
        let previous = Self::previous_pulls(cache);
        cx.spawn(async move |this, cx| {
            let dir = root.clone();
            let (result, outcomes, details, tickets) = cx
                .background_spawn(async move {
                    let mut details = None;
                    let timeout = Duration::from_secs(12);
                    let budget = Some((&*limit, manual));
                    let result = forge::list(&repo, &dir, path.as_deref(), timeout, budget)
                        .inspect(|rows| forge::record_observed_pins(&repo, &dir, rows))
                        .map(|rows| design::attach(rows, &dir, &repo, watched, is_linked))
                        .and_then(send_back::restore)
                        .and_then(|mut rows| {
                            let rules = linked.unwrap_or_else(|| Rules::resolve(&dir));
                            details = Some(Self::read_row_details(
                                &dir,
                                watched,
                                &repo,
                                rules,
                                &mut rows,
                                path.as_deref(),
                            )?);
                            Ok(rows)
                        });
                    let mut outcomes = Vec::new();
                    if let Ok(rows) = &result {
                        let open: std::collections::BTreeSet<_> =
                            rows.iter().map(|p| &p.url).collect();
                        for (url, n) in previous {
                            if crate::wake::left_listing(open.contains(&url)) {
                                let state = forge::outcome(&dir, path.as_deref(), &url);
                                if let Some(repo) = forge::repository_name(&url) {
                                    outcomes.push((repo.to_owned(), url, n, state));
                                }
                            }
                        }
                    }
                    let merged = outcomes
                        .iter()
                        .any(|(_, _, _, state)| matches!(state, Ok(forge::Outcome::Merged)));
                    let tickets = Self::notice_tickets(&dir, watched, &result, merged);
                    (result, outcomes, details, tickets)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if !shell
                    .model
                    .as_ref()
                    .is_some_and(|m| m.repos.iter().any(|r| r.root == root && r.lists_pulls()))
                {
                    shell.pulls.listings.remove(&root);
                    return;
                }
                let Some(cache) = shell.pulls.listings.get_mut(&root) else {
                    return;
                };
                if !Arc::ptr_eq(&cache.generation, &generation) {
                    if cache.discard(cx.background_executor().now()) {
                        Self::read_pulls(root, cache, shell.pulls.path.clone(), cx);
                    }
                    cx.notify();
                    return;
                }
                let result = result.map(|rows| send_back::reconcile(rows, &mut shell.pulls.fixes));
                if let Ok(rows) = &result {
                    shell.warn_advisory(&root, rows, cx);
                }
                shell.apply_outcomes(&root, outcomes, tickets.as_ref(), cx);
                if let Some(cache) = shell.pulls.listings.get_mut(&root) {
                    if let Ok(rows) = &result {
                        cache.holders = Self::listing_holders(rows, tickets.as_ref());
                    }
                    if cache.finish(result, cx.background_executor().now()) {
                        // An approval landed during this read. Keep it until the follow-up.
                        Self::read_pulls(root.clone(), cache, shell.pulls.path.clone(), cx);
                    } else if let Some(details) = details {
                        cache.approvals = details.approvals;
                        cache.rules = details.rules;
                        if let Some(recorded) = details.recorded {
                            cache.recorded = recorded;
                        }
                    }
                    shell.check_captures(&root, cx);
                    shell.compare_approvals(&root, cx);
                    shell.wake_ready(cx);
                    shell.check_alerts(cx);
                    cx.notify();
                }
            }));
        })
        .detach();
    }

    fn warn_advisory(&mut self, root: &Path, rows: &[Pull], cx: &Context<Self>) {
        if self.parked(root) {
            return;
        }
        let address = self.model.as_ref().and_then(|m| m.pull_coordinator(root));
        for p in rows {
            for check in p.issues().filter(|c| c.advisory && c.failure().is_some()) {
                let key = (
                    p.url.clone(),
                    p.head_ref_oid.clone(),
                    check.label().to_owned(),
                );
                if let std::collections::btree_map::Entry::Vacant(entry) =
                    self.pulls.advisory.entry(key.clone())
                {
                    entry.insert(false);
                    if self
                        .wakes
                        .get(root)
                        .is_some_and(|r| r.reserved_advisory(&key))
                    {
                        continue;
                    }
                    let (pull, head, check) = key;
                    Self::wake_pull(
                        root,
                        address,
                        delivery::Wake::Advisory { pull, head, check },
                        PullSubject::new(self.pull_ticket(root, p)),
                        cx,
                    );
                }
            }
        }
    }

    fn pull_target(&self, root: &Path, url: &str) -> bool {
        self.decision_checkout()
            .is_some_and(|repo| repo.root == root && repo.lists_pulls())
            && (!self.all_projects()
                || matches!(self.combined_row(), crate::scope::Row::Pull(_, selected) if selected == url))
    }
    fn pull_action_checkout(&self, root: &Path, url: &str) -> Option<&crate::model::Checkout> {
        if self.combined_pull_queue() {
            return self.model.as_ref()?.repos.iter().find(|repo| {
                repo.root == root && repo.lists_pulls() && self.pull_in(root, url).is_some()
            });
        }
        self.decision_checkout()
            .filter(|_| self.pull_target(root, url))
    }

    fn approve(&mut self, root: &Path, p: &Pull, cx: &mut Context<Self>) {
        let Some(repo) = self.pull_action_checkout(root, &p.url) else {
            return;
        };
        let watched = repo.watched();
        if !self.decisions_visible()
            || !self.desk.decision.pulls()
            || matches!(self.pulls.receipts.get(&p.url), Some(Receipt::Saving))
        {
            return;
        }
        let Some(state) = self.pulls.listings.get(root).and_then(|cache| {
            cache
                .rows
                .as_ref()?
                .iter()
                .filter(|row| row.same_inputs(p))
                .find_map(|row| {
                    let state = cache.decision(row);
                    p.approval(state).map(|_| state)
                })
        }) else {
            return;
        };
        cx.notify();
        let root = root.to_owned();
        let url = p.url.clone();
        let number = p.number;
        let pull = p.clone();
        let path = self.pulls.path.clone();
        let images = self.journal.as_ref().map(|j| j.0.join("pull-images"));
        self.pulls.receipts.insert(url.clone(), Receipt::Saving);
        cx.spawn(async move |this, cx| {
            let dir = root.clone();
            let saved = cx
                .background_spawn(async move {
                    let path = path.as_deref();
                    let pictures = design::ApprovalPictures {
                        dir: images.as_deref(),
                        path,
                    };
                    pull.approval(state)
                        .ok_or(ApprovalError::Unavailable)?
                        .publish(&dir, watched, path, &pictures)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                cx.notify();
                match saved {
                    Ok(approval) => shell.published(&root, number, approval, cx),
                    Err(error) => {
                        let (receipt, refresh) = match error {
                            ApprovalError::Unavailable => (
                                Receipt::Unsaved("Cannot verify saved approval".into()),
                                false,
                            ),
                            ApprovalError::WorkBranchUnknown => (Receipt::WorkBranchUnknown, false),
                            ApprovalError::Save { error, refresh } => {
                                (Receipt::Unsaved(crate::model::cause(&error)), refresh)
                            }
                        };
                        shell.pulls.receipts.insert(url, receipt);
                        if refresh {
                            shell.fetch_pulls(Trigger::Approved, cx);
                        }
                    }
                }
            }));
        })
        .detach();
    }

    fn record_pull(&mut self, root: &Path, p: &Pull, cx: &mut Context<Self>) {
        if !self.decisions_visible()
            || !self.desk.decision.pulls()
            || self.pulls.recording.contains(&p.url)
            || !self.pull_target(root, &p.url)
            || !self.pulls.listings.get(root).is_some_and(|cache| {
                cache.restricted()
                    && cache.rows.as_ref().is_some_and(|rows| {
                        rows.iter().any(|row| {
                            row.same_inputs(p) && cache.scope(row) == decision::Scope::Unrecorded
                        })
                    })
            })
        {
            return;
        }
        let root = root.to_owned();
        let url = p.url.clone();
        self.pulls.recording.insert(url.clone());
        self.pulls.record_errors.remove(&url);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let dir = root.clone();
            let target = url.clone();
            let saved = cx
                .background_spawn(async move {
                    docket_core::pull::recorded::record_pull(&dir, &target)
                        .map_err(|e| crate::model::cause(&e))?;
                    Recorded::load(&dir)
                        .map_err(|_error| String::from("Cannot read recorded pull requests"))
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.pulls.recording.remove(&url);
                match saved {
                    Ok(recorded) => {
                        shell.last_write = Some(Instant::now());
                        if let Some(cache) = shell.pulls.listings.get_mut(&root) {
                            cache.recorded = recorded;
                        }
                        shell.check_alerts(cx);
                    }
                    Err(error) => {
                        shell
                            .pulls
                            .record_errors
                            .insert(url, format!("Not recorded. {error}"));
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }

    // The user may have switched checkouts while git and the store were working.
    fn published(
        &mut self,
        root: &Path,
        number: u64,
        approval: ApprovalNotice,
        cx: &Context<Self>,
    ) {
        let url = approval.url().to_owned();
        self.last_write = Some(Instant::now());
        if let Some(log) = &self.journal {
            log.record(
                "window",
                Some(crate::model::name(root)),
                None,
                docket_wire::Detail::Approved { number },
            );
        }
        if let Some(cache) = self.pulls.listings.get_mut(root)
            && cache.request(Trigger::Approved, cx.background_executor().now())
        {
            Self::read_pulls(root.to_owned(), cache, self.pulls.path.clone(), cx);
        }
        if let Some(cache) = self.pulls.listings.get_mut(root)
            && cache.watched == approval.watched()
        {
            cache.approvals.insert(
                url.clone(),
                approval::Saved::Receipt(approval.head().to_owned()),
            );
        }
        // Deduplicate only the paste, never the owner's publication or cache refresh.
        let key = approval.key();
        if let Some(previous) = self.pulls.approved_notices.get(&key) {
            self.pulls.receipts.insert(url, previous.clone());
            return;
        }
        self.pulls.approved_notices.insert(key, Receipt::Saving);
        self.tell_pull(root, url, Notice::Approval(approval), cx);
    }

    fn deliver_approval_notice(
        approval: &ApprovalNotice,
        config: &Config,
        root: &Path,
        target: Option<Contact>,
    ) -> PullNoticeOutcome {
        let (route, name) = match target {
            Some(Contact {
                route: NoticeRoute::Approval(route),
                name,
                ..
            }) => (Some(route), Some(name)),
            None
            | Some(Contact {
                route: NoticeRoute::Fix(_),
                ..
            }) => (None, None),
        };
        let outcome = approval.deliver(config, root, route);
        let receipt = match (name, outcome.sent, outcome.failure.is_some()) {
            (Some(name), true, _) => Receipt::Sent(name),
            (Some(name), false, true) => Receipt::Failed(name),
            _ => Receipt::Local,
        };
        PullNoticeOutcome {
            receipt,
            fix: None,
            key: Some(approval.key()),
            copy_failure: outcome.copy_failure,
            failure: outcome.failure,
            retry: outcome.retry,
        }
    }

    fn deliver_pull_notice(
        config: &Config,
        defer_root: &Path,
        ticket: Option<String>,
        target: ContactChoice,
        notice: Notice,
    ) -> PullNoticeOutcome {
        match notice {
            Notice::Approval(approval) => {
                let target = match target {
                    ContactChoice::Ready(contact) => Some(contact),
                    ContactChoice::Missing | ContactChoice::Conflict(_) => None,
                };
                Self::deliver_approval_notice(&approval, config, defer_root, target)
            }
            Notice::Fix {
                record,
                attempt,
                watched,
                branch,
            } => {
                let mut defer_ticket = None;
                let mut failure = None;
                let mut conflict = None;
                let mut record = *record;
                let receipt = match docket_core::foreman::owns_pull(
                    defer_root,
                    &record.pull,
                    Some(&branch),
                ) {
                    // The saved send-back is Foreman's durable inbox, not a terminal paste.
                    Ok(true) => Receipt::Sent("Foreman".into()),
                    Err(error) => {
                        failure = Some(format!("Cannot check foreman's runs: {error}"));
                        Receipt::Local
                    }
                    Ok(false) => match target {
                        ContactChoice::Ready(Contact {
                            route: NoticeRoute::Fix(route),
                            name,
                            subject,
                        }) => match delivery::sent_back_result(&route, &record) {
                            Ok(()) => Receipt::Sent(name),
                            Err(err) => {
                                if !watched && matches!(err, delivery::DeliveryError::Refused(_)) {
                                    defer_ticket = Some(subject.ticket.or(ticket));
                                }
                                failure = Some(err.reason());
                                Receipt::Failed(name)
                            }
                        },
                        ContactChoice::Conflict(addresses) => {
                            conflict = Some(addresses);
                            Receipt::Local
                        }
                        ContactChoice::Missing
                        | ContactChoice::Ready(Contact {
                            route: NoticeRoute::Approval(_),
                            ..
                        }) => {
                            if !watched {
                                let snapshot = docket_core::herdr::snapshot();
                                if config.notices(defer_root, &snapshot).repo != Route::Parked {
                                    defer_ticket = Some(ticket);
                                }
                            }
                            Receipt::Local
                        }
                    },
                };
                record.delivery = match &receipt {
                    Receipt::Sent(target) => {
                        docket_core::pull::sent_back::Delivery::Sent(target.clone())
                    }
                    Receipt::Failed(target) => {
                        docket_core::pull::sent_back::Delivery::Failed(target.clone())
                    }
                    Receipt::Local => docket_core::pull::sent_back::Delivery::Local,
                    Receipt::Saving
                    | Receipt::Unsaved(_)
                    | Receipt::WorkBranchUnknown
                    | Receipt::Telling(_) => docket_core::pull::sent_back::Delivery::Unknown,
                };
                let saved = attempt.save(&record).is_ok();
                let deferred_fix = defer_ticket.is_some_and(|ticket| {
                    crate::wake::queue_sent_back(
                        defer_root,
                        record.pull.clone(),
                        record.head.clone(),
                        ticket,
                    )
                });
                PullNoticeOutcome {
                    receipt,
                    fix: Some(FixOutcome {
                        request: send_back::SavedFix::read(record),
                        saved,
                        conflict,
                        deferred: deferred_fix,
                    }),
                    key: None,
                    copy_failure: None,
                    failure,
                    retry: false,
                }
            }
        }
    }

    fn tell_pull(&mut self, root: &Path, url: String, notice: Notice, cx: &Context<Self>) {
        let ticket = self.listed_ticket(root, &url);
        let config = self.model.as_ref().map_or_default(|m| m.routing.clone());
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let checkout = root.clone();
            let resolve_config = config.clone();
            let resolve_ticket = ticket.clone();
            let (target, notice) = cx
                .background_spawn(async move {
                    (
                        Contact::resolve(&resolve_config, &checkout, resolve_ticket, &notice),
                        notice,
                    )
                })
                .await;
            if let ContactChoice::Ready(Contact { name, subject, .. }) = &target
                && this
                    .update(cx, |shell, cx| {
                        let telling = Receipt::Telling(name.clone());
                        match &notice {
                            Notice::Approval(..) => {
                                shell.pulls.subjects.insert(url.clone(), subject.clone());
                                shell.pulls.receipts.insert(url.clone(), telling);
                            }
                            Notice::Fix { record, .. } => {
                                let key = (url.clone(), record.head.clone());
                                shell.pulls.sending.insert(key, telling);
                            }
                        }
                        cx.notify();
                    })
                    .is_err()
            {
                return;
            }
            let defer_root = root.clone();
            let PullNoticeOutcome {
                receipt,
                fix,
                key,
                copy_failure,
                failure,
                retry,
            } = cx
                .background_spawn(async move {
                    Self::deliver_pull_notice(&config, &defer_root, ticket, target, notice)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if let Some(fix) = fix {
                    shell.complete_send_back(&root, fix, cx);
                    return;
                }
                if let Some(reason) = copy_failure {
                    shell.wake_failed(&root, url.clone(), reason);
                }
                if let Some(reason) = failure {
                    shell.wake_failed(&root, url.clone(), reason);
                }
                if retry {
                    shell.resume_sent_back(&root, cx);
                }
                if let Some(key) = key {
                    if matches!(receipt, Receipt::Sent(_))
                        && let Some(log) = &shell.journal
                    {
                        log.record(
                            "window",
                            Some(crate::model::name(&root)),
                            None,
                            docket_wire::Detail::NoticeSent {
                                subject: format!("pull {url}"),
                            },
                        );
                    }
                    shell.pulls.approved_notices.insert(key, receipt.clone());
                }
                if let Receipt::Sent(target) = &receipt
                    && let Some(holder) = shell.pulls.merged.get(&url)
                {
                    shell.merged_notice(&root, &url, target, holder.as_deref(), cx);
                }
                shell.pulls.receipts.insert(url, receipt);
                cx.notify();
            }));
        })
        .detach();
    }
}
