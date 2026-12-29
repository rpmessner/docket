//! Drawing the settings screen: a steps list, the pane of the selected step, "What will happen",
//! and a bar for what to do with unsaved edits.
use super::{
    RISKS, SIZE_LIMITS, Screen, Step, SyncWork, chosen,
    examples::examples,
    machine::State,
    migration::{self, Migration},
    options, setup, step_differs, template_name,
};
use crate::{
    theme::WarningTone,
    view::picker::{Shell, Theme, kit, row, stack},
};
use docket_core::{
    rules::{Risk, When},
    settings::{
        Choice, Direction, Disagreement, Edit, SyncStatus, Values, store::migration::Overview,
    },
};
use gpui::{Div, FontWeight, Stateful, Window, div, prelude::*, px, rgb};

mod changes;
mod custom_steps;
mod history;
use history::title;

fn pill(t: Theme, text: &str, hue: u32) -> Div {
    div()
        .flex_none()
        .px_1p5()
        .rounded_full()
        .text_size(px(11.))
        .text_color(rgb(t.on(hue)))
        .bg(rgb(hue))
        .child(text.to_owned())
}

/// A quiet badge: it marks a difference from the template without competing with "unsaved".
fn quiet_pill(t: Theme, text: &str) -> Div {
    div()
        .flex_none()
        .px_1p5()
        .rounded_full()
        .text_size(px(11.))
        .text_color(rgb(t.muted))
        .bg(rgb(t.well))
        .child(text.to_owned())
}

struct SyncEmphasisFont(&'static str);
impl gpui::Global for SyncEmphasisFont {}

// Linux can resolve two weights of the bundled variable face to the same glyphs.
fn sync_emphasis(cx: &mut Context<Shell>) -> Div {
    if !cx.has_global::<SyncEmphasisFont>() {
        let ui = crate::theme::ui_font(cx);
        let system = cx.text_system();
        let family = [ui, "Liberation Sans", "Noto Sans", "DejaVu Sans"]
            .into_iter()
            .find(|family| {
                let normal = gpui::font(*family);
                let mut bold = normal.clone();
                bold.weight = FontWeight::BOLD;
                system.resolve_font(&normal) != system.resolve_font(&bold)
            })
            .unwrap_or(ui);
        cx.set_global(SyncEmphasisFont(family));
    }
    div()
        .font_family(cx.global::<SyncEmphasisFont>().0)
        .font_weight(FontWeight::BOLD)
}

pub(super) fn muted(t: Theme, text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .text_color(rgb(t.muted))
        .child(text.into())
}

pub(super) fn card(t: Theme) -> Div {
    stack()
        .p_3()
        .rounded_md()
        .bg(rgb(t.surface))
        .border_1()
        .border_color(rgb(t.border))
}

pub(super) fn heading(t: Theme, text: &str) -> Div {
    div()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(t.muted))
        .child(text.to_owned())
}

fn radio(t: Theme, on: bool) -> Div {
    div()
        .flex_none()
        .size(px(16.))
        .rounded_full()
        .border_1()
        .border_color(rgb(if on { t.accent } else { t.muted }))
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| {
            d.child(div().size(px(8.)).rounded_full().bg(rgb(t.accent)))
        })
}

fn tick(t: Theme, on: bool) -> Div {
    div()
        .flex_none()
        .size(px(16.))
        .rounded_sm()
        .border_1()
        .border_color(rgb(if on { t.accent } else { t.muted }))
        .when(on, |d| d.bg(rgb(t.accent)))
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| {
            d.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(t.on(t.accent)))
                    .child("\u{2713}"),
            )
        })
}

pub(super) const fn step_label(step: Step) -> &'static str {
    match step {
        Step::Go => "Starting work (Go)",
        Step::Design => "Design",
        Step::Review => "Review",
        Step::TryIt => "Try it",
        Step::BeforePullRequest => "Before the pull request",
        Step::Approve => "Approve",
        Step::Install => "Install",
        Step::AfterMergeSteps => "Custom steps",
        Step::Checks => "Checks",
        Step::Releases => "Releases",
    }
}

const fn blurb(step: Step) -> &'static str {
    match step {
        Step::Go => "Which tickets need your Go before a build starts.",
        Step::Design => "Pictures you pick between before a visual change is built.",
        Step::Review => "A second read of the finished change, and fixing what it finds.",
        Step::TryIt => "The change runs and is recorded so you can try it before you Approve.",
        Step::BeforePullRequest => {
            "If a step fails, the pull request doesn’t open and the build goes back for a fix."
        }
        Step::Approve => "When a pull request waits for your Approve.",
        Step::AfterMergeSteps => {
            "If a step fails, the merge stays, the ticket stays open, and Docket tells you."
        }
        Step::Install => {
            "When to install after a merge. Risky changes use the checklist under Approve."
        }
        Step::Checks => {
            "Shows what happens today. These settings come in a later part, so there are no controls yet."
        }
        Step::Releases => {
            "Nothing is released yet. A project gets release settings when it gets a target."
        }
    }
}

