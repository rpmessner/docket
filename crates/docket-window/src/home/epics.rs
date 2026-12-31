mod start;

use super::BOARD_COLUMNS;
use crate::{
    Shell,
    editor::Editor,
    kit,
    theme::{Icon, Theme},
};
use docket_core::{Repository, Ticket, column::Column};
use gpui::{
    Bounds, Div, Entity, FocusHandle, KeyDownEvent, Pixels, ScrollHandle, Window, canvas, div,
    prelude::*, px, rgb,
};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Default)]
pub(super) struct Picker {
    trigger: Option<FocusHandle>,
    panel_focus: Option<FocusHandle>,
    bounds: Option<Bounds<Pixels>>,
    menu: Option<Menu>,
    start: start::Start,
}

struct Menu {
    query: Option<Entity<Editor>>,
    text: String,
    active: Option<Choice>,
    finished: bool,
    scroll: ScrollHandle,
}

impl Picker {
    pub(super) fn snapshot(&self) -> Self {
        Self {
            menu: self.menu.as_ref().map(|m| Menu {
                query: None, // The capture has a separate GPUI app.
                text: m.text.clone(),
                active: m.active.clone(),
                finished: m.finished,
                scroll: super::snapshot_scroll(&m.scroll),
            }),
            start: self.start.clone(),
            ..Self::default()
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
enum Choice {
    All,
    Epic(PathBuf, String),
    Finished,
}

enum Row<'a> {
    All,
    Epic(&'a Repository, &'a Ticket, Progress),
    Finished(usize),
    Empty(&'static str),
}

impl Row<'_> {
    fn choice(&self) -> Option<Choice> {
        match self {
            Self::All => Some(Choice::All),
            Self::Epic(repo, epic, _) => Some(Choice::Epic(repo.root.clone(), epic.id.clone())),
            Self::Finished(_) => Some(Choice::Finished),
            Self::Empty(_) => None,
        }
    }

    fn face(self, all_projects: bool, expanded: bool, t: Theme) -> (String, Div) {
        let row = div().flex_none().px_2().py_1().rounded_md();
        match self {
            Self::All => ("All epics".into(), row.child("All epics")),
            Self::Epic(repo, epic, progress) => {
                let project = all_projects.then(|| crate::model::name(&repo.root));
                let label = project.as_ref().map_or_else(
                    || epic.title.clone(),
                    |project| format!("{} · {project}", epic.title),
                );
                (
                    label,
                    row.py(px(6.))
                        .child(progress.card(epic.title.clone(), project, t)),
                )
            }
            Self::Finished(n) => {
                let action = if expanded { "Hide" } else { "Show" };
                let label = format!("{action} {n} finished");
                (
                    label.clone(),
                    row.mt_1()
                        .pt_2()
                        .rounded(px(0.))
                        .border_t_1()
                        .border_color(rgb(t.border))
                        .text_color(rgb(t.muted))
                        .child(label),
                )
            }
            Self::Empty(message) => (
                message.into(),
                row.py_2().text_color(rgb(t.muted)).child(message),
            ),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Progress {
    lanes: [usize; 6],
    startable: usize,
}

fn finished(repo: &Repository, epic: &Ticket) -> bool {
    epic.status() == docket_core::Status::Closed || repo.epic_cards_done(&epic.id)
}

impl Progress {
    fn add(&mut self, column: Column) {
        for (lane, count) in BOARD_COLUMNS.into_iter().zip(&mut self.lanes) {
            if column == lane {
                *count = count.saturating_add(1);
            }
        }
    }

    fn done(self) -> usize {
        self.lanes.last().copied().unwrap_or_default()
    }

    fn total(self) -> usize {
        self.lanes.into_iter().sum()
    }

    fn detail(self) -> String {
        let [backlog, ready, working, review, blocked, _] = self.lanes;
        [
            (working, "in progress"),
            (review, "in review"),
            (blocked, "blocked"),
            (ready, "ready"),
            (backlog, "in backlog"),
        ]
        .into_iter()
        .find(|(n, _)| *n > 0)
        .map_or_else(
            || {
                if self.total() == 0 {
                    "No tickets yet".into()
                } else {
                    "All tickets done".into()
                }
            },
            |(n, label)| format!("{n} {label}"),
        )
    }

    fn card(self, title: String, project: Option<String>, t: Theme) -> Div {
        let total = self.total();
        let done = self.done();
        let percent = done
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or_default();
        let percent = u8::try_from(percent).unwrap_or(100);
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(div().min_w_0().truncate().child(title))
                    .child(
                        div()
                            .flex_none()
                            .text_xs()
                            .text_color(rgb(t.muted))
                            .child(format!("{done} of {total}")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .h(px(3.))
                    .w_full()
                    .rounded_full()
                    .bg(rgb(t.control_border()))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_grow(f32::from(percent))
                            .bg(rgb(t.color(docket_core::graph::State::Ready))),
                    )
                    .child(div().flex_grow(f32::from(100_u8.saturating_sub(percent)))),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap_2()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(self.detail())
                    .children(project.map(|project| div().min_w_0().truncate().child(project))),
            )
    }
}

impl Menu {
    fn active(&self, rows: &[Row<'_>]) -> Option<usize> {
        if let Some(choice) = &self.active {
            rows.iter()
                .position(|row| row.choice().as_ref() == Some(choice))
        } else if self.text.trim().is_empty() {
            Some(0)
        } else {
            rows.iter().position(|row| matches!(row, Row::Epic(..)))
        }
    }
}

impl Shell {
    pub(crate) fn prepare_epics(
        &mut self,
        visible: bool,
        t: Theme,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let picker = &mut self.home.picker;
        if !visible {
            picker.menu = None;
            return;
        }
        let trigger = picker
            .trigger
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        let panel_focus = picker.panel_focus.get_or_insert_with(|| cx.focus_handle());
        if let Some(model) = &self.model {
            picker.start.observe(&model.repos);
        }
        if let Some(menu) = &mut picker.menu {
            if let Some(query) = &menu.query {
                if !query.read(cx).focus.is_focused(w)
                    && !panel_focus.contains_focused(w, cx)
                    && !trigger.is_focused(w)
                {
                    picker.menu = None;
                }
            } else {
                let editor = cx
                    .new(|cx| Editor::search_hinted(t, menu.text.clone(), "Find an epic", "", cx));
                editor.read(cx).focus.clone().focus(w, cx);
                menu.query = Some(editor);
            }
        }
    }

    pub(crate) fn clear_epics(&mut self) {
        self.home.picker.menu = None;
        self.home.epic = None;
    }

    pub(crate) fn dismiss_epics(&mut self, cx: &mut Context<Self>) {
        if self.home.picker.menu.take().is_some() {
            cx.notify();
        }
    }

    fn close_epics(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_epics(cx);
        if let Some(focus) = &self.home.picker.trigger {
            focus.focus(w, cx);
        }
    }

    fn open_epics(&mut self, t: Theme, w: &mut Window, cx: &mut Context<Self>) {
        let active = self
            .home_epic()
            .map(|(repo, epic)| Choice::Epic(repo.root.clone(), epic.id.clone()));
        let finished = self
            .home_epic()
            .is_some_and(|(repo, epic)| finished(repo, epic));
        let query = cx.new(|cx| Editor::search_hinted(t, String::new(), "Find an epic", "", cx));
        query.read(cx).focus.clone().focus(w, cx);
        cx.observe(&query, |s, editor, cx| {
            let text = &editor.read(cx).text;
            if let Some(menu) = s
                .home
                .picker
                .menu
                .as_mut()
                .filter(|m| m.query.as_ref() == Some(&editor) && &m.text != text)
            {
                menu.active = None;
                menu.finished = !text.trim().is_empty();
                menu.text.clone_from(text);
                menu.scroll.set_offset(gpui::Point::default());
                cx.notify();
            }
        })
        .detach();
        self.home.picker.start.report = None;
        self.home.picker.start.last_epic = None;
        self.home.picker.menu = Some(Menu {
            query: Some(query),
            text: String::new(),
            active,
            finished,
            scroll: ScrollHandle::new(),
        });
        self.home.picker.bounds = None;
        cx.notify();
    }

    pub(crate) fn epic_control(&self, t: Theme, compact: bool, cx: &Context<Self>) -> Div {
        let epic = self.home_epic();
        let label = epic.map_or_else(|| "All epics".into(), |(_, e)| e.title.clone());
        let tip = epic.map_or_else(
            || label.clone(),
            |(repo, e)| format!("{} · {}", e.title, crate::model::name(&repo.root)),
        );
        let open = self.home.picker.menu.is_some();
        let shell = cx.entity();
        let trigger =
            super::board::board_control(t, "epic-filter", label.clone(), t.foreground, true)
                .when(compact, |button| button.px_1().max_w(px(108.)))
                .when(self.single_width() < 546 && epic.is_some(), |button| {
                    button.max_w(px(84.))
                })
                .map(crate::hit!("Epic filter"))
                .map(crate::hit!(format!("Epic filter: {label}")))
                .aria_label(format!("Epic filter: {label}"))
                .aria_expanded(open)
                .when_some(
                    self.home.picker.trigger.as_ref(),
                    InteractiveElement::track_focus,
                )
                .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(tip.clone(), t)).into())
                .on_click(cx.listener(move |s, _, w, cx| {
                    if s.home.picker.menu.is_some() {
                        s.close_epics(w, cx);
                    } else {
                        s.open_epics(t, w, cx);
                    }
                }))
                .on_key_down(cx.listener(move |s, key: &KeyDownEvent, w, cx| {
                    if !key.keystroke.modifiers.modified()
                        && matches!(key.keystroke.key.as_str(), "up" | "down")
                    {
                        s.open_epics(t, w, cx);
                        w.prevent_default();
                        cx.stop_propagation();
                    }
                }));
        div()
            .flex()
            .items_center()
            .gap_1()
            .flex_none()
            .child(div().relative().child(trigger).when_some(
                self.home.picker.menu.as_ref(),
                |anchor, menu| {
                    anchor
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, (), _, cx| {
                                    shell.update(cx, |s, _| s.home.picker.bounds = Some(bounds));
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .child(
                            gpui::deferred(
                                div().absolute().top_full().left_0().mt(px(10.)).child(
                                    gpui::anchored()
                                        .snap_to_window_with_margin(px(6.))
                                        .child(self.epics_panel(menu, t, cx)),
                                ),
                            )
                            .with_priority(2),
                        )
                },
            ))
            .when(epic.is_some(), |row| {
                row.child(kit::icon_button(
                    t,
                    "clear-epic",
                    "Clear epic filter",
                    Icon::Error,
                    26.,
                    kit::State::Rest,
                    cx.listener(|s, _, w, cx| s.choose_epic(Choice::All, w, cx)),
                ))
            })
    }

    fn epic_rows<'a>(&'a self, menu: &Menu) -> Vec<Row<'a>> {
        let term = menu.text.trim().to_lowercase();
        let mut rows = vec![Row::All];
        let mut finished = Vec::new();
        let mut any = false;
        for repo in self.ticket_repos() {
            let epics = repo.list(None, Some("epic"));
            any |= !epics.is_empty();
            let mut counts = BTreeMap::<&str, Progress>::new();
            for child in repo.list(None, None) {
                if let Some(parent) = &child.parent {
                    counts.entry(parent).or_default().add(child.column());
                }
                if self.home.picker.start.includes(repo, child) {
                    for epic in super::work::parents(repo, child) {
                        let progress = counts.entry(&epic.id).or_default();
                        progress.startable = progress.startable.saturating_add(1);
                    }
                }
            }
            for epic in epics
                .into_iter()
                .filter(|e| e.title.to_lowercase().contains(&term))
            {
                let row = Row::Epic(
                    repo,
                    epic,
                    counts.get(epic.id.as_str()).copied().unwrap_or_default(),
                );
                if self::finished(repo, epic) {
                    finished.push(row);
                } else {
                    rows.push(row);
                }
            }
        }
        if !finished.is_empty() {
            rows.push(Row::Finished(finished.len()));
            if menu.finished {
                rows.extend(finished);
            }
        } else if rows.len() == 1 {
            rows.push(Row::Empty(if any {
                "No epics match"
            } else {
                "No epics yet"
            }));
        }
        rows
    }

    fn epics_panel(&self, menu: &Menu, t: Theme, cx: &Context<Self>) -> impl IntoElement + use<> {
        let rows = self.epic_rows(menu);
        let selected = self.home_epic().map_or(Choice::All, |(repo, epic)| {
            Choice::Epic(repo.root.clone(), epic.id.clone())
        });
        let active = menu.active(&rows);
        let start = &self.home.picker.start;
        let with_actions = start.last_epic.is_some()
            || rows
                .iter()
                .any(|row| matches!(row, Row::Epic(_, _, p) if p.startable > 0));
        let width = u32::from(self.size.width)
            .saturating_sub(12)
            .min(if with_actions { 420 } else { 340 });
        let width = px(f32::from(u16::try_from(width).unwrap_or(420)));
        let height = u32::from(self.size.height)
            .saturating_sub(120)
            .clamp(96, 376);
        let height = px(f32::from(u16::try_from(height).unwrap_or(376)));
        kit::menu_panel(t)
            .id("epic-filter-menu")
            .when_some(
                self.home.picker.panel_focus.as_ref(),
                InteractiveElement::track_focus,
            )
            .tab_group()
            .tab_stop(false)
            .role(gpui::Role::Menu)
            .aria_label("Epics")
            .w(width)
            .gap_1()
            .p_2()
            .on_mouse_down_out(cx.listener(|s, e: &gpui::MouseDownEvent, _, cx| {
                if !s
                    .home
                    .picker
                    .bounds
                    .is_some_and(|b| b.contains(&e.position))
                {
                    s.dismiss_epics(cx);
                }
            }))
            .on_key_down(cx.listener(Self::epics_key))
            .children(menu.query.clone())
            .child(
                crate::scroll_cue::wrap_fitted(
                    div()
                        .id("epic-filter-rows")
                        .flex()
                        .flex_col()
                        .max_h(height)
                        .overflow_y_scroll()
                        .track_scroll(&menu.scroll)
                        .children(rows.into_iter().enumerate().map(|(i, row)| {
                            let action = self.epic_action(i, &row, t, cx);
                            let choice = row.choice();
                            let (label, face) = row.face(self.all_projects(), menu.finished, t);
                            let Some(choice) = choice else {
                                return face.map(crate::hit!(label)).into_any_element();
                            };
                            let chosen = choice == selected;
                            let face = face
                                .when(Some(i) == active, |d| d.bg(rgb(t.wash(t.accent, 13))))
                                .when(chosen, |d| d.text_color(rgb(t.accent)))
                                .hover(|d| d.bg(rgb(t.wash(t.accent, 19))));
                            let option = kit::menu_choice(face, ("epic-option", i), label, chosen)
                                .when(choice == Choice::Finished, |i| {
                                    i.aria_expanded(menu.finished)
                                })
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    s.choose_epic(choice.clone(), w, cx);
                                }));
                            if let Some(action) = action {
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .gap_2()
                                    .pr_1()
                                    .child(option.flex_1().min_w_0())
                                    .child(action)
                                    .into_any_element()
                            } else {
                                option.into_any_element()
                            }
                        })),
                    &menu.scroll,
                    t.chrome,
                    t,
                )
                .map(crate::hit!("Epic menu rows")),
            )
            .children(self.home.picker.start.feedback(t))
    }

