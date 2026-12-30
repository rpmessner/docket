use super::{
    Machines, Page, Problem, Session, Shell, State, Tab,
    action::State as Phase,
    decisions::{Click, Decision, Reviewed, Target},
};
use crate::navigation::Event as Nav;
use crate::selection::Pane;
use crate::theme::Theme;
use crate::{kit, theme::Icon};
use docket_core::remote::{Card, Notice, Outcome};
use docket_core::{
    remote::{Config, Kind, Project, Section},
    steps,
};
use gpui::{Div, KeyDownEvent, Window, div, prelude::*, px, rgb};
use std::time::SystemTime;

mod coordinators;
mod pull_cards;
mod step_cards;
mod tickets;
pub(super) use tickets::Document;
fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}
fn line(text: String) -> Div {
    div().map(crate::hit!(text.clone())).child(text)
}
fn text_line(pane: Pane, cx: &Context<Shell>, text: String) -> Div {
    div()
        .map(crate::hit!(text.clone()))
        .child(pane.plain(cx, text))
}
fn read_slot(width: f32, pill: Div) -> Div {
    div()
        .flex()
        .flex_none()
        .w(px(width))
        .justify_end()
        .whitespace_nowrap()
        .map(crate::hit!("read slot"))
        .child(pill)
}
/// Status directly under the tabs in machine-wide readers. Keep the snapshot age beside its warning.
fn reader_status(
    t: Theme,
    ink: u32,
    label: String,
    age: Option<String>,
    detail: Option<&str>,
    trailing_detail: bool,
) -> Div {
    row()
        .flex_none()
        .flex_wrap()
        .when(trailing_detail, |strip| strip.px_4().py_2())
        .when(!trailing_detail, |strip| {
            strip.gap_x(px(12.)).gap_y_0().px(px(18.)).py(px(6.))
        })
        .border_b_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.wash(ink, if trailing_detail { 12 } else { 10 })))
        .child(
            div()
                .when(!trailing_detail, Styled::max_w_full)
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_size(px(if trailing_detail { 13. } else { 12.5 }))
                .text_color(rgb(if !trailing_detail && ink == t.identity {
                    t.foreground
                } else {
                    ink
                }))
                .child(label),
        )
        .when_some(age, |strip, age| strip.child(t.pill(ink).child(age)))
        .when_some(detail, |strip, detail| {
            strip
                .when(trailing_detail, |strip| strip.child(div().flex_1()))
                .child(
                    div()
                        .when(!trailing_detail, Styled::max_w_full)
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .text_color(rgb(t.muted))
                        .child(detail.to_owned()),
                )
        })
}

