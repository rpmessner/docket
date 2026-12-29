//! The all-projects projection of the factory and its unretired builds.
mod arrows;

use crate::{Shell, model::Model, theme::Theme};
use docket_core::factory::{Blueprint, Gate};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};
use std::collections::{BTreeMap, BTreeSet};

use super::stages::Stage;

docket_fsm::machine! {
    states { EpicMap, Flow }
    events { ShowFlow, ShowEpics }
    effects {}
    refusals {}
    transitions {
        EpicMap | Flow + ShowFlow => Flow;
        EpicMap | Flow + ShowEpics => EpicMap;
    }
    refuse {}
}

pub(super) struct View {
    pub(super) mode: State,
    cards: arrows::Cards,
}

impl Default for View {
    fn default() -> Self {
        Self {
            mode: State::EpicMap,
            cards: BTreeMap::new(),
        }
    }
}

const ROWS: [[&str; 4]; 3] = [
    ["select", "prepare", "design", "build"],
    ["publish", "try-it", "correct", "review"],
    ["merge-approval", "integrate", "close-out", ""],
];

struct Build<'a> {
    id: &'a str,
    title: Option<&'a str>,
    stage: Option<&'a Stage>,
}

struct Occupancy<'a> {
    total: usize,
    projects: Vec<String>,
    stages: BTreeMap<&'a str, Vec<Build<'a>>>,
    unstaged: Vec<Build<'a>>,
}

impl<'a> Occupancy<'a> {
    fn read(ids: &'a BTreeSet<String>, model: &'a Model) -> Self {
        let mut result = Self {
            total: ids.len(),
            projects: Vec::new(),
            stages: BTreeMap::new(),
            unstaged: Vec::new(),
        };
        let mut roots = BTreeSet::new();
        for id in ids {
            let mut candidates = model.repos.iter().filter_map(|checkout| {
                let repo = checkout.readable()?;
                Some((&repo.root, repo.get(id)?))
            });
            let matched = candidates.next().filter(|_| candidates.next().is_none());
            let stage = matched.and_then(|(root, _)| {
                roots.insert(root);
                model.stages.get(root)?.get(id)
            });
            let build = Build {
                id,
                title: matched.map(|(_, ticket)| ticket.title.as_str()),
                stage,
            };
            if let Some(stage) = stage.filter(|move_| {
                model.factory.as_ref().is_some_and(|factory| {
                    factory
                        .stages
                        .iter()
                        .any(|definition| definition.key == move_.key)
                })
            }) {
                result.stages.entry(&stage.key).or_default().push(build);
            } else {
                result.unstaged.push(build);
            }
        }
        result.projects = model
            .repos
            .iter()
            .filter(|repo| roots.contains(&repo.root))
            .map(|repo| crate::model::name(&repo.root))
            .collect();
        result
    }

    fn at(&self, key: &str) -> &[Build<'a>] {
        self.stages.get(key).map_or(&[], Vec::as_slice)
    }
}

pub(super) fn toggle(active: bool, t: Theme, cx: &Context<Shell>) -> gpui::Stateful<Div> {
    let (label, event) = if active {
        ("Epic map", Event::ShowEpics)
    } else {
        ("Factory flow", Event::ShowFlow)
    };
    crate::kit::secondary(
        t,
        "factory-flow-mode",
        label.into(),
        crate::kit::State::Rest,
    )
    .ml_auto()
    .h(px(22.))
    .px(px(7.))
    .rounded(px(6.))
    .text_size(px(11.5))
    .on_click(cx.listener(move |shell, _, _, cx| {
        let Ok(next) = step(shell.graph.factory.mode, event);
        shell.graph.factory.mode = next.to;
        cx.notify();
    }))
}

