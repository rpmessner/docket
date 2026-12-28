//! Backlog by epic: one heading per epic and one for tickets with none.
use super::{Mark, Shell};
use crate::{kit, theme::Theme};
use docket_core::{ParkedEpic, Repository, backlog::Parked};
use gpui::{Div, FontWeight, SharedString, div, prelude::*, rgb};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Group<'a> {
    pub(super) epic: Option<&'a str>,
    pub(super) title: &'a str,
    pub(super) rows: Vec<(Parked<'a>, Mark)>,
    pub(super) parked: Option<&'a ParkedEpic>,
}

impl<'a> Group<'a> {
    fn new(repo: &'a Repository, epic: Option<&'a str>, parked: Option<&'a ParkedEpic>) -> Self {
        Self {
            epic,
            title: epic
                .and_then(|id| repo.get(id))
                .map_or("No epic", |t| t.title.as_str()),
            rows: Vec::new(),
            parked,
        }
    }
    fn count(&self, mark: Mark) -> usize {
        self.rows.iter().filter(|(_, m)| *m == mark).count()
    }
}

/// Epics by title, then tickets with no epic. A parked epic's members stay
/// under it however deep they sit and its own row is its heading. A ticket
/// whose epic is not in Backlog sits under that epic with no group action.
pub(super) fn plan<'a>(repo: &'a Repository, rows: Vec<Parked<'a>>) -> Vec<Group<'a>> {
    let new: BTreeSet<_> = repo
        .new_tickets()
        .into_iter()
        .map(|t| t.id.as_str())
        .collect();
    let parked: BTreeMap<&str, &ParkedEpic> = repo
        .parked_epics()
        .iter()
        .filter(|g| repo.get(&g.id).is_some())
        .map(|g| (g.id.as_str(), g))
        .collect();
    let owner: BTreeMap<&str, &str> = parked
        .values()
        .flat_map(|g| g.members.iter().map(|m| (m.as_str(), g.id.as_str())))
        .collect();
    let mut groups: BTreeMap<Option<&str>, Group<'a>> = parked
        .iter()
        .map(|(&id, &g)| (Some(id), Group::new(repo, Some(id), Some(g))))
        .collect();
    let key_of = |row: &Parked<'a>| {
        let id = row.ticket.id.as_str();
        owner
            .get(id)
            .copied()
            .or_else(|| crate::go::epic(repo, row.ticket).map(|e| e.id.as_str()))
    };
    // An epic in Backlog that has tickets there leads its own group.
    let heads: BTreeSet<_> = rows.iter().filter_map(&key_of).collect();
    for row in rows {
        let id = row.ticket.id.as_str();
        if parked.contains_key(id) {
            continue;
        }
        let key = if heads.contains(id) {
            Some(id)
        } else {
            key_of(&row)
        };
        let mark = if new.contains(id) {
            Mark::New
        } else if row
            .reason
            .is_some_and(|r| r.starts_with("Epic ") && r.ends_with(" parked"))
        {
            Mark::WithEpic
        } else {
            Mark::Kept
        };
        groups
            .entry(key)
            .or_insert_with(|| Group::new(repo, key, None))
            .rows
            .push((row, mark));
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    for group in &mut groups {
        group.rows.sort_by_key(|(_, mark)| *mark != Mark::New);
    }
    groups.sort_by_key(|g| (g.epic.is_none(), g.title.to_lowercase()));
    groups
}

impl Shell {
    pub(super) fn backlog_groups(
        &self,
        repo: &Repository,
        rows: Vec<Parked<'_>>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let mut list = div();
        for group in plan(repo, rows) {
            let key = group.epic.map(str::to_owned);
            let folded = self.backlog.folded.contains(&(repo.root.clone(), key));
            let heading = self.group_heading(repo, &group, folded, t, cx);
            let body = (!folded).then(|| {
                let final_row = group.rows.len().saturating_sub(1);
                div()
                    .px_2()
                    .pb_1()
                    .children(group.rows.iter().enumerate().map(|(i, (row, mark))| {
                        self.backlog_row(repo, row, *mark, i == final_row, t, cx)
                    }))
            });
            list = list.child(
                div()
                    .my_2()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(t.border))
                    .overflow_hidden()
                    .child(heading)
                    .children(body),
            );
        }
        list
    }

    fn group_heading(
        &self,
        repo: &Repository,
        group: &Group<'_>,
        folded: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let name = group.epic.unwrap_or("none").to_owned();
        let count = group.rows.len();
        let new = group.count(Mark::New);
        let kept = group.rows.len().saturating_sub(new);
        let fold = (repo.root.clone(), group.epic.map(str::to_owned));
        let label = if folded {
            "Show tickets"
        } else {
            "Hide tickets"
        };
        let toggle = kit::boxed_navigation(
            t,
            SharedString::from(format!("fold-{name}")),
            label.into(),
            kit::State::Rest,
        )
        .aria_label(format!("{label} in {}", group.title))
        .aria_expanded(!folded)
        .map(crate::hit!(format!("fold backlog group {name}")))
        .on_click(cx.listener(move |s, _, _, cx| {
            if !s.backlog.folded.remove(&fold) {
                s.backlog.folded.insert(fold.clone());
            }
            cx.notify();
        }));
        let action = group
            .parked
            .and_then(|parked| self.bring_back_button(repo, parked, t, cx));
        let summary = match (group.parked, new, kept) {
            (Some(parked), ..) if action.is_some() && parked.was_approved => format!(
                "Restores approval for the epic and its {} parked {}.",
                parked.members.len(),
                if parked.members.len() == 1 {
                    "ticket"
                } else {
                    "tickets"
                }
            ),
            (Some(_), ..) if action.is_some() => {
                "Brings the epic back without approving it.".into()
            }
            (_, 0, kept) => format!("{kept} kept"),
            (_, new, 0) => format!("{new} new"),
            (_, new, kept) => format!("{new} new · {kept} kept"),
        };
        div()
            .map(crate::hit!(format!("backlog group {name}")))
            .px_3()
            .py_2()
            .bg(rgb(t.surface))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(group.title.to_owned()),
                            )
                            .child(
                                t.pill(t.accent)
                                    .flex_none()
                                    .map(crate::hit!(format!("backlog group {name} count {count}")))
                                    .child(count.to_string()),
                            )
                            .child(toggle),
                    )
                    .children(action),
            )
            .child(
                div()
                    .mt_1()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(summary),
            )
    }
}
