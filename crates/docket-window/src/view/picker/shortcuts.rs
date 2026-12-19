use super::{Choice, Shell, Theme, model, row};
use crate::{kit, theme::Icon, view::requests::top_bar_divider};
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
    kit::control(
        t,
        "project-picker",
        "Projects".into(),
        kit::Kind::Menu,
        t.accent,
        kit::State::Rest,
    )
    .aria_expanded(open)
    .map(crate::hit!("Project picker"))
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

/// Reserve the current tab first, then find the longest ranked prefix that
/// also fits its overflow action. Hiding the last badge can cost more than
/// showing it, so don't stop until the tabs alone exceed the budget.
pub(crate) fn fit_tabs(
    room: u32,
    current: Option<usize>,
    waiting: &[bool],
    tab: impl Fn(Option<usize>, &Context<Shell>) -> Option<Stateful<Div>>,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> usize {
    let measure = |index, window: &mut Window, cx: &mut Context<Shell>| {
        width(row().children(tab(index, cx)), window, cx).saturating_add(2)
    };
    let mut used = measure(current, window, cx);
    let mut remaining = waiting
        .iter()
        .enumerate()
        .filter(|(i, w)| Some(*i) != current && **w)
        .count();
    let mut shown = 0;
    for (i, needed) in waiting.iter().enumerate() {
        if Some(i) == current {
            continue;
        }
        used = used.saturating_add(measure(Some(i), window, cx));
        if used > room {
            break;
        }
        remaining = remaining.saturating_sub(usize::from(*needed));
        if remaining == 0
            || used
                .saturating_add(width(row().child(more(t, remaining)), window, cx))
                .saturating_add(8)
                <= room
        {
            shown = i.saturating_add(1);
        }
    }
    shown
}

impl Shell {
    fn request_strip(&self, t: Theme, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let model = self
            .model
            .as_ref()
            .filter(|m| self.machines.selected.is_none() && !m.requests.is_empty())?;
        Some(
            row()
                .id("repos")
                .min_w_0()
                .max_w(px(210.))
                .track_scroll(&self.scroll.repos)
                .overflow_x_scroll()
                .on_scroll(docket_platform::keep_horizontal_scroll)
                .children(
                    model
                        .requests
                        .iter()
                        .enumerate()
                        .map(|(i, r)| Self::request_button(t, i, r, cx)),
                ),
        )
    }
    fn machine_row(&self, t: Theme, cx: &Context<Self>) -> Div {
        let machines = self.machine_bar(t, cx);
        let left = match self.update_pill(t, cx) {
            Some(pill) => row().min_w_0().max_w_full().child(machines).child(pill),
            None => machines,
        };
        let Some(requests) = self.request_strip(t, cx) else {
            return left;
        };
        let empty_repos = self.model.as_ref().is_none_or(|m| m.repos.is_empty());
        if self.picker.wrapped || empty_repos {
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
    pub(crate) fn project_room(
        &self,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> u32 {
        let room = self.project_room_base(t, window, cx);
        // The Pairing button shares this row on the local screen; reserve its width too.
        if self.pairing_button_shown() {
            room.saturating_sub(width(self.pairing_button(row(), t, cx), window, cx))
                .saturating_sub(8)
        } else {
            room
        }
    }
    /// Room for the project tabs before the Pairing button is placed.
    pub(crate) fn project_room_base(
        &self,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> u32 {
        let mut room = self.single_width().saturating_sub(2 * Theme::HEADER_GUTTER);
        if !self.picker.wrapped {
            room = room
                .saturating_sub(width(self.machine_row(t, cx), window, cx))
                .saturating_sub(8);
            if let Some(requests) = self.request_strip(t, cx) {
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
                && self.machines.selected.is_none()
                && self.model.as_ref().is_some_and(|m| !m.requests.is_empty());
        }
        // With just Local there is no machine group. Preserve ticket space
        // when every direct project can share its row with the status.
        if self.machine_grouped() {
            return true;
        }
        let Some(model) = &self.model else {
            return false;
        };
        if model.repos.len() > 5 || !model.requests.is_empty() {
            return true;
        }
        let mut line = row()
            .child(self.machine_bar(t, cx))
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
            .child(self.machine_row(t, cx))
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
        let room = self.project_room(t, window, cx);
        let mut line = row().min_w_0();
        if !self.picker.wrapped
            && let Some(requests) = self.request_strip(t, cx)
        {
            line = line.child(requests).child(top_bar_divider(t));
        }
        let current = (!self.all_projects()).then_some(self.repo);
        let projects = self.ranked(model);
        let active = projects.iter().position(|p| Some(p.index) == current);
        let waiting = projects.iter().map(|p| p.count > 0).collect::<Vec<_>>();
        let tab_room = self.tab_room_with_all_projects(
            room,
            current.is_some(),
            !projects.is_empty(),
            t,
            window,
            cx,
        );
        let shown = fit_tabs(
            tab_room,
            active,
            &waiting,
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
        let mut visible = vec![None];
        let mut hidden = Vec::new();
        for (i, p) in projects.into_iter().enumerate() {
            if i < shown || Some(p.index) == current {
                visible.push(Some(p.index));
            } else if p.count > 0 {
                hidden.push(p.root);
            }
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
                projects_button(t, self.picker.open())
                    .on_click(cx.listener(|s, _, w, cx| s.open_picker(Vec::new(), w, cx))),
            ),
        )
    }
}
