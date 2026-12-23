use super::{Status, Theme};
use gpui::{Div, div, prelude::*, rgb};
use std::collections::BTreeMap;

pub(crate) type Stages = BTreeMap<String, Stage>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Stage {
    pub(super) key: String,
    pub(super) off_graph: bool,
    pub(super) origin: Option<String>,
}

impl Stage {
    pub(crate) fn new(stage: &str, off_graph: bool, origin: Option<&str>) -> Self {
        Self {
            key: stage.to_owned(),
            off_graph,
            origin: off_graph.then_some(origin).flatten().map(str::to_owned),
        }
    }
}

fn label(stage: Option<&Stage>) -> &str {
    match stage.map(|s| s.key.as_str()) {
        Some("review") => "Review",
        Some("correct") => "Correct",
        Some("try-it") => "Try it",
        Some(key) => key,
        None => "Building",
    }
}

pub(super) fn metadata(stage: Option<&Stage>, id: &str, t: Theme) -> Div {
    let _: &str = id;
    let label = label(stage);
    div()
        .ml_auto()
        .min_w_0()
        .flex()
        .items_center()
        .gap_1()
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(rgb(t.colors[0]))
                .map(crate::hit!(format!("node {id} {label}")))
                .child(label.to_owned()),
        )
        .when(stage.is_some_and(|stage| stage.off_graph), |row| {
            row.child(
                div()
                    .flex_none()
                    .text_color(rgb(t.foreground))
                    .map(crate::hit!(format!("node {id} Off graph")))
                    .child("· Off graph"),
            )
        })
}

#[derive(Default)]
pub(super) struct Counts<'a> {
    stages: BTreeMap<&'a str, usize>,
    off_graph: usize,
}

impl<'a> Counts<'a> {
    pub(super) fn add(&mut self, stage: Option<&'a Stage>) {
        let count = self.stages.entry(label(stage)).or_default();
        *count = count.saturating_add(1);
        if stage.is_some_and(|stage| stage.off_graph) {
            self.off_graph = self.off_graph.saturating_add(1);
        }
    }

    pub(super) fn row(&self, id: &str, t: Theme) -> Option<Div> {
        let _: &str = id;
        if self.stages.is_empty() {
            return None;
        }
        let order = ["Review", "Correct", "Try it", "Building"];
        let ordered = order
            .into_iter()
            .filter_map(|label| self.stages.get(label).map(|count| (label, count)));
        let extras = self
            .stages
            .iter()
            .filter(|(label, _)| !order.contains(label));
        let text = ordered
            .chain(extras.map(|(&label, count)| (label, count)))
            .map(|(label, count)| format!("{count} {label}"))
            .collect::<Vec<_>>()
            .join(" · ");
        Some(
            div()
                .mt_1()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .text_xs()
                .text_color(rgb(t.colors[0]))
                .child(t.state_mark_sized(Status::Building, 11.))
                .child(
                    div()
                        .map(crate::hit!(format!("tile {id} {text}")))
                        .child(text),
                )
                .when(self.off_graph > 0, |row| {
                    let text = format!("{} off graph", self.off_graph);
                    row.child(
                        div()
                            .ml_1()
                            .border_l_1()
                            .border_color(rgb(t.muted))
                            .pl_2()
                            .text_color(rgb(t.foreground))
                            .map(crate::hit!(format!("tile {id} {text}")))
                            .child(text),
                    )
                }),
        )
    }
}
