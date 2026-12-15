use super::{Action, Input, Menu, Target, items};
use crate::{
    Shell,
    theme::{Icon, Theme},
};
use gpui::{
    Bounds, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, ScrollEvent, ScrollHandle,
    Window, anchored, canvas, div, prelude::*, px, rgb,
};
use std::path::PathBuf;

#[derive(Clone, Eq, PartialEq)]
pub(crate) enum Subject {
    Board(PathBuf, String),
    List(PathBuf, String),
    Pane(&'static str, crate::desk::Event),
    Tab(&'static str, Option<crate::Event>),
    Project(PathBuf),
    Pull(PathBuf, String, String),
    Question(PathBuf, String),
    Step(PathBuf, String),
    Selection,
}

#[derive(Clone, Eq, PartialEq)]
struct Binding {
    subject: Subject,
    content: Content,
}

#[derive(Clone, Eq, PartialEq)]
enum Content {
    Plain,
    Badge(String),
    Retry(String),
    Evidence(Vec<String>),
    Step {
        command: Option<String>,
        ticket: Option<String>,
    },
    Selected(String),
}

impl Action {
    fn row(self, t: Theme, label: String, selected: bool) -> gpui::Div {
        let shortcut = if self == Self::CopySelection {
            Some("Ctrl+C")
        } else {
            selected.then_some("Enter")
        };
        crate::kit::menu_row(t, self.icon(), label, selected, shortcut)
    }

    fn icon(self) -> Icon {
        match self {
            Self::OpenTicket | Self::PreviewTicket | Self::Inspect(_) => Icon::Document,
            Self::OpenQuestion => Icon::Question,
            Self::OpenPull => Icon::Branch,
            Self::OpenGithub => Icon::ExternalLink,
            Self::ViewScreenshots => Icon::Monitor,
            Self::SendBack => Icon::Left,
            Self::SendAgain => Icon::Refresh,
            Self::CopyCommand | Self::CopySelection => Icon::Files,
            Self::SelectTab => Icon::Right,
            Self::SelectProject => Icon::Layers,
            Self::Pin => Icon::Pin,
            Self::Unpin => Icon::PinOff,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::Fix;

    #[test]
    fn every_menu_builds_kit_rows_and_activates_the_original_action() {
        let targets = [
            Target::Project {
                current: false,
                pinned: false,
            },
            Target::Project {
                current: true,
                pinned: true,
            },
            Target::Tab,
            Target::Ticket { question: true },
            Target::Question { evidence: 2 },
            Target::Step {
                command: true,
                ticket: true,
            },
            Target::Pull {
                screenshots: true,
                fix: Some(Fix::Request),
            },
            Target::Pull {
                screenshots: false,
                fix: Some(Fix::Retry),
            },
            Target::Selection,
        ];
        let mut menu = Menu::default();
        for (key, target) in targets.into_iter().enumerate() {
            for (index, action) in items(target).into_iter().enumerate() {
                assert_eq!(menu.handle(Input::Open(key, target)), None);
                assert_eq!(menu.handle(Input::Hover(index)), None);
                assert_eq!(menu.highlight(), Some(action));
                let mut row = action.row(Theme::default(), format!("{action:?}"), true);
                assert_eq!(row.style().size.height, Some(px(32.).into()));
                assert_eq!(menu.handle(Input::Activate), Some((key, action)));
                assert_eq!(menu.handle(Input::Activate), None);
            }
        }
    }
}

impl Binding {
    fn label(&self, action: Action) -> String {
        match action {
            Action::OpenTicket => "Open ticket".into(),
            Action::OpenQuestion => "Open question".into(),
            Action::OpenPull => "Open pull request".into(),
            Action::OpenGithub => "Open on GitHub".into(),
            Action::ViewScreenshots => {
                if let Content::Retry(label) = &self.content {
                    return label.clone();
                }
                "View screenshots".into()
            }
            Action::SendBack => "Send back for a fix".into(),
            Action::SendAgain => "Send again".into(),
            Action::Inspect(i) => {
                if let Content::Evidence(links) = &self.content
                    && let Some(name) = links.get(i)
                {
                    return format!("Open {name}");
                }
                "Open evidence".into()
            }
            Action::CopyCommand => "Copy command".into(),
            Action::PreviewTicket => "Preview ticket".into(),
            Action::SelectTab => {
                if let Subject::Tab(name, _) | Subject::Pane(name, _) = self.subject {
                    return format!("Show {name}");
                }
                "Show tab".into()
            }
            Action::SelectProject => {
                if let Subject::Project(root) = &self.subject {
                    return format!("Switch to {}", crate::model::name(root));
                }
                "Switch project".into()
            }
            Action::Pin => "Pin project".into(),
            Action::Unpin => "Unpin project".into(),
            Action::CopySelection => "Copy".into(),
        }
    }
}

#[derive(Default)]
pub(crate) struct Popup {
    menu: Menu<Binding>,
    anchor: Point<Pixels>,
    bounds: Option<Bounds<Pixels>>,
    scroll: ScrollHandle,
    focus: Option<Subject>,
    invoker: Option<gpui::FocusHandle>,
    spots: Vec<(Bounds<Pixels>, Subject)>,
}

/// Paint-time geometry respects clipping, scrolling and virtualized rows.
pub(crate) fn mark(cx: &Context<Shell>, subject: Subject) -> impl IntoElement + use<> {
    let shell = cx.entity();
    canvas(
        |_, _, _| (),
        move |bounds, (), w, cx| {
            let visible = bounds.intersect(&w.content_mask().bounds);
            if !visible.is_empty() {
                shell.update(cx, |s, _| s.popup.spots.push((visible, subject)));
            }
        },
    )
    .absolute()
    .inset_0()
}

impl Popup {
    pub(crate) fn snapshot(&self) -> Self {
        Self {
            menu: self.menu.clone(),
            anchor: self.anchor,
            ..Self::default()
        }
    }
    pub(crate) fn frame(&mut self, window: &Window) {
        // Check before prepare_divider restores root focus on a blur.
        if self.invoker.as_ref().is_some_and(|h| !h.is_focused(window)) {
            self.dismiss();
        }
        self.spots.clear();
        self.bounds = None;
    }
    pub(crate) fn open(&self) -> bool {
        matches!(self.menu, Menu::Open { .. })
    }
    pub(crate) fn dismiss(&mut self) {
        self.invoker = None;
        self.change(Input::Dismiss);
    }
    fn change(&mut self, input: Input<Binding>) {
        let result = self.menu.handle(input);
        debug_assert!(result.is_none());
    }
    fn inside(&self, point: Point<Pixels>) -> bool {
        self.bounds.is_some_and(|b| b.contains(&point))
    }
    fn at(&self, point: Point<Pixels>) -> Option<&Subject> {
        self.spots
            .iter()
            .rev()
            .find(|(b, _)| b.contains(&point))
            .map(|(_, s)| s)
    }
}

impl Shell {
    fn binding(&self, subject: &Subject) -> Option<(Binding, Target)> {
        let mut key = Binding {
            subject: subject.clone(),
            content: Content::Plain,
        };
        let target = match subject {
            Subject::Board(root, id) | Subject::List(root, id) => {
                let repo = self
                    .ticket_repos()
                    .into_iter()
                    .find(|repo| &repo.root == root)?;
                repo.get(id)?;
                if matches!(subject, Subject::Board(..))
                    && let Some(q) = self.checkout_questions(root).iter().find(|q| {
                        q.header.ticket.as_ref() == Some(id) && crate::questions::waiting(q)
                    })
                {
                    key.content = Content::Badge(q.header.id.clone());
                }
                Target::Ticket {
                    question: matches!(key.content, Content::Badge(_)),
                }
            }
            Subject::Pane(..) | Subject::Tab(..) => Target::Tab,
            Subject::Project(root) => self.project_menu_target(root)?,
            Subject::Pull(root, url, head) => {
                let (target, retry) = self.pull_menu_target(root, url, head)?;
                if let Some(label) = retry {
                    key.content = Content::Retry(label);
                }
                target
            }
            Subject::Question(root, id) => {
                if self.inbox_root()? != root || self.inbox.exiting(id) {
                    return None;
                }
                let q = self.questions().iter().find(|q| &q.header.id == id)?;
                key.content = Content::Evidence(q.evidence.clone());
                Target::Question {
                    evidence: q.evidence.len(),
                }
            }
            Subject::Step(root, id) => {
                if self.checkout_root()? != root {
                    return None;
                }
                let r = self
                    .owner_rows(self.repo)
                    .iter()
                    .find(|r| &r.id == id && r.state == docket_core::steps::State::Open)?;
                key.content = Content::Step {
                    command: r.copy.clone(),
                    ticket: r.ticket.clone(),
                };
                Target::Step {
                    command: r.copy.is_some(),
                    ticket: r.ticket.is_some(),
                }
            }
            Subject::Selection => {
                key.content = Content::Selected(self.selection.text()?);
                Target::Selection
            }
        };
        Some((key, target))
    }

    fn start_menu(
        &mut self,
        subject: &Subject,
        anchor: Point<Pixels>,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((key, target)) = self.binding(subject) {
            self.popup.anchor = anchor;
            self.popup.scroll = ScrollHandle::new();
            self.popup.change(Input::Open(key, target));
            // Keep focus on the invoking control. Capture menu keys at the root.
            self.popup.invoker = w.focused(cx).filter(|_| self.popup.open());
        } else {
            self.popup.dismiss();
        }
        cx.notify();
    }

    fn current_menu(&self) -> bool {
        let Menu::Open { key, rows, .. } = &self.popup.menu else {
            return false;
        };
        let visible = if key.subject == Subject::Selection {
            self.selection.menu_anchor(None).is_some()
        } else {
            self.popup
                .spots
                .iter()
                .any(|(_, subject)| *subject == key.subject)
        };
        visible
            && !self.picker.open()
            && self.viewer.is_none()
            && self
                .binding(&key.subject)
                .is_some_and(|(live, target)| live == *key && items(target) == *rows)
    }

    pub(crate) fn validate_menu(&mut self, cx: &mut Context<Self>) {
        if self.popup.open() && !self.current_menu() {
            self.popup.dismiss();
            cx.notify();
        }
    }

    fn invoke_menu(&mut self, cx: &mut Context<Self>) {
        self.validate_menu(cx);
        self.popup.invoker = None;
        let Some((key, action)) = self.popup.menu.handle(Input::Activate) else {
            return;
        };
        match key.subject {
            Subject::Board(root, id) | Subject::List(root, id) => {
                if action == Action::OpenQuestion
                    && let Content::Badge(q) = key.content
                {
                    self.ticket_question(&root, &q, cx);
                } else if action == Action::OpenTicket && self.target_project(&root) {
                    self.activate(crate::Event::Pick, Some(id), cx);
                }
            }
            Subject::Pane(_, event) => {
                drop(self.pane(event));
            }
            Subject::Tab("Inbox", _) => self.show_messages(cx),
            Subject::Tab(_, Some(event)) => self.navigate(event, cx),
            Subject::Tab(_, None) => self.show_answers(cx),
            Subject::Project(root) => {
                if action == Action::SelectProject {
                    self.choose_project(root, cx);
                } else if matches!(action, Action::Pin | Action::Unpin) {
                    self.pin(&root, cx);
                }
            }
            Subject::Pull(root, url, _) => self.run_pull_menu(&root, url, action, cx),
            Subject::Question(_, id) => {
                if let Action::Inspect(i) = action {
                    self.click_question(&id, crate::questions::Command::Inspect(i), cx);
                }
            }
            Subject::Step(_, id) => {
                if let Content::Step { command, ticket } = key.content {
                    if action == Action::CopyCommand
                        && let Some(text) = command
                    {
                        self.copy_command(id, &text, cx);
                    } else if action == Action::PreviewTicket
                        && let Some(ticket) = ticket
                    {
                        self.open_step_link(&ticket);
                    }
                }
            }
            Subject::Selection => {
                if let Content::Selected(text) = key.content {
                    docket_platform::copy_text(cx, &text);
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn menu_press(
        &mut self,
        e: &MouseDownEvent,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.popup.open() && self.popup.inside(e.position) {
            return true;
        }
        if self.picker.open() || self.viewer.is_some() || self.divider.dragging() {
            return false;
        }
        let subject = if e.button == MouseButton::Right
            && self.selection.menu_anchor(Some((e.position, w))).is_some()
        {
            Some(Subject::Selection)
        } else {
            self.popup.at(e.position).cloned()
        };
        if e.button == MouseButton::Right
            && let Some(subject) = subject
        {
            self.popup.focus = Some(subject.clone());
            self.start_menu(&subject, e.position, w, cx);
        } else if self.popup.open() {
            self.popup.dismiss();
            cx.notify();
        } else {
            if e.button == MouseButton::Left {
                self.popup.focus = subject;
            }
            return false;
        }
        cx.stop_propagation();
        true
    }

    pub(crate) fn menu_scroll(&mut self, e: &ScrollEvent, cx: &mut Context<Self>) -> bool {
        if !self.popup.open() {
            return false;
        }
        if !self.popup.inside(e.position) {
            self.popup.dismiss();
            cx.notify();
        }
        true
    }

    pub(crate) fn menu_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = e.keystroke.key.as_str();
        if self.popup.open() {
            match key {
                "up" => self.popup.change(Input::Previous),
                "down" => self.popup.change(Input::Next),
                "escape" => self.popup.dismiss(),
                "enter" if !e.is_held => self.invoke_menu(cx),
                "c" if e.keystroke.modifiers.control
                    && self.popup.menu.highlight() == Some(Action::CopySelection) =>
                {
                    self.invoke_menu(cx);
                }
                _ => {}
            }
            if let Menu::Open { at, .. } = &self.popup.menu {
                self.popup.scroll.scroll_to_item(*at);
            }
            cx.notify();
        } else if (key == "menu" || (key == "f10" && e.keystroke.modifiers.shift))
            && self.viewer.is_none()
            && !self.divider.dragging()
        {
            if let Some(anchor) = self.selection.menu_anchor(None) {
                self.start_menu(&Subject::Selection, anchor, w, cx);
                cx.stop_propagation();
                return;
            }
            let spot = self
                .popup
                .spots
                .iter()
                .find(|(_, s)| Some(s) == self.popup.focus.as_ref())
                .or_else(|| {
                    self.popup.spots.iter().find(|(_, s)| match s {
                        Subject::Board(_, id) | Subject::List(_, id) => {
                            self.ticket_id() == Some(id)
                        }
                        Subject::Question(_, id) => {
                            self.desk.engaged.as_ref() == Some(id)
                                || self.desk.question.as_ref() == Some(id)
                        }
                        Subject::Step(_, id) => self.steps.focus.as_ref() == Some(id),
                        Subject::Pull(_, url, _) => self.desk.pull.as_ref() == Some(url),
                        Subject::Tab(..)
                        | Subject::Pane(..)
                        | Subject::Project(_)
                        | Subject::Selection => false,
                    })
                })
                .or_else(|| {
                    self.popup
                        .spots
                        .iter()
                        .find(|(b, _)| b.contains(&w.mouse_position()))
                });
            if let Some((bounds, subject)) = spot.cloned() {
                self.start_menu(&subject, bounds.bottom_left(), w, cx);
            }
        } else {
            return;
        }
        cx.stop_propagation();
    }

    fn menu_panel(&self, key: &Binding, t: Theme, cx: &Context<Self>) -> gpui::Stateful<gpui::Div> {
        let shell = cx.entity();
        let width = if matches!(key.content, Content::Evidence(_)) {
            292.
        } else {
            216.
        };
        crate::kit::menu_panel(t)
            .id("context-menu")
            .w(px(width).min(Pixels::from(f64::from(
                u32::from(self.size.width).saturating_sub(16),
            ))))
            .max_h(Pixels::from(f64::from(
                u32::from(self.size.height).saturating_sub(16),
            )))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), _, cx| {
                        shell.update(cx, |s, _| s.popup.bounds = Some(bounds));
                    },
                )
                .absolute()
                .inset_0(),
            )
    }

    pub(crate) fn context_menu(
        &self,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let Menu::Open { key, rows, .. } = &self.popup.menu else {
            return None;
        };
        let mut list = div()
            .id("menu-items")
            .overflow_y_scroll()
            .track_scroll(&self.popup.scroll)
            .min_h_0();
        for (i, action) in rows.iter().enumerate() {
            let label = key.label(*action);
            if matches!(action, Action::SendBack | Action::SendAgain) {
                list = list.child(div().mx(px(7.)).my(px(4.)).h(px(1.)).bg(rgb(t.border)));
            }
            let selected = self.popup.menu.highlight() == Some(*action);
            let row = action
                .row(t, label.clone(), selected)
                .id(("menu-action", i))
                .when(label.len() > 22, |d| {
                    d.tooltip(move |_, cx| {
                        cx.new(|_| crate::connection::Tip(label.clone(), t)).into()
                    })
                })
                .on_mouse_move(cx.listener(move |s, _, _, cx| {
                    if !matches!(s.popup.menu, Menu::Open { at, .. } if at == i) {
                        s.popup.change(Input::Hover(i));
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    s.popup.change(Input::Hover(i));
                    s.invoke_menu(cx);
                }));
            list = list.child(row);
        }
        let panel = self.menu_panel(key, t, cx).child(list);
        Some(
            anchored()
                .attach(
                    Bounds::new(self.popup.anchor, gpui::Size::default()),
                    gpui::Anchor::BottomRight,
                )
                .snap_to_window_with_margin(px(8.))
                .child(panel),
        )
    }
}
