use super::{Status, Theme};
use gpui::{Div, div, prelude::*, rgb};
use std::collections::BTreeMap;

pub(crate) type Stages = BTreeMap<String, Stage>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Stage {
    label: String,
    off_graph: bool,
}

impl Stage {
    pub(crate) fn new(stage: &str, off_graph: bool) -> Self {
        let label = match stage {
            "review" => "Review",
            "correct" => "Correct",
            "try-it" => "Try it",
            _ => stage,
        };
        Self {
            label: label.to_owned(),
            off_graph,
        }
    }
}

fn label(stage: Option<&Stage>) -> &str {
    stage.map_or("Building", |stage| stage.label.as_str())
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
