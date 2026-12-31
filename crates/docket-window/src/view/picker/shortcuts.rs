use super::{Choice, Shell, Theme, model, row};
use crate::{
    kit,
    theme::Icon,
    view::requests::{request_trigger, top_bar_divider},
};
use gpui::{AvailableSpace, Div, FocusHandle, Stateful, Window, div, prelude::*, px, rgb, size};
use std::{cmp::Reverse, path::PathBuf};

pub(crate) fn width(button: Div, window: &mut Window, cx: &mut Context<Shell>) -> u32 {
    let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
    let mut element = button
        .font_family(crate::theme::font(cx))
        .text_size(px(13.))
        .into_any_element();
    u32::from(element.layout_as_root(space, window, cx).width.ceil())
}

pub(crate) fn adjacent<T: PartialEq>(
    items: &[T],
    current: &T,
    event: &gpui::KeyDownEvent,
) -> Option<usize> {
    let key = &event.keystroke;
    if items.len() < 2 || key.modifiers.modified() {
        return None;
    }
    let i = items.iter().position(|v| v == current)?;
    let last = items.len().saturating_sub(1);
    match key.key.as_str() {
        "left" => Some(i.checked_sub(1).unwrap_or(last)),
        "right" => Some(if i == last { 0 } else { i.saturating_add(1) }),
        _ => None,
    }
}

struct Shortcut {
    index: usize,
    root: PathBuf,
    count: usize,
    running: usize,
    pinned: bool,
}

pub(crate) fn more(t: Theme, count: usize) -> Stateful<Div> {
    kit::secondary(
        t,
        "more-projects",
        format!("+{count} more need you"),
        kit::State::Rest,
    )
    .px_2()
}

pub(crate) fn projects_button(t: Theme, open: bool) -> Stateful<Div> {
    projects_button_with(t, open, 0)
}

/// The Projects button, counting the running builds in projects whose tabs the bar dropped.
pub(crate) fn projects_button_with(t: Theme, open: bool, running: usize) -> Stateful<Div> {
    let label = if running > 0 {
        format!("Projects · {running} running")
    } else {
        "Projects".into()
    };
    kit::dropdown(t, "project-picker", None, label, open.into()).map(crate::hit!("Project picker"))
}

pub(crate) fn all_projects_tab(
    t: Theme,
    selected: bool,
    compact: bool,
    focus: Option<&FocusHandle>,
) -> Stateful<Div> {
    let text = if compact { "All" } else { "All projects" };
    let icon_color = if selected { t.accent } else { t.muted };
    kit::rail_tab(
        t,
        "all-projects-tab",
        Choice::All.label(),
        selected,
        true,
        compact,
    )
    .when_some(focus.filter(|_| selected), InteractiveElement::track_focus)
    .map(crate::hit!("All projects tab"))
    .tooltip(move |_, cx| {
        cx.new(|_| crate::connection::Tip(Choice::All.label(), t))
            .into()
    })
    .child(Icon::Layers.draw(13., icon_color))
    .child(text)
}

pub(crate) fn all_projects_divider(t: Theme) -> Div {
    div()
        .flex_none()
        .w(px(1.))
        .h(px(18.))
        .mx(px(2.))
        .bg(rgb(t.border))
        .map(crate::hit!("all projects divider"))
}

/// What a ranked tab behind the bar's edge would leave unsaid: that its project waits on the
/// owner, and how many builds it has running.
#[derive(Clone, Copy)]
pub(crate) struct Mark {
    pub(crate) waiting: bool,
    pub(crate) running: usize,
}

/// The tabs' marks, ranked, and the running builds of projects the ranking left without a tab
/// at all: those are hidden at every width.
#[derive(Clone, Copy)]
pub(crate) struct Marks<'a> {
    pub(crate) ranked: &'a [Mark],
    pub(crate) untabbed_running: usize,
}

/// How many ranked tabs fit and whether the Projects button can show its running count.
pub(crate) struct Fit {
    pub(crate) shown: usize,
    /// The Projects button carries its running count. False when even the open tab alone
    /// leaves no room for the longer label: the tab stays, the count waits for room.
    pub(crate) labelled: bool,
}

