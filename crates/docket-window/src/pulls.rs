mod approval;
mod gh;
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
    collections::{BTreeMap, BTreeSet},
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

#[derive(Default, Clone)]
pub(super) struct Feed {
    listings: BTreeMap<PathBuf, gh::Listing>,
    loading: BTreeSet<PathBuf>,
    pub(super) requested: bool,
    choosing: Option<String>,
    receipts: BTreeMap<String, Result<&'static str, &'static str>>,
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
            requested: false,
            ..self.clone()
        }
    }
    pub(super) fn configure(&mut self, model: &Model) {
        self.listings
            .retain(|root, _| model.repos.iter().any(|r| r.root == *root));
        self.requested |= model
            .repos
            .iter()
            .any(|r| !self.listings.contains_key(&r.root) && !self.loading.contains(&r.root));
    }
    pub(super) fn numbers(&self) -> BTreeMap<PathBuf, Vec<u64>> {
        self.listings
            .iter()
            .filter_map(|(root, result)| {
                let Ok(rows) = result else {
                    return None;
                };
                Some((root.clone(), rows.iter().map(|p| p.number).collect()))
            })
            .collect()
    }
}
impl Shell {
    pub(super) fn pull_count(&self, index: usize) -> Option<usize> {
        let repo = self.model.as_ref()?.repos.get(index)?;
        let questions = self.repo_questions(index);
        let Ok(rows) = self.pulls.listings.get(&repo.root)? else {
            return None;
        };
        Some(
            rows.iter()
                .filter(|p| !questions.iter().any(|q| q.approves(&p.url)))
                .count(),
        )
    }
    pub(super) fn poll_pulls(cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(240))
                    .await;
                if this
                    .update(cx, |shell, cx| {
                        if shell.screen == State::Pulls {
                            shell.pulls.requested = true;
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
    pub(super) fn refresh_pulls(&mut self, cx: &Context<Self>) {
        if !std::mem::take(&mut self.pulls.requested) {
            return;
        }
        let Some(model) = &self.model else {
            return;
        };
        for repo in &model.repos {
            let root = repo.root.clone();
            if !self.pulls.loading.insert(root.clone()) {
                continue;
            }
            let path = self.pulls.path.clone();
            cx.spawn(async move |this, cx| {
                let dir = root.clone();
                let result = cx
                    .background_spawn(async move {
                        gh::fetch(&dir, path.as_deref(), Duration::from_secs(12))
                    })
                    .await;
                drop(this.update(cx, |shell, cx| {
                    shell.pulls.loading.remove(&root);
                    if shell
                        .model
                        .as_ref()
                        .is_some_and(|m| m.repos.iter().any(|r| r.root == root))
                    {
                        shell.pulls.listings.insert(root, result);
                        cx.notify();
                    }
                }));
            })
            .detach();
        }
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
            || !self.pulls.listings.get(root).is_some_and(|result| {
                result
                    .as_ref()
                    .is_ok_and(|rows| rows.iter().any(|row| row.url == p.url))
            })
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
            self.pulls.receipts.insert(
                p.url.clone(),
                Err("Not saved. Check the question and ticket, then refresh."),
            );
            return;
        };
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
            self.pulls
                .receipts
                .insert(p.url.clone(), Ok("Approved; no coordinator to tell"));
            return;
        };
        let url = p.url.clone();
        self.pulls
            .receipts
            .insert(url.clone(), Ok("Approved; notifying coordinator…"));
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { delivery::coordinator(address, &id) })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.pulls.receipts.insert(
                    url,
                    if result.is_ok() {
                        Ok("Approved; coordinator notified")
                    } else {
                        Ok("Approved; could not notify coordinator")
                    },
                );
                cx.notify();
            }));
        })
        .detach();
    }
}
