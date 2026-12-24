use super::{Project, map_heading};
use crate::{
    Shell, kit,
    overview::{Item, Overview, TileSource},
    theme::Theme,
};
use docket_core::{Repository, graph::EpicGroup};
use gpui::{Div, FocusHandle, Window, div, prelude::*, px, rgb};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

const RECENT: usize = 3;

docket_fsm::machine! {
    states { Compact, Expanded }
    events { Toggle }
    effects { RevealDisclosure }
    refusals {}
    transitions {
        Compact + Toggle => Expanded / [RevealDisclosure];
        Expanded + Toggle => Compact / [RevealDisclosure];
    }
    refuse {}
}

#[derive(Default)]
pub(crate) struct Finished {
    expanded: BTreeSet<PathBuf>,
    focus: Option<FocusHandle>,
}

impl Finished {
    pub(crate) fn prepare(&mut self, cx: &Context<Shell>) {
        self.focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
    }

    fn state(&self, root: &Path) -> State {
        if self.expanded.contains(root) {
            State::Expanded
        } else {
            State::Compact
        }
    }
}

// Every row is one direct scroll child; the focus reveal walks the same rows.
enum BoardRow<'a> {
    Heading(&'static str, Option<usize>),
    Open(&'a Project),
    Finished(&'a Project),
    Disclosure(usize, State),
}

fn rows<'a>(
    repo: &Repository,
    map: &Overview,
    items: &'a [Project],
    state: State,
) -> Vec<BoardRow<'a>> {
    let mut rows = Vec::new();
    for (name, group) in [
        ("Active", EpicGroup::Active),
        ("Cross-blocked", EpicGroup::CrossBlocked),
        ("Idle", EpicGroup::Idle),
    ] {
        let heading = rows.len();
        rows.extend(
            map.group_items(items, group)
                .map(|(_, item)| BoardRow::Open(item)),
        );
        let count = rows.len().saturating_sub(heading);
        if count > 0 {
            rows.insert(heading, BoardRow::Heading(name, Some(count)));
        }
    }
    if let Some(item) = items
        .iter()
        .find(|item| item.id.is_none() && map.includes(item.group()))
    {
        rows.extend([
            BoardRow::Heading("Outside epics", None),
            BoardRow::Open(item),
        ]);
    }
    let mut finished: Vec<_> = map
        .group_items(items, EpicGroup::Finished)
        .map(|(_, item)| item)
        .collect();
    let count = finished.len();
    if count == 0 {
        return rows;
    }
    sort_by_completion(repo, &mut finished);
    let filtered = map.filter.is_some();
    if !filtered && state == State::Compact {
        finished.truncate(RECENT);
    }
    rows.push(BoardRow::Heading("Finished", Some(count)));
    rows.extend(finished.into_iter().map(BoardRow::Finished));
    if !filtered && count > RECENT {
        rows.push(BoardRow::Disclosure(count, state));
    }
    rows
}

fn sort_by_completion(repo: &Repository, finished: &mut [&Project]) {
    let epic_closed = |item: &Project| {
        repo.get(item.id())
            .and_then(|ticket| ticket.closed.as_deref())
    };
    let mut last_child_closed = BTreeMap::<&str, &str>::new();
    if finished.iter().any(|item| epic_closed(item).is_none()) {
        for ticket in repo.list(Some("closed"), None) {
            if let (Some(parent), Some(date)) = (ticket.parent.as_deref(), ticket.closed.as_deref())
            {
                last_child_closed
                    .entry(parent)
                    .and_modify(|previous| *previous = date.max(*previous))
                    .or_insert(date);
            }
        }
    }
    finished.sort_by_cached_key(|item| {
        Reverse(epic_closed(item).or_else(|| last_child_closed.get(item.id()).copied()))
    });
}

