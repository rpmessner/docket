use crate::{
    Shell, kit,
    theme::{Icon, Theme},
    view::{FooterDensity, FooterFit},
};
use docket_core::{
    capacity::{Capacity, Limits},
    slots::reading::{Allocation, Usage},
};
use gpui::{Bounds, Div, MouseDownEvent, Pixels, canvas, div, prelude::*, px, rgb};

docket_fsm::machine! {
    states { Closed, Open }
    events { Toggle, Change, Dismiss }
    effects { Save }
    refusals { Hidden }
    transitions {
        Closed + Toggle => Open / [];
        Open + Toggle => Closed / [];
        Open + Change => Open / [Save];
        Open + Dismiss => Closed / [];
    }
    refuse {
        Closed + Change => Hidden;
        Closed + Dismiss => Hidden;
    }
}

/// Where the open limit menu and its trigger are painted. Presses inside
/// either belong to the menu; any other press dismisses it.
#[derive(Default)]
pub(crate) struct Edges {
    pub(crate) trigger: Option<Bounds<Pixels>>,
    pub(crate) panel: Option<Bounds<Pixels>>,
}

impl Edges {
    pub(crate) fn inside(&self, point: gpui::Point<Pixels>) -> bool {
        self.panel.is_some_and(|b| b.contains(&point)) || self.on_trigger(point)
    }
    pub(crate) fn on_trigger(&self, point: gpui::Point<Pixels>) -> bool {
        self.trigger.is_some_and(|b| b.contains(&point))
    }
}

#[derive(Clone, Copy)]
enum Adjustment {
    Decrease,
    Increase,
    Clear,
}

struct Disabled;

impl Adjustment {
    fn context(self) -> &'static str {
        match self {
            Self::Decrease => "LimitDecrease",
            Self::Increase => "LimitIncrease",
            Self::Clear => "LimitClear",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Decrease => "Decrease",
            Self::Increase => "Increase",
            Self::Clear => "Clear",
        }
    }
    fn apply(self, limit: Option<u32>) -> Result<Option<u32>, Disabled> {
        match self {
            Self::Decrease => limit.and_then(|n| n.checked_sub(1)).map(Some),
            Self::Increase => limit.unwrap_or_default().checked_add(1).map(Some),
            Self::Clear => limit.map(|_| None),
        }
        .ok_or(Disabled)
    }
}

fn limit_save_error(error: docket_core::RepositoryError) -> std::io::Error {
    if let docket_core::RepositoryError::Io { source, .. } = &error
        && source.kind() == std::io::ErrorKind::PermissionDenied
    {
        return source.kind().into();
    }
    std::io::Error::other(error)
}

const LIMIT_REACHED: &str = " · Approved work waits: limit reached";
const WAITING_FOR_HERDR: &str = " · Approved work waits for Herdr";

const ALL_PROJECTS: &str = " in all projects";
pub(super) const SET_GLOBAL_LIMIT: &str = "Set limit for all projects";

fn running_label(running: Option<usize>, local: bool) -> String {
    let scope = if local { ALL_PROJECTS } else { "" };
    running.map_or_else(
        || format!("Running{scope}: unknown"),
        |n| format!("{n} running{scope}"),
    )
}

fn count(n: Option<usize>) -> String {
    n.map_or_else(|| "unknown".into(), |v| v.to_string())
}

fn label(capacity: &Capacity, local: bool) -> String {
    let mut text = running_label(capacity.running, local);
    if !local && let Some(limit) = capacity.repo_limit {
        text = format!("{text} · repo {}/{limit}", count(capacity.repo_running));
    }
    if capacity.remaining == Some(0) {
        text.push_str(LIMIT_REACHED);
    } else if capacity.running.is_none() {
        text.push_str(WAITING_FOR_HERDR);
    }
    text
}

fn counts(usage: &Usage, local: bool) -> String {
    let mut text = running_label(Some(usage.running), local);
    if usage.granted > 0 {
        text = format!("{text} · {} granted", usage.granted);
    }
    if usage.waiting > 0 {
        text = format!("{text} · {} waiting", usage.waiting);
    }
    text
}

