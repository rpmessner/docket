pub(crate) mod messages;
pub(crate) mod model_defaults;
pub(crate) mod needs_you;
pub(crate) mod panes;
mod picker;
pub(super) use picker::Screen as SettingsScreen;
pub(super) use picker::ticket_rule_words;
pub(super) use picker::{
    Mark, Marks, Picker, adjacent, all_projects_divider, all_projects_tab, fit_tabs, more,
    projects_button, width,
};
pub(crate) mod requests;
mod strip;
use crate::{Event, Shell, State, model, theme::Theme};
use gpui::{Div, Window, div, prelude::*, px, rgb};
pub(super) use strip::Strip;

pub(crate) fn custom_step_limit(seconds: u32) -> String {
    if seconds > 0 && seconds.is_multiple_of(60) {
        format!("{} min", seconds / 60)
    } else {
        format!("{seconds} s")
    }
}

const STUCK_TIP: &str = "See Decisions → Work approvals → Stuck.";

fn footer_width(row: Div, window: &mut Window, cx: &mut Context<Shell>) -> gpui::Pixels {
    use gpui::{AvailableSpace, size};
    let mut probe = row.font_family(crate::theme::font(cx)).into_any_element();
    let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
    probe.layout_as_root(space, window, cx).width.ceil()
}

fn footer_groups(
    panel: Div,
    actions: Div,
    capacity: Div,
    gap: gpui::Pixels,
    fit: FooterFit,
    t: Theme,
) -> Div {
    let panel = panel.h_auto().min_h(px(44.)).py(px(5.)).gap(gap);
    if fit.stacked {
        panel
            .flex_col()
            .items_stretch()
            .child(actions.flex_wrap())
            .child(
                capacity
                    .flex_wrap()
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .pt(px(5.)),
            )
    } else {
        panel
            .justify_between()
            .child(actions.when(!fit.short_title(), Styled::flex_none))
            .child(capacity.flex_none())
    }
}

#[derive(Clone, Copy)]
pub(super) enum FooterLedger {
    Local(usize),
    Far(usize),
}

/// Content width below which the all-projects footer drops to short wording.
const ALL_PROJECTS_FULL_FOOTER_WIDTH: u32 = 1014;

#[derive(Clone, Copy)]
pub(super) enum FooterDensity {
    Legacy,
    Full,
    SearchPath,
    ShortHerdr,
    ShortCapacity,
    CheckinsIcon,
    ShortSlots,
    CountsOnly,
    WholeWords,
    Condensed,
    ShortTitle,
}

#[derive(Clone, Copy)]
pub(super) struct FooterFit {
    pub(super) density: FooterDensity,
    pub(super) measuring: bool,
    pub(super) stacked: bool,
}

impl FooterFit {
    pub(super) const LEGACY: Self = Self {
        density: FooterDensity::Legacy,
        measuring: false,
        stacked: false,
    };

    fn probe(density: FooterDensity) -> Self {
        Self {
            density,
            measuring: true,
            ..Self::LEGACY
        }
    }

    pub(super) fn short_running(self) -> bool {
        matches!(
            self.density,
            FooterDensity::Condensed | FooterDensity::ShortTitle
        )
    }

    pub(super) fn short_title(self) -> bool {
        matches!(self.density, FooterDensity::ShortTitle)
    }

    pub(super) fn measuring_action_floor(self) -> bool {
        self.short_title() && self.measuring
    }

    pub(super) fn short_capacity(self) -> bool {
        matches!(self.density, FooterDensity::ShortCapacity) || self.checkins_icon()
    }

    pub(super) fn checkins_icon(self) -> bool {
        matches!(
            self.density,
            FooterDensity::CheckinsIcon
                | FooterDensity::ShortSlots
                | FooterDensity::CountsOnly
                | FooterDensity::WholeWords
        ) || self.short_running()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct WindowOps {
    pub(crate) close: fn(&mut Window),
    pub(crate) quit: fn(&gpui::App),
    pub(crate) hide: fn(&gpui::App),
    pub(crate) minimize: fn(&Window),
}

impl gpui::Global for WindowOps {}

impl Default for WindowOps {
    fn default() -> Self {
        Self {
            close: Window::remove_window,
            quit: gpui::App::quit,
            hide: gpui::App::hide,
            minimize: Window::minimize_window,
        }
    }
}

impl WindowOps {
    fn current(cx: &gpui::App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
}

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}

fn count_label(count: usize) -> Option<String> {
    match count {
        0 => None,
        1..=9 => Some(count.to_string()),
        _ => Some("9+".into()),
    }
}

pub(crate) fn elapsed_label(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds}s")
    } else {
        format!("{} min", seconds / 60)
    }
}
impl Theme {
    pub(crate) fn dot(self, label: String) -> Div {
        self.pill(self.needs_you).px(px(5.)).child(label)
    }
    pub(super) fn button(
        self,
        id: impl Into<gpui::ElementId>,
        label: String,
        active: bool,
    ) -> gpui::Stateful<Div> {
        let btn = if active {
            crate::kit::primary(self, id, label, crate::kit::State::Rest)
        } else {
            crate::kit::secondary(self, id, label, crate::kit::State::Rest)
        };
        btn.tab_stop(false)
    }
}

