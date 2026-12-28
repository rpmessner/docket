//! The move review and the controls that select a project's rule source.
use super::{
    Screen,
    draw::{card, heading, muted},
    examples::examples,
    now, template_name,
};
use crate::view::picker::{Shell, Theme, kit, row, stack};
use docket_core::settings::{
    Values,
    store::migration::{Comparison, Handler, Overview, Project},
};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

docket_fsm::machine! {
    states { Overview, Match, Difference, Unavailable }
    events { ShowMatch, ShowDifference, Failed, Back, Confirm, Return }
    effects { WriteMove, WriteReturn }
    refusals { NotAvailable }
    transitions {
        Overview + ShowMatch => Match;
        Overview + ShowDifference => Difference;
        Overview | Match | Unavailable + Failed => Unavailable;
        Match | Difference | Unavailable + Back => Overview;
        Match + Confirm => Overview / [WriteMove];
        Overview + Return => Overview / [WriteReturn];
    }
    refuse {
        Match | Difference | Unavailable + ShowMatch => NotAvailable;
        Match | Difference | Unavailable + ShowDifference => NotAvailable;
        Difference + Failed => NotAvailable;
        Overview + Back => NotAvailable;
        Overview | Difference | Unavailable + Confirm => NotAvailable;
        Match | Difference | Unavailable + Return => NotAvailable;
    }
}

#[derive(Clone)]
pub(super) struct Migration {
    project: Project,
    state: State,
    pub(super) overview: Option<Overview>,
    pub(super) handler: Handler,
    shown: Option<Comparison>,
    error: Option<String>,
}

impl Migration {
    pub(super) fn open(project: Project) -> Self {
        let mut migration = Self {
            project,
            state: State::Overview,
            overview: None,
            handler: Handler::Coordinator,
            shown: None,
            error: None,
        };
        migration.refresh();
        migration
    }

    pub(super) fn refresh(&mut self) {
        match self.project.overview() {
            Ok(overview) => self.overview = Some(overview),
            Err(error) => {
                self.overview = None;
                self.error = Some(error.to_string());
            }
        }
        self.handler = self.project.handler(now()).unwrap_or(Handler::Coordinator);
    }

    pub(super) fn comparing(&self) -> bool {
        self.state != State::Overview
    }

    pub(super) fn may_return(&self) -> bool {
        matches!(self.overview, Some(Overview::MayReturn { .. }))
    }

    pub(super) fn compare(screen: &mut Screen) {
        let Some(m) = &mut screen.migration else {
            return;
        };
        if m.comparing() || !matches!(m.overview, Some(Overview::UsesType { .. })) {
            return;
        }
        m.error = None;
        let event = match m.project.compare(now()) {
            Ok(shown) => {
                let can_confirm = shown.can_confirm();
                m.shown = Some(shown);
                if can_confirm {
                    Event::ShowMatch
                } else {
                    Event::ShowDifference
                }
            }
            Err(error) => {
                m.error = Some(error.to_string());
                Event::Failed
            }
        };
        if let Ok(next) = step(m.state, event) {
            m.state = next.to;
        }
    }

    pub(super) fn back(screen: &mut Screen) {
        if let Some(m) = &mut screen.migration
            && let Ok(next) = step(m.state, Event::Back)
        {
            m.state = next.to;
            m.shown = None;
            m.error = None;
            m.refresh();
        }
    }

    pub(super) fn confirm(screen: &mut Screen) {
        let Some(m) = &mut screen.migration else {
            return;
        };
        let (Ok(next), Some(shown)) = (step(m.state, Event::Confirm), &m.shown) else {
            return;
        };
        if !next.effects.contains(&Effect::WriteMove) {
            return;
        }
        match m.project.confirm(shown, now()) {
            Ok(()) => {
                m.state = next.to;
                m.shown = None;
                m.error = None;
            }
            Err(error) => {
                m.error = Some(error.to_string());
                if let Ok(failed) = step(m.state, Event::Failed) {
                    m.state = failed.to;
                }
            }
        }
        if !m.comparing() {
            screen.reload();
        }
    }

    pub(super) fn return_to_type(screen: &mut Screen) {
        let Some(m) = &mut screen.migration else {
            return;
        };
        if !m.may_return() {
            return;
        }
        let Ok(next) = step(m.state, Event::Return) else {
            return;
        };
        for effect in next.effects {
            if *effect == Effect::WriteReturn {
                m.error = m
                    .project
                    .return_to_type(now())
                    .err()
                    .map(|error| error.to_string());
            }
        }
        m.state = next.to;
        screen.reload();
    }
}

