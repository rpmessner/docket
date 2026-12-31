use super::{Choice, Shell, Theme, model, row, stack};
use crate::{Event, kit, theme::Icon};
use gpui::{Div, KeyDownEvent, Stateful, Window, div, prelude::*, px, rgb};

const WIDTH: u32 = 204;

pub(super) fn sidebar_edge() -> u32 {
    WIDTH.saturating_add(u32::from(Theme::inset()))
}

impl Shell {
    pub(crate) fn sidebar_inset(&self) -> u32 {
        if self.ticket_header_visible() && self.model_defaults.is_none() && !self.compact_bar() {
            sidebar_edge()
        } else {
            0
        }
    }

    fn sidebar_count(&self) -> Option<String> {
        self.local_decision_count(self.all_delivery_count())
            .filter(|n| n != "0")
    }

    pub(in crate::view) fn sidebar_trigger(&self, t: Theme, cx: &Context<Self>) -> Stateful<Div> {
        let name = if self.all_projects() {
            Choice::All.label()
        } else {
            self.checkout_root()
                .map_or_else(|| "Projects".into(), model::name)
        };
        let count = self.sidebar_count();
        let label = count.as_ref().map_or_else(
            || format!("Project sidebar: {name}"),
            |n| format!("Project sidebar: {name}, {n} needs you"),
        );
        // The epic menu and Graph's zoom keys share this row, so give up room.
        let tight = self.single_width() < 546;
        let face = row()
            .flex_none()
            .h(px(28.))
            .w(px(if tight { 84. } else { 120. }))
            .gap_1()
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(t.control_border()))
            .when(!tight, |d| d.child(Icon::Layers.draw(13., t.muted)))
            .child(div().min_w_0().truncate().child(name))
            .when_some(count, |d, n| d.child(t.dot(n).flex_none().ml_auto()));
        kit::flat_button(t, "project-sidebar-trigger", &label, face)
            .aria_expanded(self.picker.sidebar_open || self.picker.open())
            .when_some(
                self.picker.sidebar_trigger.as_ref(),
                InteractiveElement::track_focus,
            )
            .map(crate::hit!("Open project sidebar"))
            .hover(|d| d.bg(rgb(t.surface)))
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(label.clone(), t)).into())
            .on_click(cx.listener(|s, _, w, cx| {
                s.dismiss_epics(cx);
                s.picker.sidebar_open = true;
                if let Some(focus) = &s.picker.sidebar_needs_you {
                    focus.focus(w, cx);
                }
                cx.notify();
            }))
    }

    fn sidebar_needs_you(&self, t: Theme, cx: &Context<Self>) -> Stateful<Div> {
        let count = self.sidebar_count();
        let pending = count.as_deref().is_some_and(|n| n != "?");
        let ink = if pending {
            t.color(docket_core::graph::State::Ready)
        } else {
            t.foreground
        };
        let label = count
            .as_ref()
            .map_or_else(|| "Needs you".into(), |n| format!("{n} needs you"));
        let face = row()
            .flex_none()
            .justify_between()
            .h(px(36.))
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(if pending { ink } else { t.control_border() }))
            .text_color(rgb(ink))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .bg(rgb(t.wash(ink, 9)))
            .child("Needs you")
            .when_some(count, |d, n| d.child(div().child(n)));
        kit::flat_button(t, "sidebar-needs-you", &label, face)
            .when_some(
                self.picker.sidebar_needs_you.as_ref(),
                InteractiveElement::track_focus,
            )
            .map(crate::hit!("Open Review desk"))
            .hover(|d| d.bg(rgb(t.wash(ink, 15))))
            .on_click(cx.listener(|s, _, w, cx| {
                s.picker.dismiss();
                s.dismiss_epics(cx);
                s.cancel_board_move(cx);
                if let Some(focus) = &s.desk_focus {
                    focus.focus(w, cx);
                }
                s.open_all_local_decisions(w, cx);
                cx.notify();
            }))
    }

    fn sidebar_scope(
        &self,
        pos: usize,
        choice: &Choice,
        count: usize,
        (current, tabbable): (bool, bool),
        t: Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let name = choice.label();
        let label = if count == 0 {
            name.clone()
        } else {
            format!("{name}, {count} needs you")
        };
        #[cfg(test)]
        let hit = format!("Sidebar project {name}");
        #[cfg(test)]
        let badge_hit = format!("Sidebar {name} badge {count}");
        let face = row()
            .flex_none()
            .justify_between()
            .h(px(32.))
            .px_2()
            .rounded_md()
            .text_color(rgb(if current { t.foreground } else { t.muted }))
            .when(current, |d| {
                d.bg(rgb(t.surface)).font_weight(gpui::FontWeight::MEDIUM)
            })
            .child(div().min_w_0().truncate().child(name))
            .when(count > 0, |d| {
                d.child(
                    t.dot(count.to_string())
                        .flex_none()
                        .map(crate::hit!(badge_hit)),
                )
            });
        let project_menu = match choice {
            Choice::All => None,
            Choice::Project(root) => Some(crate::menu::mark(
                cx,
                crate::menu::Subject::Project(root.clone()),
            )),
        };
        let choice = choice.clone();
        kit::flat_button(t, ("sidebar-project", pos), &label, face)
            .relative()
            .children(project_menu)
            .role(gpui::Role::Tab)
            .aria_selected(current)
            .tab_stop(tabbable)
            .when_some(
                self.picker.project_focus.as_ref().filter(|_| tabbable),
                InteractiveElement::track_focus,
            )
            .map(crate::hit!(hit))
            .hover(|d| d.bg(rgb(t.surface)).text_color(rgb(t.foreground)))
            .when(matches!(choice, Choice::All), |d| {
                d.map(crate::hit!("All projects tab"))
            })
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(label.clone(), t)).into())
            .on_click(cx.listener(move |s, _, w, cx| s.choose_sidebar_scope(&choice, w, cx)))
    }

    fn sidebar_choices(&self) -> Vec<(Choice, usize)> {
        let mut choices = vec![(Choice::All, 0)];
        if let Some(model) = &self.model {
            let mut projects = model
                .repos
                .iter()
                .enumerate()
                .filter_map(|(index, repo)| {
                    let current = index == self.repo && !self.all_projects();
                    if model.parked.contains(&repo.root) {
                        return current.then_some((false, &repo.root, 0));
                    }
                    let count = self
                        .needs_you(index)
                        .saturating_add(self.project_delivery_count(repo));
                    let pinned = self.picker.pins.contains(&repo.root);
                    (pinned || count > 0 || current).then_some((pinned, &repo.root, count))
                })
                .collect::<Vec<_>>();
            projects.sort_by_cached_key(|(pinned, root, _)| {
                (!pinned, model::name(root).to_lowercase())
            });
            choices.extend(
                projects
                    .into_iter()
                    .map(|(_, root, count)| (Choice::Project(root.clone()), count)),
            );
        }
        choices
    }

    pub(super) fn choose_sidebar_scope(
        &mut self,
        choice: &Choice,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.flush_wheel();
        let finder = self.finder();
        self.choose_scope(choice, cx);
        if !self.watched() {
            if self.finder() != finder {
                let event = if finder.graph() {
                    Event::ShowGraph
                } else if finder.list() {
                    Event::ShowList
                } else {
                    Event::Home
                };
                self.navigate(event, cx);
            }
            if self.desk.layout.decisions() {
                drop(self.pane(crate::desk::Event::Tickets));
            }
        }
        let focus = if self.compact_bar() {
            &self.picker.sidebar_trigger
        } else {
            &self.picker.project_focus
        };
        if let Some(focus) = focus {
            focus.focus(w, cx);
        }
    }

    pub(in crate::view) fn project_sidebar(&self, t: Theme, cx: &Context<Self>) -> Stateful<Div> {
        let choices = self.sidebar_choices();
        let current = if self.all_projects() {
            None
        } else {
            self.checkout_root()
        };
        let active = choices
            .iter()
            .position(|(c, _)| match c {
                Choice::All => current.is_none(),
                Choice::Project(root) => Some(root.as_path()) == current,
            })
            .unwrap_or(0);
        let cursor = self
            .picker
            .sidebar_cursor
            .as_ref()
            .and_then(|cursor| choices.iter().position(|(choice, _)| choice == cursor))
            .unwrap_or(active);
        let projects = self.sidebar_projects(t, cx);
        let overlay = self.compact_bar();
        t.frame(stack(), false)
            .id("project-sidebar")
            .tab_group()
            .tab_index(2)
            .tab_stop(false)
            .flex_none()
            .w(gpui::Pixels::from(WIDTH))
            .max_w_full()
            .min_h_0()
            .p_2()
            .gap_2()
            .bg(rgb(t.chrome))
            .when(overlay, |d| d.shadow_lg().occlude())
            .map(crate::hit!("Project sidebar"))
            .child(self.sidebar_needs_you(t, cx))
            .child(
                stack()
                    .id("sidebar-scopes")
                    .role(gpui::Role::TabList)
                    .aria_label("Projects")
                    .flex_1()
                    .min_h_0()
                    .gap_0()
                    .child(self.sidebar_scope(
                        0,
                        &Choice::All,
                        0,
                        (active == 0, cursor == 0),
                        t,
                        cx,
                    ))
                    .child(
                        stack()
                            .id("sidebar-project-list")
                            .track_scroll(&self.picker.sidebar_scroll)
                            .min_h_0()
                            .overflow_y_scroll()
                            .gap_0()
                            .map(crate::hit!("Sidebar project list"))
                            .children(choices.iter().enumerate().skip(1).map(
                                |(pos, (choice, count))| {
                                    self.sidebar_scope(
                                        pos,
                                        choice,
                                        *count,
                                        (pos == active, pos == cursor),
                                        t,
                                        cx,
                                    )
                                },
                            )),
                    )
                    .on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
                        if s.move_sidebar_cursor(e, cursor, &choices) {
                            cx.notify();
                            cx.stop_propagation();
                            w.prevent_default();
                        }
                    })),
            )
            .child(
                div()
                    .flex_none()
                    .pt_1()
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .child(projects),
            )
            .on_key_down(kit::tab_key)
    }

    fn move_sidebar_cursor(
        &mut self,
        e: &KeyDownEvent,
        cursor: usize,
        choices: &[(Choice, usize)],
    ) -> bool {
        if e.keystroke.modifiers.modified() {
            return false;
        }
        let next = match e.keystroke.key.as_str() {
            "up" => cursor
                .checked_sub(1)
                .unwrap_or_else(|| choices.len().saturating_sub(1)),
            "down" if cursor.saturating_add(1) == choices.len() => 0,
            "down" => cursor.saturating_add(1),
            _ => return false,
        };
        let Some((choice, _)) = choices.get(next) else {
            return false;
        };
        if next > 0 {
            self.picker
                .sidebar_scroll
                .scroll_to_item(next.saturating_sub(1));
        }
        self.picker.sidebar_cursor = Some(choice.clone());
        true
    }

    fn sidebar_projects(&self, t: Theme, cx: &Context<Self>) -> Stateful<Div> {
        let open = self.picker.open();
        let face = row()
            .h(px(32.))
            .px_2()
            .justify_between()
            .rounded_md()
            .text_color(rgb(if open { t.foreground } else { t.muted }))
            .when(open, |d| d.bg(rgb(t.surface)))
            .child("Projects")
            .child(Icon::Down.draw(12., t.muted));
        kit::flat_button(t, "sidebar-projects-menu", "Projects", face)
            .aria_expanded(open)
            .when_some(
                self.picker.sidebar_projects.as_ref(),
                InteractiveElement::track_focus,
            )
            .map(crate::hit!("Project picker"))
            .hover(|d| d.bg(rgb(t.surface)).text_color(rgb(t.foreground)))
            .on_click(cx.listener(|s, _, w, cx| s.open_picker(Vec::new(), w, cx)))
    }

    fn sidebar_overlay_open(&self) -> bool {
        self.ticket_header_visible()
            && self.compact_bar()
            && (self.picker.sidebar_open || self.picker.open())
    }

    pub(in crate::view) fn sidebar_footer_backdrop(
        &self,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        (self.ticket_header_visible() && (self.picker.open() || self.sidebar_overlay_open())).then(
            || {
                div()
                    .id("dismiss-sidebar-over-footer")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_click(cx.listener(|s, _, w, cx| {
                        if s.compact_bar() {
                            s.close_sidebar(w, cx);
                        } else {
                            s.close_project_menu(w, cx);
                        }
                    }))
            },
        )
    }

    pub(in crate::view) fn project_sidebar_overlay(
        &self,
        t: Theme,
        bottom_gap: gpui::Pixels,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.sidebar_overlay_open().then(|| {
            div()
                .absolute()
                .inset_0()
                .child(
                    div()
                        .id("dismiss-project-sidebar")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_click(cx.listener(|s, _, w, cx| s.close_sidebar(w, cx))),
                )
                .child(
                    div()
                        .absolute()
                        .left(Theme::inset())
                        .top_0()
                        .bottom(bottom_gap)
                        .max_w(gpui::Pixels::from(
                            u32::from(self.size.width)
                                .saturating_sub(u32::from(Theme::inset()).saturating_mul(2)),
                        ))
                        .flex()
                        .child(self.project_sidebar(t, cx)),
                )
        })
    }

    pub(in crate::view) fn sidebar_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.picker.sidebar_open || !self.compact_bar() || !self.ticket_header_visible() {
            return;
        }
        let (Some(needs), Some(projects)) = (
            &self.picker.sidebar_needs_you,
            &self.picker.sidebar_projects,
        ) else {
            return;
        };
        match e.keystroke.key.as_str() {
            "escape" => self.close_sidebar(w, cx),
            "tab" if e.keystroke.modifiers.shift && needs.is_focused(w) => projects.focus(w, cx),
            "tab" if !e.keystroke.modifiers.shift && projects.is_focused(w) => needs.focus(w, cx),
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
    }

    pub(super) fn close_sidebar(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.picker.dismiss();
        if let Some(focus) = &self.picker.sidebar_trigger {
            focus.focus(w, cx);
        }
        cx.notify();
    }
}
