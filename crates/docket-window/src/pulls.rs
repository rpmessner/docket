mod approval;
mod gh;
mod images;
mod refresh;
use refresh::{Cache, Trigger};
#[cfg(test)]
pub(super) mod tests;
mod view;

use crate::{Model, Shell};
use docket_core::{
    Repository, Ticket,
    question::{Question, Questions, delivery},
};
use gpui::prelude::*;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pull {
    number: u64,
    title: String,
    url: String,
    head_ref_name: String,
    #[serde(skip)]
    sources: std::sync::Arc<Sources>,
    #[serde(skip)]
    body: std::sync::Arc<str>,
    created_at: String,
    is_draft: bool,
    mergeable: String,
    status_check_rollup: Option<Vec<Check>>,
}
#[derive(Clone, Deserialize)]
struct Check {
    state: Option<String>,
    status: Option<String>,
    conclusion: Option<String>,
}
impl Pull {
    fn age(&self) -> Option<i32> {
        docket_core::ages::days_ago(
            &docket_core::status::today(),
            self.created_at.split_once('T')?.0,
        )
        .map(|d| d.max(0))
    }
    // Only rows without a blocker get a primary Approve button.
    fn status(&self) -> (&'static str, Option<&'static str>) {
        if self.mergeable == "CONFLICTING" {
            return ("Conflicts", Some("Resolve conflicts"));
        }
        let mut pending = false;
        for check in self.status_check_rollup.iter().flatten() {
            let result = if check.status.as_deref() == Some("COMPLETED") {
                check.conclusion.as_deref()
            } else {
                check.state.as_deref()
            };
            match result {
                Some("SUCCESS" | "NEUTRAL" | "SKIPPED") => (),
                Some(
                    "ERROR" | "FAILURE" | "TIMED_OUT" | "CANCELLED" | "ACTION_REQUIRED"
                    | "STARTUP_FAILURE" | "STALE",
                ) => return ("Failing", Some("Checks failed")),
                _ => pending = true,
            }
        }
        if pending {
            ("Pending", Some("Waiting for checks"))
        } else if self.is_draft {
            ("Draft", Some("Not ready for review"))
        } else if self.mergeable != "MERGEABLE" {
            ("Pending", Some("GitHub is checking"))
        } else {
            ("Mergeable", None)
        }
    }
    fn candidates<'a>(&'a self, repo: &'a Repository) -> Candidates<'a> {
        let mut result = Candidates::default();
        for source in &self.sources.ordered {
            let mut seen = std::collections::BTreeSet::new();
            for id in source.iter().filter(|id| seen.insert(*id)) {
                if let Some(ticket) = repo.open_ticket(id) {
                    result.open.push(Candidate { id, ticket });
                } else if let Some(ticket) = repo.get(id) {
                    if ticket.status == docket_core::Status::Closed {
                        result.closed.get_or_insert(ticket);
                    }
                } else if self.sources.added.contains(id)
                    && id.split_once('-').map(|(prefix, _)| prefix) == repo.prefix()
                {
                    // An unmerged ticket cannot own a local confirmation yet.
                    let ancestor = id
                        .rmatch_indices('.')
                        .find_map(|(index, _)| repo.open_ticket(id.get(..index)?));
                    if let Some(ticket) = ancestor {
                        result.open.push(Candidate { id, ticket });
                    } else {
                        result.no_parent.push(id);
                    }
                }
            }
            if !result.open.is_empty() || !result.no_parent.is_empty() {
                break;
            }
        }
        result
    }
}

#[derive(Default)]
struct Sources {
    ordered: [Vec<String>; 4],
    added: std::collections::BTreeSet<String>,
}

struct Candidate<'a> {
    id: &'a str,
    ticket: &'a Ticket,
}
impl Candidate<'_> {
    fn label(&self) -> String {
        if self.id == self.ticket.id {
            self.id.to_owned()
        } else {
            format!(
                "{} (new in this pull request; recorded on {})",
                self.id, self.ticket.id
            )
        }
    }
}

#[derive(Default)]
struct Candidates<'a> {
    open: Vec<Candidate<'a>>,
    no_parent: Vec<&'a str>,
    closed: Option<&'a Ticket>,
}

#[derive(Clone)]
enum Target {
    Confirmation(Box<Question>),
    Ticket(String),
    New,
}

impl Target {
    fn save(self, root: &Path, title: String, url: String) -> Result<Question, Receipt> {
        let failure = |error| Receipt::Unsaved(crate::model::cause(&error));
        let store = Questions::open(root).map_err(failure)?;
        match self {
            Self::Confirmation(q) => store.accept_pull(&q, &url).map_err(failure),
            Self::Ticket(id) => store.approve_pull(id, url).map_err(failure),
            Self::New => {
                let id = store.new_pull_ticket(title, &url).map_err(|error| {
                    Receipt::Unsaved(format!(
                        "Ticket not created. {}",
                        crate::model::cause(&error)
                    ))
                })?;
                store
                    .approve_pull(id.clone(), url)
                    .map_err(|error| Receipt::Created(id, crate::model::cause(&error)))
            }
        }
    }
}