fn title(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

pub(super) const fn handler_name(handler: Handler) -> &'static str {
    match handler {
        Handler::Runner => "Runner",
        Handler::Coordinator => "Coordinator",
    }
}

fn compare_button(t: Theme, cx: &mut Context<Shell>) -> gpui::Stateful<Div> {
    kit::primary(
        t,
        "move-compare",
        "Compare before and after".into(),
        kit::State::Rest,
    )
    .map(crate::hit!("Compare before and after"))
    .on_click(cx.listener(|shell, _, _, cx| shell.with_settings(cx, Migration::compare)))
}

pub(super) fn inline_status(t: Theme, m: &Migration, cx: &mut Context<Shell>) -> Option<Div> {
    match m.overview? {
        Overview::UsesType { .. } => Some(
            row()
                .gap_3()
                .child(muted(t, "Not moved"))
                .child(compare_button(t, cx)),
        ),
        Overview::MayReturn { .. } => Some(muted(
            t,
            m.error.as_deref().unwrap_or("Uses settings").to_owned(),
        )),
        Overview::Finished => None,
    }
}

pub(super) fn status(t: Theme, m: &Migration, cx: &mut Context<Shell>) -> Option<Div> {
    let (label, detail, compare) = match m.overview? {
        Overview::Finished => return None,
        Overview::MayReturn { remaining } => (
            "Uses settings",
            format!(
                "{remaining} {}. You can return to the type until all projects have moved.",
                if remaining == 1 {
                    "project still uses its type"
                } else {
                    "projects still use their types"
                }
            ),
            false,
        ),
        Overview::UsesType { .. } => (
            "Not moved",
            "This project still uses its type. Compare before you decide whether to move it."
                .to_owned(),
            true,
        ),
    };
    Some(
        div().px_4().pt_3().child(
            card(t)
                .max_w(px(1136.))
                .child(
                    row()
                        .gap_3()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(label))
                        .child(div().flex_1().child(detail))
                        .when(compare, |d| d.child(compare_button(t, cx))),
                )
                .children(m.error.as_ref().map(|error| muted(t, error.clone()))),
        ),
    )
}

fn columns(t: Theme, label: &'static str, before: String, after: String) -> Div {
    let differs = before != after;
    row()
        .gap_4()
        .items_start()
        .px_4()
        .py_3()
        .border_t_1()
        .border_color(rgb(t.border))
        .when(differs, |d| d.bg(rgb(t.wash(t.colors[2], 10))))
        .child(
            div()
                .w(px(220.))
                .flex_none()
                .font_weight(FontWeight::SEMIBOLD)
                .child(label),
        )
        .child(div().flex_1().min_w_0().child(before))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .when(differs, |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(after),
        )
}

fn skip_trial(c: &Comparison) -> bool {
    use docket_core::rules::{Stage, Ticket, answer};
    let visual = Ticket {
        visual: true,
        ..Ticket::default()
    };
    answer(&c.before, visual, None).applies(Stage::TryIt)
        && !answer(&c.after, visual, None).applies(Stage::TryIt)
}

