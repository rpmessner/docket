//! Keep a window-local receipt per ready ID and destination. Never persist a route.
use crate::{Shell, model};
use docket_core::question::delivery::Wake;
use gpui::{AppContext, Context};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(super) type Ledger = BTreeMap<PathBuf, Receipts>;
#[derive(Clone, Default)]
pub(super) struct Receipts {
    address: Option<String>,
    ids: BTreeMap<String, Receipt>,
}
mod receipt;
use receipt::State as Receipt;

docket_fsm::machine! {
    states { Absent, Seen }
    events { Present, Missing }
    effects { Enter, Leave }
    refusals {}
    transitions {
        Absent + Present => Seen / [Enter];
        Seen + Present => Seen;
        Seen + Missing => Absent / [Leave];
        Absent + Missing => Absent;
    }
    refuse {}
}

fn change(before: bool, after: bool) -> Option<Effect> {
    let state = if before { State::Seen } else { State::Absent };
    let event = if after {
        Event::Present
    } else {
        Event::Missing
    };
    let Ok(next) = step(state, event);
    next.effects.first().copied()
}

pub(super) fn left_listing(still_listed: bool) -> bool {
    change(true, still_listed) == Some(Effect::Leave)
}

impl Shell {
    pub(super) fn coordinator_warning(&self, root: &Path) -> Option<String> {
        let model = self.model.as_ref()?;
        let route = model.routes.get(root)?;
        let answers = self.failed_answers(root);
        let name = model::name(root);
        if route.address().is_some() {
            if self
                .wakes
                .get(root)
                .is_some_and(|r| r.ids.values().any(|s| *s == Receipt::Failed))
            {
                return Some(format!(
                    "Could not send Go marks for {name}. Check the coordinator."
                ));
            }
            return (answers > 0).then(|| {
                format!("Answers waiting for {name}: {answers}. Choose Resend in Questions.")
            });
        }
        let marks = self.wakes.get(root).map_or(0, |r| {
            r.ids
                .iter()
                .filter(|(id, _)| !self.live.as_ref().is_some_and(|live| live.contains(*id)))
                .count()
        });
        if marks == 0 && answers == 0 {
            return None;
        }
        route.warning(&name, marks, answers)
    }

    pub(super) fn wake_ready(&mut self, startup: bool, cx: &Context<Self>) {
        let Some(model) = &self.model else { return };
        self.wakes
            .retain(|root, _| model.repos.iter().any(|r| &r.root == root));
        for (root, queue) in &model.queue {
            let address = model.coordinator(root);
            let receipts = self.wakes.entry(root.clone()).or_default();
            if address.is_some() && receipts.address.as_deref() != address {
                receipts.address = address.map(str::to_owned);
                receipts.ids.clear();
            }
            receipts.ids.retain(|id, _| queue.contains(id));
            let Some(repo) = model
                .repos
                .iter()
                .find(|r| &r.root == root)
                .and_then(model::Checkout::readable)
            else {
                continue;
            };
            let ids: Vec<_> = queue
                .iter()
                .filter(|id| {
                    repo.get(id).is_some_and(|ticket| {
                        !docket_core::graph::building(ticket, self.live.as_ref())
                    })
                })
                .filter(|id| {
                    if address.is_none() {
                        if let std::collections::btree_map::Entry::Vacant(entry) =
                            receipts.ids.entry((*id).clone())
                        {
                            entry.insert(Receipt::Waiting);
                            return !startup;
                        }
                        return false;
                    }
                    let state = receipts.ids.entry((*id).clone()).or_insert(if startup {
                        Receipt::Baseline
                    } else {
                        Receipt::Waiting
                    });
                    let Ok(next) = receipt::step(*state, receipt::Event::Reachable) else {
                        return false;
                    };
                    *state = next.to;
                    next.effects.contains(&receipt::Effect::Send)
                })
                .cloned()
                .collect();
            if !ids.is_empty() {
                Self::wake(root, address, Wake::Ready(ids), cx);
            }
        }
    }

    pub(super) fn wake(root: &Path, address: Option<&str>, notice: Wake, cx: &Context<Self>) {
        let address = address.map(str::to_owned);
        let ids = match &notice {
            Wake::Triage(id, _) => id.clone(),
            Wake::Ready(ids) => ids.join(" "),
            Wake::Merged(_, n) | Wake::Closed(_, n) => format!("#{n}"),
        };
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let (notice, address, result) = cx
                .background_spawn(async move {
                    let result = address
                        .clone()
                        .ok_or_else(|| "no reachable coordinator".to_owned())
                        .and_then(|a| notice.send(a));
                    (notice, address, result)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if let Wake::Ready(batch) = notice
                    && address.is_some()
                    && let Some(receipts) =
                        shell.wakes.get_mut(&root).filter(|r| r.address == address)
                {
                    for id in batch {
                        let event = if result.is_ok() {
                            receipt::Event::Success
                        } else {
                            receipt::Event::Failure
                        };
                        if let Some(item) = receipts.ids.get_mut(&id)
                            && let Ok(next) = receipt::step(*item, event)
                        {
                            *item = next.to;
                        }
                    }
                    cx.notify();
                }
                if let Err(reason) = result {
                    shell.wake_failed(&root, ids, reason);
                }
            }));
        })
        .detach();
    }

    pub(super) fn wake_failed(&self, root: &Path, ids: String, reason: String) {
        if let Some(log) = &self.journal {
            log.record(
                "window",
                Some(model::name(root)),
                None,
                docket_wire::Detail::WakeFailed { ids, reason },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_edges_emit_effects() {
        for row in TABLE {
            for &from in row.from {
                let next = step(from, row.event).expect("membership");
                assert_eq!(next.effects.is_empty(), next.to == from);
                assert_eq!(next.to == State::Seen, row.event == Event::Present);
            }
        }
    }
}