impl Shell {
    pub(super) fn board_overview(
        &self,
        repo: &Repository,
        items: &[Project],
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let map = &self.graph.map;
        let rows = rows(repo, map, items, self.board_finished.state(&repo.root));
        let mut list = map.map_list();
        if rows.is_empty() {
            list = list.child("No matching epics. Choose All to see every epic.");
        }
        for (index, row) in rows.into_iter().enumerate() {
            let element = match row {
                BoardRow::Heading("Finished", count) => {
                    let count = count.unwrap_or_default();
                    map_heading("Finished", format!("Finished · {count}"), t)
                        .mb_1()
                        .map(crate::hit!(format!("Finished · {count}")))
                        .map(crate::hit!("map group Finished"))
                }
                BoardRow::Heading(name, count) => {
                    let title = count.map_or_else(
                        || name.to_owned(),
                        |n| format!("{name} {}", Theme::count_bracket(n)),
                    );
                    map_heading(name, title, t).map(crate::hit!(format!("map group {name}")))
                }
                BoardRow::Open(item) => div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.board_overview_tile(repo, item, t, cx))
                    .children(self.epic_park_inline(&repo.root, item.id(), t, cx))
                    .children(self.standalone_tiles(repo, item, t, cx)),
                BoardRow::Finished(item) => self.finished_row(repo, item, t, cx),
                BoardRow::Disclosure(count, state) => self.finished_disclosure(t, count, state, cx),
            };
            let separate = matches!(row, BoardRow::Heading(..) | BoardRow::Open(_)) && index > 0;
            list = list.child(element.flex_none().when(separate, Styled::mt_2));
        }
        map.map_viewport(list, t)
    }

    fn board_overview_tile(
        &self,
        repo: &Repository,
        item: &Project,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let map = &self.graph.map;
        let badge = self.coverage_chip(repo, item.id(), t);
        map.tile(
            item,
            TileSource::Local(None),
            div()
                .child(item.content(t, badge, map.selected(item.id())))
                .children(self.epic_park_trigger(repo, item.id(), t, cx)),
            true,
            t,
            cx,
        )
        .when_some(
            self.finished_action(repo, item.id(), t, cx),
            |tile, action| tile.gap_1().child(action),
        )
    }

    fn finished_row(&self, repo: &Repository, item: &Project, t: Theme, cx: &Context<Self>) -> Div {
        let tally = format!("{} of {} done", item.summary.closed, item.summary.total);
        let text = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(item.title.clone())
                    .map(crate::hit!(format!("title {}", item.id())))
                    .map(crate::hit!(format!("Reveal number {}", item.id()))),
            )
            .children(self.coverage_chip(repo, item.id(), t))
            .child(crate::number::board_copy(item.id(), t))
            .child(
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .whitespace_nowrap()
                    .text_color(rgb(t.muted))
                    .map(crate::hit!(format!("{} {tally}", item.id())))
                    .child(tally),
            );
        let tile = self
            .graph
            .map
            .tile(item, TileSource::Local(None), text, true, t, cx)
            .px_2()
            .py_1()
            .rounded_none()
            .border_0()
            .border_t_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.background))
            .when_some(
                self.finished_action(repo, item.id(), t, cx),
                |tile, action| tile.gap_1().child(action),
            );
        div().child(tile)
    }

    fn finished_disclosure(&self, t: Theme, count: usize, state: State, cx: &Context<Self>) -> Div {
        let expanded = state == State::Expanded;
        let caption = if expanded {
            "Show fewer".to_owned()
        } else {
            format!("Show all {count}")
        };
        div()
            .flex()
            .mt_1()
            .border_t_1()
            .border_color(rgb(t.border))
            .child(
                kit::control(
                    t,
                    "board-finished-disclosure",
                    caption,
                    kit::Kind::Link,
                    t.accent,
                    kit::State::Rest,
                )
                .role(gpui::Role::Button)
                .when_some(
                    self.board_finished.focus.as_ref(),
                    InteractiveElement::track_focus,
                )
                .px_2()
                .aria_expanded(expanded)
                .on_click(cx.listener(move |s, click, window, cx| {
                    let Some(root) = s.repo().map(|repo| repo.root.clone()) else {
                        return;
                    };
                    let Ok(next) = step(s.board_finished.state(&root), Event::Toggle);
                    match next.to {
                        State::Expanded => {
                            s.board_finished.expanded.insert(root);
                        }
                        State::Compact => {
                            s.board_finished.expanded.remove(&root);
                        }
                    }
                    if matches!(click, gpui::ClickEvent::Keyboard(_))
                        && next.effects.contains(&Effect::RevealDisclosure)
                    {
                        s.reveal_board_overview(window);
                    }
                    cx.notify();
                })),
            )
    }

    pub(crate) fn reveal_board_overview(&self, window: &Window) {
        let Some(repo) = self.repo() else {
            return;
        };
        let map = &self.graph.map;
        let items = self.board_tiles(repo);
        let index = rows(repo, map, &items, self.board_finished.state(&repo.root))
            .iter()
            .position(|row| match row {
                BoardRow::Open(item) | BoardRow::Finished(item) => {
                    map.tile_focused(item.id(), window)
                        || self.epic_park.row_focused(&repo.root, item.id(), window)
                }
                BoardRow::Disclosure(..) => self
                    .board_finished
                    .focus
                    .as_ref()
                    .is_some_and(|focus| focus.is_focused(window)),
                BoardRow::Heading(..) => false,
            });
        if let Some(index) = index {
            map.scroll.scroll_to_item(index);
        }
    }
}
