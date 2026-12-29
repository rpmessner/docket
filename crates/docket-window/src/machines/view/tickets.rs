//! The checkout key is opaque. All ticket rendering works on remote rows only.
mod board;
mod home;
mod navigation;
mod reader;
mod triage;
use super::super::{Finder, Selection, State};
use super::{Session, Shell, Theme, age, line, row, stack};
use crate::{
    kit,
    menu::row::{Item, trailing_desk_footer},
    view::panes::{decision_tab, group},
};
use docket_core::{
    graph::State as Work,
    remote::{Kind, Project, TicketRow},
};
use gpui::{Div, div, prelude::*, px, rgb};
pub(in crate::machines) use navigation::Document;

const TABS: [(Finder, &str); 7] = [
    (Finder::Home, "Home"),
    (Finder::Board, "Board"),
    (Finder::List, "List"),
    (Finder::Graph, "Graph"),
    (Finder::Triage, "Triage"),
    (Finder::Timeline, "Timeline"),
    (Finder::Backlog, "Backlog"),
];

pub(super) fn scoped(s: &Session) -> Vec<&Project> {
    s.projects()
        .into_iter()
        .filter(|p| {
            p.kind == Kind::Repos
                && s.prefs
                    .page
                    .project
                    .as_ref()
                    .is_none_or(|key| *key == p.key)
        })
        .collect()
}

pub(super) fn source(s: &Session, t: Theme, now: std::time::SystemTime) -> Div {
    let projects = scoped(s);
    let selected = s.prefs.page.tickets.selection.as_ref();
    let focus = projects.iter().find(|p| {
        selected.is_some_and(|sel| sel.project == p.key)
            || s.prefs.page.project.as_ref() == Some(&p.key)
    });
    let scope = focus.map_or("All projects", |p| p.name.as_str());
    let mut failed = s.state != State::Connected;
    let mut oldest = None;
    for p in projects
        .iter()
        .filter(|p| focus.is_none_or(|f| f.key == p.key))
    {
        let section = p.sections.tickets.as_ref();
        failed |= section.is_none_or(|section| section.error.is_some());
        if section.is_some_and(|section| section.rows.is_some())
            && let Some(time) = s.ages.get(&(p.key.clone(), "Tickets"))
        {
            oldest = Some(oldest.map_or(*time, |prev| std::cmp::min(*time, prev)));
        }
    }
    let ink = if failed { t.needs_you } else { t.identity };
    row()
        .child(
            line(scope.to_owned())
                .map(crate::hit!(format!("Ticket scope {scope}")))
                .min_w_0()
                .truncate()
                .text_color(rgb(ink)),
        )
        .when(
            focus.is_none_or(|p| p.sections.approvals.is_none()) || s.prefs.page.project.is_none(),
            |bar| bar.child(t.pill(t.accent).child(line("Read only".into()))),
        )
        .when_some(oldest, |bar, time| {
            let text = format!("Tickets {}", age(now, Some(time)));
            bar.child(super::read_slot(
                168.,
                t.pill(ink).map(crate::hit!(text.clone())).child(text),
            ))
        })
}

pub(super) fn panes(root: Div, s: &Session, t: Theme, cx: &Context<Shell>) -> Div {
    let page = &s.prefs.page;
    let active = page.tickets.active().is_some();
    if !active && scoped(s).is_empty() {
        return root;
    }
    let count = super::project_counts(s, page.project.as_deref())
        .into_iter()
        .fold(0, usize::saturating_add);
    let mut bar = group(t);
    for (label, tickets, badge) in [("Tickets", true, 0), ("Decisions", false, count)] {
        let mut next = page.clone();
        next.tickets.decisions = !tickets;
        if tickets {
            next.tickets.view.get_or_insert(Finder::Board);
        }
        bar = bar
            .child(decision_tab(t, label, active == tickets, badge).on_click(
                cx.listener(move |shell, _, _, cx| shell.machine_page(next.clone(), cx)),
            ));
    }
    root.child(bar)
}

pub(super) struct View<'a> {
    shell: &'a Shell,
    s: &'a Session,
    machine: &'a str,
    t: Theme,
    finder: Finder,
    slot_waits: std::collections::BTreeSet<(&'a str, &'a str)>,
    cx: &'a Context<'a, Shell>,
}

