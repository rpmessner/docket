//! Compare successful snapshots only. The first snapshot seeds membership silently.
use crate::{Model, Shell, model};
use docket_core::question::delivery::Wake;
use gpui::{AppContext, Context};
use std::path::Path;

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
    pub(super) fn wake_ready(&self, model: &Model, cx: &Context<Self>) {
        let Some(old) = &self.model else { return };
        for (root, queue) in &model.queue {
            let Some(previous) = old.queue.get(root) else {
                continue;
            };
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
                .filter(|id| change(previous.contains(*id), true) == Some(Effect::Enter))
                .filter(|id| {
                    repo.get(id).is_some_and(|ticket| {
                        !docket_core::graph::building(ticket, self.live.as_ref())
                    })
                })
                .cloned()
                .collect();
            if !ids.is_empty() {
                Self::wake(root, model.coordinator(root), Wake::Ready(ids), cx);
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
            let result = cx
                .background_spawn(async move {
                    notice.send(address.ok_or("no coordinator configured")?)
                })
                .await;
            if let Err(reason) = result {
                drop(this.update(cx, |shell, _| shell.wake_failed(&root, ids, reason)));
            }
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
