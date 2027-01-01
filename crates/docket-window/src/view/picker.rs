use super::{Shell, Theme, model, row, stack};
use crate::kit;
use gpui::{Div, KeyDownEvent, ScrollHandle, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeSet,
    io::{Read, Write},
    path::PathBuf,
};

mod menu_machine;
mod order;
mod project_type;
mod rows;
mod settings;
pub(crate) use settings::ticket_rule_words;
mod shortcuts;
mod sidebar;
mod summaries;
use order::ProjectOrder;
pub(crate) use settings::Screen;

const FILE: &str = "pinned-projects.json";
#[derive(Clone, Default)]
pub(crate) struct Picker {
    pub(crate) wrapped: bool,
    pub(crate) project_focus: Option<gpui::FocusHandle>,
    model_defaults_focus: Option<gpui::FocusHandle>,
    sidebar_open: bool,
    sidebar_cursor: Option<Choice>,
    sidebar_trigger: Option<gpui::FocusHandle>,
    sidebar_needs_you: Option<gpui::FocusHandle>,
    sidebar_projects: Option<gpui::FocusHandle>,
    sidebar_scroll: ScrollHandle,
    pins: BTreeSet<PathBuf>,
    chat_opening: BTreeSet<PathBuf>,
    menu: Option<Menu>,
}
#[derive(Clone)]
struct Menu {
    first: Vec<PathBuf>,
    /// Hidden projects with running builds, from the Projects button's count: tagged `N running`
    /// where the saved order puts them. Kept apart from `first`, which would drop the order
    /// controls.
    running: Vec<PathBuf>,
    error: Option<String>,
    order_error: Option<(PathBuf, String)>,
    chat_error: Option<(PathBuf, String)>,
    query: String,
    active: usize,
    scroll: ScrollHandle,
    /// What the saved order is doing: browsing, a row held by its grip, writing, or failed.
    state: menu_machine::State,
    /// Row index a held row is over, and the project held.
    over: Option<usize>,
    dragging: Option<PathBuf>,
    /// The row under the pointer, which shows its tools.
    hovered: Option<usize>,
    /// Each project's second line, read once when the menu opens.
    summaries: std::collections::BTreeMap<PathBuf, summaries::Summary>,
}
impl Menu {
    /// Run one event through the table; `Some(true)` when it asks for the order to be written,
    /// `None` when the table refuses it in this state.
    fn step(&mut self, event: menu_machine::Event) -> Option<bool> {
        let Ok(step) = menu_machine::step(self.state, event) else {
            return None;
        };
        self.state = step.to;
        Some(step.effects.contains(&menu_machine::Effect::WriteOrder))
    }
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
        self.project_focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        self.model_defaults_focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        self.sidebar_trigger
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        self.sidebar_needs_you
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        self.sidebar_projects
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
    }
    pub(crate) fn dismiss(&mut self) {
        self.menu = None;
        self.sidebar_resized();
    }
    pub(super) fn sidebar_resized(&mut self) {
        self.sidebar_open = false;
        self.sidebar_cursor = None;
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
    pub(crate) fn project_order(model: &model::Model) -> Vec<PathBuf> {
        ProjectOrder::read(model).roots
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
        self.picker.dismiss();
        self.settings = None;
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
    pub(crate) fn choose_project_from_context(
        &mut self,
        root: PathBuf,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.ticket_header_visible() {
            self.choose_sidebar_scope(&Choice::Project(root), w, cx);
        } else {
            self.choose_project(root, cx);
        }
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
        if self.model_defaults_entry_key(e, w, cx) {
            return;
        }

        let Some(model) = &self.model else { return };
        let Some(menu) = self.picker.menu.as_ref() else {
            return;
        };
        let choices = self.picker.choices(model, menu);
        let alt_on = match choices.get(menu.active) {
            Some(Choice::Project(root)) if e.keystroke.modifiers.alt => {
                Some((root.clone(), model.parked.contains(root)))
            }
            _ => None,
        };
        let stale = !cx.has_active_drag();
        let folded = self.ticket_header_visible() && self.compact_bar();
        let Some(menu) = &mut self.picker.menu else {
            return;
        };
        if stale {
            // A drag that ended off every row leaves the table holding a row nobody holds.
            menu.step(menu_machine::Event::Cancel);
            menu.over = None;
            menu.dragging = None;
        }
        let key = &e.keystroke;
        if let Some((root, parked)) = alt_on {
            match key.key.as_str() {
                "up" if !parked => self.move_project(&root, order::Direction::Up, cx),
                "down" if !parked => self.move_project(&root, order::Direction::Down, cx),
                "s" => self.open_settings(&root, cx),
                "p" if !parked => self.pin(&root, cx),
                "c" => self.open_project_chat(root, cx),
                _ => {}
            }
            return;
        }
        match key.key.as_str() {
            "escape" if folded => {
                self.close_sidebar(w, cx);
            }
            "escape" => self.close_project_menu(w, cx),
            "enter" => {
                if let Some(c) = choices.get(menu.active) {
                    self.choose_menu_scope(c, w, cx);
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
    fn model_defaults_entry_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(entry) = &self.picker.model_defaults_focus else {
            return false;
        };
        let desk = self.desk_focus.as_ref();
        let focused = entry.is_focused(w);
        match e.keystroke.key.as_str() {
            "tab" => {
                if let Some(next) = if focused { desk } else { Some(entry) } {
                    next.focus(w, cx);
                }
            }
            "enter" | "space" if focused => self.open_model_defaults(w, cx),
            _ => {
                if let Some(desk) = desk.filter(|_| focused) {
                    desk.focus(w, cx);
                }
                return false;
            }
        }
        w.prevent_default();
        true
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
            self.open_decision_count(i),
            self.step_badge(i),
            self.pull_count(i).unwrap_or_default(),
            0,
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
                s.picker.dismiss();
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
            .map_or_else(Default::default, project_type::Types::read);
        let summaries = self
            .model
            .as_ref()
            .map_or_else(Default::default, |model| summaries::read(model, &types));
        self.picker.menu = Some(Menu {
            first,
            running: Vec::new(),
            error: None,
            order_error: None,
            chat_error: None,
            query: String::new(),
            active: 0,
            scroll: ScrollHandle::default(),
            state: menu_machine::State::Browsing,
            over: None,
            dragging: None,
            hovered: None,
            summaries,
        });
        if let Some(h) = &self.desk_focus {
            h.focus(w, cx);
        }
        cx.notify();
    }

    fn open_project_chat(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        if !self.picker.chat_opening.insert(root.clone()) {
            return;
        }
        if let Some(menu) = &mut self.picker.menu {
            menu.chat_error = None;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (root, result) = cx
                .background_spawn(async move {
                    let result = docket_core::herdr::owner_chat::open_project_chat(&root);
                    (root, result)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.picker.chat_opening.remove(&root);
                if let (Err(error), Some(menu)) = (result, &mut shell.picker.menu) {
                    menu.chat_error = Some((root, error.to_string()));
                }
                cx.notify();
            }));
        })
        .detach();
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
            let mut line = self.menu_row(i, &choice, menu, order.as_ref(), t, cx);
            if matches!(&choice, Choice::Project(root) if model.parked.contains(root)) && !group {
                group = true;
                line = div()
                    .mt_1()
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .child(
                        div()
                            .map(crate::hit!("Parked"))
                            .px_2()
                            .pt_2()
                            .pb_1()
                            .text_size(px(11.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.muted))
                            .child("PARKED"),
                    )
                    .child(line);
            }
            list = list.child(line);
        }
        Some(self.picker_overlay(list, menu, model.repos.len(), t, cx))
    }
    fn choose_menu_scope(&mut self, choice: &Choice, w: &mut Window, cx: &mut Context<Self>) {
        let folded = self.ticket_header_visible() && self.compact_bar();
        self.choose_scope(choice, cx);
        if folded && let Some(focus) = &self.picker.sidebar_trigger {
            focus.focus(w, cx);
        }
    }

    fn close_project_menu(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.picker.menu = None;
        if self.ticket_header_visible() {
            let focus = if !self.compact_bar() || self.picker.sidebar_open {
                &self.picker.sidebar_projects
            } else {
                &self.picker.sidebar_trigger
            };
            if let Some(focus) = focus {
                focus.focus(w, cx);
            }
        }
        cx.notify();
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
        let sidebar = self.ticket_header_visible();
        let bottom = if self.sidebar_build_count().is_some() {
            50 + sidebar::BUILD_COUNT_HEIGHT
        } else {
            50
        };
        let offset = px(if self.picker.wrapped { 96. } else { 52. });
        let panel = kit::menu_panel(t)
            .gap_2()
            .when(sidebar, Styled::max_h_full)
            .when(!sidebar, |d| {
                d.absolute().right_3().top(offset).max_h(gpui::Pixels::from(
                    u32::from(self.size.height)
                        .saturating_sub(u32::from(offset))
                        .saturating_sub(12),
                ))
            })
            .w(px(440.))
            .max_w(gpui::Pixels::from(
                u32::from(self.size.width).saturating_sub(24),
            ))
            .child(self.model_defaults_entry(t, cx))
            .child(
                div()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(t.background))
                    .truncate()
                    .map(crate::hit!("Projects filter"))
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
                    .child("↑ ↓ Move     Enter Choose     Esc Close     Drag ⠿ to reorder"),
            )
            .child(
                div()
                    .px_2()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .map(crate::hit!("Menu keys"))
                    .child("Alt+↑ ↓ Reorder   Alt+S Settings   Alt+P Pin   Alt+C Chat"),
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
                    .on_click(cx.listener(move |s, e: &gpui::ClickEvent, w, cx| {
                        if sidebar
                            && s.compact_bar()
                            && u32::from(e.position().x) >= sidebar::sidebar_edge()
                        {
                            s.close_sidebar(w, cx);
                        } else {
                            s.close_project_menu(w, cx);
                        }
                    })),
            )
            .child(if sidebar {
                div()
                    .absolute()
                    .left_3()
                    .top_3()
                    .bottom(gpui::Pixels::from(bottom))
                    .flex()
                    .items_end()
                    .child(panel.occlude())
            } else {
                div().child(panel.occlude())
            })
    }
}