fn table(t: Theme, c: &Comparison) -> Div {
    let before_title = || {
        if c.fallback {
            "Production fallback".to_owned()
        } else {
            format!("{} type", template_name(c.template))
        }
    };
    let after_title = format!("{} settings", template_name(c.settings_template));
    let examples = examples(&Values::of(&c.before), &Values::of(&c.after));
    let checks = ["Small bug fix", "Visual change"]
        .into_iter()
        .zip(examples)
        .map(|(label, example)| {
            let before = example
                .was
                .as_ref()
                .unwrap_or(&example.after)
                .replace("try it", "Try it");
            let mut after = example.after.replace("try it", "Try it");
            if label == "Visual change"
                && skip_trial(c)
                && let Some((stages, approval)) = after.split_once(". ")
            {
                after = format!("{stages}. Try it is skipped. {approval}");
            }
            columns(t, label, before, after)
        });
    let folders = |paths: &[String]| {
        if paths.is_empty() {
            "None".to_owned()
        } else {
            paths.join(" · ")
        }
    };
    let handler = if c.before_handler == Handler::Runner && c.after_handler == Handler::Coordinator
    {
        if c.before == c.after {
            "Coordinator · A setting differs from the template"
        } else {
            "Coordinator · A stage differs from the template"
        }
    } else {
        handler_name(c.after_handler)
    };
    card(t)
        .p_0()
        .gap_0()
        .overflow_hidden()
        .child(
            row()
                .gap_4()
                .items_start()
                .px_4()
                .py_3()
                .child(heading(t, "EXAMPLE CHECKS").w(px(220.)).flex_none())
                .child(
                    stack()
                        .gap_1()
                        .flex_1()
                        .min_w_0()
                        .child(heading(t, "BEFORE · IN USE"))
                        .child(
                            title(before_title())
                                .id("move-before-type")
                                .map(crate::hit!(before_title())),
                        ),
                )
                .child(
                    stack()
                        .gap_1()
                        .flex_1()
                        .min_w_0()
                        .child(heading(
                            t,
                            if c.can_confirm() {
                                "AFTER · IF YOU CONFIRM"
                            } else {
                                "AFTER · BLOCKED"
                            },
                        ))
                        .child(title(after_title)),
                ),
        )
        .children(checks)
        .child(columns(
            t,
            "Extra protected folders",
            folders(&c.before_paths),
            folders(&c.after_paths),
        ))
        .child(columns(
            t,
            "Who runs builds",
            handler_name(c.before_handler).to_owned(),
            handler.to_owned(),
        ))
}

fn detail(c: &Comparison) -> String {
    if c.can_confirm() {
        "This project keeps using its type until you confirm.".into()
    } else if c.differences == ["Try it", "Who runs builds"] && skip_trial(c) {
        "A visual change runs Try it today. The proposed settings would skip it, so the coordinator would run builds instead of the runner.".into()
    } else {
        format!("These rules would change: {}.", c.differences.join("; "))
    }
}

pub(super) fn comparison(t: Theme, s: &Screen, m: &Migration, cx: &mut Context<Shell>) -> Div {
    let mut content = stack().p_4().gap_3().w_full().max_w(px(1168.));
    if let Some(error) = &m.error {
        content = content.child(
            card(t)
                .gap_1()
                .border_l_2()
                .border_color(rgb(t.colors[2]))
                .child(title("Couldn’t move · Not moved"))
                .child(error.clone())
                .child("This project still uses its type."),
        );
    } else if let Some(c) = &m.shown {
        let (label, color) = if c.can_confirm() {
            ("The checks match", t.colors[1])
        } else {
            ("Difference found · Not moved", t.colors[2])
        };
        content = content.child(card(t).gap_1().border_l_2().border_color(rgb(color))
            .child(title(label)).child(div().child(detail(c)))
            .when(c.fallback, |d| d.child(muted(t, if c.template == c.settings_template {
                "We couldn’t read the old type. The current rules fall back to Production, so the settings start there too."
            } else {
                "We couldn’t read the old type. The current rules fall back to Production, but your saved settings use a different template."
            }))))
            .child(table(t, c))
            .child(card(t).child(row().gap_3()
                .child(div().flex_1().child(if c.can_confirm() {
                    "Only this project moves. Running builds finish under their current rules."
                } else { "The project still uses its type. It can move once the rules match." }))
                .when(c.can_confirm(), |d| d.child(kit::primary(t, "move-confirm", "Confirm move".into(), kit::State::Rest)
                    .map(crate::hit!("Confirm move"))
                    .on_click(cx.listener(|shell, _, _, cx| shell.change_rule_source(cx, Migration::confirm)))))));
    }
    stack()
        .gap_0()
        .flex_1()
        .min_h_0()
        .w_full()
        .bg(rgb(t.background))
        .child(
            row()
                .px_4()
                .py_3()
                .gap_3()
                .border_b_1()
                .border_color(rgb(t.border))
                .child(
                    kit::navigation_link(
                        t,
                        "move-compare-back",
                        "Settings".into(),
                        kit::LinkArrow::Back,
                        kit::State::Rest,
                    )
                    .map(crate::hit!("Back from comparison"))
                    .on_click(
                        cx.listener(|shell, _, _, cx| shell.with_settings(cx, Migration::back)),
                    ),
                )
                .child(title(format!("Move to settings · {}", s.name)))
                .child(div().flex_1())
                .child(muted(t, "Project settings")),
        )
        .child(
            div()
                .id("move-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(content),
        )
}