impl<'a> View<'a> {
    pub(super) fn new(
        shell: &'a Shell,
        s: &'a Session,
        machine: &'a str,
        t: Theme,
        finder: Finder,
        cx: &'a Context<'a, Shell>,
    ) -> Self {
        let mut slot_waits = std::collections::BTreeSet::new();
        if finder == Finder::Board {
            for p in scoped(s) {
                // Only a confirmed wait from the far ledger overrides the ticket state.
                // Absence from the pickup queue can have several unrelated causes.
                if p.sections.go.error.is_some() {
                    continue;
                }
                for work in p.sections.go.rows.iter().flatten() {
                    if matches!(&work.ledger,Some(docket_core::remote::Ledger::InHand(label,_)) if label=="Waiting for a slot")
                    {
                        slot_waits.insert((p.key.as_str(), work.id.as_str()));
                    }
                }
            }
        }
        Self {
            shell,
            s,
            machine,
            t,
            finder,
            slot_waits,
            cx,
        }
    }

    fn row_status(&self, project: &Project, item: &TicketRow) -> (&'static str, Work) {
        if item.state == "ready"
            && self
                .slot_waits
                .contains(&(project.key.as_str(), item.id.as_str()))
        {
            ("Blocked", Work::Blocked)
        } else {
            status(item)
        }
    }

    fn tabs(&self) -> Div {
        let mut tabs = crate::view::panes::tab_row(self.t);
        let parked = scoped(self.s)
            .iter()
            .filter_map(|p| p.sections.tickets.as_ref()?.rows.as_ref())
            .flatten()
            .filter(|r| r.status == "deferred")
            .count();
        for (view, label) in TABS {
            let mut next = self.s.prefs.page.clone();
            next.tickets.decisions = false;
            next.tickets.view = Some(view);
            next.tickets.selection = None;
            tabs = tabs.child(
                decision_tab(self.t, label, self.finder == view, 0)
                    .when(view == Finder::Backlog && parked > 0, |tab| {
                        tab.child(
                            div()
                                .text_color(rgb(self.t.muted))
                                .child(format!("({parked})")),
                        )
                    })
                    .on_click(
                        self.cx
                            .listener(move |shell, _, _, cx| shell.machine_page(next.clone(), cx)),
                    ),
            );
        }
        if !self.s.layout.narrow() {
            tabs = tabs
                .child(div().flex_1())
                .child(self.shell.decisions_toggle(self.t, self.cx));
        }
        tabs
    }

    fn warning(&self, text: String) -> Div {
        let ink = self.t.needs_you;
        line(text)
            .text_color(rgb(ink))
            .bg(rgb(self.t.wash(ink, 15)))
            .p_3()
            .border_l_4()
            .border_color(rgb(ink))
    }

    pub(super) fn render(&self, root: Div, split: bool) -> Div {
        let mut page = root.gap_0().child(self.tabs());
        if self.finder == Finder::Home {
            return self.home(page);
        }
        if self.finder == Finder::Triage {
            return self.triage(page);
        }
        let machine = self.machine;
        let projects = scoped(self.s);
        if projects.is_empty() {
            return page.child(self.warning(format!(
                "Unavailable on {machine}: no ticket checkout for this selection."
            )));
        }
        if self
            .s
            .data
            .as_ref()
            .is_none_or(|d| d.ticket_version != Some(1))
        {
            return page.child(self.warning(format!("Update docket on {machine} to see tickets.")));
        }
        let selected = self
            .s
            .prefs
            .page
            .tickets
            .active()
            .and(self.s.prefs.page.tickets.selection.as_ref());
        for p in &projects {
            let Some(section) = &p.sections.tickets else {
                return page.child(line(format!("Reading {machine}…")).p_3());
            };
            if let Some(reason) = &section.error {
                if projects.len() > 1 && selected.is_none_or(|sel| sel.project != p.key) {
                    page = page.child(line(p.name.clone()).px_3());
                }
                page = page.child(self.warning(format!(
                    "Couldn't read tickets on {machine}: {reason}. Retry."
                )));
            }
        }
        if self.finder == Finder::Board
            && (split || selected.is_none())
            && let Some(board) = self.epic_board(&projects)
        {
            return page.child(board);
        }
        if self.finder == Finder::Timeline
            && (split || selected.is_none())
            && self.s.prefs.page.project.is_some()
            && let Some(project) = projects.first()
            && project.sections.approvals.is_some()
            && let Some(rows) = project
                .sections
                .tickets
                .as_ref()
                .and_then(|section| section.rows.as_ref())
        {
            return page.child(
                self.shell
                    .far_timeline(rows, &self.s.scroll, self.t, self.cx),
            );
        }
        let list = || {
            crate::scroll_cue::wrap(
                self.results(&projects)
                    .id("far-ticket-results")
                    .flex_1()
                    .min_h_0()
                    .track_scroll(&self.s.scroll)
                    .overflow_scroll()
                    .on_scroll(docket_platform::keep_horizontal_scroll),
                &self.s.scroll,
                self.t.background,
                self.t,
            )
        };
        if split || selected.is_none() {
            return page.child(list());
        }
        self.reading(page)
    }
    pub(super) fn reading(&self, page: Div) -> Div {
        let projects = scoped(self.s);
        let Some(sel) = self.s.prefs.page.tickets.selection.as_ref() else {
            return page;
        };
        let drawer = crate::scroll_cue::wrap(
            self.reader(sel, &projects)
                .id("far-ticket-reader")
                .track_scroll(&self.s.reader_scroll)
                .overflow_y_scroll(),
            &self.s.reader_scroll,
            self.t.surface,
            self.t,
        )
        .rounded_md()
        .overflow_hidden();
        let approval = projects
            .iter()
            .find(|p| {
                p.key == sel.project
                    && Some(&p.key) == self.s.prefs.page.project.as_ref()
                    && sel.document.is_none()
            })
            .and_then(|p| {
                p.sections
                    .tickets
                    .as_ref()?
                    .rows
                    .as_ref()?
                    .iter()
                    .find(|r| r.id == sel.ticket)
            })
            .and_then(|r| self.shell.far_reader_approval(r, self.t, self.cx));
        let drawer = div()
            .flex()
            .flex_col()
            .min_h_0()
            .min_w_0()
            .flex_1()
            .child(drawer)
            .children(approval);
        page.child(drawer.m_3())
    }