/// The one line a step shows in the list when it has no choices to summarise.
const fn list_note(step: Step) -> &'static str {
    match step {
        Step::Install => "No install command",
        Step::Checks => "Shows what happens today",
        Step::Releases => "Nothing is released yet",
        Step::Go
        | Step::Design
        | Step::Review
        | Step::TryIt
        | Step::Approve
        | Step::BeforePullRequest
        | Step::AfterMergeSteps => "",
    }
}

const GROUPS: [(&str, &[Step]); 4] = [
    ("BEFORE THE BUILD", &[Step::Go, Step::Design]),
    (
        "AFTER THE BUILD",
        &[
            Step::Review,
            Step::TryIt,
            Step::BeforePullRequest,
            Step::Approve,
        ],
    ),
    ("AFTER THE MERGE", &[Step::Install, Step::AfterMergeSteps]),
    ("NOT YET HERE", &[Step::Checks, Step::Releases]),
];

impl Screen {
    pub(super) fn step_summary(&self, step: Step, values: &Values) -> &'static str {
        if self.can_choose(step) {
            options(step)
                .get(chosen(step, values))
                .map_or("", |(label, _)| *label)
        } else {
            list_note(step)
        }
    }

    pub(super) fn step_description(&self, step: Step) -> &'static str {
        if step == Step::Install && !self.can_choose(step) {
            "This project has no install command. Nothing installs after a merge."
        } else {
            blurb(step)
        }
    }
}

impl Shell {
    /// The whole screen, in place of the board under the top bar.
    pub(in crate::view) fn settings_screen(
        &mut self,
        t: Theme,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(s) = self.settings.clone() else {
            return div();
        };
        if let Some(m) = &s.migration
            && m.comparing()
        {
            return migration::comparison(t, &s, m, cx);
        }
        let wide = self.size.width >= px(900.);
        let short = self.size.height < px(640.) && s.step.custom_point().is_none();
        let unreadable = s.state == State::CantRead;
        let has_values = !unreadable || s.last_good.is_some();
        let show_list =
            has_values && (wide || (!s.in_step && s.history.is_none() && !s.showing_preview()));
        let show_pane =
            s.history.is_some() || (has_values && (wide || s.in_step || s.showing_preview()));
        let compact = short && !matches!(s.sync, SyncStatus::Synced);
        let mut main = row()
            .min_h_0()
            .items_start()
            .gap_4()
            .px_4()
            .when(compact, Styled::py_1)
            .when(!compact, Styled::py_4);
        if short {
            // Columns take the height left over and clip what does not fit, so the
            // first example under the options stays on screen.
            main = main.items_stretch().overflow_hidden();
        }
        if show_list {
            main = main.child(
                Self::steps_list(t, &s, wide, cx).when(short, |d| d.min_h_0().overflow_hidden()),
            );
        }
        if show_pane {
            main = main.child(Self::pane_column(t, &s, wide, short, cx));
        }
        let layout = stack()
            .gap_0()
            .flex_1()
            .min_h_0()
            .w_full()
            .bg(rgb(t.background))
            .child(Self::settings_header(t, &s, wide, short && wide, cx))
            .children(Self::settings_sync_banner(t, &s, short && wide, cx));
        if s.setup == setup::State::Open {
            return layout.child(setup::panel(t, cx));
        }
        layout
            .children(
                (!s.follows && !unreadable)
                    .then(|| crate::view::picker::project_type::panel(t, &s.root, &s.types, cx))
                    .flatten(),
            )
            .children(s.migration.as_ref().and_then(|m| {
                if unreadable || s.showing_preview() || short && wide {
                    None
                } else {
                    migration::status(t, m, cx)
                }
            }))
            .when(unreadable, |d| d.child(history::read_warning(t, &s, cx)))
            .child(if short && s.history.is_none() && !s.showing_preview() {
                main.flex_1().into_any_element()
            } else {
                // Tall steps (Approve and its examples) scroll under the bar, not past it.
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(main)
                    .into_any_element()
            })
            .when(!unreadable && s.history.is_none(), |d| {
                d.child(Self::settings_bar(t, &s, cx))
            })
    }