fn running_text(
    text: String,
    detail: String,
    muted: bool,
    fit: FooterFit,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    div().min_w_0().child(
        crate::connection::message_with_detail("running", text, detail, fit, t, cx)
            .map(crate::hit!("running status"))
            .when(muted, |d| d.text_color(rgb(t.muted)).text_size(px(11.8))),
    )
}

fn breakdown(project_names: &[String], total: u32, t: Theme) -> Div {
    let projects = u32::try_from(project_names.len()).unwrap_or(u32::MAX);
    let guaranteed = projects.min(total);
    let shared = total.saturating_sub(projects);
    let crowded = projects > total;
    let names = if crowded || projects == 0 {
        String::new()
    } else {
        format!(" ({})", project_names.join(", "))
    };
    let guarantee = format!("Guaranteed: {guaranteed}{names}");
    let shared = if crowded {
        let unit = if total == 1 { "slot" } else { "slots" };
        format!("Shared: {shared} · {projects} projects share {total} {unit}")
    } else {
        format!("Shared: {shared}")
    };
    div()
        .flex()
        .gap(px(5.))
        .rounded(px(4.))
        .bg(rgb(t.background))
        .px(px(7.))
        .py(px(6.))
        .whitespace_normal()
        .when(crowded, Styled::flex_col)
        .when(!crowded, |row| {
            row.flex_wrap().justify_between().items_center()
        })
        .child(
            div()
                .max_w_full()
                .map(crate::hit!(guarantee.clone()))
                .child(guarantee),
        )
        .child(
            div()
                .flex_none()
                .max_w_full()
                .map(crate::hit!(shared.clone()))
                .child(shared)
                .when(crowded, |d| d.text_color(rgb(t.muted))),
        )
}

struct BuildStatus {
    running: Option<usize>,
    counts: String,
    note: String,
    waiting: bool,
}

impl BuildStatus {
    fn read(capacity: &Capacity, allocation: Option<&Allocation>, local: bool) -> Self {
        let usage = allocation
            .filter(|a| capacity.limit == Some(a.total))
            .and_then(|a| Some((a.total, a.usage.as_ref()?)));
        let Some((total, usage)) = usage else {
            return Self {
                running: capacity.running,
                counts: label(capacity, local),
                note: String::new(),
                waiting: capacity.running.is_none() || capacity.remaining == Some(0),
            };
        };
        let full = total > 0
            && usage.running.saturating_add(usage.granted)
                >= usize::try_from(total).unwrap_or(usize::MAX);
        let mut counts = counts(usage, local);
        let mut note = String::new();
        if full {
            counts.push(':');
            note.push_str("all slots busy");
        }
        if usage.lent > 0 {
            note = if full {
                format!("{note} · {} lent", usage.lent)
            } else {
                format!("· {} lent", usage.lent)
            };
        }
        Self {
            running: Some(usage.running),
            counts,
            note,
            waiting: full,
        }
    }

    fn text(&self) -> String {
        if self.note.is_empty() {
            self.counts.clone()
        } else {
            format!("{} {}", self.counts, self.note)
        }
    }

