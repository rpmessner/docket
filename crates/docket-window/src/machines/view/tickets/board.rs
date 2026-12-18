//! Adapt remote rows to Local’s map without manufacturing a checkout or a local click target.
use super::{Project, TicketRow, View, Work, div, line, row, stack};
use crate::{
    board::Project as Tile,
    machines::Machines,
    overview::{Item, TileSource},
};
use docket_core::graph::{EpicGroup, Summary};
use gpui::{Div, ScrollHandle, prelude::*};
use std::collections::BTreeMap;

type Index<'a> = BTreeMap<&'a str, &'a TicketRow>;

fn parked(ticket: &TicketRow) -> bool {
    ticket.backlogged.unwrap_or(ticket.status == "deferred")
}

fn parent<'a>(ticket: &'a TicketRow, index: &Index<'_>) -> Option<&'a str> {
    ticket
        .parent
        .as_deref()
        .filter(|id| index.get(id).is_some_and(|p| p.ticket_type == "epic"))
}

fn lane_parent<'a>(ticket: &'a TicketRow, index: &Index<'_>) -> Option<&'a str> {
    parent(ticket, index).filter(|id| index.get(id).is_some_and(|p| !parked(p)))
}

fn outside(ticket: &TicketRow, epic: Option<&str>, index: &Index<'_>) -> bool {
    ticket.blocked_by.iter().any(|id| {
        if Some(id.as_str()) == epic {
            return false;
        }
        if let Some(other) = index.get(id.as_str()) {
            other.status != "closed"
                && (other.parent.as_deref() != epic
                    || (epic.is_none() && other.ticket_type == "epic"))
        } else {
            ticket
                .foreign
                .iter()
                .any(|edge| edge.id == *id && edge.status.as_deref() != Some("closed"))
        }
    })
}

fn tile(
    epic: Option<&str>,
    children: &[&TicketRow],
    index: &Index<'_>,
    lane: &impl Fn(&TicketRow) -> Work,
) -> Tile {
    let header = epic.and_then(|id| index.get(id)).copied();
    let counts = crate::list::COLUMNS.map(|state| {
        children
            .iter()
            .filter(|r| {
                r.ticket_type != "epic"
                    && !parked(r)
                    && lane_parent(r, index) == epic
                    && lane(r) == state
            })
            .count()
    });
    let total = children.len();
    let open = children.iter().copied().filter(|r| lane(r) != Work::Closed);
    let closed = total.saturating_sub(open.clone().count());
    let ready = open.clone().filter(|r| lane(r) == Work::Ready).count();
    let go = open.clone().filter(|r| r.approved_by.is_some()).count();
    let group = if closed == total && !header.is_some_and(parked) {
        EpicGroup::Finished
    } else if ready > 0 || go > 0 || open.clone().any(|r| lane(r) == Work::Building) {
        EpicGroup::Active
    } else if open.clone().any(|r| outside(r, epic, index)) {
        EpicGroup::CrossBlocked
    } else {
        EpicGroup::Idle
    };
    Tile {
        id: epic.map(str::to_owned),
        title: header.map_or_else(|| "No project".into(), |r| r.title.clone()),
        counts,
        summary: Summary {
            group,
            closed,
            total,
            ready,
            go,
            blockers: Vec::new(),
        },
    }
}

fn tiles(rows: &[TicketRow], lane: impl Fn(&TicketRow) -> Work) -> Vec<Tile> {
    let index: Index<'_> = rows.iter().map(|r| (r.id.as_str(), r)).collect();
    let mut groups: BTreeMap<Option<&str>, Vec<_>> = BTreeMap::new();
    for r in rows {
        if let Some(epic) = parent(r, &index) {
            groups.entry(Some(epic)).or_default().push(r);
        }
        if r.ticket_type != "epic" && !parked(r) && lane_parent(r, &index).is_none() {
            groups.entry(None).or_default().push(r);
        }
    }
    let mut projects: Vec<_> = groups
        .into_iter()
        .map(|(id, children)| tile(id, &children, &index, &lane))
        .collect();
    projects.sort_by(|a, b| docket_core::natural_cmp(a.id(), b.id()));
    projects
}

impl Machines {
    pub(crate) fn open_far_epic(&mut self, project: &str, id: &str) {
        let Some(s) = self.session_mut() else { return };
        if s.map.navigate(crate::overview::Event::Open, None).is_ok() {
            s.map_project = Some(project.into());
            s.map.expanded = Some(id.into());
            s.scroll = ScrollHandle::default();
        }
    }
    pub(crate) fn far_map(&mut self, label: Option<&str>) {
        let Some(s) = self.session_mut() else { return };
        if let Ok((event, group)) = s.map.request(label, false)
            && s.map.navigate(event, group).is_ok()
        {
            s.map_project = None;
            s.map.expanded = None;
        }
    }
}

