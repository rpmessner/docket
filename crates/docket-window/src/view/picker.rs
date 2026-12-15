use super::{Shell, Theme, model, row, stack};
use crate::theme::Icon;
use gpui::{Div, KeyDownEvent, ScrollHandle, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeSet,
    io::{Read, Write},
    path::PathBuf,
};

mod shortcuts;
pub(crate) use shortcuts::width;

const FILE: &str = "pinned-projects.json";
#[derive(Clone, Default)]
pub(crate) struct Picker {
    pins: BTreeSet<PathBuf>,
    menu: Option<Menu>,
}
#[derive(Clone, Default)]
struct Menu {
    first: Vec<PathBuf>,
    error: Option<String>,
    query: String,
    active: usize,
    scroll: ScrollHandle,
}
#[derive(Clone)]
enum Choice {
    All,
    Project(PathBuf),
}
impl Choice {
    fn label(&self) -> String {
        match self {
            Self::All => "All projects".into(),
            Self::Project(root) => model::name(root),
        }
    }
}
impl Picker {
    pub(crate) fn load(journal: Option<&crate::journal::Journal>) -> Self {
        let pins = journal.map_or_else(BTreeSet::new, |j| match docket_platform::journal_options()
            .read(true)
            .open(j.0.join(FILE))
        {
            Ok(file) => match serde_json::from_reader(file.take(1024 * 1024)) {
                Ok(pins) => pins,
                Err(error) => {
                    drop(writeln!(std::io::stderr(), "docket project pins: {error}"));
                    BTreeSet::new()
                }
            },
            Err(_) => BTreeSet::new(),
        });
        Self { pins, menu: None }
    }
    pub(crate) fn dismiss(&mut self) {
        self.menu = None;
    }
    pub(crate) fn open(&self) -> bool {
        self.menu.is_some()
    }
    pub(crate) fn ordered<'a>(&self, model: &'a model::Model) -> Vec<&'a model::Checkout> {
        let mut repos: Vec<_> = model.repos.iter().collect();
        repos.sort_by_cached_key(|r| {
            (
                model.parked.contains(&r.root),
                !self.pins.contains(&r.root),
                model::name(&r.root).to_lowercase(),
            )
        });
        repos
    }
    fn choices(&self, model: &model::Model, filter: &str) -> Vec<Choice> {
        let query = filter.to_lowercase();
        let mut choices = vec![Choice::All];
        choices.extend(
            self.ordered(model)
                .into_iter()
                .map(|r| Choice::Project(r.root.clone())),
        );
        choices.retain(|c| c.label().to_lowercase().contains(&query));
        if let Some(menu) = self.menu.as_ref().filter(|m| !m.first.is_empty()) {
            choices.sort_by_cached_key(|choice| match choice {
                Choice::All => usize::MAX,
                Choice::Project(root) if model.parked.contains(root) => usize::MAX,
                Choice::Project(root) => menu
                    .first
                    .iter()
                    .position(|r| r == root)
                    .unwrap_or(usize::MAX),
            });
        }
        choices
    }
}
impl Shell {
    fn choose_scope(&mut self, choice: &Choice, cx: &mut Context<Self>) {
        self.picker.menu = None;
        match choice {
            Choice::All => {
                drop(self.show_all());
            }
            Choice::Project(root) => {
                if let Some(i) = self
                    .model
                    .as_ref()
                    .and_then(|m| m.repos.iter().position(|r| &r.root == root))
                {
                    self.change_repo(i);
                    self.navigate(crate::Event::Switch, cx);
                }
            }
        }
        cx.notify();
    }
    fn park_project(&mut self, root: &std::path::Path, parked: bool, cx: &mut Context<Self>) {
        use docket_core::coordinator::parking::{self, Event};
        let Some(model) = &mut self.model else { return };
        let action = if parked {
            Event::BringBack
        } else {
            Event::Park
        };
        match parking::change(&model.config_path, root, action) {
            Ok(config) => {
                model.routing.parked = config.parked;
                model.refresh_parking();
                // Discard route polls and config reloads started before the click.
                self.last_write = Some(std::time::Instant::now());
                self.installed = self.last_write;
                self.graph.invalidate();
                self.refresh_scope();
                self.refresh_ready(false, cx);
                if let Some(menu) = &mut self.picker.menu {
                    menu.error = None;
                    menu.first.clear();
                    menu.active = 0;
                    menu.scroll.scroll_to_item(0);
                }
            }
            Err(e) => {
                if let Some(menu) = &mut self.picker.menu {
                    menu.error = Some(format!(
                        "Could not update {}: {e}. Try again.",
                        model::name(root)
                    ));
                }
            }
        }
        cx.notify();
    }
    pub(crate) fn project_menu_target(&self, root: &PathBuf) -> Option<crate::menu::Target> {
        let model = self.model.as_ref()?;
        let i = model.repos.iter().position(|r| &r.root == root)?;
        (!model.parked.contains(root)).then_some(crate::menu::Target::Project {
            current: !self.all_projects() && i == self.repo,
            pinned: self.picker.pins.contains(root),
        })
    }
    pub(crate) fn choose_project(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        self.choose_scope(&Choice::Project(root), cx);
    }
    pub(crate) fn pin(&mut self, root: &PathBuf, cx: &mut Context<Self>) {
        if !self.picker.pins.remove(root) {
            self.picker.pins.insert(root.clone());
        }
        if let Some(menu) = &mut self.picker.menu {
            menu.active = 0;
            menu.scroll.scroll_to_item(0);
        }
        if let Some(j) = &self.journal {
            let result = docket_platform::journal_options()
                .create(true)
                .write(true)
                .truncate(true)
                .open(j.0.join(FILE))
                .and_then(|f| {
                    serde_json::to_writer(f, &self.picker.pins).map_err(std::io::Error::other)
                });
            if let Err(e) = result {
                drop(writeln!(std::io::stderr(), "docket project pins: {e}"));
            }
        }
        cx.notify();
    }
    pub(super) fn picker_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        self.history_key(e, w, cx);
        cx.stop_propagation();

