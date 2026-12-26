use super::{Shell, Theme, model, row, stack};
use crate::kit;
use gpui::{Div, KeyDownEvent, ScrollHandle, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeSet,
    io::{Read, Write},
    path::PathBuf,
};

mod order;
mod project_type;
mod shortcuts;
use order::ProjectOrder;
pub(crate) use shortcuts::{
    Mark, Marks, adjacent, all_projects_divider, all_projects_tab, fit_tabs, more, projects_button,
    width,
};

const FILE: &str = "pinned-projects.json";
#[derive(Clone, Default)]
pub(crate) struct Picker {
    pub(crate) wrapped: bool,
    pub(crate) machine_focus: Option<gpui::FocusHandle>,
    pub(crate) project_focus: Option<gpui::FocusHandle>,
    model_defaults_focus: Option<gpui::FocusHandle>,
    pins: BTreeSet<PathBuf>,
    menu: Option<Menu>,
}
#[derive(Clone, Default)]
struct Menu {
    first: Vec<PathBuf>,
    /// Hidden projects with running builds, from the Projects button's count: tagged `N running`
    /// where the saved order puts them. Kept apart from `first`, which would drop the order
    /// controls.
    running: Vec<PathBuf>,
    error: Option<String>,
    order_error: Option<(PathBuf, String)>,
    query: String,
    active: usize,
    scroll: ScrollHandle,
    types: project_type::Types,
}
#[derive(Clone, PartialEq, Eq)]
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
        Self {
            pins,
            ..Self::default()
        }
    }
    pub(super) fn prepare_tabs(&mut self, cx: &mut Context<Shell>) {
        self.machine_focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        self.project_focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        self.model_defaults_focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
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
    fn choices(&self, model: &model::Model, menu: &Menu) -> Vec<Choice> {
        let query = menu.query.to_lowercase();
        let mut choices = vec![Choice::All];
        let repos = self.ordered(model);
        if menu.first.is_empty() {
            choices.extend(
                ProjectOrder::read(model)
                    .roots
                    .into_iter()
                    .map(Choice::Project),
            );
            choices.extend(
                repos
                    .into_iter()
                    .filter(|r| r.watched() || model.parked.contains(&r.root))
                    .map(|r| Choice::Project(r.root.clone())),
            );
        } else {
            choices.extend(repos.into_iter().map(|r| Choice::Project(r.root.clone())));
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
        choices.retain(|c| c.label().to_lowercase().contains(&query));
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
            Ok(change) => {
                let unparked = change.unparked.then(|| change.project());
                model.routing.parked = change.config.parked;
                model.refresh_parking();
                // Discard route polls and config reloads started before the click.
                self.last_write = Some(std::time::Instant::now());
                self.installed = self.last_write;
                self.graph.invalidate();
                self.refresh_scope();
                self.refresh_ready(false, cx);
                if let Some(project) = unparked {
                    Self::wake(
                        root,
                        None,
                        docket_core::question::delivery::Wake::Unparked(project),
                        cx,
                    );
                }
                if let Some(menu) = &mut self.picker.menu {
                    menu.error = None;
                    menu.order_error = None;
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
        let Some(menu) = self.picker.menu.as_ref() else {
            return;
        };
        let choices = self.picker.choices(model, menu);
        let Some(menu) = &mut self.picker.menu else {
            return;
        };
        let key = &e.keystroke;
        let model_focus = self.picker.model_defaults_focus.as_ref();
        let model_focused = model_focus.is_some_and(|focus| focus.is_focused(w));
        if key.key == "tab" {
            if model_focused {
                if let Some(focus) = &self.desk_focus {
                    focus.focus(w, cx);
                }
            } else if let Some(focus) = model_focus {
                focus.focus(w, cx);
            }
            w.prevent_default();
            return;
        }
        if model_focused && matches!(key.key.as_str(), "enter" | "space") {
            w.prevent_default();
            self.open_model_defaults(w, cx);
            return;
        }
        if model_focused && let Some(focus) = &self.desk_focus {
            focus.focus(w, cx);
        }
        match key.key.as_str() {
            "escape" => {
                if !self.close_type_panel() {
                    self.picker.menu = None;
                }
            }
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
            self.repo_questions(i)
                .iter()
                .filter(|q| crate::questions::open_decision(q))
                .count(),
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
    pub(super) fn all_needs_you(&self) -> usize {
        self.model
            .iter()
            .flat_map(model::Model::active_projects)
            .map(|(index, _)| self.needs_you(index))
            .fold(0, usize::saturating_add)
    }
    pub(crate) fn needs_you(&self, index: usize) -> usize {
        self.project_counts(index)
            .into_iter()
            .fold(self.project_review_count(index), usize::saturating_add)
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
            Theme::monogram(name)
        )));
        row().min_w_0().gap(px(9.)).child(mark).child(label)
    }

    fn project_label(&self, choice: &Choice, t: Theme, cx: Option<&Context<Self>>) -> Div {
        let name = choice.label();
        let mut target = None;
        let mut warning = false;
        let total = match choice {
            Choice::All => {
                return Self::project_count(&name, self.all_needs_you(), false, t, None);
            }
            Choice::Project(root) if self.parked(root) => 0,
            Choice::Project(root) => {
                if let Some((i, repo)) = self
                    .model
                    .as_ref()
                    .and_then(|m| m.repos.iter().enumerate().find(|(_, r)| &r.root == root))
                {
                    warning = !repo.lists_pulls()
                        || (!repo.watched() && self.coordinator_warning(root).is_some());
                    target = cx.map(|cx| (i, cx));
                    self.needs_you(i)
                } else {
                    0
                }
            }
        };
        let label = Self::project_count(&name, total, warning, t, target);
        Self::marked_name(&name, label, t)
    }
    pub(crate) fn project_badges(name: &str, counts: [usize; 4], warning: bool, t: Theme) -> Div {
        let n = counts.into_iter().fold(0, usize::saturating_add);
        Self::project_count(name, n, warning, t, None)
    }
    fn project_count(
        name: &str,
        n: usize,
        warning: bool,
        t: Theme,
        target: Option<(usize, &Context<Self>)>,
    ) -> Div {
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
    /// Open from the Projects button: the saved-order list with hidden running projects tagged
    /// in place.
    pub(crate) fn open_running_picker(
        &mut self,
        running: Vec<PathBuf>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_picker(Vec::new(), w, cx);
        if let Some(menu) = &mut self.picker.menu {
            menu.running = running;
        }
    }
    pub(crate) fn open_picker(
        &mut self,
        first: Vec<PathBuf>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let types = self
            .model
            .as_ref()
            .map_or_else(project_type::Types::default, project_type::Types::read);
        self.picker.menu = Some(Menu {
            first,
            types,
            ..Menu::default()
        });
        if let Some(h) = &self.desk_focus {
            h.focus(w, cx);
        }
        cx.notify();
    }

    fn running_tag(&self, menu: &Menu, choice: &Choice, t: Theme) -> Option<Div> {
        let Choice::Project(root) = choice else {
            return None;
        };
        if !menu.running.contains(root) {
            return None;
        }
        let index = self
            .model
            .as_ref()?
            .repos
            .iter()
            .position(|r| &r.root == root)?;
        let n = self.running_in(index);
        (n > 0).then(|| {
            let text = format!("{n} running");
            div()
                .ml_2()
                .flex_none()
                .text_size(px(12.))
                .text_color(rgb(t.muted))
                .map(crate::hit!(text.clone()))
                .child(text)
        })
    }

    pub(super) fn project_menu(&self, t: Theme, cx: &Context<Self>) -> Option<gpui::Stateful<Div>> {
        let menu = self.picker.menu.as_ref()?;
        let model = self.model.as_ref()?;
        let choices = self.picker.choices(model, menu);
        let order = menu.first.is_empty().then(|| ProjectOrder::read(model));
        let mut list = div()
            .id("project-options")
            .track_scroll(&menu.scroll)
            .min_h_0()
            .max_h(px(if menu.types.is_open() { 560. } else { 400. }))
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
                .when(i == menu.active, |d| {
                    d.bg(rgb(t.wash(t.accent, 15))).text_color(rgb(t.accent))
                });
            let select = choice.clone();
            let ranked = match &choice {
                Choice::Project(root) => order
                    .as_ref()
                    .and_then(|order| order.index(root).map(|index| (order, index, root))),
                Choice::All => None,
            };
            line = line
                .child(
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
                        .children(ranked.map(|(order, index, _)| order.place_cell(index, t)))
                        .child(self.project_label(&choice, t, Some(cx)))
                        .children(self.running_tag(menu, &choice, t))
                        .on_click(cx.listener(move |s, _, _, cx| s.choose_scope(&select, cx))),
                )
                .children(ranked.and_then(|(order, index, root)| order.arrows(index, root, t, cx)));
            let mut type_panel = None;
            if let Choice::Project(root) = choice {
                let parked = model.parked.contains(&root);
                if !parked && menu.first.is_empty() {
                    type_panel = project_type::panel(t, &root, &menu.types, cx);
                    line = line.children(project_type::button(t, i, &root, &menu.types, cx));
                }
                let verb = if parked { "Bring back" } else { "Park" };
                let path = root.clone();
                line = line.child(
                    kit::secondary(t, ("park", i), verb.into(), kit::State::Rest)
                        .px_2()
                        .map(crate::hit!(format!("{verb} {}", model::name(&root))))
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
                let error = menu.order_error.as_ref().filter(|(path, _)| path == &root);
                let pinned = self.picker.pins.contains(&root);
                let verb = if pinned { "Unpin" } else { "Pin" };
                let pin = kit::secondary(t, ("pin", i), verb.into(), pinned.into())
                    .px_2()
                    .map(crate::hit!(format!("{verb} {}", model::name(&root))))
                    .w(px(62.))
                    .on_click(cx.listener(move |s, _, _, cx| s.pin(&root, cx)));
                line = order::with_error(line.child(pin), error.map(|(_, text)| text), t);
            }
            list = list.child(project_type::beneath(line, type_panel));
        }
        Some(self.picker_overlay(list, menu, model.repos.len(), t, cx))
    }
    fn model_defaults_entry(&self, t: Theme, cx: &Context<Self>) -> Div {
        row()
            .px_2()
            .gap_3()
            .justify_between()
            .child(div().text_color(rgb(t.muted)).child("This machine"))
            .child(
                kit::secondary(
                    t,
                    "project-menu-model-defaults",
                    "Model defaults".into(),
                    kit::State::Rest,
                )
                .when_some(
                    self.picker.model_defaults_focus.as_ref(),
                    InteractiveElement::track_focus,
                )
                .on_click(cx.listener(|s, _, w, cx| s.open_model_defaults(w, cx))),
            )
    }

    fn picker_overlay(
        &self,
        list: gpui::Stateful<Div>,
        menu: &Menu,
        total: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let top = px(if self.picker.wrapped { 96. } else { 52. });
        let panel = kit::menu_panel(t)
            .gap_2()
            .absolute()
            .right_3()
            .top(top)
            .w(px(match (menu.first.is_empty(), menu.running.is_empty()) {
                (false, _) => 382.,
                (true, true) => 560.,
                (true, false) => 660.,
            }))
            .max_w(gpui::Pixels::from(
                u32::from(self.size.width).saturating_sub(24),
            ))
            .max_h(gpui::Pixels::from(
                u32::from(self.size.height)
                    .saturating_sub(u32::from(top))
                    .saturating_sub(12),
            ))
            .child(self.model_defaults_entry(t, cx))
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