    fn view(
        self,
        compact: bool,
        local: bool,
        fit: FooterFit,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let detail = self.text();
        if fit.short_running() {
            return running_text(
                running_label(self.running, false),
                detail,
                self.waiting,
                fit,
                t,
                cx,
            )
            .text_color(rgb(t.muted));
        }
        let visible = |text: &str| {
            if compact && local {
                text.replacen(ALL_PROJECTS, "", 1)
            } else {
                text.to_owned()
            }
        };
        let short = detail
            .strip_suffix(WAITING_FOR_HERDR)
            .map(|counts| (counts, "Waiting for Herdr", "Running: unknown"))
            .or_else(|| {
                detail
                    .strip_suffix(LIMIT_REACHED)
                    .map(|counts| (counts, "Limit reached", "Limit reached"))
            });
        if matches!(fit.density, FooterDensity::CountsOnly)
            && let Some(counts) = detail.strip_suffix(LIMIT_REACHED)
        {
            return running_text(visible(counts), detail, true, fit, t, cx);
        }
        if matches!(fit.density, FooterDensity::ShortSlots)
            && let Some((counts, reason, _)) = short
        {
            let text = format!("{} · {reason}", visible(counts));
            return running_text(text, detail, self.waiting, fit, t, cx);
        }
        if matches!(fit.density, FooterDensity::WholeWords) {
            let text = short.map_or_else(|| visible(&detail), |(_, _, brief)| brief.to_owned());
            return running_text(text, detail, self.waiting, fit, t, cx);
        }
        if compact || self.note.is_empty() {
            return running_text(visible(&detail), detail, self.waiting, fit, t, cx)
                .when(local, |d| d.text_color(rgb(t.muted)));
        }
        div()
            .flex()
            .items_center()
            .min_w_0()
            .gap(px(4.))
            .child(running_text(
                self.counts.clone(),
                self.counts,
                true,
                fit,
                t,
                cx,
            ))
            .child(
                div()
                    .flex_none()
                    .text_color(rgb(t.foreground))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .map(crate::hit!(self.note.clone()))
                    .child(self.note),
            )
    }
}

impl Shell {
    fn allocation(&self) -> Option<&Allocation> {
        if self.machines.selected.is_some() {
            self.machines.far_allocation()
        } else {
            self.allocation.as_ref()
        }
    }