pub(super) fn render(shell: &Shell, t: Theme, cx: &Context<Shell>) -> Div {
    let model = shell.model.as_ref();
    let blueprint = model.and_then(|m| m.factory.as_ref());
    let occupancy = shell
        .factory_builds
        .as_ref()
        .zip(model)
        .map(|(ids, model)| Occupancy::read(ids, model));
    div().flex().flex_col().size_full().min_h_0()
        .child(div().flex().items_center().gap_3().px_4().h(px(42.)).flex_none()
            .border_b_1().border_color(rgb(t.border))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Factory flow"))
            .child(meta(t, "All projects").ml_auto())
            .child(toggle(true, t, cx).ml_0()))
        .child(div().id("factory-scroll").overflow_y_scroll().flex_1().min_h_0()
            .child(div().flex().flex_col().gap_3().p_4().max_w(px(1160.)).mx_auto()
                .child(summary(occupancy.as_ref(), t))
                .when_some(blueprint, |column, blueprint| {
                    column.child(flow_map(blueprint, occupancy.as_ref(), shell.ticket_width() < 800, t, cx))
                })
                .when(blueprint.is_none(), |column| {
                    column.child(meta(t, "Couldn’t read the factory definition. Open the epic map to see tickets by project."))
                })
                .children(occupancy.as_ref().map(|data| unstaged(&data.unstaged, t)))))
}

fn label(key: &str) -> String {
    match key {
        "try-it" => "Try it".into(),
        "merge-approval" => "Merge approval".into(),
        _ => {
            let mut chars = key.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        }
    }
}

fn meta(t: Theme, text: impl Into<gpui::SharedString>) -> Div {
    div().text_sm().text_color(rgb(t.muted)).child(text.into())
}

fn count(t: Theme, n: Option<usize>) -> Div {
    let occupied = n.is_some_and(|n| n > 0);
    div()
        .flex_none()
        .min_w(px(18.))
        .text_center()
        .line_height(px(19.))
        .px_1()
        .rounded_md()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .bg(rgb(if occupied { t.well } else { t.background }))
        .text_color(rgb(if occupied { t.foreground } else { t.muted }))
        .child(n.map_or_else(|| "–".into(), |n| n.to_string()))
}

fn summary(data: Option<&Occupancy<'_>>, t: Theme) -> Div {
    let Some(data) = data else {
        return meta(
            t,
            "Live builds are unavailable. The map will update when Herdr reconnects.",
        );
    };
    if data.total == 0 {
        return meta(t, "No live builds across projects.");
    }
    let busiest = data.stages.iter().max_by_key(|(_, builds)| builds.len());
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .gap_x_3()
                .gap_y_1()
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!(
                            "{} live {}",
                            data.total,
                            if data.total == 1 { "build" } else { "builds" }
                        )),
                )
                .when(!data.projects.is_empty(), |row| {
                    row.child(meta(t, data.projects.join(" · ")))
                }),
        )
        .children(busiest.map(|(key, builds)| {
            meta(t, format!("Most builds: {} · {}", label(key), builds.len()))
        }))
}

fn unstaged(builds: &[Build<'_>], t: Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_1()
        .px_3()
        .py_2()
        .border_1()
        .border_color(rgb(t.border))
        .rounded_md()
        .bg(rgb(t.chrome))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Unstaged")
                .child(count(t, Some(builds.len()))),
        )
        .when(!builds.is_empty(), |row| {
            row.child(meta(t, "No matching factory stage."))
        })
        .children(builds.iter().map(|build| {
            div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .gap_x_2()
                .text_sm()
                .child(
                    meta(t, build.id.to_owned()).map(crate::hit!(format!("Unstaged {}", build.id))),
                )
                .children(build.title.map(str::to_owned))
                .children(off_graph(build, t))
        }))
}

