//! Compare immutable commits off the UI thread. A count never grants approval.
use super::{Cache, Context, Feed, Pull, Question, Shell, forge};
use gpui::AppContext as _;
use std::path::Path;

#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct Comparison {
    url: String,
    pub(super) from: String,
    to: String,
}

#[derive(Clone)]
pub(super) enum Saved {
    Receipt(String),
    History(Option<String>),
}

pub(super) enum Earlier {
    Legacy,
    Known(Comparison),
}

impl Cache {
    pub(super) fn stale(&self, p: &Pull, questions: &[Question]) -> Option<Earlier> {
        if p.carried_from.is_some() || self.scope(p) != super::decision::Scope::Allowed {
            return None;
        }
        let head = match self.approvals.get(&p.url) {
            Some(Saved::Receipt(head)) => Some(head),
            Some(Saved::History(head)) => head.as_ref(),
            None if self.watched => return None,
            None => questions
                .iter()
                .filter(|q| q.accepted_pull(&p.url))
                .filter_map(|q| q.history.last())
                .max_by_key(|e| e.at.parse().unwrap_or(jiff::Timestamp::MIN))?
                .head
                .as_ref(),
        };
        if head == Some(&p.head_ref_oid) {
            return None;
        }
        Some(head.map_or(Earlier::Legacy, |from| {
            Earlier::Known(Comparison {
                url: p.url.clone(),
                from: from.clone(),
                to: p.head_ref_oid.clone(),
            })
        }))
    }
}

impl Feed {
    pub(super) fn earlier_label(&self, earlier: &Earlier) -> String {
        let detail = match earlier {
            Earlier::Legacy => "previous commit unknown".into(),
            Earlier::Known(key) => match self.comparisons.get(key).copied().flatten() {
                Some(1) => "1 new commit".into(),
                Some(n) => format!("{n} new commits"),
                None => "changed since you approved".into(),
            },
        };
        format!("Approved at an earlier version · {detail}")
    }
}

impl Shell {
    pub(super) fn compare_approvals(&mut self, root: &Path, cx: &Context<Self>) {
        let Some(cache) = self.pulls.listings.get(root) else {
            return;
        };
        let questions = self.checkout_questions(root);
        let pending: Vec<_> = cache
            .rows
            .iter()
            .flatten()
            .filter_map(|p| {
                let Earlier::Known(key) = cache.stale(p, questions)? else {
                    return None;
                };
                (!self.pulls.comparisons.contains_key(&key)).then_some(key)
            })
            .collect();
        if pending.is_empty() {
            return;
        }
        for key in &pending {
            self.pulls.comparisons.insert(key.clone(), None);
        }
        let path = self.pulls.path.clone();
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            for key in pending {
                let dir = root.clone();
                let bin = path.clone();
                let (key, count) = cx
                    .background_spawn(async move {
                        let count =
                            forge::ahead(&dir, bin.as_deref(), &key.url, &key.from, &key.to);
                        (key, count)
                    })
                    .await;
                if this
                    .update(cx, |shell, cx| {
                        if let Some(count) = count {
                            shell.pulls.comparisons.insert(key, Some(count));
                            cx.notify();
                        } else {
                            shell.pulls.comparisons.remove(&key);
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
}