#[derive(Clone)]
enum Receipt {
    Saving,
    Unsaved(String),
    Created(String, String),
    Local,
    Telling(String),
    Sent(String),
    Failed(String),
}

#[derive(Default, Clone)]
pub(super) struct Feed {
    listings: BTreeMap<PathBuf, Cache>,
    description: images::Description,
    requested: Option<Trigger>,
    choosing: Option<String>,
    receipts: BTreeMap<String, Receipt>,
    pub(super) path: Option<OsString>,
}
impl Feed {
    pub(super) fn failure(&self, url: &str) -> Option<String> {
        match self.receipts.get(url)? {
            Receipt::Unsaved(reason) => Some(format!("Approval not saved. {reason}. Try again.")),
            Receipt::Created(id, reason) => Some(format!(
                "Created {id}. Approval not saved. {reason}. Try again."
            )),
            Receipt::Saving
            | Receipt::Local
            | Receipt::Telling(_)
            | Receipt::Sent(_)
            | Receipt::Failed(_) => None,
        }
    }

    fn transition(&mut self, url: &str, event: approval::Event) -> bool {
        use approval::{Effect, State as Mode};
        let mode = if self.choosing.as_deref() == Some(url) {
            Mode::Choosing
        } else {
            Mode::Listing
        };
        let Ok(next) = approval::step(mode, event) else {
            return false;
        };
        for effect in next.effects {
            match effect {
                Effect::Dismiss => self.choosing = None,
                Effect::ShowChooser => self.choosing = Some(url.into()),
                Effect::Publish => return true,
            }
        }
        false
    }
    pub(super) fn cancel(&mut self) {
        self.transition("", approval::Event::Cancel);
    }
    pub(super) fn snapshot(&self) -> Self {
        Self {
            requested: None,
            ..self.clone()
        }
    }
    pub(super) fn configure(&mut self, model: &Model) {
        // Keep the single-flight guard if a checkout disappears and returns mid-read.
        self.listings.retain(|root, cache| {
            if model
                .repos
                .iter()
                .any(|r| r.root == *root && r.readable().is_some())
            {
                return true;
            }
            cache.rows = None;
            cache.busy()
        });
    }
    pub(super) fn navigate(&mut self, event: crate::Event) {
        if event == crate::Event::ShowPulls {
            self.requested = Some(Trigger::Enter);
        } else if event == crate::Event::Switch {
            self.requested = Some(Trigger::Switch);
        }
    }
    pub(super) fn settled(&self, root: &Path) -> bool {
        self.listings
            .get(root)
            .is_some_and(|cache| cache.rows.is_some() || cache.error.is_some())
    }
    pub(super) fn waiting<'a>(
        &'a self,
        root: &Path,
        questions: &'a [Question],
    ) -> Option<impl Iterator<Item = (&'a str, u64, &'a str)>> {
        let rows = self.listings.get(root)?.rows.as_ref()?;
        Some(
            rows.iter()
                .filter(|p| !questions.iter().any(|q| q.approves(&p.url)))
                .map(|p| (p.url.as_str(), p.number, p.title.as_str())),
        )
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
        self.pulls
            .listings
            .get(&self.repo()?.root)?
            .rows
            .as_ref()?
            .iter()
            .find(|p| p.url == url)
    }
    pub(super) fn has_pull(&self, url: &str) -> bool {
        self.pull(url).is_some()
    }
    pub(super) fn pull_count(&self, index: usize) -> Option<usize> {
        let repo = self.model.as_ref()?.repos.get(index)?.readable()?;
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
                        if shell.screen.pulls() {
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
    pub(super) fn start_pulls(&mut self, cx: &mut Context<Self>) {
        self.fetch_pulls(Trigger::Startup, cx);
    }
    pub(super) fn activate_pulls(&mut self, cx: &mut Context<Self>) {
        self.fetch_pulls(Trigger::Activate, cx);
    }
    fn fetch_pulls(&mut self, trigger: Trigger, cx: &mut Context<Self>) {
        let Some(model) = &self.model else { return };
        let now = cx.background_executor().now();
        for (index, repo) in model.repos.iter().enumerate() {
            if repo.readable().is_none() || (trigger == Trigger::Switch && index != self.repo) {
                continue;
            }
            let cache = self
                .pulls
                .listings
                .entry(repo.root.clone())
                .or_insert_with(|| Cache::new(now));
            if cache.request(trigger, now) {
                Self::read_pulls(repo.root.clone(), cache, self.pulls.path.clone(), cx);
                cx.notify();
            }
        }
    }
    fn read_pulls(root: PathBuf, cache: &Cache, path: Option<OsString>, cx: &Context<Self>) {
        let previous: Vec<_> = cache
            .rows
            .iter()
            .flatten()
            .map(|p| (p.url.clone(), p.number))
            .collect();
        cx.spawn(async move |this, cx| {
            let dir = root.clone();
            let (result, outcomes) = cx
                .background_spawn(async move {
                    let result = gh::fetch(&dir, path.as_deref(), Duration::from_secs(12));
                    let mut outcomes = Vec::new();
                    if let Ok(rows) = &result {
                        let open: std::collections::BTreeSet<_> =
                            rows.iter().map(|p| &p.url).collect();
                        for (url, n) in previous {
                            if crate::wake::left_listing(open.contains(&url)) {
                                let state = gh::outcome(&dir, path.as_deref(), &url);
                                // gh::identity validated owner/repo/pull/number on the original read.
                                if let Some(repo) = url.rsplit('/').nth(2) {
                                    outcomes.push((repo.to_owned(), n, state));
                                }
                            }
                        }
                    }
                    (result, outcomes)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if !shell.model.as_ref().is_some_and(|m| {
                    m.repos
                        .iter()
                        .any(|r| r.root == root && r.readable().is_some())
                }) {
                    shell.pulls.listings.remove(&root);
                    return;
                }
                for (repo, n, state) in outcomes {
                    let notice = match state {
                        Ok(gh::Outcome::Open) => continue,
                        Ok(gh::Outcome::Merged) => delivery::Wake::Merged(repo, n),
                        Ok(gh::Outcome::Closed) => delivery::Wake::Closed(repo, n),
                        Err(reason) => {
                            shell.wake_failed(&root, format!("#{n}"), reason.into());
                            continue;
                        }
                    };
                    let address = shell.model.as_ref().and_then(|m| m.coordinator(&root));
                    Self::wake(&root, address, notice, cx);
                }
                if let Some(cache) = shell.pulls.listings.get_mut(&root) {
                    if cache.finish(result, cx.background_executor().now()) {
                        Self::read_pulls(root, cache, shell.pulls.path.clone(), cx);
                    }
                    shell.check_alerts(cx);
                    cx.notify();
                }
            }));
        })
        .detach();
    }
    fn approve(
        &mut self,
        root: &Path,
        p: &Pull,
        target: Option<Target>,
        event: approval::Event,
        cx: &mut Context<Self>,
    ) {
        if !self.screen.pulls()
            || matches!(self.pulls.receipts.get(&p.url), Some(Receipt::Saving))
            || self.repo().is_none_or(|r| r.root != root)
            || !self
                .pulls
                .listings
                .get(root)
                .and_then(|cache| cache.rows.as_ref())
                .is_some_and(|rows| rows.iter().any(|row| row.url == p.url))
        {
            return;
        }
        let previous = self.pulls.receipts.get(&p.url).cloned();
        cx.notify();
        if !self.pulls.transition(&p.url, event) {
            return;
        }
        let root = root.to_owned();
        let url = p.url.clone();
        let number = p.number;
        let Some(target) = target else { return };
        let title = p.title.clone();
        let coordinator = self
            .model
            .as_ref()
            .and_then(|m| m.coordinator(&root))
            .map(str::to_owned);
        self.pulls.receipts.insert(url.clone(), Receipt::Saving);
        cx.spawn(async move |this, cx| {
            let dir = root.clone();
            let evidence = url.clone();
            let saved = cx
                .background_spawn(async move {
                    target
                        .save(&dir, title, evidence)
                        .map_err(|error| match (previous, error) {
                            (Some(Receipt::Created(id, _)), Receipt::Unsaved(reason)) => {
                                Receipt::Created(id, reason)
                            }
                            (_, error) => error,
                        })
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                cx.notify();
                match saved {
                    Ok(question) => shell.published(&root, url, number, question, coordinator, cx),
                    Err(error) => {
                        shell.pulls.receipts.insert(url, error);
                    }
                }
            }));
        })
        .detach();
    }

    // The user may have switched checkouts while git and the store were working.
    fn published(
        &mut self,
        root: &Path,
        url: String,
        number: u64,
        question: Question,
        coordinator: Option<String>,
        cx: &Context<Self>,
    ) {
        self.inbox.last_write = Some(Instant::now());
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
        let id = question.header.id.clone();
        if let Some(model) = &mut self.model {
            let records = model.questions.entry(root.to_owned()).or_default();
            records.retain(|q| q.header.id != id);
            records.push(question);
        }
        let Some(address) = coordinator else {
            self.pulls.receipts.insert(url, Receipt::Local);
            return;
        };
        self.pulls
            .receipts
            .insert(url.clone(), Receipt::Telling(address.clone()));
        cx.spawn(async move |this, cx| {
            let target = address.clone();
            let result = cx
                .background_spawn(async move { delivery::coordinator(address, &id) })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.pulls.receipts.insert(
                    url,
                    if result.is_ok() {
                        Receipt::Sent(target)
                    } else {
                        Receipt::Failed(target)
                    },
                );
                cx.notify();
            }));
        })
        .detach();
    }
}