impl View<'_> {
    fn standalone(&self, p: &Project, item: &Tile) -> Option<Div> {
        use crate::board::standalone::{Candidate, owner_ids, tiles};
        use docket_core::forge::mentions;
        if item.id.is_some() {
            return None;
        }
        let sections = &p.sections;
        let rows = sections.tickets.as_ref()?.rows.as_ref()?;
        let index: Index<'_> = rows.iter().map(|r| (r.id.as_str(), r)).collect();
        let owners = owner_ids(
            sections
                .questions
                .rows
                .iter()
                .flatten()
                .map(|c| &c.question),
            sections.steps.rows.iter().flatten(),
        );
        let reviews: std::collections::BTreeSet<_> = sections
            .pulls
            .rows
            .iter()
            .flatten()
            .flat_map(|pull| [&pull.head, &pull.title, &pull.body])
            .flat_map(|text| mentions(text))
            .collect();
        let candidates = rows
            .iter()
            .filter(|r| r.ticket_type != "epic" && lane_parent(r, &index).is_none())
            .map(|r| Candidate {
                id: &r.id,
                title: &r.title,
                parked: parked(r),
                lane: self.row_status(p, r).1,
                owner: owners.contains(r.id.as_str()),
                review: reviews.contains(&r.id),
            });
        let key = p.key.clone();
        let page = self.s.prefs.page.clone();
        tiles(candidates, self.t, self.cx, move |shell, id, cx| {
            let mut next = page.clone();
            // The split Board remains visible even when Decisions owns focus.
            next.tickets.decisions = false;
            if let Some(id) = id {
                next.tickets.view = Some(super::Finder::Board);
                next.tickets.selection = Some(super::Selection {
                    project: key.clone(),
                    ticket: id.to_owned(),
                    document: None,
                });
            } else {
                next.project = Some(key.clone());
                next.tickets.selection = None;
                next.tickets.view = Some(super::Finder::List);
                next.tickets.search.clear();
                shell
                    .machines
                    .edit_ticket_filters(|f| *f = crate::list::Filters::default());
            }
            shell.machine_page(next, cx);
        })
    }

    fn expanded_epic_board(&self, board: Div, p: &Project, rows: &[TicketRow], epic: &Tile) -> Div {
        let mode = self.s.filters.board;
        let t = self.t;
        let index: Index<'_> = rows.iter().map(|r| (r.id.as_str(), r)).collect();
        let cards: Vec<_> = rows
            .iter()
            .filter(|r| {
                r.ticket_type != "epic"
                    && !parked(r)
                    && lane_parent(r, &index) == epic.id.as_deref()
                    && mode.visible(self.row_status(p, r).1)
            })
            .collect();
        let [_, _, _, done] = epic.counts;
        board
            .px_4()
            .child(t.board_heading(mode, done, true, self.cx))
            .child(line(epic.title.clone()).py_2())
            .child(crate::scroll_cue::wrap(
                div()
                    .id("far-epic-lanes")
                    .flex_1()
                    .min_h_0()
                    .track_scroll(&self.s.scroll)
                    .overflow_scroll()
                    .child(self.board(p, &cards)),
                &self.s.scroll,
                t.background,
                t,
            ))
    }

    pub(super) fn epic_board(&self, projects: &[&Project]) -> Option<Div> {
        let sections: Vec<_> = projects
            .iter()
            .filter_map(|p| {
                let rows = p.sections.tickets.as_ref()?.rows.as_ref()?;
                Some((*p, rows, tiles(rows, |r| self.row_status(p, r).1)))
            })
            .collect();
        let many = |items: &[Tile]| items.iter().filter(|p| p.id.is_some()).count() >= 3;
        // Only All projects switches between grouped lanes and maps by epic count.
        if projects.len() != 1 && !sections.iter().any(|(_, _, items)| many(items)) {
            return None;
        }
        let map = &self.s.map;
        let mode = self.s.filters.board;
        let t = self.t;
        let cx = self.cx;
        if sections.is_empty() {
            return Some(div()); // The ticket section error is already shown above the Board.
        }
        if matches!(sections.as_slice(), [(_, _, items)] if items.is_empty()) {
            return Some(t.empty_board(mode, cx));
        }
        let mut board = stack().gap_0().flex_1().min_h_0();
        if !map.on_map()
            && let Some(id) = map.expanded.as_deref()
            && let Some((p, rows, items)) = sections
                .iter()
                .find(|(p, _, _)| Some(&p.key) == self.s.map_project.as_ref())
            && let Some(epic) = items.iter().find(|item| item.id() == id)
        {
            return Some(self.expanded_epic_board(board, p, rows, epic));
        }
        board = board.child(map.map_bar(t, cx));
        if let [(p, _, items)] = sections.as_slice() {
            return Some(board.child(map.tiles(
                items,
                TileSource::Far(&p.key),
                self.shell.ticket_width(),
                t,
                cx,
                |item| (None, None, self.standalone(p, item)),
            )));
        }
        let mut list = div()
            .id("far-boards")
            .flex_1()
            .min_h_0()
            .track_scroll(&map.scroll)
            .overflow_scroll()
            .px_4();
        for (p, rows, items) in sections {
            let heading = row().child(t.mark(&p.name)).child(p.name.clone());
            let section = if many(&items) {
                map.group_rows(
                    &items,
                    |item, selected| (item.content(t, None, selected), self.standalone(p, item)),
                    TileSource::Far(&p.key),
                    None,
                    t,
                    cx,
                )
            } else {
                let cards: Vec<_> = rows
                    .iter()
                    .filter(|r| !parked(r) && mode.visible(self.row_status(p, r).1))
                    .collect();
                self.board(p, &cards)
            };
            list = list.child(
                div()
                    .id(gpui::SharedString::from(p.key.clone()))
                    .child(heading)
                    .child(section),
            );
        }
        Some(board.child(crate::scroll_cue::wrap(list, &map.scroll, t.background, t)))
    }
}