impl Shell {
    pub(super) fn observe_dock_badge(
        cx: &mut Context<Self>,
        mut update: impl FnMut(usize) + 'static,
    ) {
        let mut last = None;
        // Observe model notifications rather than paints, including while inactive.
        cx.observe_self(move |shell, _| {
            let count = shell
                .all_counts()
                .into_iter()
                .fold(0, usize::saturating_add);
            if last != Some(count) {
                last = Some(count);
                update(count);
            }
        })
        .detach();
    }

    pub(crate) fn section(root: &std::path::Path, count: usize, t: Theme) -> Div {
        let name = model::name(root);
        div()
            .w_full()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .py_2()
            .bg(rgb(t.surface))
            .border_b_1()
            .border_color(rgb(t.border))
            .map(crate::hit!(format!("Section {name}")))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(name),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child(Theme::count_bracket(count)),
            )
    }
    fn body(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut body = div().flex().flex_1().min_h_0();
        if self.screen.list() {
            body = body.child(self.list_view(t, cx));
        } else if self.screen.backlog() {
            body = body.child(self.backlog_view(t, cx));
        } else if self.screen.triage() {
            body = body.child(self.triage_view(t, cx));
        } else if self.screen.graph() {
            body = body.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .child(self.graph.render(t, self, cx)),
            );
        }
        body
    }
    fn open_repo_badge(&mut self, index: usize, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let [questions, steps, pulls, approvals] = self.project_counts(index);
        let approvals = if self.saved_columns_view() {
            0
        } else {
            approvals
        };
        // Keep approval two clicks away even when other queues have work.
        let event = if pulls > 0 {
            Event::ShowPulls
        } else if questions > 0 {
            Event::ShowQuestions
        } else if steps > 0 {
            Event::ShowSteps
        } else {
            Event::ShowGo
        };
        if self.repo != index || self.all_projects() {
            self.change_repo(index);
            self.navigate(Event::Switch, cx);
        }
        if self.decision_image() {
            drop(self.viewer_event(crate::viewer::Event::Close, None));
        }
        if event == Event::ShowPulls {
            self.begin_visit();
            self.desk.pull = None;
        }
        if event == Event::ShowGo && approvals == 0 && self.project_review_count(index) > 0 {
            self.show_results(cx);
        } else if event != Event::ShowGo || !self.saved_columns_view() {
            self.navigate(event, cx);
        }
    }

    fn repo_button(
        &self,
        t: Theme,
        index: usize,
        repo: &model::Checkout,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let label = model::name(&repo.root);
        let active = index == self.repo && !self.all_projects();
        let n = self.needs_you(index);
        let stalled = repo
            .readable()
            .and_then(|repo| self.project_grant_lapses(repo))
            .is_some();
        let name = if stalled {
            format!("{label} · Stalled")
        } else {
            label.clone()
        };
        let warning = self.window_warning(&repo.root);
        let mut tip = self
            .connection_text(&repo.root, true)
            .map_or_else(|| name.clone(), |text| format!("{name}\n{text}"));
        if let Some(message) = &warning
            && !tip.contains(message)
        {
            tip.push_str("\n\n");
            tip.push_str(message);
        }
        let text = gpui::StyledText::new(label.clone());
        let cell = div()
            .min_w_0()
            .truncate()
            .map(crate::hit!(format!("project text {label}")));
        #[cfg(test)]
        let cell = cell
            .relative()
            .when(
                self.model.as_ref().is_some_and(|m| m.repos.len() <= 5),
                |d| d.map(crate::hit!(label.clone())),
            )
            .when(active, |d| {
                d.child(crate::input_tests::text_target(
                    "selected project",
                    text.layout().clone(),
                ))
            });
        let compact = self.compact_bar();
        let button = crate::kit::rail_tab(t, ("repo", index), name, active, true, compact)
            .when_some(
                self.picker.project_focus.as_ref().filter(|_| active),
                InteractiveElement::track_focus,
            )
            .max_w(self.repo_tab_max_w(n > 0))
            .child(t.mark(&label).map(crate::hit!(format!(
                "project mark {label} {}",
                Theme::monogram(&label)
            ))))
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(tip.clone(), t)).into())
            .relative()
            .map(crate::hit!(format!("repo frame {label}")))
            .map(crate::hit!(label.clone()))
            .child(cell.child(text))
            .when(stalled, |button| {
                button.child(
                    t.state_mark_sized(docket_core::graph::State::Stalled, 13.)
                        .map(crate::hit!(format!("project stalled {label}"))),
                )
            })
            .when(!repo.lists_pulls() || warning.is_some(), |button| {
                button.child(
                    div()
                        .relative()
                        .map(crate::hit!(format!("warning {}", model::name(&repo.root))))
                        .flex_none()
                        .px_0p5()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(t.needs_you))
                        .child("!"),
                )
            });
        let button = button.when_some(count_label(n), |b, count| {
            let dot = t
                .dot(count)
                .map(crate::hit!(format!("repo {index} needs you {n}")))
                .map(crate::hit!(format!(
                    "needs you {}",
                    model::name(&repo.root)
                )));
            b.child(Self::needs_you_button(dot, index, n, t, cx))
        });
        button
            .child(crate::menu::mark(
                cx,
                crate::menu::Subject::Project(repo.root.clone()),
            ))
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.flush_wheel();
                shell.change_repo(index);
                shell.navigate(Event::Switch, cx);
            }))
    }

    fn reader_keys(&self, root: Div, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let reading = self.desk.layout.reading();
        // Restore List navigation on return, not on every redraw while tabbing in the reader.
        if let Some(search) = &self.search {
            let was_reading = w
                .use_keyed_state("list-reader", cx, |_, _| false)
                .update(cx, |previous, _| std::mem::replace(previous, reading));
            if was_reading != reading
                && !search.focus.contains_focused(w, cx)
                && !self.divider_focus.as_ref().is_some_and(|h| h.is_focused(w))
            {
                search.focus.focus(w, cx);
            }
        }
        if !reading || (self.viewer.is_some() && !self.decision_image()) {
            return root;
        }
        if self.search.is_none() {
            // Reclaim focus when the document header (and its focused button) disappears.
            let key = if self.screen.document() {
                "document-focus"
            } else {
                "ticket-focus"
            };
            let focus = self.desk_focus.clone();
            w.use_keyed_state(key, cx, |window, cx| {
                if let Some(focus) = focus {
                    focus.focus(window, cx);
                }
            });
        }
        root.on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, window, cx| {
            if s.backlog
                .editor
                .as_ref()
                .is_some_and(|editor| editor.read(cx).focus.is_focused(window))
                || s.composer_focused(window, cx)
            {
                return;
            }
            if !s.saved_columns_view() && s.first_open_key(e, window, cx) {
                cx.stop_propagation();
                window.prevent_default();
                return;
            }
            if e.keystroke.key == "escape" && !s.divider.dragging() {
                cx.stop_propagation();
                window.prevent_default();
                if s.pairing_ui_open() {
                    s.pairing_cancel(cx);
                    cx.notify();
                } else if !s.first_escape(window, cx) {
                    s.navigate(Event::Close, cx);
                }
            } else if e.keystroke.key == "tab" {
                if e.keystroke.modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            }
        }))
    }
    pub(super) fn compact_footer(&self) -> bool {
        // Allow for both action groups, the stalled chip and the panel gutters.
        self.single_width() < 570
    }

    pub(crate) fn footer_panel(&self, t: Theme) -> Div {
        let compact = self.compact_footer();
        // Follow the top bar (group 2), then the open limit menu (group 4).
        row()
            .tab_group()
            .tab_index(3)
            .tab_stop(false)
            .flex_none()
            .bg(rgb(t.chrome))
            .px(px(if compact { 3. } else { 10. }))
            .h(px(44.))
            .gap(px(if compact { 3. } else { 10. }))
            .text_size(px(12.5))
            .whitespace_nowrap()
            .mx(Theme::inset())
            .on_key_down(crate::kit::tab_key)
            .map(crate::hit!("footer panel"))
    }
    fn local_footer_panel(&self, t: Theme) -> Div {
        self.footer_panel(t)
            .when(self.narrow_window() && !self.compact_footer(), |panel| {
                if self.all_projects() {
                    panel.gap(px(3.)).px(px(4.))
                } else {
                    panel.gap(px(4.)).px(px(7.))
                }
            })
    }

    fn footer(&self, t: Theme, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        if !self.all_projects()
            && let Some(root) = self.checkout_root().filter(|r| self.parked(r))
        {
            let text = format!("{} · Parked", model::name(root));
            return Some(
                t.frame(
                    self.footer_panel(t)
                        .child(crate::connection::message("parked", text, t, cx)),
                    false,
                ),
            );
        }
        if self.watched() {
            let text = self.connection_text(self.checkout_root()?, false)?;
            return Some(
                t.frame(
                    self.footer_panel(t)
                        .child(crate::connection::message("watched", text, t, cx)),
                    false,
                ),
            );
        }
        if !self.all_projects()
            && let Some(root) = self.checkout_root()
        {
            return Some(self.local_footer(root, t, window, cx));
        }
        // From 860 px (the narrow breakpoint) until the full all-projects row
        // fits, use the short capacity wording. The row-measuring probe of the
        // repo footer cannot lay out this footer's selectable status text, so
        // this steps down at a fixed width.
        let fit = if self.all_projects()
            && self.machines.selected.is_none()
            && self.single_width() < ALL_PROJECTS_FULL_FOOTER_WIDTH
        {
            FooterFit {
                density: FooterDensity::ShortCapacity,
                ..FooterFit::LEGACY
            }
        } else {
            FooterFit::LEGACY
        };
        let row = self.footer_row(
            self.local_footer_panel(t)
                .children(self.global_control(t, cx)),
            || FooterLedger::Local(self.footer_stuck_count()),
            fit,
            t,
            cx,
        );
        Some(self.frame_footer(row, t, cx))
    }
    fn local_footer(
        &self,
        root: &std::path::Path,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let stalled = self.footer_stuck_count();
        let scoped = self.has_scoped_footer(root);
        let offline = self.fit_offline_footer(root);
        let offline_without_scope = offline && !scoped;
        let build_row = |fit: FooterFit, (repo_floor, initiative_floor), cx: &Context<Self>| {
            let reserve =
                |line: Div, floor: Option<gpui::Pixels>| line.when_some(floor, Styled::min_w);
            let repo = self
                .connection_controls(root, fit, t, cx)
                .map(|line| reserve(line, repo_floor));
            let initiative = self
                .initiative_line(fit, t, cx)
                .map(|line| reserve(line, initiative_floor));
            let panel = self.local_footer_panel(t);
            if offline_without_scope {
                let panel = panel.when(!self.narrow_window(), |p| p.gap(px(6.)).px(px(6.)));
                return self.footer_row(
                    panel.children(repo),
                    || FooterLedger::Local(stalled),
                    fit,
                    t,
                    cx,
                );
            }
            let gap = px(if self.narrow_window() { 4. } else { 10. });
            let actions = row()
                .min_w_0()
                .gap(gap)
                .children(repo)
                .children(initiative)
                .children(self.stalled_button(stalled, t, cx));
            let capacity_fit = if fit.measuring_action_floor() {
                FooterFit {
                    density: FooterDensity::Condensed,
                    ..fit
                }
            } else {
                fit
            };
            let checkins_fit = if fit.stacked {
                self.checkins_fit(fit)
            } else {
                capacity_fit
            };
            let capacity = row()
                .min_w_0()
                .gap(gap)
                .justify_end()
                .children(self.checkins_footer_trigger(checkins_fit, t, cx))
                .children(self.build_indicator(capacity_fit, t, cx));
            footer_groups(panel, actions, capacity, gap, fit, t)
        };
        // The frame inset and border are not content; only the row has to fit.
        let density = self
            .footer_densities(scoped, offline)
            .iter()
            .copied()
            .find(|&density| {
                let probe = build_row(FooterFit::probe(density), (None, None), cx).mx(px(0.));
                u32::from(footer_width(probe, window, cx)) <= self.single_width()
            })
            .unwrap_or(if offline_without_scope {
                FooterDensity::WholeWords
            } else {
                FooterDensity::ShortTitle
            });
        let fit = FooterFit {
            density,
            ..FooterFit::LEGACY
        };
        let floors = if fit.short_title() {
            let probe = FooterFit::probe(density);
            let minimum = build_row(probe, (None, None), cx).mx(px(0.));
            if u32::from(footer_width(minimum, window, cx)) > self.single_width() {
                return self.frame_footer(
                    build_row(self.stacked_footer_fit(), (None, None), cx),
                    t,
                    cx,
                );
            }
            let repo = self.connection_controls(root, probe, t, cx);
            let initiative = self.initiative_line(probe, t, cx);
            (
                repo.map(|row| footer_width(row, window, cx)),
                initiative.map(|row| footer_width(row, window, cx)),
            )
        } else {
            (None, None)
        };
        self.frame_footer(build_row(fit, floors, cx), t, cx)
    }

    fn stacked_footer_fit(&self) -> FooterFit {
        FooterFit {
            density: if self.compact_footer() {
                FooterDensity::CountsOnly
            } else {
                FooterDensity::ShortCapacity
            },
            stacked: true,
            ..FooterFit::LEGACY
        }
    }

    fn footer_densities(&self, scoped: bool, offline: bool) -> &'static [FooterDensity] {
        use FooterDensity::{
            CheckinsIcon, Condensed, CountsOnly, Full, SearchPath, ShortCapacity, ShortHerdr,
            ShortSlots,
        };
        if offline {
            &[
                Full,
                SearchPath,
                ShortHerdr,
                ShortCapacity,
                CheckinsIcon,
                ShortSlots,
            ]
        } else if self.narrow_window() {
            &[Full, Condensed]
        } else if scoped {
            &[
                ShortCapacity,
                CheckinsIcon,
                ShortSlots,
                CountsOnly,
                Condensed,
            ]
        } else {
            &[
                Full,
                ShortCapacity,
                CheckinsIcon,
                ShortSlots,
                CountsOnly,
                Condensed,
            ]
        }
    }

    pub(crate) fn finish_footer(
        &self,
        footer: Div,
        ledger: impl FnOnce() -> FooterLedger,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let row = self.footer_row(footer, ledger, FooterFit::LEGACY, t, cx);
        self.frame_footer(row, t, cx)
    }

    fn checkins_fit(&self, fit: FooterFit) -> FooterFit {
        if self.narrow_window() && self.repo().is_some_and(|r| r.repo_limit.is_some()) {
            FooterFit {
                density: FooterDensity::CheckinsIcon,
                ..fit
            }
        } else {
            fit
        }
    }

    fn footer_row(
        &self,
        mut footer: Div,
        ledger: impl FnOnce() -> FooterLedger,
        fit: FooterFit,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        if let Some(indicator) = self.build_indicator(fit, t, cx) {
            footer = match ledger() {
                FooterLedger::Local(count) => footer.children(self.stalled_button(count, t, cx)),
                FooterLedger::Far(count) => footer.children(self.stuck_chip(count, t)),
            }
            .child(div().min_w_0().flex_grow(1.))
            .children(self.checkins_footer_trigger(self.checkins_fit(fit), t, cx))
            .child(indicator);
        }
        footer
    }

    fn frame_footer(&self, mut footer: Div, t: Theme, cx: &Context<Self>) -> Div {
        if self.machines.selected.is_none()
            && let Some(notice) = self.launch_notice(t, cx)
        {
            let compact = self.compact_footer();
            footer = div()
                .flex()
                .flex_col()
                .flex_none()
                .mx(Theme::inset())
                .bg(rgb(t.chrome))
                .text_size(px(12.5))
                .pb(px(6.))
                .child(footer.mx(px(0.)))
                .child(div().px(px(if compact { 3. } else { 10. })).child(notice));
        }
        if let Some(warning) = self.grant_lapse_warning(t) {
            footer = div()
                .flex()
                .flex_col()
                .flex_none()
                .mx(Theme::inset())
                .bg(rgb(t.chrome))
                .overflow_hidden()
                .child(footer.mx(px(0.)))
                .child(warning);
        }
        let controls = t.frame(footer, false);
        let Some(reason) = self.coordinator_guard_error() else {
            return controls;
        };
        let (fill, edge, _) = t.badge_tinted(t.colors[2]);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(5.))
            .child(
                div()
                    .id("agy-coordinator-guard-error")
                    .map(crate::hit!(reason.to_owned()))
                    .mx(Theme::inset())
                    .min_w_0()
                    .whitespace_normal()
                    .border_l_2()
                    .border_color(rgb(edge))
                    .bg(rgb(fill))
                    .px(px(12.))
                    .py(px(8.))
                    .text_size(px(13.))
                    .child(reason.to_owned()),
            )
            .child(controls)
    }

    fn grant_lapse_warning(&self, t: Theme) -> Option<Div> {
        if self.all_projects() {
            return None;
        }
        let repo = self.repo()?;
        let lapse = self.project_grant_lapses(repo)?;
        let noun = if lapse.count == 1 { "grant" } else { "grants" };
        let text = format!(
            "{} · {} {noun} ran out unused",
            model::name(&repo.root),
            lapse.count
        );
        let state = docket_core::graph::State::Stalled;
        let ink = t.color(state);
        let detail = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(div().map(crate::hit!(text.clone())).child(text))
            .when_some(lapse.launch_failure_reason.as_deref(), |detail, reason| {
                let text = format!("Launcher refused: {reason}");
                let tip = text.clone();
                detail.child(
                    div()
                        .id("grant-lapse-reason")
                        .text_size(px(12.))
                        .text_color(rgb(t.muted))
                        .line_clamp(2)
                        .text_ellipsis()
                        .map(crate::hit!(text.clone()))
                        .child(text)
                        .tooltip(move |_, cx| {
                            cx.new(|_| crate::connection::Tip(tip.clone(), t)).into()
                        }),
                )
            });
        Some(
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .border_t_1()
                .border_color(rgb(t.border))
                .bg(rgb(t.wash(ink, 9)))
                .when(!self.narrow_window(), |row| {
                    row.ml_auto().w(px(432.)).max_w_full().border_l_1()
                })
                .px(px(10.))
                .py(px(8.))
                .text_size(px(13.))
                .whitespace_normal()
                .child(t.state_mark_sized(state, 14.).mt(px(2.)))
                .child(detail),
        )
    }

    fn footer_stuck_count(&self) -> usize {
        self.ticket_scope_stuck_count()
    }

    fn stalled_button(
        &self,
        count: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        if count == 0 {
            return None;
        }
        let state = docket_core::graph::State::Stalled;
        let ink = t.color(state);
        let label = format!("{count} stuck");
        let tiny = self.single_width() < 300;
        let chip = div()
            .id("stalled")
            .role(gpui::Role::Button)
            .aria_label(label.clone())
            .focusable()
            .tab_stop(true)
            .cursor_pointer()
            .flex_none()
            .h(px(26.))
            .px(px(if tiny {
                1.
            } else if self.compact_footer() {
                2.
            } else if self.narrow_window() {
                if self.all_projects() { 4. } else { 5. }
            } else {
                8.
            }))
            .flex()
            .items_center()
            .gap_1()
            .rounded(px(4.))
            .border_1()
            .border_color(rgb(t.control_border()))
            .bg(rgb(t.wash(ink, 15)))
            .text_color(rgb(ink))
            .text_size(px(11.5))
            .hover(move |d| d.bg(rgb(t.wash(ink, 25))))
            .focus_visible(move |d| crate::kit::ring(d, t))
            .map(crate::hit!(label.clone()))
            .map(crate::hit!("stalled chip"))
            .when(!tiny, |button| button.child(t.state_mark_sized(state, 12.)));
        #[cfg(test)]
        let (chip, label) = {
            let text = gpui::StyledText::new(label);
            let probe = crate::input_tests::text_target("stalled label", text.layout().clone());
            (chip.child(probe), text)
        };
        Some(
            chip.child(label)
                .tooltip(move |_, cx| {
                    cx.new(|_| crate::connection::Tip("Open Home at the top".into(), t))
                        .into()
                })
                .on_click(cx.listener(|shell, _, _, cx| shell.home_from_footer(cx))),
        )
    }

    fn stuck_chip(&self, count: usize, t: Theme) -> Option<gpui::Stateful<Div>> {
        if count == 0 {
            return None;
        }
        let label = format!("{count} stuck");
        let ink = t.color(docket_core::graph::State::Blocked);
        let chip = t
            .pill(ink)
            .id("stuck")
            .flex_none()
            .h(px(26.))
            .text_size(px(11.5))
            .px(px(if self.compact_footer() { 4. } else { 8. }))
            .map(crate::hit!(label.clone()));
        #[cfg(test)]
        let (chip, label) = {
            let text = gpui::StyledText::new(label);
            let probe = crate::input_tests::text_target("stuck label", text.layout().clone());
            (chip.child(probe), text)
        };
        Some(chip.child(label).tooltip(move |_, cx| {
            cx.new(|_| crate::connection::Tip(STUCK_TIP.into(), t))
                .into()
        }))
    }
}
fn code_header(link: &docket_core::CodeLink, t: Theme) -> Div {
    let path = &link.configured;
    let header = row().flex_wrap().text_sm().px_3().py_1();
    let label = |s| div().text_color(rgb(t.muted)).child(s);
    if let Err(reason) = link.checkout {
        let (message, hint) = if reason == docket_core::LinkError::Unreadable {
            (
                format!("Can’t read code repo: {path}"),
                "Check folder permissions.",
            )
        } else {
            (
                format!("Code repo not found: {path}"),
                "Check the path in docket.toml.",
            )
        };
        return header
            .map(crate::hit!(message.clone()))
            .child(div().text_color(rgb(t.needs_you)).child(message))
            .child(label(hint));
    }
    header
        .map(crate::hit!(format!(
            "Code repo {path} · Work branch {}",
            link.branch
        )))
        .child(label("Code repo"))
        .child(path.clone())
        .child(label("·"))
        .child(label("Work branch"))
        .child(link.branch.clone())
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui_font = crate::theme::font(cx);
        let start = std::time::Instant::now();
        self.popup.frame(window, cx);
        if self.size != window.viewport_size() {
            self.popup.dismiss();
            self.size = window.viewport_size();
            self.resize_desk();
            self.record(docket_wire::Detail::Resize {
                size: self.state().size,
            });
        }
        self.scale = window.scale_factor();
        self.appearance = docket_platform::THEME_SOURCE.appearance(window.appearance());
        self.picker.prepare_tabs(cx);
        self.prepare_request_menu(window, cx);
        self.sync_update_saving(cx);
        let t = self
            .model
            .as_ref()
            .map_or_else(Theme::default, |m| m.theme)
            .for_window(window);
        self.fit_top_bar(t, window, cx);
        if let Some(page) = &self.model_defaults {
            return self
                .model_defaults_page(page, t, window, cx)
                .font_family(ui_font);
        }
        self.selection.frame(t.border);
        self.dismiss_stale_picture_browser(cx);
        if let Some(name) = self.machines.selected.clone() {
            self.mermaid.cancel();
            self.checkins.close();
            self.prepare_limits(cx);
            window.set_window_title(&format!("docket · {name}"));
            return self
                .machine_screen(&name, t, window, cx)
                .child(Self::monitor(cx.entity(), start))
                .children(self.pairing_sheet(t, cx))
                .children(self.context_menu(t, cx))
                .on_scroll(cx.listener(Self::history_swipe))
                .font_family(ui_font);
        }
        window.set_window_title("docket");
        self.local_desk_page(t, start, window, cx)
            .font_family(ui_font)
    }
}
impl Shell {
    fn local_desk_page(
        &mut self,
        t: Theme,
        start: std::time::Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        self.prepare_mermaid(t, cx);
        self.prepare_local(start, t, window, cx);
        self.begin_home_frame();
        let board = self.board_page();
        let mut header = if board {
            self.board_header(t, cx)
        } else {
            self.top_bar(t, cx)
        };
        let mut body = self.screen_body(t, window, cx);
        #[cfg(test)]
        if crate::input_tests::kit::show_sheet() {
            body = crate::input_tests::kit::sheet(t);
        }
        let mut notices = div()
            .id("notices")
            .text_color(rgb(t.needs_you))
            .track_scroll(&self.scroll.notices)
            .max_h(px(120.))
            .overflow_y_scroll();
        if let Some(model) = &self.model {
            notices = notices.children(model.notices.iter().chain(&model.question_notices).map(
                |n| {
                    div()
                        .px_4()
                        .py_2()
                        .child(crate::selection::Pane::Notices.plain(cx, n.clone()))
                },
            ));
            if !board {
                header = self.project_header(header, model, window, cx);
            }
            if !board
                && !self.all_projects()
                && let Some(repo) = model.repos.get(self.repo)
                && let Some(link) = model.links.get(&repo.root)
            {
                header = stack().gap_0().child(header).child(code_header(link, t));
            }
            notices = notices.children(
                model
                    .routing
                    .deprecations()
                    .into_iter()
                    .map(|n| div().map(crate::hit!(n)).px_4().text_sm().child(n)),
            );
        } else if !self.screen.triage() {
            body = div()
                .flex_1()
                .children(model::loading(self.started.elapsed()));
        }
        t.well(self.root_keys(window, cx))
            // Bubble last: Graph and the tab strip stop their own pans first.
            .on_scroll(cx.listener(Self::history_swipe))
            .size_full()
            .gap_0()
            .text_color(rgb(t.foreground))
            .text_size(px(13.))
            .child(t.frame(header.mx(Theme::inset()), false))
            .children(self.issue_chat_notice(t))
            .children(self.machine_form(t, window, cx))
            .children(self.request_detail(t, cx))
            .child(notices)
            .child(body)
            .children((!board).then(|| self.footer(t, window, cx)).flatten())
            .children(self.bottom_panels(t, cx))
            .children(self.pairing_sheet(t, cx))
            .child(Self::monitor(cx.entity(), start))
            .children(self.project_menu(t, cx))
            .children(self.context_menu(t, cx))
    }

