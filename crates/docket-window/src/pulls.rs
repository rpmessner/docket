mod forge;
use forge::Pull;
pub(crate) use forge::checkout;
mod images;
mod refresh;
use refresh::{Cache, Trigger};
#[cfg(test)]
pub(super) mod tests;
mod view;

use crate::{Model, Shell};
use docket_core::forge::Remote;
use docket_core::{
    Repository,
    question::{Question, Questions, delivery},
};
use gpui::prelude::*;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{Path, PathBuf},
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

#[derive(Default)]
struct Sources {
    ordered: [Vec<String>; 4],
    added: std::collections::BTreeSet<String>,
}

#[derive(Clone)]
enum Receipt {
    Saving,
    Unsaved(String),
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
    receipts: BTreeMap<String, Receipt>,
    merged: std::collections::BTreeSet<String>,
    pub(super) path: Option<OsString>,
}
impl Feed {
    pub(super) fn failure(&self, url: &str) -> Option<String> {
        let Receipt::Unsaved(reason) = self.receipts.get(url)? else {
            return None;
        };
        Some(format!("Approval not saved. {reason}. Try again."))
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
    pub(super) fn checked(&self, root: &Path) -> bool {
        self.listings
            .get(root)
            .is_some_and(|cache| cache.rows.is_some() && cache.error.is_none())
    }
    pub(super) fn branch_pull(&self, root: &Path, id: &str) -> Option<u64> {
        let rows = self.listings.get(root)?.rows.as_ref()?;
        rows.iter()
            .find(|p| {
                p.sources
                    .ordered
                    .first()
                    .is_some_and(|ids| ids.iter().any(|s| s == id))
            })
            .map(|p| p.number)
    }
    pub(super) fn settled(&self, root: &Path) -> bool {
        self.listings.get(root).is_some_and(|cache| {
            cache.remote.repo().is_none() || cache.rows.is_some() || cache.error.is_some()
        })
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
    pub(super) fn pull_title(&self, url: &str) -> Option<&str> {
        self.pull(url).map(|p| p.title.as_str())
    }
    pub(super) fn selectable_pull(&self, url: &str) -> bool {
        self.decisions_visible() && self.desk.decision.pulls() && self.pull(url).is_some()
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
            let remote = model.remotes.get(&repo.root).unwrap_or(&Remote::Missing);
            cache.retarget(remote);
            if cache.remote.repo().is_some() && cache.request(trigger, now) {
                Self::read_pulls(repo.root.clone(), cache, self.pulls.path.clone(), cx);
                cx.notify();
            }
        }
    }
    fn read_pulls(root: PathBuf, cache: &Cache, path: Option<OsString>, cx: &Context<Self>) {
        let Some(repo) = cache.remote.repo().cloned() else {
            return;
        };
        let previous: Vec<_> = cache
            .rows
            .iter()
            .flatten()
            .map(|p| (p.url.clone(), p.number))
            .collect();
        cx.spawn(async move |this, cx| {
            let dir = root.clone();
            let (repo, result, outcomes) = cx
                .background_spawn(async move {
                    let result =
                        forge::fetch(&repo, &dir, path.as_deref(), Duration::from_secs(12));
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
                    (repo, result, outcomes)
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
                let Some(cache) = shell.pulls.listings.get_mut(&root) else {
                    return;
                };
                if cache.remote.repo() != Some(&repo) {
                    if cache.discard(cx.background_executor().now()) {
                        Self::read_pulls(root, cache, shell.pulls.path.clone(), cx);
                    }
                    cx.notify();
                    return;
                }
                for (repo, url, n, state) in outcomes {
                    let notice = match state {
                        Ok(forge::Outcome::Open) => continue,
                        Ok(forge::Outcome::Merged) => {
                            // The approval paste and the forced listing race. The second
                            // completion sends; a repeated disappearance never does.
                            if shell.pulls.receipts.contains_key(&url)
                                && shell.pulls.merged.insert(url.clone())
                                && let Some(Receipt::Sent(target)) = shell.pulls.receipts.get(&url)
                            {
                                shell.tell_merged(&root, target, repo, n, cx);
                            }
                            continue;
                        }
                        Ok(forge::Outcome::Closed) => delivery::Wake::Closed(repo, n),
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
                    shell.wake_ready(cx);
                    shell.check_alerts(cx);
                    cx.notify();
                }
            }));
        })
        .detach();
    }
    fn tell_merged(
        &self,
        root: &Path,
        target: &str,
        repo: String,
        number: u64,
        cx: &Context<Self>,
    ) {
        let address = self.model.as_ref().and_then(|m| m.coordinator(root));
        if address == Some(target) {
            Self::wake(root, address, delivery::Wake::Merged(repo, number), cx);
        }
    }

    fn approve(&mut self, root: &Path, p: &Pull, card: Option<Question>, cx: &mut Context<Self>) {
        if !self.decisions_visible()
            || !self.desk.decision.pulls()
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
        cx.notify();
        let root = root.to_owned();
        let url = p.url.clone();
        let number = p.number;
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
                    let store = Questions::open(&dir)?;
                    match card {
                        Some(q) => store.accept_pull(&q, &evidence),
                        None => store.approve_pull(evidence),
                    }
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                cx.notify();
                match saved {
                    Ok(question) => shell.published(&root, url, number, question, coordinator, cx),
                    Err(error) => {
                        shell
                            .pulls
                            .receipts
                            .insert(url, Receipt::Unsaved(crate::model::cause(&error)));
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
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let target = address.clone();
            let result = cx
                .background_spawn(async move { delivery::coordinator(address, &id) })
                .await;
            drop(this.update(cx, |shell, cx| {
                if result.is_ok()
                    && shell.pulls.merged.contains(&url)
                    && let Some(repo) = forge::repository_name(&url)
                {
                    shell.tell_merged(&root, &target, repo.to_owned(), number, cx);
                }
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
