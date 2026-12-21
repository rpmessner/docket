use super::{Diagram, Event, Shell, State, Theme, Viewport};
use docket_core::graph::OutsideBlocker;
use gpui::{Div, SharedString, div, prelude::*, rgb};

use crate::overview::Origin;

impl Shell {
    pub(crate) fn follow_graph_blocker(
        &mut self,
        source: &str,
        ticket: &str,
    ) -> Result<(), String> {
        let g = &self.graph;
        let d = g
            .diagrams()
            .iter()
            .find(|d| d.id == source)
            .ok_or("Unknown epic.")?;
        let visible = if g.on_map() {
            g.map.includes(d.summary.group)
        } else {
            g.diagram().is_some_and(|current| current.id == source)
        };
        if !self.screen.graph() || !self.finder_visible() || !visible {
            return Err("Show the waiting epic in Graph first.".into());
        }
        let (index, target) = d
            .summary
            .blockers
            .iter()
            .find(|b| b.ticket == ticket)
            .and_then(|b| g.destination(b))
            .ok_or("No local epic link for this blocker.")?;
        let event = if g.map.includes(target.summary.group) {
            Event::FollowVisible
        } else {
            Event::FollowHidden
        };
        self.move_graph(event, index, g.map.filter, Some(source))
    }

    pub(crate) fn graph_back(&mut self) -> Result<(), String> {
        let g = &self.graph;
        if !self.screen.graph() || !self.finder_visible() {
            return Err("Open Graph first.".into());
        }
        let Some(origin) = g.map.history.last() else {
            if g.on_map() && g.many_epics() {
                return self.move_graph(Event::GraphTab, g.current, g.map.filter, None);
            }
            return self.epic_map(None, None);
        };
        let index = g.diagrams().iter().position(|d| d.id == origin.id);
        let event = if origin.mode == State::Focus && index.is_some() {
            Event::BackFocus
        } else {
            Event::BackMap
        };
        self.move_graph(event, index.unwrap_or(g.current), g.map.filter, None)
    }
}

impl Viewport {
    fn destination(&self, blocker: &OutsideBlocker) -> Option<(usize, &Diagram)> {
        if blocker.repo.is_some() {
            return None;
        }
        let epic = blocker.epic.as_ref()?;
        self.diagrams()
            .iter()
            .enumerate()
            .find(|(_, d)| &d.id == epic)
    }

    pub(super) fn save_origin(&mut self, mode: State, source: &str) {
        self.map.history.push(Origin {
            mode,
            id: source.to_owned(),
            offset: self.map.scroll.offset(),
            expanded: self.map.expanded.clone(),
            camera: self.framing,
        });
    }

    pub(super) fn restore_origin(&mut self, index: usize) {
        if let Some(origin) = self.map.history.pop() {
            self.map.scroll.set_offset(origin.offset);
            self.map.expanded = origin.expanded;
            self.map.highlight = Some(origin.id);
            self.current = index;
            self.selected = None;
            self.framing = origin.camera;
        }
    }

    pub(in crate::graph) fn back_link(&self, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        let origin = self.map.history.last()?;
        let name = self
            .diagrams()
            .iter()
            .find(|d| d.id == origin.id)
            .map_or(&origin.id, |d| &d.title);
        Some(
            div().px_4().flex_none().text_sm().child(
                div()
                    .id("graph-back")
                    .map(crate::hit!("graph-back"))
                    .text_color(rgb(t.accent))
                    .underline()
                    .cursor_pointer()
                    .flex()
                    .gap_2()
                    .child(format!("Back to {name}"))
                    .map(|row| crate::number::reveal(row, &origin.id, false, t))
                    .on_click(cx.listener(|s, _, _, cx| {
                        drop(s.graph_back());
                        cx.notify();
                    })),
            ),
        )
    }

    pub(crate) fn highlighted_epic(&self) -> Option<String> {
        self.on_map().then(|| self.map.highlight.clone()).flatten()
    }

    pub(crate) fn graph_blockers(
        &self,
    ) -> std::collections::BTreeMap<String, Vec<docket_wire::GraphBlocker>> {
        self.diagrams()
            .iter()
            .map(|d| {
                (
                    d.id.clone(),
                    d.summary
                        .blockers
                        .iter()
                        .map(|b| docket_wire::GraphBlocker {
                            ticket: b.ticket.clone(),
                            title: b.title.clone(),
                            epic: b.epic.clone(),
                            epic_title: b.epic_title.clone(),
                            repo: b.repo.clone(),
                            resolved: b.resolved,
                        })
                        .collect(),
                )
            })
            .collect()
    }

    pub(in crate::graph) fn needs(
        &self,
        d: &Diagram,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        let blockers = &d.summary.blockers;
        let first = blockers.first()?;
        let expanded = blockers.len() > 1 && self.map.expanded.as_ref() == Some(&d.id);
        let mut list = div().flex().flex_col().gap_1().min_w_0().text_sm();
        if self.on_map() {
            let mut row = div().flex().gap_2().items_start();
            if !expanded {
                row = row.child(self.blocker_line(d, first, false, t, cx));
            }
            if blockers.len() > 1 {
                let label = if expanded {
                    "Show less".to_owned()
                } else {
                    format!("+{}", blockers.len().saturating_sub(1))
                };
                let id = d.id.clone();
                row = row.child(
                    div()
                        .id("more-blockers")
                        .flex_none()
                        .cursor_pointer()
                        .underline()
                        .text_color(rgb(t.accent))
                        .map(crate::hit!(format!("more-{id}")))
                        .child(label)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            cx.stop_propagation();
                            s.graph.map.expanded = (!expanded).then(|| id.clone());
                            cx.notify();
                        })),
                );
            }
            list = list.child(row);
            if !expanded {
                return Some(list);
            }
        }
        for b in blockers {
            list = list.child(self.blocker_line(d, b, true, t, cx));
        }
        Some(list)
    }

    fn blocker_line(
        &self,
        d: &Diagram,
        b: &OutsideBlocker,
        detail: bool,
        t: Theme,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let project = b
            .repo
            .as_ref()
            .map_or_else(String::new, |name| format!("{name} · "));
        let mut label = format!(
            "Needs {project}{}",
            b.epic_title.as_ref().unwrap_or(&b.ticket)
        );
        if detail {
            if b.epic.is_some() {
                label.push_str(" · ");
                label.push_str(&b.ticket);
            }
            if let Some(title) = &b.title {
                label.push_str(" · ");
                label.push_str(title);
            }
        }
        let source = d.id.clone();
        let ticket = b.ticket.clone();
        let link = self.destination(b).is_some();
        let key = format!("needs-{source}-{ticket}");
        let text = div().min_w_0().map(crate::hit!(key.clone())).child(label);
        div()
            .id(SharedString::from(key))
            .min_w_0()
            .when(detail, Styled::flex_none)
            .map(|el| {
                if link {
                    el.text_color(rgb(t.accent)).cursor_pointer().underline()
                } else {
                    el.text_color(rgb(t.muted)).cursor_default()
                }
            })
            .child(text)
            .when_some(b.epic.as_deref(), |row, id| {
                crate::number::reveal(row.flex().gap_2(), id, false, t)
            })
            .on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                if link {
                    drop(s.follow_graph_blocker(&source, &ticket));
                    cx.notify();
                }
            }))
    }
}