    fn search(&self) -> Div {
        let query = &self.s.prefs.page.tickets.search;
        let label = if query.is_empty() {
            "Search tickets".into()
        } else {
            query.clone()
        };
        row()
            .child(
                line(label)
                    .p_2()
                    .flex_1()
                    .rounded_md()
                    .bg(rgb(self.t.well))
                    .text_color(rgb(if self.s.filtering {
                        self.t.accent
                    } else {
                        self.t.muted
                    }))
                    .id("ticket-search")
                    .cursor_text()
                    .on_click(self.cx.listener(|shell, _, _, cx| {
                        if let Some(s) = shell.machines.session_mut() {
                            s.filtering = true;
                        }
                        cx.notify();
                    })),
            )
            .when(!query.is_empty() || self.finder == Finder::List, |bar| {
                bar.child(
                    self.t
                        .button("clear-ticket-filter", "Clear filters".into(), false)
                        .on_click(
                            self.cx
                                .listener(|shell, _, _, cx| shell.clear_ticket_filter(cx)),
                        ),
                )
            })
    }

    fn results(&self, projects: &[&Project]) -> Div {
        let filter = self.s.prefs.page.tickets.search.to_lowercase();
        let mut list = stack().p_2().min_h_0().child(self.search());
        match self.finder {
            Finder::List => {
                list = list.child(Shell::list_controls(
                    self.t,
                    &self.s.filters,
                    Some(&crate::list::COLUMNS),
                    false,
                    self.cx,
                ));
            }
            Finder::Board => {
                let done = projects
                    .iter()
                    .filter_map(|p| p.sections.tickets.as_ref()?.rows.as_ref())
                    .flatten()
                    .filter(|r| r.state == "closed")
                    .count();
                let bar = self
                    .t
                    .board_heading(self.s.filters.board, done, false, self.cx);
                list = list.child(bar);
            }
            Finder::Graph => {
                let mut bar = row().flex_wrap();
                for label in ["Epic map", "Previous", "Next", "Zoom out", "Fit", "Zoom in"] {
                    let t = self.t;
                    bar = bar.child(
                        kit::secondary(t, label, label.into(), kit::State::Disabled).tooltip(
                            move |_, cx| {
                                cx.new(|_| {
                                    crate::connection::Tip(
                                        "Graph navigation is unavailable on another machine."
                                            .into(),
                                        t,
                                    )
                                })
                                .into()
                            },
                        ),
                    );
                }
                list = list.child(bar);
            }
            Finder::Home | Finder::Timeline | Finder::Triage | Finder::Backlog => {}
        }
        for p in projects {
            let Some(section) = &p.sections.tickets else {
                continue;
            };
            let Some(rows) = &section.rows else { continue };
            let mut items: Vec<_> = rows
                .iter()
                .filter(|item| {
                    self.includes(item)
                        && crate::list::matches_query(&filter, &item.id, &item.title)
                })
                .collect();
            if self.finder == Finder::List {
                self.s.filters.select_remote(&mut items, |r| status(r).1);
            }
            if self.finder == Finder::Board {
                items.retain(|r| self.s.filters.board.visible(self.row_status(p, r).1));
            }
            if projects.len() > 1 {
                list = list.child(row().child(self.t.mark(&p.name)).child(p.name.clone()));
            }
            if items.is_empty() {
                if section.error.is_none() {
                    list = list.child(line(self.empty(!filter.is_empty())));
                }
                continue;
            }
            match self.finder {
                Finder::Board => list = list.child(self.board(p, &items)),
                Finder::Timeline => {
                    items.sort_by_key(|r| (std::cmp::Reverse(r.effective_idle_days), r.priority));
                    list = list.child(self.cards(p, &items));
                }
                Finder::Graph => list = list.child(self.graph(p, &items)),
                Finder::List | Finder::Backlog => list = list.child(self.cards(p, &items)),
                Finder::Home | Finder::Triage => {}
            }
        }
        list
    }