fn age(now: SystemTime, time: Option<SystemTime>) -> String {
    time.map(|t| now.duration_since(t).unwrap_or(std::time::Duration::ZERO))
        .map_or_else(
            || "No projects read yet".into(),
            |d| format!("read {} ago", crate::view::elapsed_label(d.as_secs())),
        )
}
fn counts(p: &Project) -> [Option<usize>; 4] {
    let s = &p.sections;
    [
        s.questions.rows.as_ref().map(|v| {
            v.iter()
                .filter(|q| crate::questions::open_decision(&q.question))
                .count()
        }),
        s.steps
            .rows
            .as_ref()
            .map(|v| v.iter().filter(|r| r.state == steps::State::Open).count()),
        s.pulls.rows.as_ref().map(|v| {
            v.iter()
                .filter(|r| !r.draft && r.approval() == Some(false))
                .count()
        }),
        s.go.rows
            .as_ref()
            .map(|v| v.iter().filter(|r| r.approved_by.is_none()).count()),
    ]
}
fn waiting(p: &Project) -> usize {
    counts(p)
        .into_iter()
        .flatten()
        .fold(0_usize, usize::saturating_add)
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
const DECISIONS: [(Nav, Tab); 4] = [
    (Nav::ShowQuestions, Tab::Questions),
    (Nav::ShowSteps, Tab::Steps),
    (Nav::ShowPulls, Tab::Pulls),
    (Nav::ShowGo, Tab::Go),
];

impl Machines {
    pub(crate) fn split(&self) -> bool {
        !self.menu
            && self
                .session()
                .is_some_and(|s| s.layout.split() && !tickets::scoped(s).is_empty())
    }
    pub(crate) fn reading(&self) -> bool {
        self.session().is_some_and(|s| {
            s.prefs.page.tickets.active().is_some() && s.prefs.page.tickets.selection.is_some()
        })
    }
    pub(crate) fn decision_data(&self) -> Option<(Nav, [usize; 4])> {
        let s = self.session()?;
        let page = &s.prefs.page;
        let (event, _) = DECISIONS.into_iter().find(|(_, tab)| *tab == page.tab)?;
        Some((event, project_counts(s, page.project.as_deref())))
    }
    pub(crate) fn decision_badge(&self, t: Theme) -> Option<Div> {
        let count = self
            .decision_data()?
            .1
            .into_iter()
            .fold(0, usize::saturating_add);
        (count > 0).then(|| {
            t.dot(if count > 9 {
                "9+".into()
            } else {
                count.to_string()
            })
        })
    }
}
impl Shell {
    pub(crate) fn far_decision(&mut self, event: Nav, cx: &mut Context<Self>) {
        let Some(s) = self.machines.session_mut() else {
            return;
        };
        let mut page = s.prefs.page.clone();
        let Some((_, tab)) = DECISIONS.into_iter().find(|(nav, _)| *nav == event) else {
            return;
        };
        page.tab = tab;
        page.tickets.decisions = true;
        s.pane(crate::desk::Event::Decisions);
        self.machine_page(page, cx);
    }
    pub(crate) fn toggle_far_decisions(&mut self) {
        self.cancel_divider();
        if let Some(s) = self.machines.session_mut() {
            s.pane(crate::desk::Event::Focus);
        }
    }
    fn switch(&mut self, name: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.viewer = None;
        self.desk.image_question = None;
        self.flush_wheel();
        self.cancel_divider();
        self.strip = crate::view::Strip::default();
        if let Some(s) = self.machines.session_mut() {
            s.galleries.clear();
            s.viewing = None;
            s.pane(crate::desk::Event::Narrow);
        }
        self.picker.dismiss();
        self.popup.dismiss();
        self.machines.menu = false;
        self.selection.clear();
        self.machines.selected = name;
        self.machines.visit();
        self.click(Some("Switch machine"));
        if let Some(focus) = &self.desk_focus {
            focus.focus(window, cx);
        }
        self.discover(cx);
        cx.notify();
    }
    fn local_decision_count(&self) -> Option<String> {
        self.model.as_ref().map(|m| {
            tally(m.active_projects().flat_map(|(i, repo)| {
                [
                    (!m.unreadable_questions.contains(&repo.root))
                        .then(|| self.open_decision_count(i)),
                    (!m.unreadable_steps.contains(&repo.root)).then(|| self.step_badge(i)),
                    self.pull_count(i),
                    Some(self.go_count(i)),
                ]
            }))
        })
    }

    fn local_decisions(&self, t: Theme, cx: &Context<Self>) -> Div {
        let count = self.local_decision_count();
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
                        .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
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

    fn local_machine(&self, t: Theme, grouped: bool, cx: &Context<Self>) -> Div {
        let selected = &self.machines.selected;
        let local = self.local_decision_count();
        let open_decisions =
            selected.is_none() && local.as_deref().is_some_and(|n| !matches!(n, "0" | "?"));
        #[cfg(test)]
        let local_label = local
            .as_ref()
            .map_or_else(|| "Local".to_owned(), |n| format!("Local  {n}"));
        let compact = self.compact_bar();
        let (anchor, tab) = if grouped {
            (
                div(),
                kit::rail_tab(
                    t,
                    "machine-local",
                    "Local".into(),
                    selected.is_none(),
                    true,
                    compact,
                ),
            )
        } else {
            (
                kit::group(t).p_0(),
                kit::standalone_rail_button(
                    t,
                    "machine-local",
                    "Local".into(),
                    open_decisions,
                    compact,
                ),
            )
        };
        let local_tab = anchor.child(
            tab.when_some(
                self.picker
                    .machine_focus
                    .as_ref()
                    .filter(|_| grouped && selected.is_none()),
                InteractiveElement::track_focus,
            )
            .child(Icon::Monitor.draw(
                15.,
                if grouped && selected.is_none() {
                    t.accent
                } else {
                    t.muted
                },
            ))
            .child(div().map(crate::hit!("Local label")).child("Local"))
            .child(Theme::spot(t.colors[1]))
            .when_some(local.filter(|n| n != "0"), |b, n| b.child(t.dot(n)))
            .map(crate::hit!("Local machine"))
            .map(crate::hit!(local_label))
            .when(selected.is_some(), |b| {
                b.on_click(cx.listener(|s, _, w, cx| s.switch(None, w, cx)))
            })
            .when(open_decisions, |b| {
                b.aria_label("Local decisions across all projects")
                    .on_click(cx.listener(|s, _, w, cx| s.open_all_local_decisions(w, cx)))
                    .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                        if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                            cx.stop_propagation();
                            s.open_all_local_decisions(w, cx);
                        }
                    }))
            }),
        );
        local_tab
            .relative()
            .children(self.revision_marker(t, cx))
            .children(self.revision_card(t, cx))
    }
    pub(crate) fn machine_grouped(&self) -> bool {
        self.machines.legacy_ui()
            && (self.machines.selected.is_some() || !self.machines.routes.is_empty())
    }
    pub(crate) fn machine_bar(&self, t: Theme, cx: &Context<Self>) -> Div {
        if self.machines.legacy_ui() {
            self.legacy_machine_bar(t, cx)
        } else {
            self.local_decisions(t, cx)
        }
    }
    fn legacy_machine_bar(&self, t: Theme, cx: &Context<Self>) -> Div {
        let selected = &self.machines.selected;
        let grouped = self.machine_grouped();
        let local = self.local_machine(t, grouped, cx);
        if !grouped {
            return self.pairing_button(self.add_button(kit::group(t).child(local), t, cx), t, cx);
        }
        // Keep keyboard traversal stable even as the strip promotes the
        // current machine to the front of its scroll viewport.
        let mut choices = vec![None];
        let mut routes = Vec::new();
        for m in &self.machines.routes {
            let online = m.state == "connected";
            if online || selected.as_ref() == Some(&m.name) {
                choices.push(Some(m.name.clone()));
            }
            routes.push((m.name.clone(), online, self.machines.sessions.get(&m.key)));
        }
        if let Some(name) = selected
            && !choices.contains(selected)
        {
            choices.push(selected.clone());
            routes.push((name.clone(), false, None));
        }
        routes.sort_by_key(|(n, _, _)| Some(n) != selected.as_ref());
        let mut buttons = row()
            .gap(px(2.))
            .id(gpui::SharedString::from(format!(
                "machine-routes-{selected:?}"
            )))
            .min_w_0()
            .max_w(px(240.))
            .overflow_x_scroll()
            .on_scroll(docket_platform::keep_horizontal_scroll);
        for (i, (name, online, session)) in routes.into_iter().enumerate() {
            let active = selected.as_ref() == Some(&name);
            #[cfg(test)]
            let label = session.map_or_else(|| name.clone(), |s| format!("{name}  {}", total(s)));
            buttons = buttons.child(
                kit::rail_tab(
                    t,
                    ("machine", i),
                    if online {
                        name.clone()
                    } else {
                        format!("{name} Unreachable")
                    },
                    active,
                    online,
                    self.compact_bar(),
                )
                .when_some(
                    self.picker.machine_focus.as_ref().filter(|_| active),
                    InteractiveElement::track_focus,
                )
                .max_w(px(240.))
                .child(if online {
                    Icon::Server.draw(15., if active { t.accent } else { t.muted })
                } else {
                    Icon::ServerOff.draw(15., t.needs_you)
                })
                .map(crate::hit!(label.clone()))
                .child(div().min_w_0().truncate().child(name.clone()))
                .map(crate::hit!(name.clone()))
                .when(!online, |b| {
                    b.tooltip(move |_, cx| {
                        cx.new(|_| crate::connection::Tip("Unreachable".into(), t))
                            .into()
                    })
                })
                .when_some(session.filter(|s| online || s.data.is_some()), |b, s| {
                    b.child(t.dot(total(s)))
                })
                .when(online && !active, |b| {
                    b.on_click(cx.listener(move |s, _, w, cx| s.switch(Some(name.clone()), w, cx)))
                }),
            );
        }
        let tabs = kit::group(t)
            .p_0()
            .child(local)
            .child(buttons)
            .id("machine-tabs")
            .map(crate::hit!("Machine tabs"))
            .role(gpui::Role::TabList)
            .aria_label("Machines")
            .on_key_down(cx.listener(move |s, e, w, cx| {
                if let Some(next) = crate::view::adjacent(&choices, &s.machines.selected, e)
                    .and_then(|i| choices.get(i))
                {
                    s.switch(next.clone(), w, cx);
                    if let Some(h) = &s.picker.machine_focus {
                        h.focus(w, cx);
                    }
                    cx.stop_propagation();
                }
            }));
        self.pairing_button(
            self.add_button(kit::group(t).flex_none().child(tabs), t, cx),
            t,
            cx,
        )
    }
    pub(crate) fn far_work_link(
        target: &docket_core::stalled::ledger::Target,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        use docket_core::stalled::ledger::Target as Link;
        let (tab, id, label) = match target {
            Link::Question(id) => (Tab::Questions, id.clone(), "Open question".into()),
            Link::Options(id) => (Tab::Questions, id.clone(), "View options".into()),
            Link::Step(id) => (Tab::Steps, id.clone(), "Open step".into()),
            Link::Pull(n) => (Tab::Pulls, n.to_string(), format!("Open pull request #{n}")),
        };
        kit::secondary(t, "work-link", label, kit::State::Rest).on_click(cx.listener(
            move |shell, _, _, cx| {
                let Some(s) = shell.machines.session() else {
                    return;
                };
                let mut page = s.prefs.page.clone();
                page.tab = tab.clone();
                page.tickets.decisions = true;
                shell.machine_page(page, cx);
                if let Some(s) = shell.machines.session_mut() {
                    s.linked = Some(id.clone());
                }
            },
        ))
    }
    pub(crate) fn open_far_work(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(s) = self.machines.session() else {
            return;
        };
        let mut page = s.prefs.page.clone();
        let Some(project) = page.project.clone() else {
            return;
        };
        page.tickets.view = Some(super::Finder::List);
        page.tickets.decisions = false;
        page.tickets.selection = Some(super::Selection {
            project,
            ticket: id.into(),
            document: None,
        });
        self.machine_page(page, cx);
    }
    fn machine_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.machines.menu = false;
        if let Some(s) = self.machines.session_mut()
            && s.prefs.visit(page)
        {
            self.enter_machine_page(cx);
            self.click(Some("Change machine view"));
        }
        cx.notify();
    }
    pub(crate) fn history_swipe(
        &mut self,
        event: &gpui::ScrollEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.touch_phase != gpui::TouchPhase::Started {
            return;
        }
        let session = self.machines.current().cloned();
        let shell = cx.weak_entity();
        let app = cx.to_async();
        let travel = move |direction| {
            // AppKit can complete during dispatch or after switching machines.
            let session = session.clone();
            let shell = shell.clone();
            app.spawn(async move |cx| {
                drop(shell.update(cx, |s, cx| {
                    if let Some(key) = session {
                        if s.machines.current() == Some(&key) {
                            s.history_move(direction == gpui::NavigationDirection::Back, cx);
                        }
                    } else if s.machines.selected.is_none() {
                        s.travel(direction, cx);
                    }
                }));
            })
            .detach();
        };
        #[cfg(test)]
        if let Some(page) = cx.try_global::<crate::input_tests::Page>() {
            return travel(page.0);
        }
        docket_platform::track_history_swipe(event, travel);
    }

    pub(crate) fn history_move(&mut self, back: bool, cx: &mut Context<Self>) {
        if let Some(s) = self.machines.session_mut()
            && s.prefs.go(back)
        {
            self.enter_machine_page(cx);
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
    fn machine_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.viewer.is_some() {
            return;
        }
        let key = &e.keystroke;
        if let Some(docket_platform::Shortcut::History(direction)) =
            docket_platform::remote_shortcut(cx, key)
        {
            self.history_move(direction == gpui::NavigationDirection::Back, cx);
            if docket_platform::KeyMap::current(cx) == docket_platform::KeyMap::Command {
                cx.stop_propagation();
                w.prevent_default();
            }
            return;
        }
        if !self.machines.menu {
            if self.desk_focus.as_ref().is_some_and(|h| h.is_focused(w)) {
                if key.key == "tab" {
                    kit::tab_key(e, w, cx);
                } else {
                    self.ticket_key(e, cx);
                }
            }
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
                    && let Some(s) = m.session()
                {
                    let page = s.prefs.page.in_project(project.clone());
                    self.machine_page(page, cx);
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
        let mut menu = kit::menu_panel(t)
            .gap_2()
            .id("far-menu")
            .max_h(px(360.))
            .overflow_y_scroll()
            .child(
                div()
                    .p_2()
                    .truncate()
                    .bg(rgb(t.background))
                    .rounded_md()
                    .child(format!("Filter projects: {}", self.machines.filter)),
            );
        let choices = self.choices();
        if choices.is_empty() {
            menu = menu.child("No matches. Clear filters.");
        }
        for (i, (label, key)) in choices.into_iter().enumerate() {
            let page = s.prefs.page.in_project(key.clone());
            let mut choice = row().child(
                row()
                    .id(("project", i))
                    .min_w_0()
                    .flex_1()
                    .h(px(32.))
                    .px_2()
                    .rounded_md()
                    .cursor_pointer()
                    .when(i == self.machines.cursor, |d| {
                        d.bg(rgb(t.wash(t.accent, 15))).text_color(rgb(t.accent))
                    })
                    .hover(|d| d.text_color(rgb(t.accent)))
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
                choice = choice.child(
                    kit::secondary(t, ("pin", i), pin.into(), kit::State::Rest).on_click(
                        cx.listener(move |shell, _, _, cx| {
                            if let Some(session) = shell.machines.session_mut() {
                                session.prefs.toggle_pin(&key);
                            }
                            shell.save_machine();
                            cx.notify();
                        }),
                    ),
                );
            }
            menu = menu.child(choice);
        }
        div().child(menu)
    }
    fn remote_projects<'a>(&self, s: &'a Session) -> Vec<&'a Project> {
        let mut projects = s.projects();
        let direct = projects.len() <= 5;
        let limit = if self.size.width < px(860.) { 2 } else { 4 };
        let pins: Vec<_> = projects
            .iter()
            .filter(|p| s.prefs.pins.contains(&p.key))
            .take(limit)
            .map(|p| &p.key)
            .collect();
        projects.retain(|p| {
            direct
                || Some(&p.key) == s.prefs.page.project.as_ref()
                || pins.contains(&&p.key)
                || waiting(p) > 0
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
        projects
    }
    fn remote_project_tab(
        &self,
        projects: &[&Project],
        current: Option<usize>,
        index: Option<usize>,
        t: Theme,
    ) -> gpui::Stateful<Div> {
        let Some(project) = index.and_then(|i| projects.get(i)) else {
            return crate::view::all_projects_tab(
                t,
                current.is_none(),
                self.compact_bar(),
                self.picker.project_focus.as_ref(),
            );
        };
        let label = project.name.as_str();
        let tip = label.to_owned();
        let active = index == current;
        let totals = counts(project).map(Option::unwrap_or_default);
        kit::rail_tab(
            t,
            ("quick-project", index.unwrap_or(projects.len())),
            label.into(),
            active,
            true,
            self.compact_bar(),
        )
        .when_some(
            self.picker.project_focus.as_ref().filter(|_| active),
            InteractiveElement::track_focus,
        )
        .map(crate::hit!(label.to_owned()))
        .map(crate::hit!(format!("Project shortcut {label}")))
        .max_w(self.repo_tab_max_w(true))
        .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(tip.clone(), t)).into())
        .child(t.mark(label))
        .child(Shell::project_badges(label, totals, false, t))
    }
    fn machine_shortcuts(
        &self,
        s: &Session,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        use crate::view::{Mark, Marks, all_projects_divider, fit_tabs, more};
        let projects = self.remote_projects(s);
        let current = projects
            .iter()
            .position(|p| Some(&p.key) == s.prefs.page.project.as_ref());
        let tab = |index: Option<usize>, _: &Context<Self>| {
            Some(self.remote_project_tab(&projects, current, index, t))
        };
        let needs = projects
            .iter()
            .map(|p| Mark {
                waiting: waiting(p) > 0,
                running: 0,
            })
            .collect::<Vec<_>>();
        let tab_room = self.tab_room_with_all_projects(
            self.project_room(t, window, cx),
            current.is_some(),
            !projects.is_empty(),
            t,
            window,
            cx,
        );
        let shown = fit_tabs(
            tab_room,
            current,
            Marks {
                ranked: &needs,
                untabbed_running: 0,
            },
            tab,
            t,
            window,
            cx,
        )
        .shown;
        let mut hidden = Vec::new();
        let all_page = s.prefs.page.in_project(None);
        let mut visible = vec![None];
        let mut tabs = kit::group(t).children(tab(None, cx).map(|b| {
            b.on_click(cx.listener(move |shell, _, _, cx| shell.machine_page(all_page.clone(), cx)))
        }));
        let mut has_repo = false;
        for (i, p) in projects.iter().enumerate() {
            if i >= shown && Some(i) != current {
                if waiting(p) > 0 {
                    hidden.push(p.key.clone());
                }
                continue;
            }
            if !has_repo {
                tabs = tabs.child(all_projects_divider(t));
                has_repo = true;
            }
            let key = Some(p.key.clone());
            let page = s.prefs.page.in_project(key.clone());
            visible.push(key);
            tabs = tabs.children(tab(Some(i), cx).map(|b| {
                b.on_click(cx.listener(move |shell, _, _, cx| shell.machine_page(page.clone(), cx)))
            }));
        }
        let mut header = row().child(
            tabs.id("remote-project-tabs")
                .role(gpui::Role::TabList)
                .aria_label("Projects")
                .on_key_down(cx.listener(move |shell, e, _, cx| {
                    if let Some(session) = shell.machines.session()
                        && let Some(key) =
                            crate::view::adjacent(&visible, &session.prefs.page.project, e)
                                .and_then(|i| visible.get(i))
                    {
                        shell.machine_page(session.prefs.page.in_project(key.clone()), cx);
                        cx.stop_propagation();
                    }
                })),
        );
        if !hidden.is_empty() {
            header = header.child(more(t, hidden.len()).on_click(cx.listener(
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
    fn machine_root(&mut self, t: Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        self.far_editors(t, cx);
        let editing = self.machines.prepare_tools(window, cx)
            || self.machines.answers.editors.iter().any(|(k, (_, e))| {
                Some(&k.machine) == self.machines.current() && e.read(cx).focus.is_focused(window)
            });
        let adding = self.machine_form_focused(window, cx);
        let focus = self.desk_focus.get_or_insert_with(|| cx.focus_handle());
        if !editing
            && !adding
            && !focus.contains_focused(window, cx)
            && !self
                .picker
                .machine_focus
                .as_ref()
                .is_some_and(|h| h.is_focused(window))
        {
            focus.focus(window, cx);
        }
        stack()
            .gap_0()
            .track_focus(focus)
            .capture_key_down(Self::window_key)
            .capture_key_down(cx.listener(Self::pairing_key))
            .capture_key_down(cx.listener(Self::menu_key))
            .when(!adding && !self.popup.open(), |root| {
                root.capture_key_down(cx.listener(Self::text_key))
                    .capture_key_down(cx.listener(Self::divider_key))
                    .capture_key_down(cx.listener(Self::machine_key))
                    .on_key_down(kit::tab_key)
            })
            .size_full()
            .map(|root| t.well(root))
            .text_color(rgb(t.foreground))
            .text_size(px(13.))
    }

    pub(crate) fn machine_screen(
        &mut self,
        name: &str,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let wide = !self.narrow_window();
        if let Some(s) = self.machines.session_mut()
            && s.layout.narrow() == wide
        {
            s.pane(if wide {
                crate::desk::Event::Wide
            } else {
                crate::desk::Event::Narrow
            });
            if s.needs_tickets() {
                self.machines.visit();
                self.discover(cx);
            }
        }
        self.prepare_divider(window, cx);
        if !self.machines.menu
            && self
                .machines
                .session()
                .is_some_and(|s| self.far_decisions_visible(s))
        {
            self.prepare_far_images(cx);
        }
        let mut root = self.machine_root(t, window, cx);
        let mut header = self.top_bar(t, cx);
        let session = self.machines.session();
        if let Some(s) = session
            && s.data
                .as_ref()
                .is_some_and(|data| !data.projects.is_empty())
        {
            let projects = self.machine_shortcuts(s, t, window, cx);
            header = header.child(projects.child(
                crate::view::projects_button(t, self.machines.menu).on_click(cx.listener(
                    |shell, _, _, cx| {
                        shell.machines.menu = !shell.machines.menu;
                        shell.machines.first.clear();
                        shell.machines.filter.clear();
                        shell.machines.cursor = 0;
                        cx.notify();
                    },
                )),
            ));
        }
        let split = self.split_visible();
        // When Decisions is beside Home its machine chrome and controls still belong to it.
        let home_only =
            !self.machines.menu && !split && session.is_some_and(|s| s.home_visible(split));
        let triage = session.is_some_and(Session::reading_triage);
        root = root
            .child(t.frame(header.mx(Theme::inset()), false))
            .children(self.machine_form(t, window, cx))
            .when(!home_only, |root| {
                root.child(self.machine_strip(name, t, cx))
            })
            .children(self.revision_line(name, t, cx));
        let body = self.machine_body(root, name, t, window, cx);
        if self.machines.menu || home_only || triage {
            return body;
        }
        body.when(
            !self
                .machines
                .session()
                .is_some_and(|s| s.prefs.page.tab == Tab::Go && self.far_decisions_visible(s)),
            |body| body.children(self.machines.work_feedback(name, t, cx)),
        )
        .children(self.work_footer(t, cx))
        .children(self.limit_controls(t, cx))
    }

    fn machine_strip(&self, name: &str, t: Theme, cx: &Context<Self>) -> Div {
        let session = self.machines.session();
        let state = session.map_or(State::Offline, |s| s.state);
        let triage = session.is_some_and(Session::reading_triage);
        let failed = session.is_some_and(|s| {
            if triage {
                s.triage.failed || !s.triage.missing_projects().is_empty()
            } else {
                s.ticket_failure()
            }
        });
        let retry = if state == State::Connected && !failed {
            "Refresh"
        } else {
            "Retry"
        };
        let now = SystemTime::now();
        #[cfg(test)]
        let now = session.and_then(|s| s.strip_clock).unwrap_or(now);
        let status = self
            .machine_status(name, now)
            .flex_1()
            .text_color(rgb(t.muted));
        let status = match session {
            _ if triage => div().flex_1(),
            Some(s) if s.showing_tickets() && !tickets::scoped(s).is_empty() => {
                let source = tickets::source(s, t, now).flex_1();
                if state == State::Connected {
                    source
                } else {
                    stack().flex_1().child(source).child(status)
                }
            }
            Some(s) if state == State::Connected => row().flex_1().child(read_slot(
                128.,
                t.pill(t.identity)
                    .map(crate::hit!("read pill"))
                    .child(age(now, s.received)),
            )),
            _ => status,
        };
        row()
            .mx(Theme::inset())
            .px_2()
            .flex_none()
            .text_size(px(12.5))
            .bg(rgb(t.wash(t.identity, 12)))
            .map(crate::hit!("machine strip"))
            .child(
                line(if triage {
                    format!("Viewing {name}")
                } else {
                    format!("Actions apply to {name} only.")
                })
                .min_w_0()
                .truncate()
                .text_color(rgb(t.identity)),
            )
            .child(status.min_w_0().justify_end())
            .when(self.machines.legacy_ui(), |strip| {
                let label = self.pairing_label(name);
                let recording = name.to_owned();
                strip.child(
                    kit::secondary(t, "pair-machine", label.into(), kit::State::Rest)
                        .on_key_down(kit::tab_key)
                        .map(crate::hit!(label))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.pairing_open(&recording);
                            cx.notify();
                        })),
                )
            })
            .when(state != State::Refreshing, |d| {
                d.child(
                    kit::secondary(t, "retry", retry.into(), kit::State::Rest)
                        .on_key_down(kit::tab_key)
                        .on_click(cx.listener(|shell, _, _, cx| {
                            shell.refresh_machine_view(cx);
                        })),
                )
            })
    }

    pub(super) fn refresh_machine_view(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.machines.current().cloned() {
            self.machines.signed_approvals.refresh_machine(&id);
        }
        if let Some(s) = self.machines.session_mut() {
            s.retry_document();
            s.refresh_home();
            s.triage.next = None;
        }
        self.machines.visit();
        self.discover(cx);
        cx.notify();
    }

    fn far_decisions_visible(&self, s: &Session) -> bool {
        if self.split_visible() {
            !self.machines.reading()
        } else {
            s.layout != crate::desk::State::Focused && s.prefs.page.tickets.active().is_none()
        }
    }
    fn machine_body(
        &mut self,
        mut root: Div,
        name: &str,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let tabs = (!self.machines.menu
            && self.machines.session().is_some_and(|s| {
                s.data.as_ref().is_some_and(|d| !d.projects.is_empty())
                    && (self.split_visible() || self.far_decisions_visible(s))
            }))
        .then(|| self.decision_tabs(t, window, cx));
        let session = self.machines.session();
        if self.machines.answers.warning {
            root = root.child(
                line(
                    "Couldn’t save changes here. Nothing new was sent. Check local storage.".into(),
                )
                .p_2(),
            );
        }
        let Some(s) = session else {
            return root;
        };
        if self.machines.menu {
            return root.child(self.machine_picker(s, t, cx));
        }
        let Some(data) = &s.data else {
            return root.child(self.machines.unlisted(s, name, t, cx));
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
            return root
                .child(line(text).p_3())
                .child(self.machines.unlisted(s, name, t, cx));
        }
        let split = self.split_visible();
        let mut desk = self.frame_base(t).map(crate::hit!("machine desk"));
        if self.narrow_window() {
            desk = tickets::panes(desk, s, t, cx);
        }
        let mut panes = Self::pane_row();
        // As on Local, only a wide comparison spans the divider.
        let wide_pair = split && self.showing_pairs();
        let mut modal = if self.far_decisions_visible(s) {
            self.modal(t, window, cx)
        } else {
            None
        };
        let place = &s.prefs.page.tickets;
        let active = place.active().is_some() || s.layout == crate::desk::State::Focused;
        let view = tickets::View::new(
            self,
            s,
            name,
            t,
            place.view.unwrap_or(super::Finder::Home),
            cx,
        );
        if split || active {
            let left = self.pane_frame(t, active && !self.machines.reading(), true);
            panes = panes.child(view.render(left, split));
        }
        if let Some(tabs) = tabs {
            let right = self
                .pane_frame(t, !active || self.machines.reading(), false)
                .child(tabs);
            panes = panes.child(if split && self.machines.reading() {
                view.reading(right)
            } else {
                self.machine_list(right, s, name, t, cx)
                    .when(!wide_pair, |pane| pane.children(modal.take()))
            });
        }
        if split {
            panes = panes.child(self.divider_view(t, cx));
        }
        root.child(desk.child(panes.children(modal)))
    }
    fn machine_list(
        &self,
        root: Div,
        s: &Session,
        name: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let selected = s.prefs.page.project.as_ref();
        let projects = s.projects();
        let project = projects.iter().find(|p| Some(&p.key) == selected);
        let mut list = stack()
            .id("overview")
            .track_scroll(&s.decision_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_3();
        if s.prefs.page.tab == Tab::Go {
            list = list.children(self.machines.work_feedback(name, t, cx));
        }
        if matches!(s.prefs.page.tab, Tab::Questions | Tab::Steps) {
            list = list.child(self.machines.unlisted(s, name, t, cx));
        }
        if selected.is_some() && project.is_none() {
            return root
                .child(format!("Unavailable on {name}. Choose another project."))
                .child(crate::scroll_cue::wrap(
                    list,
                    &s.decision_scroll,
                    t.background,
                    t,
                ));
        }
        if selected.is_none() && matches!(s.prefs.page.tab, Tab::Go | Tab::Steps) {
            return root.child(crate::scroll_cue::wrap(
                list.child(line(format!("Choose a project on {name}"))),
                &s.decision_scroll,
                t.background,
                t,
            ));
        }
        for p in projects
            .into_iter()
            .filter(|p| selected.is_none_or(|k| *k == p.key))
        {
            list = list.child(section(self, s, p, name, t, cx));
        }
        root.child(crate::scroll_cue::wrap(
            list,
            &s.decision_scroll,
            t.background,
            t,
        ))
    }
    fn machine_status(&self, name: &str, now: SystemTime) -> Div {
        let session = self.machines.session();
        let received = session.and_then(|s| s.received);
        let age = age(now, received);
        let last = if received.is_some() {
            format!("Showing what was {age}.")
        } else {
            "No projects read yet.".into()
        };
        // Allow a break between sentences, not inside a timer. Leave room
        // for week-long outages (five digits of minutes) from the first tick.
        let status = div().flex().flex_wrap().gap_x(px(4.));
        let read = |text: String| div().min_w(px(252.)).whitespace_nowrap().child(text);
        let (prefix, suffix) = match session.map_or(State::Offline, |s| s.state) {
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
                let loss = since.map_or(0, |t| now.duration_since(t).map_or(0, |d| d.as_secs()));
                let duration = if loss == 0 {
                    String::new()
                } else {
                    format!(" for {}", crate::view::elapsed_label(loss))
                };
                let prefix = format!("Not connected to {name}");
                return status
                    .map(crate::hit!(format!("{prefix}{duration}.{reason} {last}")))
                    .child(
                        div().flex().min_w_0().child(prefix).child(
                            div()
                                .flex_none()
                                .min_w(px(100.))
                                .whitespace_nowrap()
                                .child(format!("{duration}.")),
                        ),
                    )
                    .when(!reason.is_empty(), |d| d.child(reason.trim_start()))
                    .child(read(last));
            }
            State::Refreshing if received.is_none() => return line(format!("Reading {name}…")),
            State::Refreshing => (format!("Refreshing {name} ·"), age),
            State::Connected => (format!("{name} ·"), age),
            State::Stale => {
                let reason = match session.and_then(|s| s.problem) {
                    Some(Problem::Failed(reason)) => reason,
                    _ => "Refresh overdue",
                };
                (format!("{reason}."), last)
            }
            State::Missing => {
                if session.is_some_and(|s| s.problem == Some(Problem::Missing)) {
                    (format!("Install docket on {name}."), last)
                } else {
                    (format!("Update docket on {name}."), last)
                }
            }
        };
        status
            .map(crate::hit!(format!("{prefix} {suffix}")))
            .child(prefix)
            .child(read(suffix))
    }
}

fn status(d: &Decision) -> String {
    match (&d.phase, &d.result) {
        (Phase::Draft, _) => "Draft kept here".into(),
        (Phase::Sent, _) => "Sent".into(),
        (Phase::Unknown | Phase::Retryable, _) => "Sent, not confirmed".into(),
        (Phase::Retiring, _) if matches!(d.reviewed, Reviewed::Pull { .. }) => {
            "Sent, not confirmed · Checking the previous request…".into()
        }
        (Phase::Changed, _) if matches!(d.reviewed, Reviewed::Pull { .. }) => {
            "Pull changed. Review it again before sending.".into()
        }
        (Phase::Retiring, _) if d.target.step => {
            "Sent, not confirmed · The step changed. Checking the previous response…".into()
        }
        (Phase::Changed, _) if d.target.step => {
            "This step changed. Review it again before sending.".into()
        }
        (Phase::Retiring, _) => {
            "Sent, not confirmed · The question changed. Checking the previous answer…".into()
        }
        (Phase::Changed, _) => "This question changed. Review it again before sending.".into(),
        (Phase::Refused, Some(Outcome::Refused { reason })) => format!("Refused · {reason}"),
        (Phase::Confirmed, Some(Outcome::Confirmed { at, notice, .. })) => {
            let delivery = match notice {
                Notice::None => "",
                Notice::Delivered => " · Notice delivered",
                Notice::Failed => " · Notice not delivered",
                Notice::Unknown => " · Notice delivery unknown",
            };
            let time = at.parse::<jiff::Timestamp>().map_or_else(
                |_| "Time unavailable".into(),
                |ts| crate::answered::date(ts, &jiff::Zoned::now(), true),
            );
            format!("Confirmed · {time}{delivery}")
        }
        _ => "Check the latest question".into(),
    }
}
fn feedback(mut card: Div, d: &Decision, t: Theme, cx: &Context<Shell>, editable: bool) -> Div {
    let color = match d.phase {
        Phase::Sent | Phase::Retiring => t.colors[0],
        Phase::Confirmed
            if matches!(
                d.result,
                Some(Outcome::Confirmed {
                    notice: Notice::Failed | Notice::Unknown,
                    ..
                })
            ) =>
        {
            t.needs_you
        }
        Phase::Confirmed => t.closed,
        Phase::Refused => t.colors[2],
        Phase::Draft => t.muted,
        Phase::Changed | Phase::Retryable | Phase::Unknown => t.needs_you,
    };
    let pane = if d.target.step {
        Pane::Steps
    } else {
        Pane::Questions
    };
    let line = |text| text_line(pane, cx, text);
    card = card.child(line(status(d)).text_color(rgb(color)));
    if !editable && !d.text.is_empty() {
        let text = d.text.clone();
        card =
            card.child(line(format!("Your draft: {}", d.text)))
                .child(
                    row().child(t.button("copy-draft", "Copy draft".into(), false).on_click(
                        cx.listener(move |_, _, _, cx| docket_platform::copy_text(cx, &text)),
                    )),
                );
    }
    if !d.marked.is_empty()
        && let Reviewed::Question(q) = &d.reviewed
    {
        let items: Vec<_> = d
            .marked
            .iter()
            .filter_map(|i| q.question.header.options.get(*i).cloned())
            .collect();
        card = card.child(line(format!("Your choices: {}", items.join(", "))));
    }
    card
}
impl Machines {
    fn unlisted(&self, s: &Session, name: &str, t: Theme, cx: &Context<Shell>) -> Div {
        let mut list = stack();
        for d in &self.answers.rows {
            if (s
                .data
                .as_ref()
                .is_some_and(|data| !data.projects.is_empty())
                && d.target.step != (s.prefs.page.tab == Tab::Steps))
                || Some(&d.target.machine) != self.current()
                || s.data.iter().flat_map(|x| &x.projects).any(|p| {
                    if d.target.step {
                        return p.key == d.target.project
                            && p.sections
                                .step_versions
                                .as_ref()
                                .is_some_and(|v| v.contains_key(&d.target.id));
                    }
                    p.key == d.target.project
                        && p.sections
                            .questions
                            .rows
                            .iter()
                            .flatten()
                            .any(|q| q.question.header.id == d.target.id)
                })
            {
                continue;
            }
            let card = match &d.reviewed {
                Reviewed::Work { .. } | Reviewed::Coordinator { .. } | Reviewed::Pull { .. } => {
                    continue;
                }
                Reviewed::Question(q) => Shell::far_question(&q.question, name, t, false, cx)
                    .child("Last reviewed · Current question unavailable"),
                Reviewed::Step { step, .. } => card(
                    t,
                    &format!("{name} · {}", d.target.project),
                    step.instruction.clone(),
                    Pane::Steps,
                    cx,
                )
                .child("Last reviewed · Current step unavailable"),
            };
            list = list.child(feedback(card, d, t, cx, false));
        }
        list
    }
}
fn question_recovery(phase: Phase, q: &Card) -> Option<(&'static str, Click)> {
    match phase {
        Phase::Retryable => Some(("Send again", Click::Retry)),
        Phase::Changed | Phase::Refused
            if crate::questions::waiting(&q.question)
                || q.question.header.status == docket_core::question::State::Answered =>
        {
            Some(("Review question", Click::Review))
        }
        Phase::Draft
        | Phase::Sent
        | Phase::Unknown
        | Phase::Retiring
        | Phase::Confirmed
        | Phase::Changed
        | Phase::Refused => None,
    }
}

impl Shell {
    fn illustrated_question(
        &self,
        gallery: &super::Gallery,
        q: &Card,
        source: &str,
        interactive: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let review = gallery.design(interactive);
        let mut shown = q.question.clone();
        if review.is_some() {
            shown.header.options.clear();
        }
        shown.evidence.retain(|u| !gallery.contains(u));
        let card = Shell::far_question(&shown, source, t, interactive, cx)
            .relative()
            .child(gallery.visibility(cx));
        if let Some(review) = review {
            let scope = gpui::SharedString::from(format!(
                "design-{}-{}",
                gallery.source.project, gallery.source.target
            ));
            card.child(self.review_body(&review, true, t, cx).id(scope))
        } else {
            card.child(gallery.previews(t, cx))
        }
    }
    fn decision_card(
        &self,
        s: &Session,
        source: &str,
        key: Target,
        q: &Card,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let online = s.fresh(&key, &q.version);
        let repeated = project_counts(s, s.prefs.page.project.as_deref())[0] > 1;
        let d = self.machines.answers.find(&key);
        let interactive = online
            && d.is_none_or(|draft| {
                matches!(draft.phase, Phase::Draft | Phase::Confirmed)
                    && s.data.as_ref().is_some_and(|x| x.store == draft.store)
            });
        let mut card = if let Some(g) = s.gallery(&key.project, &key.id) {
            self.illustrated_question(g, q, source, interactive, t, cx)
        } else {
            Shell::far_question(&q.question, source, t, interactive, cx)
        };
        let mut resend = false;
        if let Some(d) = d {
            let same_store = s.data.as_ref().is_some_and(|x| x.store == d.store);
            card = feedback(
                card,
                d,
                t,
                cx,
                same_store && d.phase == Phase::Draft && crate::questions::waiting(&q.question),
            );
            if !same_store {
                return card
                    .child("The records on this machine were replaced. Check the answer there.");
            }
            if matches!(d.phase, Phase::Changed | Phase::Retiring)
                && q.version != d.reviewed.version()
                && let Reviewed::Question(previous) = &d.reviewed
            {
                card = card.child(Shell::far_question(
                    &previous.question,
                    "Previously reviewed",
                    t,
                    false,
                    cx,
                ));
            }
            if online && let Some((label, action)) = question_recovery(d.phase, q) {
                let q = Reviewed::Question(Box::new(q.clone()));
                let button = if repeated {
                    kit::secondary
                } else {
                    kit::primary
                };
                return card.child(row().justify_end().child(
                    button(t, label, label.into(), kit::State::Rest).on_click(cx.listener(
                        move |shell, _, _, cx| {
                            shell.far_click(&key, &q, action.clone(), cx);
                        },
                    )),
                ));
            }
            if !matches!(d.phase, Phase::Draft | Phase::Confirmed) {
                return card;
            }
            resend = matches!(&d.result,Some(Outcome::Confirmed{notice:Notice::Failed|Notice::Unknown,version,..}) if version==&q.version);
        }
        let inputs = crate::questions::Inputs {
            editor: self
                .machines
                .answers
                .editors
                .get(&key)
                .map(|(_, editor)| editor),
            marked: d.map(|d| &d.marked),
            always: None,
            resend,
            dismiss: false,
            online,
            remote_repeated: Some(repeated),
        };
        let reviewed = Reviewed::Question(Box::new(q.clone()));
        let (fields, footer) = Shell::desk_answer_sections(
            &q.question,
            t,
            cx,
            inputs,
            self.machines
                .desk_chat(&key.project, q.question.header.ticket.as_deref(), t, cx),
            None,
            move |shell, response, cx| shell.far_click(&key, &reviewed, Click::Reply(response), cx),
        );
        card.child(fields).child(footer)
    }
}

fn card(t: Theme, source: &str, title: String, pane: Pane, cx: &Context<Shell>) -> Div {
    stack()
        .p_3()
        .flex_none()
        .rounded_md()
        .bg(rgb(t.surface))
        .child(text_line(pane, cx, source.to_owned()).text_color(rgb(t.muted)))
        .child(text_line(pane, cx, title).text_color(rgb(t.foreground)))
}
fn failure<T>(
    s: &Session,
    p: &Project,
    name: &str,
    label: &'static str,
    section: &Section<T>,
) -> Option<Div> {
    let error = section.error.as_ref()?;
    let age = age(
        SystemTime::now(),
        s.ages.get(&(p.key.clone(), label)).copied(),
    );
    Some(line(format!(
        "Couldn't read {label} on {name}: {error}. {age}. Retry."
    )))
}
fn section(
    shell: &Shell,
    s: &Session,
    p: &Project,
    name: &str,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    let m = &shell.machines;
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
        Tab::Steps => return shell.far_steps(s, p, name, t, cx),
        Tab::Questions => {
            let data = &sections.questions;
            list = list.children(failure(s, p, name, "Questions", data));
            let mut empty = true;
            let Some(machine) = m.current() else {
                return list;
            };
            let mut rows: Vec<_> = data.rows.iter().flatten().collect();
            rows.sort_by_key(|q| s.linked.as_ref() != Some(&q.question.header.id));
            for q in rows {
                let key = Target {
                    machine: machine.clone(),
                    project: p.key.clone(),
                    id: q.question.header.id.clone(),
                    step: false,
                };
                if !crate::questions::waiting(&q.question)
                    && m.answers.find(&key).is_none()
                    && q.question.header.status != docket_core::question::State::Answered
                {
                    continue;
                }
                empty = false;
                list = list.child(shell.decision_card(s, &source, key, q, t, cx));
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
            let mut rows: Vec<_> = data.rows.iter().flatten().collect();
            rows.sort_by_key(|p| s.linked.as_ref() != Some(&p.number.to_string()));
            for pull in rows {
                list = list.child(shell.pull_card(p, pull, name, t, cx));
            }
        }
        Tab::Go => {
            let data = &sections.go;
            list = list.children(failure(s, p, name, "Work approvals", data));
            if let (Some(a), Some(rows)) = (&sections.approvals, &data.rows)
                && rows
                    .iter()
                    .all(|row| row.ticket().is_some_and(|ticket| ticket.id == row.id))
            {
                return list.children(shell.far_go_rows(a, rows, t, cx));
            }
            return read_only_work(list, data, name, &source, t, cx);
        }
    }
    list
}
fn read_only_work(
    mut list: Div,
    data: &Section<docket_core::remote::Work>,
    name: &str,
    source: &str,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    for approved in [false, true] {
        list = list.child(Shell::go_heading(if approved {
            "Approved"
        } else {
            "Awaiting approval"
        }));
        let mut empty = true;
        for work in data
            .rows
            .iter()
            .flatten()
            .filter(|r| r.approved_by.is_some() == approved)
        {
            empty = false;
            let mut item = card(
                t,
                source,
                format!("{} · {}", work.id, work.title),
                Pane::Go,
                cx,
            )
            .child(Pane::Go.plain(cx, format!("P{} · {}", work.priority, work.progress)));
            if let Some(id) = &work.approved_by {
                item = item.child(Pane::Go.plain(cx, format!("Approved via {id}")));
            }
            if let Some(reason) = &work.hold {
                item = item.child(Pane::Go.plain(cx, format!("Held: {reason}")));
            }
            if !work.blocked_by.is_empty() {
                item = item
                    .child(Pane::Go.plain(cx, format!("Blockers: {}", work.blocked_by.join(", "))));
            }
            list = list.child(item);
        }
        if empty && data.error.is_none() {
            let message = if approved {
                format!("No approved work on {name}. Approvals stay on each machine.")
            } else {
                format!("No tickets need approval on {name}. Questions are on the Questions tab.")
            };
            list = list.child(line(message).px_3().text_color(rgb(t.muted)));
        }
    }
    list
}