    pub(super) fn build_indicator(
        &self,
        fit: FooterFit,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let far = self.machines.selected.is_some();
        let (capacity, state) = if far {
            (
                self.machines.far_approvals()?.capacity.clone()?,
                self.machines.far_limits()?,
            )
        } else {
            let model = self.model.as_ref()?;
            let repo = self.repo()?;
            (
                model
                    .limits
                    .capacity(repo.prefix(), repo.repo_limit, self.builds.as_deref()),
                self.limits,
            )
        };
        let status = BuildStatus::read(&capacity, self.allocation(), !far);
        let waiting = status.waiting;
        let tight = self.compact_footer();
        let compact = tight || (!far && (self.narrow_window() || fit.short_capacity()));
        let compact_global = compact && !far && self.all_projects();
        let title = match (far, capacity.limit) {
            (true, Some(n)) => format!("Builds: {n}"),
            (true, None) => "Set build limit".into(),
            (false, Some(n)) => format!("Limit for all projects: {n}"),
            (false, None) => SET_GLOBAL_LIMIT.into(),
        };
        let detail = if far || tight {
            format!("{title} · {}", status.text())
        } else {
            title.clone()
        };
        let (label, value) = match (tight, compact, far, capacity.limit) {
            (true, _, _, _) => (None, "Limit".into()),
            (_, true, _, Some(n)) => (Some("Limit:"), n.to_string()),
            (_, _, true, Some(n)) => (Some("Builds:"), n.to_string()),
            (_, _, false, Some(n)) => (Some("Limit for all projects:"), n.to_string()),
            _ => (None, title.clone()),
        };
        let menu = kit::dropdown(t, "builds", label, value, (state == State::Open).into())
            .map(crate::hit!("build indicator"))
            .aria_label(title)
            .when(compact, |b| {
                b.px(px(if tight {
                    3.
                } else if compact_global {
                    4.
                } else {
                    7.
                }))
            })
            .when(capacity.limit.is_none(), |b| b.text_color(rgb(t.colors[0])))
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(detail.clone(), t)).into());
        let share = self.repo_share(&capacity, compact, fit, t, cx);
        Some(
            div()
                .flex()
                .items_center()
                .justify_end()
                .min_w(px(if compact { 80. } else { 226. }))
                .when(!tight && !waiting, Styled::flex_none)
                .gap(px(if compact_global && !tight && !self.narrow_window() {
                    8.
                } else if tight || compact_global {
                    3.
                } else if compact {
                    4.
                } else {
                    10.
                }))
                .when(!waiting && !compact, |row| {
                    row.child(Icon::Layers.draw(16., t.muted))
                })
                .child(status.view(compact, !far, fit, t, cx))
                .child(self.bind_limit_trigger(menu, cx))
                .when_some(share, |row, share| {
                    row.child(div().flex_none().w(px(1.)).h(px(18.)).bg(rgb(t.border)))
                        .child(share)
                }),
        )
    }

    fn repo_share(
        &self,
        capacity: &Capacity,
        compact: bool,
        fit: FooterFit,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        if self.machines.selected.is_some() {
            return None;
        }
        let limit = capacity.repo_limit?;
        let name = crate::model::name(&self.repo()?.root);
        let share = format!("{name}: {} of {limit}", count(capacity.repo_running));
        Some(
            crate::connection::message_with_detail("repo-share", share.clone(), share, fit, t, cx)
                .text_color(rgb(t.muted))
                .max_w(px(if compact { 125. } else { 230. })),
        )
    }

    fn bind_limit_trigger(
        &self,
        menu: gpui::Stateful<Div>,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let far = self.machines.selected.is_some();
        let shell = cx.entity();
        let probe = canvas(
            |_, _, _| (),
            move |bounds, (), _, cx| {
                shell.update(cx, |s, _| s.limit_edges.trigger = Some(bounds));
            },
        )
        .absolute()
        .inset_0();
        let menu = menu
            .child(probe)
            .on_click(cx.listener(move |shell, _, _, cx| {
                if far {
                    shell.machines.toggle_limits();
                    cx.notify();
                } else {
                    shell.change_limit(Event::Toggle, None, None, cx);
                }
            }));
        match &self.limit_focus {
            Some(handle) => menu.track_focus(handle),
            None => menu,
        }
    }

    pub(crate) fn prepare_limits(&mut self, cx: &mut Context<Self>) {
        if self.limit_focus.is_none() {
            self.limit_focus = Some(cx.focus_handle().tab_stop(true));
        }
    }

    fn limits_open(&self) -> bool {
        if self.machines.selected.is_some() {
            self.machines.far_limits() == Some(State::Open)
        } else {
            self.limits == State::Open
        }
    }

    fn dismiss_limits(&mut self) {
        if self.machines.selected.is_some() {
            self.machines.dismiss_limits();
        } else if let Ok(next) = step(self.limits, Event::Dismiss) {
            self.limits = next.to;
        }
    }

    /// A press outside an open footer menu closes it and is not passed on to
    /// the controls behind it. Returns whether the press was consumed.
    pub(crate) fn footer_menu_press(&mut self, e: &MouseDownEvent, cx: &mut Context<Self>) -> bool {
        // A press on the other menu's trigger is not outside: that trigger
        // switches menus in this same click.
        let local = self.machines.selected.is_none();
        let resume = &mut self.connections.resume;
        if local && resume.open() {
            if resume.inside(e.position)
                || self.limit_edges.on_trigger(e.position)
                || self.checkins.on_trigger(e.position)
            {
                return false;
            }
            resume.close();
        } else if self.limits_open() {
            if self.limit_edges.inside(e.position)
                || (local
                    && (self.checkins.on_trigger(e.position)
                        || self.connections.resume.on_trigger(e.position)))
            {
                return false;
            }
            self.dismiss_limits();
        } else if local && self.checkins.open() {
            if self.checkins.inside(e.position)
                || self.limit_edges.on_trigger(e.position)
                || self.connections.resume.on_trigger(e.position)
            {
                return false;
            }
            self.checkins.close();
        } else {
            return false;
        }
        cx.stop_propagation();
        cx.notify();
        true
    }

    pub(crate) fn limits_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.limits_open() && e.keystroke.key == "escape" && !self.divider.dragging() {
            cx.stop_propagation();
            window.prevent_default();
            if let Some(handle) = &self.limit_focus {
                handle.focus(window, cx);
            }
            self.dismiss_limits();
            cx.notify();
        }
    }

    fn change_limit(
        &mut self,
        event: Event,
        prefix: Option<&str>,
        value: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        if self.machines.selected.is_some() {
            return;
        }
        let Ok(next) = step(self.limits, event) else {
            return;
        };
        self.limits = next.to;
        if self.limits == State::Open {
            self.checkins.close();
            self.connections.resume.close();
        }
        self.limit_error = None;
        self.click(Some(if event == Event::Toggle {
            "Builds"
        } else {
            "Build limit"
        }));
        for Effect::Save in next.effects {
            if let Some(model) = &mut self.model {
                let saved = if prefix.is_some() {
                    model
                        .repos
                        .get_mut(self.repo)
                        .and_then(|checkout| match &mut checkout.health {
                            crate::model::Health::Readable(repo) if repo.prefix() == prefix => {
                                Some(repo)
                            }
                            crate::model::Health::Readable(_)
                            | crate::model::Health::Watched
                            | crate::model::Health::Unreadable { .. } => None,
                        })
                        .ok_or_else(|| std::io::Error::other("repository changed"))
                        .and_then(|repo| {
                            repo.set_repo_limit(value, Some(docket_core::Role::Owner))
                                .map_err(limit_save_error)
                        })
                } else {
                    Limits::set_global(&model.config_path, value)
                        .map(|limits| model.limits = limits)
                };
                match saved {
                    Ok(()) => self.last_write = Some(std::time::Instant::now()),
                    Err(e) => {
                        let reason = if e.kind() == std::io::ErrorKind::IsADirectory {
                            "the config path is a folder".into()
                        } else {
                            crate::model::io_reason(&e)
                        };
                        self.limit_error = Some((
                            prefix.map(str::to_owned),
                            format!("Build limit not saved: {reason}. Try again."),
                        ));
                    }
                }
            }
        }
        cx.notify();
    }

    fn build_limit(&self, prefix: Option<&str>) -> Option<u32> {
        if self.machines.selected.is_some() {
            let work = self.machines.far_approvals()?;
            return if prefix.is_some() {
                work.repo.value
            } else {
                work.global.as_ref()?.value
            };
        }
        match prefix {
            Some(_) => self.repo()?.repo_limit,
            None => self.model.as_ref()?.limits.global,
        }
    }

    pub(super) fn limit_controls(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let prefix = if self.machines.selected.is_some() {
            if self.machines.far_limits()? == State::Closed {
                return None;
            }
            let work = self.machines.far_approvals()?;
            work.capacity.as_ref()?;
            work.prefix.as_deref()
        } else {
            if self.limits == State::Closed {
                return None;
            }
            self.repo()?.prefix()
        };
        // The rows contain independent controls, not a single menu_row action.
        let mut row = kit::menu_panel(t)
            .tab_group()
            .tab_index(4)
            .tab_stop(false)
            .on_key_down(kit::tab_key)
            .gap_1();
        row = row.child(self.limit_row(None, t, cx));
        if let Some(allocation) = self.allocation()
            && let Some(total) = self.build_limit(None)
        {
            row = row.child(breakdown(&allocation.projects, total, t));
        }
        if let Some(prefix) = prefix {
            row = row.child(self.limit_row(Some(prefix), t, cx));
        }
        let controls = row.child(
            div()
                .text_xs()
                .text_color(rgb(t.muted))
                .child("0 pauses builds"),
        );
        let shell = cx.entity();
        let probe = canvas(
            |_, _, _| (),
            move |bounds, (), _, cx| {
                shell.update(cx, |s, _| s.limit_edges.panel = Some(bounds));
            },
        )
        .absolute()
        .inset_0();
        Some(
            div()
                .absolute()
                .right(Theme::inset())
                .bottom(px(52.))
                .w(px(324.))
                .max_w(Pixels::from(self.single_width()))
                .child(controls)
                .child(probe),
        )
    }

    fn limit_row(&self, key: Option<&str>, t: Theme, cx: &Context<Self>) -> Div {
        let limit = self.build_limit(key);
        let scope = key.map_or_else(|| "Total".into(), |p| format!("Repo ({p})"));
        let value = format!(
            "{scope}: {}",
            limit.map_or_else(|| "unset".into(), |n| n.to_string())
        );
        let mut group = div().flex().items_center().gap_1().child(
            crate::connection::message(
                if key.is_some() {
                    "repo-value"
                } else {
                    "global-value"
                },
                value,
                t,
                cx,
            )
            .flex_1(),
        );
        for (title, change) in [
            ("−", Adjustment::Decrease),
            ("+", Adjustment::Increase),
            ("Clear", Adjustment::Clear),
        ] {
            let prefix = key.map(str::to_owned);
            let far = self.machines.selected.is_some();
            let target = self
                .machines
                .work_control(if key.is_some() { "limit" } else { "global" });
            let enabled =
                change.apply(limit).is_ok() && (!far || target.as_ref().is_some_and(|w| w.enabled));
            let id_scope = if key.is_none() { "Global" } else { &scope };
            let name = format!("{} {scope} build limit", change.label());
            let button = kit::secondary(
                t,
                gpui::SharedString::from(format!("{id_scope}-{title}")),
                title.into(),
                if enabled {
                    kit::State::Rest
                } else {
                    kit::State::Disabled
                },
            )
            .px(px(7.))
            .min_w(px(32.))
            .map(crate::hit!(format!("{id_scope}-{title}")))
            .key_context(change.context())
            .aria_label(name.clone())
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(name.clone(), t)).into());
            group = group.child(if enabled {
                button.on_click(
                    cx.listener(move |shell, click: &gpui::ClickEvent, window, cx| {
                        if far {
                            if let Some(target) = &target
                                && shell.machines.far_limits() == Some(State::Open)
                                && let Ok(value) = change.apply(limit)
                            {
                                target.send(
                                    shell,
                                    "set_limit",
                                    docket_core::remote::Args::Limit { limit: value },
                                    cx,
                                );
                            }
                            return;
                        }
                        // Several clicks can use the same frame's listener.
                        let prefix = prefix.as_deref();
                        if let Ok(value) = change.apply(shell.build_limit(prefix)) {
                            shell.change_limit(Event::Change, prefix, value, cx);
                            // Keep Tab in the row when this control disables itself.
                            if matches!(click, gpui::ClickEvent::Keyboard(_))
                                && change.apply(shell.build_limit(prefix)).is_err()
                            {
                                match change {
                                    Adjustment::Clear | Adjustment::Increase => {
                                        window.focus_prev(cx);
                                    }
                                    Adjustment::Decrease => window.focus_next(cx),
                                }
                            }
                        }
                    }),
                )
            } else {
                button
            });
        }
        let mut row = div().child(group);
        if self.machines.selected.is_none()
            && let Some((failed, message)) = &self.limit_error
            && failed.as_deref() == key
        {
            row = row.child(
                div()
                    .px_4()
                    .text_right()
                    .text_color(rgb(t.colors[2]))
                    .child(format!("{scope}: {message}")),
            );
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_visible_controls_save_limits() {
        for row in TABLE {
            for state in row.from {
                let save = step(*state, row.event).is_ok_and(|s| s.effects == [Effect::Save]);
                assert_eq!(save, *state == State::Open && row.event == Event::Change);
            }
        }
    }

    #[test]
    fn unavailable_is_not_idle_and_a_full_repo_explains_the_wait() {
        let mut settings = Limits::default();
        let unknown = label(&settings.capacity(Some("demo"), None, None), false);
        assert!(unknown.contains("unknown"));
        assert_eq!(unknown, "Running: unknown · Approved work waits for Herdr");
        settings.global = Some(3);
        let full = settings.capacity(
            Some("demo"),
            Some(1),
            Some(&["demo-1".into(), "other-2".into()]),
        );
        assert_eq!(
            label(&full, false),
            "2 running · repo 1/1 · Approved work waits: limit reached"
        );
    }
}
