mod approval;
mod gh;
mod refresh;
use refresh::{Cache, Trigger};
#[cfg(test)]
pub(super) mod tests;
mod view;

use crate::{Model, Shell, State};
use docket_core::{
    Repository,
    question::{Action, Question, Questions, delivery},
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
    fn ticket(&self, repo: &Repository) -> Option<String> {
        [&self.head_ref_name, &self.title]
            .into_iter()
            .flat_map(|s| {
                s.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '.'))
            })
            .find_map(|word| {
                let (prefix, tail) = word.split_once('-')?;
                let code = tail.split('-').next()?.trim_end_matches('.');
                let id = format!("{prefix}-{code}");
                repo.get(&id).map(|_| id)
            })
    }
}

#[derive(Clone)]
enum Receipt {
    Unsaved,
    Local,
    Telling(String),
    Sent(String),
    Failed(String),
}

#[derive(Default, Clone)]
pub(super) struct Feed {
    listings: BTreeMap<PathBuf, Cache>,
    requested: Option<Trigger>,
    choosing: Option<String>,
    receipts: BTreeMap<String, Receipt>,
    pub(super) path: Option<OsString>,
}
impl Feed {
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
            if model.repos.iter().any(|r| r.root == *root) {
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
    pub(super) fn pull_count(&self, index: usize) -> Option<usize> {
        let repo = self.model.as_ref()?.repos.get(index)?;
        let questions = self.repo_questions(index);
        let rows = self.pulls.listings.get(&repo.root)?.rows.as_ref()?;
        Some(
            rows.iter()
                .filter(|p| !questions.iter().any(|q| q.approves(&p.url)))
                .count(),
        )
    }
    pub(super) fn poll_pulls(cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this
                    .update(cx, |shell, cx| {
                        shell.fetch_pulls(Trigger::Tick, cx);
                        if shell.screen == State::Pulls {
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
            if matches!(trigger, Trigger::Switch | Trigger::Approved) && index != self.repo {
                continue;
            }
            let cache = self
                .pulls
                .listings
                .entry(repo.root.clone())
                .or_insert_with(|| Cache::new(now));
            if cache.request(trigger, now) {
                Self::read_pulls(repo.root.clone(), self.pulls.path.clone(), cx);
                cx.notify();
            }
        }
    }
    fn read_pulls(root: PathBuf, path: Option<OsString>, cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            let dir = root.clone();
            let result = cx
                .background_spawn(async move {
                    gh::fetch(&dir, path.as_deref(), Duration::from_secs(12))
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if !shell
                    .model
                    .as_ref()
                    .is_some_and(|m| m.repos.iter().any(|r| r.root == root))
                {
                    shell.pulls.listings.remove(&root);
                    return;
                }
                if let Some(cache) = shell.pulls.listings.get_mut(&root) {
                    if cache.finish(result, cx.background_executor().now()) {
                        Self::read_pulls(root, shell.pulls.path.clone(), cx);
                    }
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
        card: Option<&Question>,
        epic: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        if self.screen != State::Pulls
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
        let Some(repo) = self.repo() else {
            return;
        };
        let ticket = epic.map(str::to_owned).or_else(|| p.ticket(repo));
        let event = if epic.is_some() {
            approval::Event::PickEpic
        } else if card.is_some() || ticket.is_some() {
            approval::Event::Matched
        } else {
            approval::Event::Unmatched
        };
        cx.notify();
        if !self.pulls.transition(&p.url, event) {
            return;
        }
        let result = if let Some(q) = card {
            Questions::open(root)
                .and_then(|store| store.respond(q, Action::Accept))
                .map(|c| c.question)
        } else if let Some(ticket) = ticket {
            Questions::open(root).and_then(|store| store.approve_pull(ticket, p.url.clone()))
        } else {
            return;
        };
        let Ok(question) = result else {
            self.pulls.receipts.insert(p.url.clone(), Receipt::Unsaved);
            return;
        };
        self.fetch_pulls(Trigger::Approved, cx);
        self.inbox.last_write = Some(Instant::now());
        self.record(docket_wire::Detail::Approved { number: p.number });
        let Some(model) = &mut self.model else {
            return;
        };
        let id = question.header.id.clone();
        let records = model.questions.entry(root.to_owned()).or_default();
        records.retain(|q| q.header.id != id);
        records.push(question);
        let Some(address) = model.coordinator.clone() else {
            self.pulls.receipts.insert(p.url.clone(), Receipt::Local);
            return;
        };
        let url = p.url.clone();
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