    fn includes(&self, item: &TicketRow) -> bool {
        match self.finder {
            Finder::Home | Finder::Triage => false,
            Finder::Backlog => item.status == "deferred",
            Finder::Timeline => matches!(item.status.as_str(), "open" | "in_progress"),
            Finder::Board | Finder::List | Finder::Graph => item.status != "deferred",
        }
    }

    fn empty(&self, filtered: bool) -> String {
        if filtered {
            return "No matches. Clear filters.".into();
        }
        let m = self.machine;
        match self.finder {
            Finder::Board => format!("No tickets on this board on {m}."),
            Finder::List => format!("No tickets on {m}."),
            Finder::Graph => format!("No tickets to graph on {m}."),
            Finder::Timeline => format!("No open work on the timeline on {m}."),
            Finder::Backlog => format!("Nothing in Backlog on {m}."),
            Finder::Home | Finder::Triage => String::new(),
        }
    }

    fn board(&self, p: &Project, items: &[&TicketRow]) -> Div {
        let mut lanes = div().flex().gap_2().flex_none();
        for state in crate::list::COLUMNS {
            let lane: Vec<_> = items
                .iter()
                .copied()
                .filter(|item| self.row_status(p, item).1 == state)
                .collect();
            if let Some(first) = lane.first() {
                let ink = self.t.color(state);
                let heading = self
                    .t
                    .lane_title(self.row_status(p, first).0, lane.len(), ink)
                    .flex_none();
                lanes = lanes.child(
                    stack()
                        .flex_1()
                        .min_w(px(210.))
                        .child(heading)
                        .child(self.cards(p, &lane)),
                );
            }
        }
        lanes
    }

    fn graph(&self, p: &Project, items: &[&TicketRow]) -> Div {
        let mut groups = std::collections::BTreeMap::new();
        for &item in items {
            let epic = item
                .parent
                .as_deref()
                .or_else(|| (item.ticket_type == "epic").then_some(item.id.as_str()));
            let (layer, row) = item.graph_position.unwrap_or_default();
            let columns = groups
                .entry(epic)
                .or_insert_with(std::collections::BTreeMap::new);
            columns
                .entry(layer)
                .or_insert_with(Vec::new)
                .push((row, item));
        }
        let mut graph = stack().flex_none();
        for (epic, columns) in groups {
            if let Some(id) = epic {
                graph = graph.child(line(id.to_owned()).text_color(rgb(self.t.identity)));
            }
            let mut lanes = div().flex().gap_2().flex_none();
            for (index, mut nodes) in columns.into_values().enumerate() {
                if index != 0 {
                    lanes = lanes.child(line("→".into()).text_color(rgb(self.t.accent)));
                }
                nodes.sort_by_key(|(row, _)| *row);
                let column: Vec<_> = nodes.into_iter().map(|(_, item)| item).collect();
                lanes = lanes.child(self.cards(p, &column).w(px(264.)));
            }
            graph = graph.child(lanes);
        }
        graph
    }