    fn epic_action(
        &self,
        i: usize,
        row: &Row<'_>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let Row::Epic(repo, epic, progress) = row else {
            return None;
        };
        if progress.startable > 0 {
            return Some(
                self.epic_start_button(i, repo, epic, progress.startable, t, cx)
                    .into_any_element(),
            );
        }
        // A second click at the old button must not select the epic.
        self.home
            .picker
            .start
            .last_epic
            .as_ref()
            .filter(|(root, id)| root == &repo.root && id == &epic.id)
            .map(|_| {
                div()
                    .flex_none()
                    .w(px(start::BUTTON_WIDTH))
                    .into_any_element()
            })
    }

    fn choose_epic(&mut self, choice: Choice, w: &mut Window, cx: &mut Context<Self>) {
        if choice == Choice::Finished {
            if let Some(menu) = &mut self.home.picker.menu {
                menu.finished = !menu.finished;
                menu.active = Some(choice);
                cx.notify();
            }
            return;
        }
        self.close_epics(w, cx);
        match choice {
            Choice::All => self.return_home_epic(cx),
            Choice::Epic(root, id) => self.open_home_epic(root, id, cx),
            Choice::Finished => (),
        }
    }

    fn epics_key(&mut self, key: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &key.keystroke;
        if k.modifiers.modified() || (key.is_held && matches!(k.key.as_str(), "enter" | "escape")) {
            return;
        }
        let Some(menu) = self.home.picker.menu.as_ref() else {
            return;
        };
        match k.key.as_str() {
            "escape" => self.close_epics(w, cx),
            "up" | "down" | "enter"
                if !self.home.picker.panel_focus.as_ref().is_some_and(|panel| {
                    panel.contains_focused(w, cx)
                        && !menu
                            .query
                            .as_ref()
                            .is_some_and(|query| query.read(cx).focus.is_focused(w))
                }) =>
            {
                let rows = self.epic_rows(menu);
                let active = menu.active(&rows);
                let step = match k.key.as_str() {
                    "up" => Some(active.map_or(0, |i| i.saturating_sub(1))),
                    "down" => Some(
                        active.map_or(0, |i| i.saturating_add(1).min(rows.len().saturating_sub(1))),
                    ),
                    _ => active,
                };
                if let Some(step) = step
                    && let Some(choice) = rows.get(step).and_then(Row::choice)
                {
                    if k.key == "enter" {
                        self.choose_epic(choice, w, cx);
                    } else if let Some(menu) = &mut self.home.picker.menu {
                        menu.active = Some(choice);
                        menu.scroll.scroll_to_item(step);
                        cx.notify();
                    }
                }
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
    }
}