    /// The window's main body: the panes, or a project's settings screen when one is open.
    fn screen_body(&mut self, t: Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        if self.settings.is_some() {
            self.settings_screen(t, window, cx)
        } else {
            self.panes(t, window, cx)
        }
    }

    fn prepare_local(
        &mut self,
        start: std::time::Instant,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prepare();
        self.finish_visit();
        self.prepare_resume(cx);
        #[cfg(test)]
        if crate::input_tests::kit::show_sheet() {
            self.prepare_checkins(cx);
            self.refresh_pulls(cx);
            self.check_start(cx);
            return;
        }
        self.prepare_graph(start, window, cx);
        self.prepare_editors(t, window, cx);
        self.prepare_results(t, window, cx);
        self.prepare_search(t, window, cx);
        self.prepare_divider(window, cx);
        self.prepare_checkins(cx);
        self.prepare_limits(cx);
        self.refresh_pulls(cx);
        self.check_start(cx);
    }
    fn bottom_panels(&self, t: Theme, cx: &Context<Self>) -> Vec<Div> {
        let mut panels = Vec::new();
        panels.extend(self.limit_controls(t, cx));
        panels.extend(self.checkins_footer_popover(t, cx));
        panels.extend(self.resume_popover(t, cx));
        panels
    }
    fn monitor(this: gpui::Entity<Self>, start: std::time::Instant) -> impl IntoElement {
        gpui::canvas(
            |_, _, _| (),
            move |_, (), window, cx| {
                docket_platform::trace_gestures(window);
                let remote = this.read(cx).machines.selected.is_some();
                // A drag can finish over an occluding divider or outside the
                // root hitbox. Observe both ends at window scope.
                let pressing = this.clone();
                window.on_mouse_event(move |e: &gpui::MouseDownEvent, phase, w, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        pressing.update(cx, |s, cx| {
                            if s.menu_press(e, w, cx) {
                                return;
                            }
                            if s.footer_menu_press(e, cx) {
                                return;
                            }
                            if s.revision_press(e, cx) {
                                return;
                            }
                            // The picker and divider can occlude the root hitbox.
                            if let gpui::MouseButton::Navigate(direction) = e.button {
                                cx.stop_propagation();
                                if remote {
                                    s.history_move(
                                        direction == gpui::NavigationDirection::Back,
                                        cx,
                                    );
                                } else {
                                    s.travel(direction, cx);
                                }
                            } else {
                                s.text_down(e, w, cx);
                            }
                        });
                    }
                });
                this.read(cx).scroll_selection(window, this.downgrade());
                if !remote {
                    this.read(cx).slow("frame", start);
                }
                this.update(cx, |s, cx| s.validate_menu(window, cx));
                let reclaiming = this.downgrade();
                window.defer(cx, move |window, cx| {
                    drop(reclaiming.update(cx, |s, cx| s.reclaim_focus(window, cx)));
                });
                let releasing = this.clone();
                window.on_mouse_event(move |e: &gpui::MouseUpEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        releasing.update(cx, |s, cx| {
                            if s.text_up(e, cx) {
                                s.handled_release = true;
                            }
                        });
                    }
                });
                let moving = this.clone();
                window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture && !moving.read(cx).divider.dragging()
                    {
                        moving.update(cx, |s, cx| s.text_move(e, cx));
                    }
                });
                window.on_mouse_event(move |e: &gpui::ScrollEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        if this.update(cx, |s, cx| s.menu_scroll(e, cx)) {
                            return;
                        }
                        if remote {
                            return;
                        }
                        if this.read(cx).divider.dragging() {
                            cx.stop_propagation();
                        } else {
                            this.update(cx, |shell, cx| shell.scroll_tick(e, cx));
                        }
                    }
                });
            },
        )
        .absolute()
    }
    /// Window shortcuts (Close, Quit, Hide, Minimize) act before key dispatch, so they work
    /// whatever holds focus. GPUI dispatches a key only along the focused element's path; when
    /// the focused handle was not painted in the last frame that path is the window root alone,
    /// and no listener on the shell, `window_key` included, sees the key.
    pub(crate) fn bind_shortcuts(cx: &mut gpui::App) {
        cx.intercept_keystrokes(|e, w, cx| {
            let ops = WindowOps::current(cx);
            match docket_platform::shortcut(cx, &e.keystroke) {
                Some(docket_platform::Shortcut::Close) => (ops.close)(w),
                Some(docket_platform::Shortcut::Quit) => (ops.quit)(cx),
                Some(docket_platform::Shortcut::Hide) => (ops.hide)(cx),
                Some(docket_platform::Shortcut::Minimize) => (ops.minimize)(w),
                _ => return,
            }
            cx.stop_propagation();
            w.prevent_default();
        })
        .detach();
    }

    /// GPUI still hands an intercepted key to the first listener on the focus path; keep it
    /// from reaching the shell's own key handlers.
    pub(crate) fn window_key(e: &gpui::KeyDownEvent, w: &mut Window, cx: &mut gpui::App) {
        if docket_platform::shortcut(cx, &e.keystroke)
            .is_some_and(docket_platform::Shortcut::is_window)
        {
            cx.stop_propagation();
            w.prevent_default();
        }
    }

    /// Reclaim focus onto the shell root when the focused handle was not painted in the
    /// finished frame, so shell key handlers stay on GPUI's focus dispatch path.
    fn reclaim_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.focused(cx).is_some_and(|h| h.is_rendered(window)) {
            return;
        }
        if let Some(focus) = self.desk_focus.as_ref().filter(|h| h.is_rendered(window)) {
            focus.focus(window, cx);
        }
    }

    fn rail_decision(&self) -> bool {
        self.decisions_visible()
            && (self.desk.mail.active
                || matches!(
                    self.desk.decision,
                    State::Steps | State::Pulls | State::PullReading
                ))
    }
    fn root_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let focus = self
            .desk_focus
            .get_or_insert_with(|| cx.focus_handle())
            .clone();
        let root = stack()
            .track_focus(&focus)
            .capture_key_down(Self::window_key)
            .capture_key_down(cx.listener(Self::pairing_key))
            .capture_key_down(cx.listener(Self::pull_picture_key));
        if self.picker.open() {
            return root.capture_key_down(cx.listener(Self::picker_key));
        }
        if self.settings.is_some() {
            return root.capture_key_down(cx.listener(Self::settings_key));
        }
        let root = root.capture_key_down(cx.listener(Self::menu_key));
        if self.popup.open() || self.machine_form_focused(window, cx) {
            return root;
        }
        let root = root
            .capture_key_down(cx.listener(Self::request_menu_key))
            .capture_key_down(cx.listener(Self::limits_key))
            .capture_key_down(cx.listener(Self::resume_key));
        let root = root.capture_key_down(cx.listener(Self::revision_key));
        let root = root.capture_key_down(cx.listener(Self::checkins_key));
        let root = root.capture_key_down(cx.listener(Self::text_key));
        self.reader_keys(root, window, cx)
            .capture_key_down(cx.listener(Self::divider_key))
            .capture_key_down(cx.listener(Self::answer_key))
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                if s.board_page() && e.keystroke.key == "escape" && !e.is_held {
                    if s.cancel_board_move(cx) || s.dismiss_board_epics(cx) {
                        cx.stop_propagation();
                        w.prevent_default();
                        return;
                    }
                    if s.desk.layout.decisions() && !s.decision_image() {
                        drop(s.pane(crate::desk::Event::Tickets));
                        cx.stop_propagation();
                        w.prevent_default();
                        cx.notify();
                        return;
                    }
                }
                s.home_epic_escape(e, w, cx);
            }))
            // Split view already forwards the desk's first Tab via divider_key.
            .when(
                !self.split_visible() && self.current() == State::Dashboard,
                |root| {
                    root.on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                        if e.keystroke.key == "tab"
                            && s.desk_focus.as_ref().is_some_and(|h| h.is_focused(w))
                        {
                            if e.keystroke.modifiers.shift {
                                w.focus_prev(cx);
                            } else {
                                w.focus_next(cx);
                            }
                        }
                    }))
                },
            )
            .when(
                !self.split_visible()
                    && self.decisions_visible()
                    && (matches!(
                        self.desk.decision,
                        State::Go | State::Steps | State::Pulls | State::PullReading
                    ) || self.desk.mail.active
                        || self.chooser_tab().is_some()),
                |root| {
                    root.on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                        if s.desk_focus.as_ref().is_some_and(|h| h.is_focused(w)) {
                            s.approval_tab(e, w, cx);
                        }
                    }))
                },
            )
            .on_key_down(cx.listener(Self::history_key))
            .capture_any_mouse_up(cx.listener(|s, e: &gpui::MouseUpEvent, _, cx| {
                if matches!(e.button, gpui::MouseButton::Navigate(_)) || s.divider.dragging() {
                    return;
                }
                s.flush_wheel();
                s.handled_release = false;
                let this = cx.entity();
                cx.defer(move |cx| {
                    let shell = this.read(cx);
                    if !shell.handled_release {
                        shell.click(None);
                    }
                });
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::count_label;
    #[test]
    fn count_label_hides_zero_and_caps_only_above_nine() {
        assert_eq!(count_label(0), None);
        assert_eq!(count_label(1).as_deref(), Some("1"));
        assert_eq!(count_label(9).as_deref(), Some("9"));
        assert_eq!(count_label(10).as_deref(), Some("9+"));
    }
}
