use super::{Page, Problem, Session, Shell, State, Tab};
use crate::theme::Theme;
use docket_core::{
    remote::{Config, Kind, Project, Section},
    steps,
};
use gpui::{Div, KeyDownEvent, ScrollHandle, Window, div, prelude::*, px, rgb};
use std::time::SystemTime;

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}
fn line(text: String) -> Div {
    div().map(crate::hit!(text.clone())).child(text)
}
fn age(time: Option<SystemTime>) -> String {
    time.map(|t| t.elapsed().unwrap_or(std::time::Duration::ZERO))
        .map_or_else(
            || "No snapshot yet".into(),
            |d| format!("read {} ago", crate::view::elapsed_label(d.as_secs())),
        )
}
fn counts(p: &Project) -> [Option<usize>; 4] {
    let s = &p.sections;
    [
        s.questions
            .rows
            .as_ref()
            .map(|v| v.iter().filter(|q| crate::questions::waiting(q)).count()),
        s.steps
            .rows
            .as_ref()
            .map(|v| v.iter().filter(|r| r.state == steps::State::Open).count()),
        s.pulls.rows.as_ref().map(|v| {
            v.iter()
                .filter(|r| !r.draft && r.approved == Some(false))
                .count()
        }),
        s.go.rows
            .as_ref()
            .map(|v| v.iter().filter(|r| r.approved_by.is_none()).count()),
    ]
}
fn project_counts(s: &Session, key: Option<&str>) -> [usize; 4] {
    let mut totals = [0_usize; 4];
    for p in s
        .data
        .iter()
        .flat_map(|data| &data.projects)
        .filter(|p| key.is_none_or(|key| p.key == key))
    {
        for (sum, count) in totals.iter_mut().zip(counts(p)) {
            *sum = sum.saturating_add(count.unwrap_or_default());
        }
    }
    if key.is_none() {
        totals[1] = 0;
        totals[3] = 0;
    }
    totals
}
fn picker_button(s: &Session, t: Theme) -> gpui::Stateful<Div> {
    let key = s.prefs.page.project.as_deref();
    let label = s
        .data
        .iter()
        .flat_map(|d| &d.projects)
        .find(|p| Some(p.key.as_str()) == key)
        .map_or("All projects", |p| p.name.as_str());
    t.button_frame("far-project", false)
        .map(crate::hit!("Project picker"))
        .flex()
        .items_center()
        .min_w_0()
        .gap_2()
        .max_w(px(300.))
        .child(Shell::project_badges(
            label,
            project_counts(s, key),
            false,
            t,
        ))
        .child("▾")
}
fn tally(counts: impl Iterator<Item = Option<usize>>) -> String {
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
fn total(s: &Session) -> String {
    let Some(data) = s.data.as_ref().filter(|d| d.config == Config::Ok) else {
        return "?".into();
    };
    tally(data.projects.iter().flat_map(counts))
}
impl Shell {
    fn switch(&mut self, name: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.flush_wheel();
        self.picker.dismiss();
        self.machines.menu = false;
        self.machines.selected = name;
        self.machines.visit();
        self.click(Some("Switch machine"));
        if let Some(focus) = &self.desk_focus {
            focus.focus(window, cx);
        }
        self.discover(cx);
        cx.notify();
    }
    pub(crate) fn machine_bar(&self, t: Theme, cx: &Context<Self>) -> Div {
        let selected = &self.machines.selected;
        let local = self.model.as_ref().map(|m| {
            tally(m.repos.iter().enumerate().flat_map(|(i, repo)| {
                [
                    (!m.unreadable_questions.contains(&repo.root)).then(|| self.waiting_count(i)),
                    (!m.unreadable_steps.contains(&repo.root)).then(|| self.step_badge(i)),
                    self.pull_count(i),
                    Some(self.go_count(i)),
                ]
            }))
        });
        let label = local.map_or_else(|| "Local".into(), |n| format!("Local  {n}"));
        let mut bar = row().flex_none().gap_1().child(
            t.button("machine-local", label, selected.is_none())
                .map(crate::hit!("Local machine"))
                .px_2()
                .on_click(cx.listener(|s, _, w, cx| s.switch(None, w, cx))),
        );
        let mut routes: Vec<_> = self
            .machines
            .routes
            .iter()
            .map(|m| m.name.clone())
            .collect();
        if let Some(name) = selected
            && !routes.contains(name)
        {
            routes.push(name.clone());
        }
        routes.sort_by_key(|n| Some(n) != selected.as_ref());
        let mut buttons = row()
            .id("machine-routes")
            .min_w_0()
            .max_w(px(240.))
            .overflow_x_scroll();
        for (i, name) in routes.into_iter().enumerate() {
            let session = self
                .machines
                .routes
                .iter()
                .find(|m| m.name == name)
                .and_then(|m| self.machines.sessions.get(&m.key));
            let label = session.map_or_else(|| name.clone(), |s| format!("{name}  {}", total(s)));
            buttons = buttons.child(
                t.button(("machine", i), label, selected.as_ref() == Some(&name))
                    .map(crate::hit!(name.clone()))
                    .px_2()
                    .flex_none()
                    .on_click(cx.listener(move |s, _, w, cx| s.switch(Some(name.clone()), w, cx))),
            );
        }
        bar = bar.child(buttons);
        bar
    }
    fn machine_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.machines.menu = false;
        if let Some(s) = self.machines.session_mut()
            && s.prefs.page != page
        {
            s.prefs.forward.clear();
            s.prefs
                .back
                .push(std::mem::replace(&mut s.prefs.page, page));
            if s.prefs.back.len() > 100 {
                s.prefs.back.remove(0);
            }
            s.scroll = ScrollHandle::default();
            self.save_machine();
            self.click(Some("Change machine view"));
        }
        cx.notify();
    }
    fn history_move(&mut self, back: bool, cx: &mut Context<Self>) {
        if let Some(s) = self.machines.session_mut() {
            let p = &mut s.prefs;
            let (from, to) = if back {
                (&mut p.back, &mut p.forward)
            } else {
                (&mut p.forward, &mut p.back)
            };
            if let Some(page) = from.pop() {
                to.push(std::mem::replace(&mut p.page, page));
                s.scroll = ScrollHandle::default();
                self.save_machine();
            }
        }
        cx.notify();
    }
    fn choices(&self) -> Vec<(String, Option<String>)> {
        let Some(s) = self.machines.session() else {
            return vec![];
        };
        let query = self.machines.filter.to_lowercase();
        let mut choices: Vec<_> = std::iter::once(("All projects".into(), None))
            .chain(
                s.projects()
                    .into_iter()
                    .map(|p| (p.name.clone(), Some(p.key.clone()))),
            )
            .filter(|(name, _)| name.to_lowercase().contains(&query))
            .collect();
        choices.sort_by_key(|(_, key)| {
            self.machines
                .first
                .iter()
                .position(|id| Some(id) == key.as_ref())
                .unwrap_or(usize::MAX)
        });
        choices
    }
    fn machine_key(&mut self, e: &KeyDownEvent, _w: &mut Window, cx: &mut Context<Self>) {
        let key = &e.keystroke;
        if key.modifiers.alt && matches!(key.key.as_str(), "left" | "right") {
            self.history_move(key.key == "left", cx);
            return;
        }
        if !self.machines.menu {
            return;
        }
        cx.stop_propagation();
        let choices = self.choices();
        let m = &mut self.machines;
        match key.key.as_str() {
            "escape" => m.menu = false,
            "up" => m.cursor = m.cursor.saturating_sub(1),
            "down" => {
                m.cursor = m
                    .cursor
                    .saturating_add(1)
                    .min(choices.len().saturating_sub(1));
            }
            "enter" => {
                if let Some((_, project)) = choices.get(m.cursor)
                    && let Some(tab) = m.session().map(|s| s.prefs.page.tab.clone())
                {
                    self.machine_page(
                        Page {
                            project: project.clone(),
                            tab,
                        },
                        cx,
                    );
                }
            }
            _ => {
                m.cursor = 0;
                if key.key == "backspace" {
                    m.filter.pop();
                } else if key.key == "space" {
                    m.filter.push(' ');
                } else if let Some(text) = &key.key_char {
                    m.filter.push_str(text);
                }
            }
        }
        cx.notify();
    }
    fn machine_picker(&self, s: &Session, t: Theme, cx: &Context<Self>) -> Div {
        let mut menu = stack()
            .id("far-menu")
            .max_h(px(360.))
            .overflow_y_scroll()
            .p_3()
            .child(format!("Filter projects: {}", self.machines.filter));
        let choices = self.choices();
        if choices.is_empty() {
            menu = menu.child("No matches. Clear filters.");
        }
        for (i, (label, key)) in choices.into_iter().enumerate() {
            let page = Page {
                project: key.clone(),
                tab: s.prefs.page.tab.clone(),
            };
            let mut choice = row().child(
                t.button_frame(("project", i), i == self.machines.cursor)
                    .map(crate::hit!(format!("Choose {label}")))
                    .child(Shell::project_badges(
                        &label,
                        project_counts(s, key.as_deref()),
                        false,
                        t,
                    ))
                    .on_click(
                        cx.listener(move |shell, _, _, cx| shell.machine_page(page.clone(), cx)),
                    ),
            );
            if let Some(key) = key {
                let pin = if s.prefs.pins.contains(&key) {
                    "Unpin"
                } else {
                    "Pin"
                };
                choice = choice.child(t.button(("pin", i), pin.into(), false).on_click(
                    cx.listener(move |shell, _, _, cx| {
                        if let Some(session) = shell.machines.session_mut()
                            && !session.prefs.pins.remove(&key)
                        {
                            session.prefs.pins.insert(key.clone());
                        }
                        shell.save_machine();
                        cx.notify();
                    }),
                ));
            }
            menu = menu.child(choice);
        }
        div().child(menu)
    }
    fn machine_shortcuts(
        &self,
        mut header: Div,
        s: &Session,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        use crate::view::header_width;
        let mut projects = s.projects();
        let direct = projects.len() <= 5;
        let limit = if self.size.width < px(860.) { 2 } else { 4 };
        let waiting = |p: &Project| {
            counts(p)
                .into_iter()
                .flatten()
                .fold(0_usize, usize::saturating_add)
        };
        let pins: Vec<_> = projects
            .iter()
            .filter(|p| s.prefs.pins.contains(&p.key))
            .take(limit)
            .map(|p| &p.key)
            .collect();
        projects.retain(|p| {
            direct
                || (Some(&p.key) != s.prefs.page.project.as_ref()
                    && (pins.contains(&&p.key) || waiting(p) > 0))
        });
        if !direct {
            projects.sort_by_key(|p| {
                if pins.contains(&&p.key) {
                    (false, 0)
                } else {
                    (true, usize::MAX.saturating_sub(waiting(p)))
                }
            });
        }
        let fixed = row()
            .child(self.machine_bar(t, cx))
            .child(picker_button(s, t));
        let mut remaining = u32::from(self.size.width)
            .saturating_sub(header_width(fixed, window, cx))
            .saturating_sub(32);
        let mut hidden: Vec<_> = projects
            .iter()
            .filter(|p| waiting(p) > 0)
            .map(|p| p.key.clone())
            .collect();
        let more = |n| t.button("far-more", format!("+{n} more need you"), false);
        for (i, p) in projects.iter().enumerate() {
            let button = || {
                t.button_frame(
                    ("quick-project", i),
                    Some(&p.key) == s.prefs.page.project.as_ref(),
                )
                .map(crate::hit!(p.name.clone()))
                .flex()
                .items_center()
                .flex_none()
                .px_2()
                .max_w(px(180.))
                .child(Shell::project_badges(
                    &p.name,
                    counts(p).map(Option::unwrap_or_default),
                    false,
                    t,
                ))
            };
            let width = header_width(row().child(button()), window, cx).saturating_add(8);
            let after = hidden.len().saturating_sub(usize::from(waiting(p) > 0));
            let reserve = if after == 0 {
                0
            } else {
                header_width(row().child(more(after)), window, cx).saturating_add(8)
            };
            if remaining < width.saturating_add(reserve) {
                break;
            }
            remaining = remaining.saturating_sub(width);
            hidden.retain(|id| *id != p.key);
            let page = Page {
                project: Some(p.key.clone()),
                tab: s.prefs.page.tab.clone(),
            };
            header = header.child(button().on_click(
                cx.listener(move |shell, _, _, cx| shell.machine_page(page.clone(), cx)),
            ));
        }
        if !hidden.is_empty() {
            header = header.child(more(hidden.len()).on_click(cx.listener(
                move |shell, _, _, cx| {
                    shell.machines.menu = true;
                    shell.machines.first.clone_from(&hidden);
                    shell.machines.filter.clear();
                    shell.machines.cursor = 0;
                    cx.notify();
                },
            )));
        }
        header
    }
    pub(crate) fn machine_screen(
        &mut self,
        name: &str,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let focus = self.desk_focus.get_or_insert_with(|| cx.focus_handle());
        if !focus.is_focused(window) {
            focus.focus(window, cx);
        }
        let mut root = stack()
            .track_focus(focus)
            .capture_key_down(cx.listener(Self::machine_key))
            .size_full()
            .bg(rgb(t.background))
            .text_color(rgb(t.foreground))
            .text_size(px(13.));
        let mut header = row()
            .p_3()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(self.machine_bar(t, cx));
        let session = self.machines.session();
        if let Some(s) = session
            && s.data
                .as_ref()
                .is_some_and(|data| !data.projects.is_empty())
        {
            header = self.machine_shortcuts(header.child(div().flex_1()), s, t, window, cx);
            header = header.child(picker_button(s, t).on_click(cx.listener(|shell, _, _, cx| {
                shell.machines.menu = !shell.machines.menu;
                shell.machines.first.clear();
                shell.machines.filter.clear();
                shell.machines.cursor = 0;
                cx.notify();
            })));
        }
        let state = session.map_or(State::Offline, |s| s.state);
        let retry = if state == State::Connected {
            "Refresh"
        } else {
            "Retry"
        };
        let status = self.machine_status(name);
        root = root.child(header).child(
            row()
                .px_3()
                .child(line(status).flex_1().text_color(rgb(t.muted)))
                .when(state != State::Refreshing, |d| {
                    d.child(t.button("retry", retry.into(), false).on_click(cx.listener(
                        |shell, _, _, cx| {
                            shell.machines.visit();
                            shell.discover(cx);
                            cx.notify();
                        },
                    )))
                }),
        );
        let Some(s) = session else {
            return root;
        };
        if self.machines.menu {
            return root.child(self.machine_picker(s, t, cx));
        }
        let Some(data) = &s.data else {
            return root;
        };
        if data.projects.is_empty() {
            let text = match data.config {
                Config::Missing => format!("Set up docket on {name} in the checkout."),
                Config::Error => format!(
                    "Couldn't read config on {name}: {}",
                    data.reason.as_deref().unwrap_or("Invalid config")
                ),
                Config::Ok => format!("No projects configured on {name}."),
            };
            return root.child(line(text).p_3());
        }
        Self::machine_list(root, s, name, t, cx)
    }
    fn machine_list(mut root: Div, s: &Session, name: &str, t: Theme, cx: &Context<Self>) -> Div {
        let selected = s.prefs.page.project.as_ref();
        let projects = s.projects();
        let project = projects.iter().find(|p| Some(&p.key) == selected);
        let [questions, _, pulls, go] = project_counts(s, selected.map(String::as_str));
        let mut tabs = crate::view::panes::group(t);
        for (tab, title, count, color) in [
            (Tab::Questions, "Questions", questions, t.accent),
            (Tab::Pulls, "Pull requests", pulls, t.colors[0]),
            (Tab::Go, "Go", go, t.colors[1]),
        ] {
            let active = s.prefs.page.tab == tab;
            let page = Page {
                project: selected.cloned(),
                tab,
            };
            tabs = tabs.child(
                crate::view::panes::decision_tab(t, title, active, count, color).on_click(
                    cx.listener(move |shell, _, _, cx| shell.machine_page(page.clone(), cx)),
                ),
            );
        }
        root = root.child(tabs);
        let mut list = stack()
            .id("overview")
            .track_scroll(&s.scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_3();
        if selected.is_some() && project.is_none() {
            return root.child(format!("Unavailable on {name}. Choose another project."));
        }
        if selected.is_none() && s.prefs.page.tab == Tab::Go {
            return root.child(line(format!("Choose a project on {name}")).p_3());
        }
        for p in projects
            .into_iter()
            .filter(|p| selected.is_none_or(|k| *k == p.key))
        {
            list = list.child(section(s, p, name, t));
        }
        root.child(list)
    }
    fn machine_status(&self, name: &str) -> String {
        let session = self.machines.session();
        let received = session.and_then(|s| s.received);
        let age = age(received);
        let last = if received.is_some() {
            format!("Showing what was {age}.")
        } else {
            "No snapshot yet.".into()
        };
        match session.map_or(State::Offline, |s| s.state) {
            State::Offline => {
                let since = session.and_then(|s| s.lost).or(self.machines.unknown_since);
                let reason = match self
                    .machines
                    .routes
                    .iter()
                    .find(|m| m.name == name)
                    .map(|m| m.state.as_str())
                {
                    Some("needs_login") => " Sign in with Herdr.",
                    Some("Herdr unavailable") => " Check Herdr.",
                    None => " Check the machine name in Herdr.",
                    _ => "",
                };
                let loss = since.map_or(0, |t| t.elapsed().map_or(0, |d| d.as_secs()));
                let duration = if loss == 0 {
                    String::new()
                } else {
                    format!(" for {}", crate::view::elapsed_label(loss))
                };
                format!("Not connected to {name}{duration}.{reason} {last}")
            }
            State::Refreshing if received.is_none() => format!("Reading {name}…"),
            State::Refreshing => format!("Refreshing {name} · {age}"),
            State::Connected => format!("{name} · {age}"),
            State::Stale => {
                let reason = match session.and_then(|s| s.problem) {
                    Some(Problem::Failed(reason)) => reason,
                    _ => "Refresh overdue",
                };
                format!("{reason}. {last}")
            }
            State::Missing => {
                if session.is_some_and(|s| s.problem == Some(Problem::Missing)) {
                    format!("Install docket on {name}. {last}")
                } else {
                    format!("Update docket on {name}. {last}")
                }
            }
        }
    }
}

fn card(t: Theme, source: &str, title: String) -> Div {
    stack()
        .p_3()
        .flex_none()
        .rounded_md()
        .bg(rgb(t.surface))
        .child(line(source.to_owned()).text_color(rgb(t.muted)))
        .child(line(title).text_color(rgb(t.accent)))
}
fn failure<T>(
    s: &Session,
    p: &Project,
    name: &str,
    label: &'static str,
    section: &Section<T>,
) -> Option<Div> {
    let error = section.error.as_ref()?;
    let age = age(s.ages.get(&(p.key.clone(), label)).copied());
    Some(line(format!(
        "Couldn't read {label} on {name}: {error}. {age}. Retry."
    )))
}
fn section(s: &Session, p: &Project, name: &str, t: Theme) -> Div {
    let source = format!("{name} · {}", p.name);
    let mut list = stack().flex_none();
    let sections = &p.sections;
    if s.prefs.page.project.is_none() && s.data.as_ref().is_some_and(|d| d.projects.len() > 1) {
        list = list.child(line(p.name.clone()).font_weight(gpui::FontWeight::SEMIBOLD));
    }
    if p.kind == Kind::Watch {
        list = list.child("Watch only · GitHub pull requests");
        if s.prefs.page.tab != Tab::Pulls {
            return list;
        }
    }
    match s.prefs.page.tab {
        Tab::Questions => {
            let data = &sections.questions;
            list = list.children(failure(s, p, name, "Questions", data));
            let mut empty = true;
            for q in data
                .rows
                .iter()
                .flatten()
                .filter(|q| crate::questions::waiting(q))
            {
                empty = false;
                list = list.child(Shell::read_only_question(q, &source, t));
            }
            if empty && data.error.is_none() {
                list = list.child(line(format!("No questions waiting for you on {name}.")));
            }
        }
        Tab::Pulls => {
            let data = &sections.pulls;
            list = list.children(failure(s, p, name, "Pull requests", data));
            if data.rows.as_ref().is_some_and(Vec::is_empty) && data.error.is_none() {
                list = list.child(line(format!(
                    "No open GitHub pull requests for this selection on {name}."
                )));
            }
            for pull in data.rows.iter().flatten() {
                list = list.child(Shell::read_only_pull(t, &source, name, pull));
            }
        }
        Tab::Go => {
            let data = &sections.go;
            list = list.children(failure(s, p, name, "Go", data));
            for approved in [false, true] {
                list = list.child(Shell::go_heading(if approved {
                    "Approved"
                } else {
                    "Go decisions"
                }));
                let mut empty = true;
                for work in data
                    .rows
                    .iter()
                    .flatten()
                    .filter(|r| r.approved_by.is_some() == approved)
                {
                    empty = false;
                    let mut item = card(t, &source, format!("{} · {}", work.id, work.title))
                        .child(format!("P{} · {}", work.priority, work.progress));
                    if let Some(id) = &work.approved_by {
                        item = item.child(format!("Go from {id}"));
                    }
                    if let Some(reason) = &work.hold {
                        item = item.child(format!("Held: {reason}"));
                    }
                    if !work.blocked_by.is_empty() {
                        item = item.child(format!("Blockers: {}", work.blocked_by.join(", ")));
                    }
                    list = list.child(item);
                }
                if empty && data.error.is_none() {
                    let message = if approved {
                        format!("No approved work on {name}. Go marks stay on each machine.")
                    } else {
                        format!(
                            "No tickets need a Go decision on {name}. Questions are on the Questions tab."
                        )
                    };
                    list = list.child(line(message).px_3().text_color(rgb(t.muted)));
                }
            }
        }
    }
    list
}