    fn cards(&self, p: &Project, items: &[&TicketRow]) -> Div {
        let span = items
            .iter()
            .map(|r| r.age_days)
            .max()
            .unwrap_or_default()
            .max(1);
        let mut cards = stack().flex_none();
        for item in items {
            let mut next = self.s.prefs.page.clone();
            next.tickets.decisions = false;
            next.tickets.view = Some(self.finder);
            next.tickets.selection = Some(Selection {
                project: p.key.clone(),
                ticket: item.id.clone(),
                document: None,
            });
            let label = format!("Open {} {}", p.key, item.id);
            cards = cards.child(
                self.card(p, item)
                    .when(self.finder == Finder::Timeline, |d| {
                        d.child(crate::timeline::Timeline::far_track(item, span, self.t))
                    })
                    .map(crate::hit!(label.clone()))
                    .id(gpui::SharedString::from(label))
                    .cursor_pointer()
                    .on_click(self.cx.listener(move |shell, event, _, cx| {
                        if shell.selection.is_click(event) {
                            shell.machine_page(next.clone(), cx);
                        }
                    })),
            );
        }
        cards
    }

    fn backlog_actions(&self, project: &Project, item: &TicketRow) -> Div {
        let target = (item.backlogged == Some(true)
            && self.s.prefs.page.project.as_ref() == Some(&project.key))
        .then(|| self.shell.machines.work_control(&item.id))
        .flatten();
        let label = if item.ticket_type == "epic" {
            "Bring back epic"
        } else {
            "Bring back"
        };
        let primary = target.map(|target| {
            div()
                .id("bring-back-hit")
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(target.button(label, "bring_back", self.t, self.cx))
        });
        trailing_desk_footer(
            &format!("far-backlog-{}", project.key),
            &item.id,
            div().children(primary),
            vec![Item::copy(&item.id)],
            None,
            self.t,
            self.cx.weak_entity(),
        )
        .w(px(160.))
        .flex_none()
    }

    fn card(&self, project: &Project, item: &TicketRow) -> Div {
        let t = self.t;
        let (label, state) = self.row_status(project, item);
        let ink = t.color(state);
        // Unlike Local's virtual list, these cards are laid out in full each frame.
        let pane = crate::selection::Pane::Board;
        let line = |text| super::text_line(pane, self.cx, text);
        if self.finder == Finder::List {
            return row()
                .py_1()
                .flex_none()
                .child(t.state_mark(state))
                .child(
                    stack()
                        .gap_0()
                        .min_w_0()
                        .flex_1()
                        .child(line(item.title.clone()))
                        .child(line(item.id.clone()).text_xs().text_color(rgb(t.muted))),
                )
                .child(line(label.into()).text_color(rgb(ink)))
                .child(pane.plain(self.cx, format!("P{}", item.priority)))
                .child(pane.plain(self.cx, format!("Age {}d", item.age_days)));
        }
        let mut card = stack()
            .p_2()
            .rounded_md()
            .bg(rgb(t.surface))
            .flex_none()
            .when(self.finder == Finder::Board, |el| {
                el.gap_0().border_l_2().border_color(rgb(ink))
            })
            .child(
                row()
                    .child(t.state_mark(state))
                    .child(t.pill(ink).child(pane.plain(self.cx, label)))
                    .child(line(item.id.clone()))
                    .child(div().flex_1())
                    .child(
                        div()
                            .map(crate::hit!(format!("priority {}", item.id)))
                            .child(pane.plain(self.cx, format!("P{}", item.priority))),
                    )
                    .when(self.finder == Finder::Backlog, |d| {
                        d.child(self.backlog_actions(project, item))
                    }),
            )
            .child(line(item.title.clone()).text_size(px(14.)));
        if !item.blocked_by.is_empty() {
            card = card.child(
                line(format!("Blocked by {}", item.blocked_by.join(", "))).text_color(rgb(ink)),
            );
        }
        if self.finder == Finder::Graph {
            if let Some(parent) = &item.parent {
                card = card.child(line(format!("↳ {parent}"))).ml_3();
            }
            for edge in &item.foreign {
                card = card.child(line(format!(
                    "{} · {}",
                    edge.id,
                    edge.status.as_deref().unwrap_or("Unavailable")
                )));
            }
        }
        if self.finder == Finder::Timeline {
            let idle = item.effective_idle_days.map_or_else(
                || "Idle time unknown".into(),
                |d| {
                    format!(
                        "Idle {d} days · {}",
                        item.idle_basis.as_deref().unwrap_or("unknown source")
                    )
                },
            );
            card = card.child(
                line(format!("{} → {} · {idle}", item.created, item.today))
                    .text_color(rgb(t.muted)),
            );
        }
        card
    }
}

fn status(item: &TicketRow) -> (&'static str, Work) {
    match item.state.as_str() {
        _ if item.status == "deferred" => ("Backlog", Work::Blocked),
        "building" => ("Building", Work::Building),
        "blocked" => ("Blocked", Work::Blocked),
        "closed" => ("Done", Work::Closed),
        _ => ("Ready", Work::Ready),
    }
}
