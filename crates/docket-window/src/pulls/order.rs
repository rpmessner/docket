use super::{Cache, Pull, Shell};
use crate::model::Checkout;
use gpui::{Context, FocusHandle, Window};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Default)]
pub(super) struct Order {
    pub(super) focus: Option<FocusHandle>,
    project: Option<PathBuf>,
    rows: Vec<Slot>,
}

#[derive(Clone)]
struct Slot {
    // Identity survives a listing replacement. Indices only live for this frame.
    id: (PathBuf, u64),
    repo: usize,
    row: usize,
}

impl Shell {
    pub(crate) fn prepare_pull_order(&mut self, w: &Window, cx: &Context<Self>) {
        if self.desk.decision != crate::State::Pulls || !self.decisions_visible() {
            self.pulls.order = Order::default();
            return;
        }
        let project = self
            .decision_checkout()
            .filter(|_| !self.all_projects())
            .map(|r| r.root.clone());
        if self.pulls.order.project != project {
            self.pulls.order = Order {
                project,
                ..Order::default()
            };
        }
        let focus = self
            .pulls
            .order
            .focus
            .get_or_insert_with(|| cx.focus_handle());
        let held = self.scroll.pulls.bounds().contains(&w.mouse_position())
            || (!focus.is_focused(w) && focus.contains_focused(w, cx));
        // Keep existing rows in place and append arrivals while held. Never freeze
        // card contents or use an old head to decide whether a button is enabled.
        if !held {
            self.pulls.order.rows.clear();
        }
        let ranks: BTreeMap<_, _> = self
            .pulls
            .order
            .rows
            .iter()
            .enumerate()
            .map(|(i, slot)| (&slot.id, i))
            .collect();
        let mut items = Vec::new();
        let selected = self.pulls.order.project.as_ref();
        for (i, repo) in self.model.iter().flat_map(|m| &m.repos).enumerate() {
            if !repo.lists_pulls() || (!self.all_projects() && selected != Some(&repo.root)) {
                continue;
            }
            let Some(cache) = self.pulls.listings.get(&repo.root) else {
                continue;
            };
            for (j, p) in cache.rows.iter().flatten().enumerate() {
                let id = (repo.root.clone(), p.number);
                let rank = ranks.get(&id).copied().unwrap_or(usize::MAX);
                let group = if self.all_projects() && cache.waiting(p) {
                    None
                } else {
                    Some(self.pull_group(repo, p, cache.decision(p)))
                };
                let slot = Slot {
                    id,
                    repo: i,
                    row: j,
                };
                items.push(((rank, group, &p.created_at), slot));
            }
        }
        items.sort_by(|(a, left), (b, right)| a.cmp(b).then_with(|| left.id.cmp(&right.id)));
        self.pulls.order.rows = items.into_iter().map(|(_, slot)| slot).collect();
    }

    pub(super) fn ordered_pulls(&self) -> impl Iterator<Item = (&Checkout, &Pull, &Cache)> {
        self.pulls.order.rows.iter().filter_map(|slot| {
            let repo = self.model.as_ref()?.repos.get(slot.repo)?;
            let cache = self.pulls.listings.get(&repo.root)?;
            Some((repo, cache.rows.as_ref()?.get(slot.row)?, cache))
        })
    }
}