    fn settings_header(
        t: Theme,
        s: &Screen,
        wide: bool,
        inline_status: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = s.migration.as_ref().and_then(|m| m.overview);
        let handler = s
            .migration
            .as_ref()
            .map(|m| migration::handler_name(m.handler));
        row()
            .px_4()
            .py_3()
            .gap_3()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(
                kit::navigation_link(
                    t,
                    "settings-back",
                    "Back".into(),
                    kit::LinkArrow::Back,
                    kit::State::Rest,
                )
                .when(view.is_none(), Styled::px_2)
                .map(crate::hit!("Back from settings"))
                .on_click(cx.listener(|s, _, _, cx| s.close_settings(cx))),
            )
            .child(
                stack()
                    .gap_0()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_ellipsis()
                            .child(format!("Settings · {}", s.name)),
                    )
                    .child(Self::settings_source_row(t, s, view, cx)),
            )
            .child(div().flex_1())
            .children(s.migration.as_ref().and_then(|m| {
                (inline_status && s.state != State::CantRead && !s.showing_preview())
                    .then(|| migration::inline_status(t, m, cx))
                    .flatten()
            }))
            .when(wide, |d| {
                d.child(muted(
                    t,
                    format!("{} runs builds", handler.unwrap_or("The coordinator")),
                ))
            })
            .when(s.state != State::CantRead, |d| {
                d.child(Self::settings_sync_badge(t, &s.sync, cx))
            })
            .child(
                kit::navigation_link(
                    t,
                    "settings-history",
                    "History".into(),
                    kit::LinkArrow::Forward,
                    s.history.is_some().into(),
                )
                .px_2()
                .map(crate::hit!("Settings history"))
                .on_click(cx.listener(|s, _, _, cx| s.with_settings(cx, Screen::show_history))),
            )
    }

    fn settings_source_row(
        t: Theme,
        s: &Screen,
        view: Option<Overview>,
        cx: &mut Context<Self>,
    ) -> Div {
        let count = if s.changed == 0 {
            "Nothing changed".to_string()
        } else {
            format!("{} changed", s.changed)
        };
        let line = if s.state == State::CantRead {
            if s.last_good.is_some() {
                format!("Starts from {} · Last good copy", template_name(s.template))
            } else {
                "No readable settings".into()
            }
        } else if s.follows {
            format!("Starts from {} · {count}", template_name(s.template))
        } else {
            count
        };
        let source = Self::type_source(s, view);
        let show_type = !s.follows && s.state != State::CantRead && !s.showing_preview();
        let viewing = s.state == State::Viewing && s.history.is_none();
        row()
            .gap_2()
            .items_center()
            .when(show_type, |d| {
                d.child(Self::type_row(t, s, source.as_deref(), cx))
            })
            .when(!show_type || source.is_none(), |d| d.child(muted(t, line)))
            .when(
                viewing && matches!(view, Some(Overview::MayReturn { .. })),
                |d| {
                    d.child(
                        kit::secondary(t, "move-return", "Return to type".into(), kit::State::Rest)
                            .px_2()
                            .map(crate::hit!("Return to type"))
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.change_rule_source(cx, Migration::return_to_type);
                            })),
                    )
                },
            )
            .when(viewing && s.next_template_version.is_some(), |d| {
                d.child(
                    kit::secondary(
                        t,
                        "settings-template-update",
                        "Preview template update".into(),
                        kit::State::Rest,
                    )
                    .px_2()
                    .map(crate::hit!("Preview template update"))
                    .on_click(cx.listener(|s, _, w, cx| {
                        s.preview_template_update(w, cx);
                    })),
                )
            })
    }

    fn type_source(s: &Screen, overview: Option<Overview>) -> Option<String> {
        let Some(Overview::UsesType { template, fallback }) = overview else {
            return None;
        };
        let name = s.types.type_name(&s.root);
        Some(match (name, fallback) {
            (Some(name), _) => format!("Uses {name} type"),
            (None, false) => format!("Uses {} type", template_name(template)),
            (None, true) => "Uses type · Type could not be read".to_owned(),
        })
    }

    fn settings_sync_badge(t: Theme, status: &SyncStatus, cx: &mut Context<Self>) -> Div {
        let (label, color) = match status {
            SyncStatus::Synced => ("Synced".into(), t.colors[1]),
            SyncStatus::Disagree { settings, .. } => {
                let count = settings.len();
                let name = if count == 1 { "setting" } else { "settings" };
                (
                    format!("{count} {name} to decide"),
                    t.warning_banner(WarningTone::Orange).ink,
                )
            }
            SyncStatus::LocalOnly
            | SyncStatus::NoRepository
            | SyncStatus::Pending
            | SyncStatus::Offline
            | SyncStatus::SyncFailed => (
                "Saved here only".into(),
                t.warning_banner(WarningTone::Amber).ink,
            ),
        };
        row()
            .flex_none()
            .gap_1p5()
            .text_size(px(12.))
            .child(div().size(px(7.)).rounded_full().bg(rgb(color)))
            .child(sync_emphasis(cx).child(label))
    }

    fn settings_sync_banner(
        t: Theme,
        s: &Screen,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        if s.state == State::CantRead {
            return None;
        }
        let (title, detail, tone) = match &s.sync {
            SyncStatus::Synced => return None,
            SyncStatus::LocalOnly => (
                "Settings stay on this machine",
                "This project is registered on this machine only.",
                WarningTone::Amber,
            ),
            SyncStatus::NoRepository => (
                "Settings stay on this machine",
                "Settings stay on this machine until you create the private repository.",
                WarningTone::Amber,
            ),
            SyncStatus::Pending => (
                "Saved here. Not on your other machines yet.",
                "Try again to send these settings to your other machines.",
                WarningTone::Amber,
            ),
            SyncStatus::Offline => (
                "Saved here. Not on your other machines yet.",
                "Try again when this machine is back online.",
                WarningTone::Amber,
            ),
            SyncStatus::SyncFailed => (
                "Couldn't reach your other machines",
                "Saved here; they'll sync when this works again.",
                WarningTone::Amber,
            ),
            SyncStatus::Disagree { .. } => (
                "Two machines changed the same settings",
                "The stricter value applies until you choose which to keep.",
                WarningTone::Orange,
            ),
        };
        let action = if s.sync_job.is_some() {
            kit::State::Disabled
        } else {
            kit::State::Rest
        };
        let copy = if compact {
            row().gap_2()
        } else {
            stack().gap_0()
        };
        let colors = t.warning_banner(tone);
        let mut banner = stack()
            .gap_2()
            .px_3()
            .when(compact, Styled::py_0p5)
            .when(!compact, Styled::py_2)
            .border_l_2()
            .border_color(rgb(colors.ink))
            .rounded_md()
            .bg(rgb(colors.fill))
            .child(
                row()
                    .gap_3()
                    .child(
                        copy.min_w_0()
                            .flex_1()
                            .child(sync_emphasis(cx).text_color(rgb(colors.ink)).child(title))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(colors.detail))
                                    .child(detail),
                            ),
                    )
                    .children(Self::settings_sync_action(t, s, action, compact, cx)),
            );
        if let SyncStatus::Disagree { version, settings } = &s.sync {
            for question in settings {
                banner = banner.child(Self::settings_sync_question(
                    t, question, *version, action, cx,
                ));
            }
        }
        Some(
            div()
                .id("settings-sync-banner")
                .mx_4()
                .when(compact, Styled::mt_1)
                .when(!compact, Styled::mt_3)
                .flex_none()
                .max_h(if compact { px(112.) } else { px(226.) })
                .overflow_y_scroll()
                .child(banner),
        )
    }

    fn settings_sync_action(
        t: Theme,
        s: &Screen,
        action: kit::State,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        match &s.sync {
            SyncStatus::NoRepository => Some(
                kit::secondary(
                    t,
                    "settings-sync-setup",
                    "Set up the repository".into(),
                    (s.setup == setup::State::Open).into(),
                )
                .when(compact, |button| button.h(px(24.)))
                .map(crate::hit!("Set up the repository"))
                .on_click(
                    cx.listener(|shell, _, _, cx| shell.settings_setup(setup::Event::Open, cx)),
                ),
            ),
            SyncStatus::Pending | SyncStatus::Offline | SyncStatus::SyncFailed => Some(
                kit::secondary(t, "settings-sync-retry", "Try again".into(), action)
                    .map(crate::hit!("Retry settings sync"))
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.run_settings_sync(SyncWork::Publish, cx);
                    })),
            ),
            SyncStatus::LocalOnly | SyncStatus::Synced | SyncStatus::Disagree { .. } => None,
        }
    }

    fn settings_sync_question(
        t: Theme,
        question: &Disagreement,
        version: u32,
        action: kit::State,
        cx: &mut Context<Self>,
    ) -> Div {
        let buttons = [
            (&question.first_machine, Choice::First),
            (&question.second_machine, Choice::Second),
        ]
        .into_iter()
        .enumerate()
        .map(|(side, (machine, choice))| {
            let key = question.key.clone();
            kit::secondary(
                t,
                (
                    gpui::SharedString::from(format!("settings-keep-{key}")),
                    side,
                ),
                format!("Keep {machine}'s"),
                action,
            )
            .map(crate::hit!(format!(
                "Keep {machine}'s {} setting",
                question.setting
            )))
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.run_settings_sync(
                    SyncWork::Answer {
                        version,
                        key: key.clone(),
                        choice,
                    },
                    cx,
                );
            }))
        });
        row()
            .flex_wrap()
            .gap_2()
            .border_t_1()
            .border_color(rgb(t.border))
            .pt_2()
            .child(
                stack()
                    .flex_1()
                    .min_w(px(200.))
                    .gap_0()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(question.setting.clone()),
                    )
                    .child(muted(
                        t,
                        format!(
                            "{}: {} · {}: {} · Applies now: {}",
                            question.first_machine,
                            question.first_value,
                            question.second_machine,
                            question.second_value,
                            question.applies
                        ),
                    )),
            )
            .children(buttons)
    }

    fn steps_list(t: Theme, s: &Screen, wide: bool, cx: &mut Context<Self>) -> Div {
        let mut list = card(t).gap_1().flex_none().when(wide, |d| d.w(px(300.)));
        if !wide {
            list = list.w_full();
        }
        let read_only = s.state == State::CantRead;
        let values = if s.preview.as_ref().is_some_and(|p| p.stale) {
            &s.saved
        } else {
            &s.draft
        };
        for (group, steps) in GROUPS {
            list = list.child(
                heading(t, group)
                    .when(read_only, Styled::pt_1)
                    .when(!read_only, Styled::pt_2),
            );
            for step in steps {
                let step = *step;
                let on = wide && s.step == step;
                let (summary, differs) = if let Some(point) = step.custom_point() {
                    let count = super::custom_steps::at(&s.draft_steps, point).count();
                    (custom_steps::count_label(count), count > 0)
                } else {
                    (
                        s.step_summary(step, values).to_owned(),
                        s.can_choose(step) && step_differs(step, &s.base, values),
                    )
                };
                list = list.child(
                    row()
                        .id((
                            "settings-step",
                            Step::ALL.iter().position(|x| *x == step).unwrap_or(0),
                        ))
                        .map(crate::hit!(format!("Settings step {}", step_label(step))))
                        .px_2()
                        .py_1()
                        .gap_2()
                        .cursor_pointer()
                        .border_l_2()
                        .border_color(rgb(if on { t.accent } else { t.surface }))
                        .when(on, |d| d.bg(rgb(t.wash(t.accent, 10))))
                        .hover(|d| d.bg(rgb(t.wash(t.accent, 10))))
                        .child(
                            stack()
                                .gap_0()
                                .flex_1()
                                .min_w_0()
                                .child(div().child(step_label(step)))
                                .when(!read_only, |d| d.child(muted(t, summary))),
                        )
                        .when(differs && !read_only, |d| d.child(quiet_pill(t, "changed")))
                        .child(muted(t, "\u{203a}"))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.with_settings(cx, |screen| screen.select(step));
                        })),
                );
            }
        }
        list.when(!read_only, |d| {
            d.child(
                muted(
                    t,
                    "Select, prepare, build, publish, merge and close-out always run.",
                )
                .pt_2(),
            )
        })
    }

    fn pane_column(t: Theme, s: &Screen, wide: bool, short: bool, cx: &mut Context<Self>) -> Div {
        let compact = short && !matches!(s.sync, SyncStatus::Synced);
        let mut col = stack()
            .flex_1()
            .min_w_0()
            .max_w(px(820.))
            .when(compact, Styled::gap_2)
            .when(!compact, Styled::gap_3);
        if short {
            col = col.min_h_0();
        }
        if s.history.is_some() {
            return col.child(history::history_pane(t, s, cx));
        }
        if s.showing_preview() {
            return col.child(Self::preview_pane(t, s, cx));
        }
        if !wide {
            col = col.child(
                kit::navigation_link(
                    t,
                    "settings-all",
                    "All steps".into(),
                    kit::LinkArrow::Back,
                    kit::State::Rest,
                )
                .map(crate::hit!("All steps"))
                .on_click(cx.listener(|s, _, _, cx| {
                    s.with_settings(cx, |screen| {
                        screen.in_step = false;
                        screen.close_custom_step();
                    });
                })),
            );
        }
        if s.state == State::CantRead {
            return col.child(history::read_only_pane(t, s));
        }
        if s.state == State::Loading {
            return col.child(muted(t, "Loading settings\u{2026}"));
        }
        let pane = Self::step_pane(t, s, compact, cx);
        col = col.child(if short {
            pane.min_h_0()
                .id("settings-short-options")
                .overflow_y_scroll()
                .into_any_element()
        } else {
            // The column scrolls, so the pane keeps its height instead of shrinking under the
            // examples below it.
            pane.flex_none().into_any_element()
        });
        if s.can_choose(s.step) {
            col = col.child(Self::what_will_happen(t, s, short).flex_none());
        }
        col
    }

    fn step_pane(t: Theme, s: &Screen, compact: bool, cx: &mut Context<Self>) -> Div {
        let step = s.step;
        if let Some(point) = step.custom_point() {
            return custom_steps::pane(t, s, point, cx);
        }
        let mut pane = card(t)
            .when(compact, Styled::gap_1)
            .when(!compact, Styled::gap_3)
            .child(
                div()
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(step_label(step)),
            )
            .child(muted(t, s.step_description(step)));
        if !s.can_choose(step) {
            return pane;
        }
        let template_n = chosen(step, &s.base);
        let draft_n = chosen(step, &s.draft);
        let saved_n = chosen(step, &s.saved);
        for (i, (label, edit)) in options(step).into_iter().enumerate() {
            let on = i == draft_n;
            let edited = on && draft_n != saved_n;
            pane = pane.child(
                row()
                    .id(("settings-choice", i))
                    .map(crate::hit!(format!("Choose {label}")))
                    .gap_2()
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .border_1()
                    .border_color(rgb(if on { t.accent } else { t.border }))
                    .when(on, |d| d.bg(rgb(t.wash(t.accent, 10))))
                    .hover(|d| d.bg(rgb(t.wash(t.accent, 10))))
                    .child(radio(t, on))
                    .child(
                        if step == Step::Install && matches!(edit, Edit::Install(When::Never)) {
                            stack()
                                .gap_0()
                                .flex_1()
                                .child(div().child(label))
                                .child(muted(t, "Nothing installs after a merge."))
                        } else {
                            div().flex_1().child(label)
                        },
                    )
                    .when(!on && i == template_n, |d| {
                        d.child(muted(t, "Template")).child(
                            kit::secondary(
                                t,
                                ("settings-use", i),
                                "Use this".into(),
                                kit::State::Rest,
                            )
                            .px_2()
                            .map(crate::hit!(format!("Use {label}")))
                            .on_click(cx.listener(
                                move |s, _, _, cx| {
                                    s.with_settings(cx, |screen| screen.choose(i));
                                },
                            )),
                        )
                    })
                    .when(edited, |d| d.child(pill(t, "unsaved", t.accent)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.with_settings(cx, |screen| screen.choose(i));
                    })),
            );
        }
        if step == Step::Approve {
            pane = pane.child(Self::risk_rows(t, s, cx));
        }
        pane
    }

    fn risk_rows(t: Theme, s: &Screen, cx: &mut Context<Self>) -> Div {
        let mut rows = stack()
            .gap_1()
            .child(heading(t, "RISKY MEANS ANY OF THESE"));
        for (n, (risk, label)) in RISKS.into_iter().enumerate() {
            let on = s.draft.checklist.ticked.contains(&risk);
            rows = rows.child(
                row()
                    .id(("settings-risk", n))
                    .map(crate::hit!(format!("Risk {label}")))
                    .gap_2()
                    .py_1()
                    .cursor_pointer()
                    .child(tick(t, on))
                    .child(div().child(label))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.with_settings(cx, |screen| screen.toggle_risk(risk));
                    })),
            );
        }
        let limit = s.draft.checklist.size_over;
        let on = s.draft.checklist.ticked.contains(&Risk::Size) && limit.is_some();
        let text = limit.map_or_else(
            || "A pull request over a size".to_owned(),
            |n| format!("A pull request over {n} lines"),
        );
        let template_limit = s.base.checklist.size_over;
        let size_edited = s.draft.checklist.size_over != s.saved.checklist.size_over
            || s.draft.checklist.ticked != s.saved.checklist.ticked;
        let template_text = template_limit.map_or_else(
            || "Template: no limit".to_owned(),
            |n| format!("Template: {n} lines"),
        );
        let mut limits = row()
            .gap_1()
            .items_center()
            .pl_6()
            .child(muted(t, "Limit, in lines:"));
        for (n, lines) in SIZE_LIMITS.into_iter().enumerate() {
            limits = limits.child(
                kit::secondary(
                    t,
                    ("settings-size-limit", n),
                    lines.to_string(),
                    (on && limit == Some(lines)).into(),
                )
                .px_2()
                .map(crate::hit!(format!("Size limit {lines}")))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.with_settings(cx, |screen| screen.set_size(lines));
                })),
            );
        }
        rows.child(
            stack()
                .gap_1()
                .py_1()
                .child(
                    row()
                        .gap_2()
                        .child(
                            row()
                                .id("settings-size")
                                .map(crate::hit!("Risk A pull request over a size"))
                                .gap_2()
                                .cursor_pointer()
                                .child(tick(t, on))
                                .child(div().child(text))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.with_settings(cx, |screen| screen.toggle_risk(Risk::Size));
                                })),
                        )
                        .child(div().flex_1())
                        .when(
                            s.draft.checklist.size_over != template_limit
                                || s.draft.checklist.ticked != s.base.checklist.ticked,
                            |d| {
                                d.child(muted(t, template_text)).child(
                                    kit::secondary(
                                        t,
                                        "settings-size-use",
                                        "Use this".into(),
                                        kit::State::Rest,
                                    )
                                    .px_2()
                                    .map(crate::hit!("Use the template's risks"))
                                    .on_click(cx.listener(
                                        |s, _, _, cx| {
                                            s.with_settings(cx, |screen| {
                                                screen.use_template_size();
                                            });
                                        },
                                    )),
                                )
                            },
                        )
                        .when(size_edited, |d| d.child(pill(t, "unsaved", t.accent))),
                )
                .child(limits),
        )
    }

    fn what_will_happen(t: Theme, s: &Screen, short: bool) -> Div {
        let all = if s.step == Step::Install {
            super::examples::install_examples(&s.saved_rules, &s.draft_rules)
        } else {
            examples(&s.saved_rules, &s.draft_rules)
        };
        let hidden = if short {
            all.len().saturating_sub(1)
        } else {
            0
        };
        let mut c = card(t).gap_2().child(heading(t, "WHAT WILL HAPPEN"));
        for (i, example) in all.iter().enumerate() {
            if short && i > 0 {
                break;
            }
            c = c.child(
                stack()
                    .id(("settings-example", i))
                    .map(crate::hit!(format!("Example {}", example.title)))
                    .gap_0()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(example.title))
                    .child(
                        div()
                            .text_color(rgb(if example.was.is_some() {
                                t.colors[0]
                            } else {
                                t.foreground
                            }))
                            .child(example.after.clone()),
                    )
                    .when_some(example.was.clone(), |d, was| {
                        d.child(muted(t, format!("Was: {was}")))
                    }),
            );
        }
        if hidden > 0 {
            c = c.child(muted(t, format!("{hidden} more examples below")));
        }
        c
    }

    fn preview_pane(t: Theme, s: &Screen, cx: &mut Context<Self>) -> Div {
        let Some(shown) = &s.preview else {
            return muted(t, "Loading the preview\u{2026}");
        };
        let count = shown
            .preview
            .stricter
            .len()
            .saturating_add(shown.preview.looser.len());
        let mut pane = card(t).gap_3().child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(format!(
                    "Preview: {count} change{}",
                    if count == 1 { "" } else { "s" }
                )),
        );
        for (title, sub, lines, hue) in [
            (
                "Stricter: starts now",
                "Applies at once, to builds already running too.",
                &shown.preview.stricter,
                t.needs_you,
            ),
            (
                "Looser: only for builds that start later",
                "Builds already running keep the rules they started with.",
                &shown.preview.looser,
                t.accent,
            ),
        ] {
            if lines.is_empty() {
                continue;
            }
            let mut block = stack()
                .gap_1()
                .pl_3()
                .border_l_2()
                .border_color(rgb(hue))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title)
                        .map(crate::hit!(title)),
                )
                .child(muted(t, sub));
            for line in lines {
                debug_assert!(matches!(
                    line.direction,
                    Direction::Stricter | Direction::Looser
                ));
                block = block.child(div().child(super::say::line_words(line)));
            }
            pane = pane.child(block);
        }
        pane = pane.child(muted(t, shown.effects.note.clone()));
        if s.why.is_some() || s.why_static {
            let field = match &s.why {
                Some(why) => div().child(why.clone()),
                None => div()
                    .border_1()
                    .border_color(rgb(t.accent))
                    .px_2()
                    .py_1()
                    .child(s.why_text.clone()),
            };
            pane = pane.child(
                stack()
                    .gap_1()
                    .child(muted(t, "Why? (optional)"))
                    .child(field),
            );
        }
        let details = shown.restores.map(|from| {
            card(t).gap_1().border_l_2().border_color(rgb(t.accent))
                .child(title(format!("Restore version {from}")).map(crate::hit!(format!("Restore version {from}"))))
                .child(muted(t, format!("Review the differences from version {}. Saving makes version {}; it does not remove any saved versions.", shown.base_version, shown.base_version.saturating_add(1))))
        });
        stack()
            .gap_3()
            .when(shown.stale, |d| d.child(changes::stale_notice(t, shown)))
            .children(changes::conflicts(t, shown, cx))
            .children(details)
            .when_some(shown.template_update.as_ref(), |d, update| {
                d.child(changes::template_impact(t, shown, update))
            })
            .when(!shown.conflicts.is_empty(), |d| {
                d.child(heading(t, "IF YOU KEEP YOUR EDIT"))
            })
            .child(pane)
    }

    /// Leave the preview; off while the save is being written.
    fn keep_button(
        t: Theme,
        label: &'static str,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let state = if busy {
            kit::State::Disabled
        } else {
            kit::State::Rest
        };
        kit::secondary(t, "settings-keep", label.into(), state)
            .px_2()
            .map(crate::hit!(label))
            .on_click(cx.listener(|s, _, _, cx| {
                s.with_settings(cx, Screen::keep_editing);
            }))
    }

    /// "Save", which writes what the preview showed.
    fn save_button(
        t: Theme,
        label: &'static str,
        busy: bool,
        blocked: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let state = if busy {
            kit::State::Busy("Saving\u{2026}")
        } else if blocked {
            kit::State::Disabled
        } else {
            kit::State::Rest
        };
        kit::primary(t, "settings-save", label.into(), state)
            .px_2()
            .map(crate::hit!(if label == "Save" {
                "Save settings"
            } else {
                label
            }))
            .on_click(cx.listener(|s, _, _, cx| s.save_settings(cx)))
    }

    fn settings_bar(t: Theme, s: &Screen, cx: &mut Context<Self>) -> Div {
        let n = s.unsaved_count();
        let mut bar = row()
            .px_4()
            .py_2()
            .gap_3()
            .border_t_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.chrome));
        let discard = kit::secondary(t, "settings-discard", "Discard".into(), kit::State::Rest)
            .px_2()
            .map(crate::hit!("Discard changes"))
            .on_click(cx.listener(|s, _, _, cx| s.with_settings(cx, Screen::discard)));
        let preview = kit::primary(
            t,
            "settings-preview",
            "Preview and save".into(),
            kit::State::Rest,
        )
        .px_2()
        .map(crate::hit!("Preview and save"))
        .on_click(cx.listener(|s, _, w, cx| s.preview_settings(w, cx)));
        match s.state {
            State::Unsaved => {
                bar = bar
                    .child(div().child(format!(
                        "{n} unsaved change{}",
                        if n == 1 { "" } else { "s" }
                    )))
                    .child(div().flex_1())
                    .child(discard)
                    .child(preview);
            }
            State::Failed => {
                let why = s.error.clone().unwrap_or_default();
                bar = bar
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(t.colors[2]))
                            .child(why),
                    )
                    .child(muted(t, "Your changes are still here."))
                    .child(div().flex_1())
                    .child(discard)
                    .child(preview);
            }
            State::Preview | State::Conflict | State::Saving => {
                bar = Self::preview_actions(bar, t, s, cx);
            }
            State::Loading | State::Viewing | State::CantRead => {
                bar = bar.child(muted(t, "No unsaved changes"));
            }
        }
        let special_preview = s
            .preview
            .as_ref()
            .is_some_and(|p| p.stale || p.restores.is_some() || p.template_update.is_some());
        stack()
            .gap_0()
            .child(bar)
            .when(!special_preview, |d| d.child(
                muted(
                    t,
                    "\u{2191} \u{2193} Step   1 2 3 Choose   U Use template   Enter Preview, then Save   D Discard   H History   Esc Back",
                )
                .px_4()
                .py_1()
                .bg(rgb(t.chrome)),
            ))
    }

    fn preview_actions(bar: Div, t: Theme, s: &Screen, cx: &mut Context<Self>) -> Div {
        let (hint, back, save) = if let Some(from) = s.preview.as_ref().and_then(|p| p.restores) {
            (
                format!("Restores version {from} as a new version."),
                "Back to history",
                "Save restore",
            )
        } else if let Some(shown) = s.preview.as_ref().filter(|p| p.template_update.is_some()) {
            (
                format!("Only {} will be updated.", shown.project),
                "Cancel",
                "Apply template update",
            )
        } else {
            (
                "Saving writes exactly what is shown above.".into(),
                "Keep editing",
                "Save",
            )
        };
        let blocked = s.state == State::Conflict;
        let hint = if blocked {
            "Choose which settings to keep.".into()
        } else {
            hint
        };
        bar.child(div().child(hint))
            .child(div().flex_1())
            .child(Self::keep_button(t, back, s.state == State::Saving, cx))
            .child(Self::save_button(
                t,
                save,
                s.state == State::Saving,
                blocked || s.sync_job.is_some(),
                cx,
            ))
    }

    /// "Starts from <type>" and the control that changes it, for a project no settings drive yet.
    fn type_row(t: Theme, s: &Screen, source: Option<&str>, cx: &mut Context<Self>) -> Div {
        let root = &s.root;
        let root_owned = root.clone();
        let open = s.types.is_open(root);
        let text = || source.map_or_else(|| s.types.label(root), str::to_owned);
        let mut line = row().gap_2().child(
            muted(t, text())
                .id("settings-starts-from")
                .map(crate::hit!(text())),
        );
        if s.types.can_change(root) {
            line = line.child(
                kit::secondary(t, "settings-type", "Change type".into(), open.into())
                    .px_2()
                    .map(crate::hit!(format!("Change type for {}", s.name)))
                    .on_click(cx.listener(move |s, _, _, cx| s.toggle_type(&root_owned, cx))),
            );
        }
        line
    }
}
