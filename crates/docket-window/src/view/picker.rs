use super::{Shell, Theme, model, row, stack};
use gpui::{Div, KeyDownEvent, ScrollHandle, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeSet,
    io::{Read, Write},
    path::PathBuf,
};

const FILE: &str = "pinned-projects.json";
#[derive(Clone, Default)]
pub(crate) struct Picker {
    pins: BTreeSet<PathBuf>,
    menu: Option<Menu>,
}
#[derive(Clone, Default)]
struct Menu {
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
    pub(super) fn open(&self) -> bool {
        self.menu.is_some()
    }
    pub(crate) fn ordered<'a>(&self, model: &'a model::Model) -> Vec<&'a model::Checkout> {
        let mut repos: Vec<_> = model.repos.iter().collect();
        repos.sort_by_cached_key(|r| {
            (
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
    fn pin(&mut self, root: &PathBuf, cx: &mut Context<Self>) {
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
    pub(super) fn picker_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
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
    fn project_label(&self, choice: &Choice, t: Theme) -> Div {
        let mut label = row()
            .min_w_0()
            .gap_1()
            .child(div().min_w_0().truncate().child(choice.label()));
        let counts = match choice {
            Choice::All => {
                let mut counts = [0usize; 4];
                for i in self.model.iter().flat_map(|m| 0..m.repos.len()) {
                    counts[0] = counts[0].saturating_add(self.waiting_count(i));
                    counts[2] = counts[2].saturating_add(self.pull_count(i).unwrap_or_default());
                }
                counts
            }
            Choice::Project(root) => {
                let Some((i, repo)) = self
                    .model
                    .as_ref()
                    .and_then(|m| m.repos.iter().enumerate().find(|(_, r)| &r.root == root))
                else {
                    return label;
                };
                if !repo.lists_pulls()
                    || (!repo.watched() && self.coordinator_warning(root).is_some())
                {
                    label = label.child(div().text_color(rgb(t.colors[0])).child("!"));
                }
                [
                    self.waiting_count(i),
                    self.step_badge(i),
                    self.pull_count(i).unwrap_or_default(),
                    self.go_count(i),
                ]
            }
        };
        for (n, color) in counts
            .into_iter()
            .zip([t.accent, t.colors[2], t.colors[0], t.colors[1]])
        {
            if let Some(text) = super::count_label(n) {
                label = label.child(t.dot(text, color).flex_none());
            }
        }
        label
    }
    pub(super) fn project_header(
        &self,
        header: Div,
        mut switcher: gpui::Stateful<Div>,
        model: &model::Model,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let Some(repo) = model.repos.get(self.repo) else {
            return header.child(switcher);
        };
        let current = if self.all_projects() {
            Choice::All
        } else {
            Choice::Project(repo.root.clone())
        };
        let button = t
            .button_frame("project-picker", false)
            .map(crate::hit!("Project picker"))
            .flex()
            .items_center()
            .flex_none()
            .gap_2()
            .max_w(px(300.))
            .child(self.project_label(&current, t))
            .child("▾")
            .on_click(cx.listener(|s, _, w, cx| {
                s.picker.menu = Some(Menu::default());
                if let Some(h) = &s.desk_focus {
                    h.focus(w, cx);
                }
                cx.notify();
            }));
        if model.repos.len() <= 5 {
            for (i, r) in model.repos.iter().enumerate() {
                switcher = switcher.child(self.repo_button(t, i, r, cx));
            }
            return header.child(div().flex_1()).child(switcher).child(button);
        }
        let mut header = header.child(switcher).child(div().flex_1());
        if self.picker.pins.is_empty() {
            return header.child(button);
        }
        let limit = if self.size.width < px(860.) { 2 } else { 4 };
        for choice in self
            .picker
            .choices(model, "")
            .into_iter()
            .filter(|c| matches!(c,Choice::Project(r) if self.picker.pins.contains(r)))
            .take(limit)
        {
            let label = choice.label();
            header = header.child(
                t.button_frame(gpui::SharedString::from(format!("pin-{label}")), false)
                    .max_w(px(124.))
                    .truncate()
                    .map(crate::hit!(label.clone()))
                    .child(label)
                    .on_click(cx.listener(move |s, _, _, cx| s.choose_scope(&choice, cx))),
            );
        }
        header.child(button)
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
                    .child(self.project_label(&choice, t))
                    .on_click(cx.listener(move |s, _, _, cx| s.choose_scope(&select, cx))),
            );
            if let Choice::Project(root) = choice {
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
