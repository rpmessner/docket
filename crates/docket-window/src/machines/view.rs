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
            |d| format!("{} s old", d.as_secs()),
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
fn badge(p: &Project) -> String {
    let mut text = p.name.clone();
    for (label, count) in ["Q", "Steps", "PR", "Go"].into_iter().zip(counts(p)) {
        if let Some(n) = count.filter(|v| *v > 0) {
            use std::fmt::Write;
            if write!(text, "  {label} {n}").is_err() {
                break;
            }
        }
    }
    text
}
fn total(s: &Session) -> Option<usize> {
    let data = s.data.as_ref()?;
    if data.config != Config::Ok {
        return None;
    }
    let mut total = 0_usize;
    for p in &data.projects {
        for n in counts(p) {
            total = total.saturating_add(n?);
        }
    }
    Some(total)
}
impl Shell {
    fn switch(&mut self, name: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.flush_wheel();
        self.picker.dismiss();
        self.machines.menu = false;
        self.machines.selected = name;
        self.machines.visit();
        if let Some(focus) = &self.desk_focus {
            focus.focus(window, cx);
        }
        self.discover(cx);
        cx.notify();
    }
    pub(crate) fn machine_bar(&self, t: Theme, cx: &Context<Self>) -> Div {
        let selected = &self.machines.selected;
        let local = self.model.as_ref().map(|m| {
            (0..m.repos.len())
                .flat_map(|i| {
                    [
                        self.waiting_count(i),
                        self.step_badge(i),
                        self.pull_count(i).unwrap_or_default(),
                        self.go_count(i),
                    ]
                })
                .fold(0_usize, usize::saturating_add)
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
            let label = session.map_or_else(
                || name.clone(),
                |s| total(s).map_or_else(|| format!("{name}  ?"), |n| format!("{name}  {n}")),
            );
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
        std::iter::once(("All projects".into(), None))
            .chain(
                s.projects()
                    .into_iter()
                    .map(|p| (badge(p), Some(p.key.clone()))),
            )
            .filter(|(name, _)| name.to_lowercase().contains(&query))
            .collect()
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
                t.button(("project", i), label, i == self.machines.cursor)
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
        let selected = session.and_then(|s| s.prefs.page.project.as_ref());
        let projects = session.map_or_else(Vec::new, Session::projects);
        let project = projects.iter().find(|p| Some(&p.key) == selected);
        if !projects.is_empty() {
            let label = project.map_or_else(|| "All projects".into(), |p| badge(p));
            header = header.child(
                t.button("far-project", format!("{label}  ▾"), false)
                    .map(crate::hit!("Project picker"))
                    .min_w_0()
                    .truncate()
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.machines.menu = !shell.machines.menu;
                        shell.machines.filter.clear();
                        shell.machines.cursor = 0;
                        cx.notify();
                    })),
            );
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
                .child(line(format!("Read only · {status}")).flex_1())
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
        if projects.is_empty() {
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
        let mut tabs = row().px_3();
        for (id, tab, title) in [
            ("questions", Tab::Questions, "Questions"),
            ("go", Tab::Go, "Go"),
            ("pulls", Tab::Pulls, "Pull requests"),
        ] {
            let active = s.prefs.page.tab == tab;
            let page = Page {
                project: selected.cloned(),
                tab,
            };
            tabs = tabs.child(t.button(id, title.into(), active).on_click(
                cx.listener(move |shell, _, _, cx| shell.machine_page(page.clone(), cx)),
            ));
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
        match session.map_or(State::Offline, |s| s.state) {
            State::Offline => {
                let since = session.and_then(|s| s.lost).or(self.machines.unknown_since);
                let reason = self.machines.routes.iter().find(|m| m.name == name).map_or(
                    "Unavailable",
                    |m| match m.state.as_str() {
                        "needs_login" => "Sign in with Herdr",
                        "connected" => "Checking Herdr",
                        other => other,
                    },
                );
                let loss = since.map_or(0, |t| t.elapsed().map_or(0, |d| d.as_secs()));
                format!("Not connected to {name} since {loss} s ago · {reason} · {age}")
            }
            State::Refreshing if received.is_none() => format!("Reading {name}…"),
            State::Refreshing => format!("Refreshing {name} · {age}"),
            State::Connected => format!("Connected to {name} · {age}"),
            State::Stale => {
                let reason = match session.and_then(|s| s.problem) {
                    Some(Problem::Failed(reason)) => reason,
                    _ => "Refresh overdue",
                };
                format!("Stale · {age} · {reason}")
            }
            State::Missing => {
                if session.is_some_and(|s| s.problem == Some(Problem::Missing)) {
                    format!("Install docket on {name} · {age}")
                } else {
                    format!("Update docket on {name} · {age}")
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
fn pull_card(t: Theme, source: &str, name: &str, pull: &docket_core::remote::Pull) -> Div {
    let status = match pull.approved {
        Some(true) => "Approved",
        Some(false) => "Not approved",
        None => "Approval unknown",
    };
    let draft = if pull.draft { "Draft · " } else { "" };
    card(
        t,
        source,
        format!("GitHub · #{} · {}", pull.number, pull.title),
    )
    .child(format!(
        "{draft}{status} on {name} · {} → {}",
        pull.head, pull.base
    ))
    .child(pull.url.clone())
    .child(pull.body.clone())
}
fn section(s: &Session, p: &Project, name: &str, t: Theme) -> Div {
    let source = format!("{name} · {}", p.name);
    let mut list = stack().flex_none().child(line(source.clone()));
    let sections = &p.sections;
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
                let mut item = card(t, &source, q.header.title.clone())
                    .child(format!(
                        "{} · {:?} · {}",
                        q.header.id,
                        q.header.status,
                        q.header.ticket.as_deref().unwrap_or_default()
                    ))
                    .child(q.ask.clone());
                for opt in &q.header.options {
                    item = item.child(format!("• {opt}"));
                }
                if let Some(r) = &q.header.recommendation {
                    item = item.child(format!("Recommended: {r}"));
                }
                for e in &q.evidence {
                    item = item.child(format!("Evidence: {e}"));
                }
                list = list.child(item);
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
                list = list.child(pull_card(t, &source, name, pull));
            }
        }
        Tab::Go => {
            let data = &sections.go;
            list = list.children(failure(s, p, name, "Go", data));
            for approved in [false, true] {
                list = list.child(if approved { "Approved" } else { "Go decisions" });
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
                    list=list.child(line(if approved{format!("No approved work on {name}. Go marks stay on each machine.")}else{format!("No tickets need a Go decision on {name}. Questions are on the Questions tab.")}));
                }
            }
        }
    }
    list
}