/// Reserve the current tab first, then find the longest ranked prefix that
/// also fits its overflow action and the Projects button's running count for the tabs left
/// behind (`running` is per ranked tab, empty for none). Hiding the last badge can cost more
/// than showing it, so don't stop until the tabs alone exceed the budget.
pub(crate) fn fit_tabs(
    room: u32,
    current: Option<usize>,
    marks: Marks,
    tab: impl Fn(Option<usize>, &Context<Shell>) -> Option<Stateful<Div>>,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> Fit {
    let measure = |index, window: &mut Window, cx: &mut Context<Shell>| {
        width(row().children(tab(index, cx)), window, cx).saturating_add(2)
    };
    // The "+N more" chip plus what the longer Projects label adds to the button.
    let chip = |remaining: usize, running: usize, window: &mut Window, cx: &mut Context<Shell>| {
        let more = if remaining == 0 {
            0
        } else {
            width(row().child(more(t, remaining)), window, cx).saturating_add(8)
        };
        let label = if running == 0 {
            0
        } else {
            width(
                row().child(projects_button_with(t, false, running)),
                window,
                cx,
            )
            .saturating_sub(width(row().child(projects_button(t, false)), window, cx))
        };
        more.saturating_add(label)
    };
    let mut used = measure(current, window, cx);
    let mut remaining = marks
        .ranked
        .iter()
        .enumerate()
        .filter(|(i, m)| Some(*i) != current && m.waiting)
        .count();
    let mut running_left = marks
        .ranked
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != current)
        .map(|(_, m)| m.running)
        .fold(marks.untabbed_running, usize::saturating_add);
    let labelled = used.saturating_add(chip(remaining, running_left, window, cx)) <= room;
    let mut fit = Fit { shown: 0, labelled };
    for (i, mark) in marks.ranked.iter().enumerate() {
        if Some(i) == current {
            continue;
        }
        used = used.saturating_add(measure(Some(i), window, cx));
        if used > room {
            break;
        }
        remaining = remaining.saturating_sub(usize::from(mark.waiting));
        running_left = running_left.saturating_sub(mark.running);
        let with_chip = used.saturating_add(chip(remaining, running_left, window, cx));
        if with_chip <= room {
            fit = Fit {
                shown: i.saturating_add(1),
                labelled: true,
            };
        }
    }
    fit
}

/// The project tabs that fit the top bar, ranked.
struct LocalTabs {
    projects: Vec<Shortcut>,
    /// Projects the ranking gave no tab, with their running builds (only those with any).
    untabbed: Vec<(PathBuf, usize)>,
    current: Option<usize>,
    fit: Fit,
}

impl Shell {
    pub(in crate::view) fn local_decision_count(&self, deliveries: usize) -> Option<String> {
        self.model.as_ref().map(|m| {
            let counts = m.active_projects().flat_map(|(i, repo)| {
                [
                    (!m.unreadable_questions.contains(&repo.root))
                        .then(|| self.open_decision_count(i)),
                    (!m.unreadable_steps.contains(&repo.root)).then(|| self.step_badge(i)),
                    self.pull_count(i),
                ]
            });
            decision_tally(std::iter::once(Some(deliveries)).chain(counts))
        })
    }