fn flow_map(
    blueprint: &Blueprint,
    data: Option<&Occupancy<'_>>,
    narrow: bool,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    let stages: BTreeMap<_, _> = blueprint
        .stages
        .iter()
        .map(|stage| (stage.key.as_str(), stage))
        .collect();
    let spare: Vec<_> = stages
        .keys()
        .copied()
        .filter(|key| !ROWS.iter().flatten().any(|slot| slot == key))
        .collect();
    let rows = ROWS.iter().map(<[_; 4]>::as_slice).chain(spare.chunks(4));
    let arrows = arrows::Layout::new(&stages);
    let grid = div()
        .relative()
        .flex()
        .flex_col()
        .min_w(px(490.))
        .gap(px(arrows::GAP))
        .children(rows.map(|row| {
            div()
                .flex()
                .gap(px(arrows::GAP))
                .children((0..4).map(|column| {
                    let cell = div().flex_1().min_w_0().flex().flex_col();
                    let Some(stage) = row.get(column).and_then(|key| stages.get(key)) else {
                        return cell;
                    };
                    let builds = data.map(|data| data.at(&stage.key));
                    arrows::measure(&stage.key, cell.child(card(stage, builds, narrow, t)), cx)
                }))
        }))
        .child(arrows.paint(t, cx));
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_x_3()
                .child(meta(
                    t,
                    "Arrows connect stages. Each ticket sits at its current stage.",
                ))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(t.colors[0]))
                        .child("◆ Owner gate"),
                ),
        )
        .child(
            div()
                .id("factory-map-horizontal")
                .overflow_x_scroll()
                .child(grid),
        )
        .child(other_routes(blueprint, &arrows, t))
}

fn card(
    stage: &docket_core::factory::Stage,
    builds: Option<&[Build<'_>]>,
    narrow: bool,
    t: Theme,
) -> Div {
    let name = label(&stage.key);
    let n = builds.map(<[_]>::len);
    div()
        .flex_1()
        .min_w_0()
        .min_h(px(if narrow { 112. } else { 86. }))
        .rounded_md()
        .border_1()
        .px_2()
        .py_2()
        .border_color(rgb(t.border))
        .bg(rgb(if n.is_some_and(|n| n > 0) {
            t.surface
        } else {
            t.background
        }))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap_1()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child(div().min_w_0().line_height(px(17.)).child(name))
                .child(count(t, n)),
        )
        .children(stage.gates.iter().map(|gate| {
            let text = match gate {
                Gate::Go => "◆ Go",
                Gate::DesignPick => "◆ Design pick",
                Gate::ApprovePr => "◆ Approve PR",
            };
            div()
                .text_xs()
                .line_height(px(16.))
                .text_color(rgb(t.colors[0]))
                .map(crate::hit!(text))
                .child(text)
        }))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .children(builds.unwrap_or_default().iter().map(|build| {
                    let chip = div()
                        .max_w_full()
                        .px(px(2.))
                        .rounded_sm()
                        .bg(rgb(t.well))
                        .text_sm()
                        .line_height(px(18.))
                        .map(crate::hit!(format!("{} {}", label(&stage.key), build.id)))
                        .child(build.id.to_owned());
                    if let Some(note) = off_graph(build, t) {
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap_1()
                            .child(chip)
                            .child(note)
                    } else {
                        chip
                    }
                })),
        )
}

fn off_graph(build: &Build<'_>, t: Theme) -> Option<Div> {
    let stage = build.stage.filter(|stage| stage.off_graph)?;
    let text = stage.origin.as_deref().map_or_else(
        || "Off graph".into(),
        |source| format!("Off graph from {}", label(source)),
    );
    Some(
        div()
            .text_xs()
            .line_height(px(16.))
            .text_color(rgb(t.colors[2]))
            .map(crate::hit!(format!("{} {text}", build.id)))
            .child(text),
    )
}

fn other_routes(blueprint: &Blueprint, arrows: &arrows::Layout, t: Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x_3()
        .gap_y_1()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Other routes"),
        )
        .child(meta(t, format!("Start → {}", label(&blueprint.start))))
        .children(blueprint.stages.iter().filter_map(|stage| {
            let extra: Vec<_> = stage
                .next
                .iter()
                .filter(|to| !arrows.contains(&stage.key, to))
                .map(|key| label(key))
                .collect();
            if extra.is_empty() {
                return None;
            }
            let text = format!("{} → {}", label(&stage.key), extra.join(", "));
            Some(div().map(crate::hit!(text.clone())).child(meta(t, text)))
        }))
}