        let Some(model) = &self.model else { return };
        let Some(query) = self.picker.menu.as_ref().map(|m| &m.query) else {
            return;
        };
        let choices = self.picker.choices(model, query);
        let Some(menu) = &mut self.picker.menu else {
            return;
        };
        let key = &e.keystroke;
        match key.key.as_str() {
            "escape" => self.picker.menu = None,
            "enter" => {
                if let Some(c) = choices.get(menu.active) {
                    self.choose_scope(c, cx);
                }
            }
            "up" | "down" => {
                menu.active = if key.key == "up" {
                    menu.active.saturating_sub(1)
                } else {
                    menu.active
                        .saturating_add(1)
                        .min(choices.len().saturating_sub(1))
                };
                menu.scroll.scroll_to_item(menu.active);
            }
            _ => {
                if key.key == "backspace" {
                    menu.query.pop();
                } else if key.key == "space" {
                    menu.query.push(' ');
                } else if !key.modifiers.control && !key.modifiers.platform && !key.modifiers.alt {
                    let text = key.key_char.as_deref().unwrap_or(&key.key);
                    if text.chars().count() == 1 {
                        menu.query.push_str(text);
                    }
                }
                menu.active = 0;
                menu.scroll.scroll_to_item(0);
            }
        }
        cx.notify();
    }
    pub(super) fn project_counts(&self, i: usize) -> [usize; 4] {
        if self
            .model
            .as_ref()
            .and_then(|m| m.repos.get(i))
            .is_some_and(model::Checkout::watched)
        {
            return [0, 0, self.pull_count(i).unwrap_or_default(), 0];
        }
        [
            self.waiting_count(i),
            self.step_badge(i),
            self.pull_count(i).unwrap_or_default(),
            self.go_count(i),
        ]
    }
    pub(super) fn all_counts(&self) -> [usize; 4] {
        let mut counts = [0usize; 4];
        for (i, _) in self.model.iter().flat_map(model::Model::active_projects) {
            for (total, n) in counts.iter_mut().zip(self.project_counts(i)) {
                *total = total.saturating_add(n);
            }
        }
        counts
    }
    pub(super) fn needs_you(&self, index: usize) -> usize {
        self.project_counts(index)
            .into_iter()
            .fold(0, usize::saturating_add)
    }
    pub(super) fn needs_you_button(
        dot: Div,
        index: usize,
        n: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        dot.id(("needs-you", index))
            .hover(|dot| dot.border_color(rgb(t.muted)))
            .tooltip(move |_, cx| {
                let text = if n == 1 {
                    "1 item needs you".to_owned()
                } else {
                    format!("{n} items need you")
                };
                cx.new(|_| crate::connection::Tip(text, t)).into()
            })
            .on_click(cx.listener(move |s, _, _, cx| {
                s.picker.menu = None;
                s.open_repo_badge(index, cx);
            }))
    }
    fn marked_name(name: &str, label: Div, t: Theme) -> Div {
        let mark = t.mark(name).map(crate::hit!(format!(
            "project mark {name} {}",
            name.chars().next().unwrap_or_default()
        )));
        row().min_w_0().gap(px(9.)).child(mark).child(label)
    }

    fn project_label(&self, choice: &Choice, t: Theme, cx: Option<&Context<Self>>) -> Div {
        let name = choice.label();
        let mut target = None;
        let mut warning = false;
        let counts = match choice {
            Choice::All => {
                return Self::project_badges(&name, self.all_counts(), false, t);
            }
            Choice::Project(root) if self.parked(root) => [0; 4],
            Choice::Project(root) => {
                if let Some((i, repo)) = self
                    .model
                    .as_ref()
                    .and_then(|m| m.repos.iter().enumerate().find(|(_, r)| &r.root == root))
                {
                    warning = !repo.lists_pulls()
                        || (!repo.watched() && self.coordinator_warning(root).is_some());
                    target = cx.map(|cx| (i, cx));
                    self.project_counts(i)
                } else {
                    [0; 4]
                }
            }
        };
        let label = Self::project_count(&name, counts, warning, t, target);
        Self::marked_name(&name, label, t)
    }
    pub(crate) fn project_badges(name: &str, counts: [usize; 4], warning: bool, t: Theme) -> Div {
        Self::project_count(name, counts, warning, t, None)
    }
    fn project_count(
        name: &str,
        counts: [usize; 4],
        warning: bool,
        t: Theme,
        target: Option<(usize, &Context<Self>)>,
    ) -> Div {
        let n = counts.into_iter().fold(0, usize::saturating_add);
        row()
            .min_w_0()
            .gap_1()
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .map(crate::hit!(format!("project text {name}")))
                    .child(name.to_owned()),
            )
            .when(warning, |d| {
                d.child(div().text_color(rgb(t.needs_you)).child("!"))
            })
            .when_some(super::count_label(n), |d, text| {
                let dot = t.dot(text).map(crate::hit!(format!("{name} badge {n}")));
                if let Some((i, cx)) = target {
                    d.child(Self::needs_you_button(dot, i, n, t, cx))
                } else {
                    d.child(dot)
                }
            })
    }
    fn open_picker(&mut self, first: Vec<PathBuf>, w: &mut Window, cx: &mut Context<Self>) {
        self.picker.menu = Some(Menu {
            first,
            ..Menu::default()
        });
        if let Some(h) = &self.desk_focus {
            h.focus(w, cx);
        }
        cx.notify();
    }
    fn header_budget(&self, fixed: u32, gaps: u32) -> u32 {
        self.single_width()
            .saturating_sub(Theme::HEADER_GUTTER * 2)
            .saturating_sub(gaps.saturating_mul(8))
            .saturating_sub(fixed)
    }
    pub(super) fn project_header(
        &self,
        header: Div,
        mut switcher: gpui::Stateful<Div>,
        model: &model::Model,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = model.theme.for_window(window);
        let Some(repo) = model.repos.get(self.repo) else {
            return header.child(switcher);
        };
        let current = if self.all_projects() {
            Choice::All
        } else {
            Choice::Project(repo.root.clone())
        };
        let named = !self.all_projects() && !model.parked.contains(&repo.root);
        let button = |cx: &Context<Self>, tight: bool| {
            t.button_frame("project-picker", false)
                .h(px(28.))
                .rounded(px(7.))
                .bg(rgb(t.chrome))
                .border_0()
                .text_color(rgb(t.muted))
                .map(crate::hit!("Project picker"))
                .flex()
                .items_center()
                .min_w_0()
                .gap_2()
                .max_w(px(300.))
                .child(
                    if !self.all_projects() && model.parked.contains(&repo.root) {
                        div().child("Projects")
                    } else if !self.all_projects() && model.repos.len() <= 5 {
                        let name = current.label();
                        let label = div()
                            .min_w_0()
                            .truncate()
                            .map(crate::hit!("picker text"))
                            .child(name.clone());
                        Self::marked_name(&name, label, t).when(tight, Styled::gap_1)
                    } else {
                        self.project_label(&current, t, None)
                    },
                )
                .when(tight, |b| b.px_0().gap_1())
                .child(Icon::Down.draw(13., t.muted))
                .on_click(cx.listener(|s, _, w, cx| s.open_picker(Vec::new(), w, cx)))
        };
        if model.repos.len() <= 5 {
            // Reclaim the frame from the two 12px gutters before scrolling a project.
            let machine = width(self.machine_bar(t, cx), window, cx);
            let normal = self.header_budget(machine, 3);
            let budget = normal.saturating_add(Theme::SINGLE_TRIM);
            let natural = width(row().child(button(cx, false)), window, cx);
            let compact = natural.saturating_sub(20);
            // Tight picker: 18px mark, two 4px gaps, 27px text and 13px arrow.
            let minimum = if named { compact.min(66) } else { compact };
            let available = budget.saturating_sub(minimum);
            let mut needed = 0_u32;
            let mut whole = 0;
            let mut include = |item_width: u32| {
                if needed > 0 {
                    needed = needed.saturating_add(8);
                }
                needed = needed.saturating_add(item_width);
                if needed <= available {
                    whole = needed;
                }
            };
            for (i, request) in model.requests.iter().enumerate() {
                let item = row().child(Self::request_button(t, i, request, cx));
                include(width(item, window, cx));
            }
            for (i, r) in model.active_projects() {
                let item = row().child(self.repo_button(t, i, r, cx));
                include(width(item, window, cx));
                switcher = switcher.child(self.repo_button(t, i, r, cx));
            }
            // Leave the next project entirely beyond the initial viewport.
            if needed > available && (whole > 0 || model.requests.is_empty()) {
                switcher = switcher.max_w(gpui::Pixels::from(whole));
            }
            let snug = normal < needed.saturating_add(natural);
            let header = header.px(Theme::header_gutter(snug));
            let room = budget.saturating_sub(needed);
            let tight = named && room < compact;
            return header.child(div().flex_1()).child(switcher).child(
                button(cx, tight)
                    .flex_none()
                    .when(!tight && room < natural, Styled::px_1)
                    .when(tight, |b| b.max_w(gpui::Pixels::from(room.max(minimum)))),
            );
        }
        let fixed = row()
            .child(self.machine_bar(t, cx))
            .child(button(cx, false))
            .children(
                model
                    .requests
                    .first()
                    .map(|request| Self::request_button(t, 0, request, cx)),
            );
        // Two 12px gutters and two 8px gaps around the flexible spacer.
        let available = self.header_budget(width(fixed, window, cx), 2);
        let header = header.child(switcher).child(div().flex_1());
        self.shortcuts(header, model, available, window, cx)
            .child(button(cx, false))
    }
    pub(super) fn project_menu(&self, t: Theme, cx: &Context<Self>) -> Option<gpui::Stateful<Div>> {
        let menu = self.picker.menu.as_ref()?;
        let model = self.model.as_ref()?;
        let choices = self.picker.choices(model, &menu.query);
        let mut list = div()
            .id("project-options")
            .track_scroll(&menu.scroll)
            .min_h_0()
            .max_h(px(400.))
            .overflow_y_scroll();
        if choices.is_empty() {
            list = list.child(
                div()
                    .p_3()
                    .child("No matching projects. Try a shorter name."),
            );
        }
        let mut group = false;
        for (i, choice) in choices.into_iter().enumerate() {
            let mut line = row()
                .h(px(40.))
                .px_2()
                .rounded_md()
                .when(i == menu.active, |d| d.bg(rgb(t.border)));
            let select = choice.clone();
            line = line.child(
                row()
                    .id(("choose", i))
                    .map(crate::hit!(format!("Choose {}", choice.label())))
                    .when(matches!(choice, Choice::All), |d| {
                        d.map(crate::hit!("All projects"))
                    })
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .cursor_pointer()
                    .hover(|d| d.text_color(rgb(t.accent)))
                    .child(self.project_label(&choice, t, Some(cx)))
                    .on_click(cx.listener(move |s, _, _, cx| s.choose_scope(&select, cx))),
            );
            if let Choice::Project(root) = choice {
                let parked = model.parked.contains(&root);
                let verb = if parked { "Bring back" } else { "Park" };
                let path = root.clone();
                line = line.child(
                    t.button_frame(("park", i), false)
                        .map(crate::hit!(format!("{verb} {}", model::name(&root))))
                        .text_center()
                        .child(verb)
                        .on_click(
                            cx.listener(move |s, _, _, cx| s.park_project(&path, parked, cx)),
                        ),
                );
                if parked {
                    if !group {
                        group = true;
                        line = stack()
                            .child(
                                div()
                                    .map(crate::hit!("Parked"))
                                    .px_2()
                                    .py_1()
                                    .text_sm()
                                    .text_color(rgb(t.muted))
                                    .child("Parked"),
                            )
                            .child(line);
                    }
                    list = list.child(line);
                    continue;
                }
                let pinned = self.picker.pins.contains(&root);
                let verb = if pinned { "Unpin" } else { "Pin" };
                line = line.child(
                    t.button_frame(("pin", i), false)
                        .map(crate::hit!(format!("{verb} {}", model::name(&root))))
                        .w(px(62.))
                        .text_center()
                        .text_color(rgb(if pinned { t.accent } else { t.muted }))
                        .child(verb)
                        .on_click(cx.listener(move |s, _, _, cx| s.pin(&root, cx))),
                );
            }
            list = list.child(line);
        }
        Some(Self::picker_overlay(list, menu, model.repos.len(), t, cx))
    }
    fn picker_overlay(
        list: gpui::Stateful<Div>,
        menu: &Menu,
        total: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let panel = stack()
            .absolute()
            .right_3()
            .top(px(52.))
            .w(px(382.))
            .max_h(gpui::relative(0.85))
            .p_2()
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(t.border))
            .rounded_lg()
            .shadow_lg()
            .child(
                div()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(t.background))
                    .truncate()
                    .child(if menu.query.is_empty() {
                        format!("Type to filter projects ({total})")
                    } else {
                        menu.query.clone()
                    }),
            )
            .children(
                menu.error
                    .as_ref()
                    .map(|e| div().p_2().text_color(rgb(t.needs_you)).child(e.clone())),
            )
            .child(list)
            .child(
                div()
                    .px_2()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child("↑ ↓ Move     Enter Choose     Esc Close"),
            );
        div()
            .id("picker-overlay")
            .absolute()
            .inset_0()
            .occlude()
            .child(
                div()
                    .id("dismiss-picker")
                    .absolute()
                    .inset_0()
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.picker.menu = None;
                        cx.notify();
                    })),
            )
            .child(panel.occlude())
    }
}