    fn local_decisions(&self, t: Theme, cx: &Context<Self>) -> Div {
        let count = self.local_decision_count(0);
        let actionable = count.as_deref().is_some_and(|n| !matches!(n, "0" | "?"));
        let label = count
            .as_deref()
            .map_or_else(|| "Needs you".into(), |n| format!("{n} needs you"));
        #[cfg(test)]
        let hit = label.clone();
        kit::group(t)
            .relative()
            .child(
                kit::standalone_rail_button(
                    t,
                    "local-decisions",
                    label,
                    actionable,
                    self.compact_bar(),
                )
                .child("Needs you")
                .when_some(count, |b, n| {
                    let ink = if actionable { t.needs_you } else { t.muted };
                    b.child(t.pill(ink).px(px(5.)).child(n))
                })
                .map(crate::hit!(hit))
                .map(crate::hit!("Local decisions"))
                .when(actionable, |b| {
                    b.border_color(rgb(t.control_border()))
                        .on_click(cx.listener(|s, _, w, cx| s.open_all_local_decisions(w, cx)))
                        .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                            if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                cx.stop_propagation();
                                s.open_all_local_decisions(w, cx);
                            }
                        }))
                }),
            )
            .children(self.revision_marker(t, cx))
            .children(self.revision_card(t, cx))
    }

    /// Running builds in the project at `index`, by its ticket prefix.
    pub(crate) fn running_in(&self, index: usize) -> usize {
        let Some(model) = &self.model else { return 0 };
        let Some(repo) = model.repos.get(index).and_then(|r| r.readable()) else {
            return 0;
        };
        model
            .limits
            .capacity(repo.prefix(), None, self.builds.as_deref())
            .repo_running
            .unwrap_or(0)
    }
    fn measure_requests(&self, t: Theme) -> Option<Stateful<Div>> {
        let count = self.local_requests().len();
        (count > 0).then(|| request_trigger(t, count, false))
    }
    /// Needs you and the update pill: the top bar's leading cluster.
    fn top_bar_leading(&self, t: Theme, cx: &Context<Self>) -> Div {
        let decisions = self.local_decisions(t, cx);
        match self.update_pill(t, cx) {
            Some(pill) => row().min_w_0().max_w_full().child(decisions).child(pill),
            None => decisions,
        }
    }
    fn top_bar_row(&self, t: Theme, cx: &Context<Self>) -> Div {
        let left = self.top_bar_leading(t, cx);
        let empty_repos = self.model.as_ref().is_none_or(|m| m.repos.is_empty());
        if (self.picker.wrapped || empty_repos)
            && let Some(requests) = self.request_control(t, cx)
        {
            row()
                .w_full()
                .min_w_0()
                .justify_between()
                .child(left)
                .child(requests)
        } else {
            left
        }
    }
    /// Room for the project tabs after the leading controls.
    pub(crate) fn project_room(
        &self,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> u32 {
        let mut room = self.single_width().saturating_sub(2 * Theme::HEADER_GUTTER);
        if !self.picker.wrapped {
            room = room
                .saturating_sub(width(self.top_bar_leading(t, cx), window, cx))
                .saturating_sub(8);
            if let Some(requests) = self.measure_requests(t) {
                let request_cluster = row().child(requests).child(top_bar_divider(t));
                room = room
                    .saturating_sub(width(request_cluster, window, cx))
                    .saturating_sub(8);
            }
        }
        // Picker, gap, group padding, less one trailing 2px inter-tab gap.
        room.saturating_sub(width(row().child(projects_button(t, false)), window, cx))
            .saturating_sub(10)
    }
    pub(in crate::view) fn fit_top_bar(
        &mut self,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.picker.wrapped = self.wrap_bar(t, window, cx);
    }
    pub(crate) fn compact_bar(&self) -> bool {
        self.size.width < px(900.)
    }
    pub(crate) fn repo_tab_max_w(&self, has_waiting: bool) -> gpui::Pixels {
        px(if !has_waiting {
            124.
        } else if self.size.width < px(520.) {
            144.
        } else {
            180.
        })
    }
    pub(in crate::view) fn wrap_bar(
        &self,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.compact_bar() {
            // Keep the onboarding queue reachable without squeezing out the current tab.
            return self.size.width < px(1120.)
                && self.model.as_ref().is_some_and(|m| !m.requests.is_empty());
        }
        // Preserve ticket space when the projects can share a row with Needs you.
        let Some(model) = &self.model else {
            return false;
        };
        if model.repos.len() > 5 || !model.requests.is_empty() {
            return true;
        }
        let mut line = row()
            .child(self.local_decisions(t, cx))
            .children(self.update_pill(t, cx));
        let mut tabs = kit::group(t).children(self.project_tab(model, None, t, cx));
        let mut active = model.active_projects().peekable();
        if active.peek().is_some() {
            tabs = tabs.child(all_projects_divider(t));
        }
        for (index, repo) in active {
            tabs = tabs.child(self.repo_button(t, index, repo, cx));
        }
        line = line.child(tabs).child(projects_button(t, false));
        width(line, window, cx) > self.single_width().saturating_sub(2 * Theme::HEADER_GUTTER)
    }
    pub(crate) fn top_bar(&self, t: Theme, cx: &Context<Self>) -> Div {
        // The desk's first Tab still enters the active pane. Shift-Tab
        // reaches this group without walking through the ticket list.
        row()
            .tab_group()
            .tab_index(2)
            .tab_stop(false)
            .flex_none()
            .justify_between()
            .bg(rgb(t.chrome))
            .px(gpui::Pixels::from(Theme::HEADER_GUTTER))
            .when(self.picker.wrapped, |d| {
                d.flex_col().items_start().gap(px(2.)).h(px(90.)).py(px(7.))
            })
            .when(!self.picker.wrapped, |d| d.h(px(46.)))
            .child(self.top_bar_row(t, cx))
            .on_key_down(kit::tab_key)
    }
    fn ranked(&self, model: &model::Model) -> Vec<Shortcut> {
        let limit = if self.size.width < px(860.) { 2 } else { 4 };
        let direct = model.repos.len() <= 5;
        let current = (!self.all_projects()).then_some(self.repo);
        let mut projects: Vec<_> = model
            .active_projects()
            .map(|(index, repo)| Shortcut {
                index,
                root: repo.root.clone(),
                count: self.needs_you(index),
                running: self.running_in(index),
                pinned: self.picker.pins.contains(&repo.root),
            })
            .collect();
        if !direct {
            projects.sort_by_cached_key(|p| model::name(&p.root).to_lowercase());
            for p in projects
                .iter_mut()
                .filter(|p| p.pinned && Some(p.index) != current)
                .skip(limit)
            {
                p.pinned = false;
            }
            projects.retain(|p| p.pinned || p.count > 0 || Some(p.index) == current);
            projects.sort_by_key(|p| (!p.pinned, Reverse(if p.pinned { 0 } else { p.count })));
        }
        projects
    }
    pub(crate) fn tab_room_with_all_projects(
        &self,
        room: u32,
        reserve_all: bool,
        has_repos: bool,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> u32 {
        let mut tab_room = room;
        if reserve_all {
            let all_w = width(
                row().child(all_projects_tab(
                    t,
                    false,
                    self.compact_bar(),
                    self.picker.project_focus.as_ref(),
                )),
                window,
                cx,
            )
            .saturating_add(2);
            tab_room = tab_room.saturating_sub(all_w);
        }
        if has_repos {
            tab_room = tab_room.saturating_sub(9);
        }
        tab_room
    }
    fn project_tab(
        &self,
        model: &model::Model,
        index: Option<usize>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        if let Some(i) = index {
            return Some(self.repo_button(t, i, model.repos.get(i)?, cx));
        }
        Some(
            all_projects_tab(
                t,
                self.all_projects(),
                self.compact_bar(),
                self.picker.project_focus.as_ref(),
            )
            .on_click(cx.listener(|shell, _, _, cx| {
                shell.flush_wheel();
                drop(shell.show_all());
                cx.notify();
            })),
        )
    }
    fn local_tabs(
        &self,
        model: &model::Model,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> LocalTabs {
        let room = self.project_room(t, window, cx);
        let current = (!self.all_projects()).then_some(self.repo);
        let projects = self.ranked(model);
        let active = projects.iter().position(|p| Some(p.index) == current);
        let marks = projects
            .iter()
            .map(|p| Mark {
                waiting: p.count > 0,
                running: p.running,
            })
            .collect::<Vec<_>>();
        let untabbed = model
            .active_projects()
            .filter(|(i, _)| !projects.iter().any(|p| p.index == *i))
            .map(|(i, repo)| (repo.root.clone(), self.running_in(i)))
            .filter(|(_, n)| *n > 0)
            .collect::<Vec<_>>();
        let untabbed_running = untabbed.iter().fold(0, |sum, (_, n): &(PathBuf, usize)| {
            usize::saturating_add(sum, *n)
        });
        let room = self.tab_room_with_all_projects(
            room,
            current.is_some(),
            !projects.is_empty(),
            t,
            window,
            cx,
        );
        let fit = fit_tabs(
            room,
            active,
            Marks {
                ranked: &marks,
                untabbed_running,
            },
            |i, cx| {
                self.project_tab(
                    model,
                    i.and_then(|n| projects.get(n)).map(|p| p.index),
                    t,
                    cx,
                )
            },
            t,
            window,
            cx,
        );
        LocalTabs {
            projects,
            untabbed,
            current,
            fit,
        }
    }
    pub(in crate::view) fn project_header(
        &self,
        header: Div,
        model: &model::Model,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = model.theme.for_window(window);
        if model.repos.is_empty() {
            return header;
        }
        let mut line = row().min_w_0();
        if !self.picker.wrapped
            && let Some(requests) = self.request_control(t, cx)
        {
            line = line.child(requests).child(top_bar_divider(t));
        }
        let LocalTabs {
            projects,
            untabbed,
            current,
            fit,
            ..
        } = self.local_tabs(model, t, window, cx);
        let (shown, labelled) = (fit.shown, fit.labelled);
        let mut visible = vec![None];
        let mut hidden = Vec::new();
        let mut hidden_running = Vec::new();
        let mut running = 0_usize;
        for (i, p) in projects.into_iter().enumerate() {
            if i < shown || Some(p.index) == current {
                visible.push(Some(p.index));
            } else {
                if p.running > 0 {
                    running = running.saturating_add(p.running);
                    hidden_running.push(p.root.clone());
                }
                if p.count > 0 {
                    hidden.push(p.root);
                }
            }
        }
        for (root, n) in untabbed {
            running = running.saturating_add(n);
            hidden_running.push(root);
        }
        if !labelled {
            // No count on the button, so no tagged list behind it either.
            hidden_running.clear();
        }
        let mut tabs = kit::group(t).map(crate::hit!("Project scroller"));
        for (pos, index) in visible.iter().enumerate() {
            if pos == 1 {
                tabs = tabs.child(all_projects_divider(t));
            }
            tabs = tabs.children(self.project_tab(model, *index, t, cx));
        }
        line = line.child(
            tabs.id("project-tabs")
                .role(gpui::Role::TabList)
                .aria_label("Projects")
                .on_key_down(cx.listener(move |s, e, _, cx| {
                    if let Some(target) = adjacent(&visible, &current, e)
                        .and_then(|n| visible.get(n))
                        .copied()
                    {
                        s.flush_wheel();
                        if let Some(i) = target {
                            s.change_repo(i);
                            s.navigate(crate::Event::Switch, cx);
                        } else {
                            drop(s.show_all());
                            cx.notify();
                        }
                        cx.stop_propagation();
                    }
                })),
        );
        if !hidden.is_empty() {
            line = line
                .child(more(t, hidden.len()).on_click(
                    cx.listener(move |s, _, w, cx| s.open_picker(hidden.clone(), w, cx)),
                ));
        }
        header.child(
            line.child(
                projects_button_with(t, self.picker.open(), if labelled { running } else { 0 })
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.open_running_picker(hidden_running.clone(), w, cx);
                    })),
            ),
        )
    }
}

fn decision_tally(counts: impl Iterator<Item = Option<usize>>) -> String {
    let mut partial = false;
    let mut total = 0_usize;
    for count in counts {
        if let Some(n) = count {
            total = total.saturating_add(n);
        } else {
            partial = true;
        }
    }
    match (total, partial) {
        (0, true) => "?".into(),
        (n, true) => format!("{n}+"),
        (n, false) => n.to_string(),
    }
}
