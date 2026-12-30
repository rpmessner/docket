//! The local decision ledger. Readers delegate writes to the owning queue.
mod chrome;
mod delivery;
mod navigation;
mod rows;

use super::{Event as Nav, Shell, State as NavState, Theme, messages::Folder, row, stack};
use crate::{kit, theme::Icon};
use gpui::{Div, FocusHandle, ScrollHandle, SharedString, Window, div, prelude::*, px, rgb};
use std::{collections::BTreeMap, path::PathBuf};

use chrome::Popup;

use rows::Entry;

docket_fsm::machine! {
    states { List, Reader, Peek, Queue }
    events { Show, Open, Inspect, SeeQueue, Resume }
    effects { ForgetItem }
    refusals { NoItem }
    transitions {
        List | Reader | Peek | Queue + Show => List / [ForgetItem];
        List | Reader | Peek | Queue + Open => Reader;
        List | Reader | Peek | Queue + Inspect => Queue / [ForgetItem];
        Reader | Peek + SeeQueue => Peek;
        Reader | Peek + Resume => Reader;
    }
    refuse {
        List | Queue + SeeQueue => NoItem;
        List | Queue + Resume => NoItem;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Filter {
    #[default]
    Open,
    Answered,
    Done,
    SetAside,
    Saved,
    Dismissed,
}
impl Filter {
    const HISTORY: [Self; 5] = [
        Self::Answered,
        Self::SetAside,
        Self::Done,
        Self::Saved,
        Self::Dismissed,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Open => "Open decisions",
            Self::Answered => "Answered questions",
            Self::Done => "Other decisions",
            Self::SetAside => "Set aside",
            Self::Saved => "Saved",
            Self::Dismissed => "Dismissed",
        }
    }

    fn folder(self) -> Folder {
        match self {
            Self::Open | Self::Answered | Self::Done | Self::SetAside => Folder::Inbox,
            Self::Saved => Folder::Saved,
            Self::Dismissed => Folder::Dismissed,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    Pull,
    Question,
    Step,
    Go,
    Mail,
}
impl Kind {
    const ALL: [Self; 5] = [Self::Pull, Self::Question, Self::Step, Self::Go, Self::Mail];

    fn label(self) -> &'static str {
        match self {
            Self::Pull => "Pull requests",
            Self::Question => "Questions",
            Self::Step => "Your steps",
            Self::Go => "Go approvals",
            Self::Mail => "To read",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Pull => Icon::Branch,
            Self::Question => Icon::Question,
            Self::Step => Icon::Check,
            Self::Go => Icon::Pen,
            Self::Mail => Icon::Document,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Target {
    kind: Kind,
    root: PathBuf,
    id: String,
    title: String,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Visit {
    state: State,
    filter: Filter,
    kind: Option<Kind>,
    by_age: bool,
    target: Option<Target>,
}
impl Visit {
    pub(crate) fn listing(&self) -> bool {
        self.state == State::List
    }
}

#[derive(Clone)]
pub(crate) struct Panel {
    state: State,
    filter: Filter,
    kind: Option<Kind>,
    by_age: bool,
    open_kind: Option<Kind>,
    open_by_age: bool,
    scroll: ScrollHandle,
    positions: BTreeMap<(Filter, Option<Kind>, bool), ScrollHandle>,
    menu: Popup,
    focus: Option<(Target, FocusHandle)>,
    item_focus: Option<FocusHandle>,
    results_focus: Option<FocusHandle>,
    target: Option<Target>,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            state: State::List,
            filter: Filter::Open,
            kind: None,
            by_age: false,
            open_kind: None,
            open_by_age: false,
            scroll: ScrollHandle::default(),
            positions: BTreeMap::new(),
            menu: Popup::default(),
            focus: None,
            item_focus: None,
            results_focus: None,
            target: None,
        }
    }
}
impl Panel {
    pub(crate) fn visit(&self) -> Visit {
        Visit {
            state: self.state,
            filter: self.filter,
            kind: self.kind,
            by_age: self.by_age,
            target: self.target.clone(),
        }
    }

    pub(crate) fn position(&self) -> Self {
        let copy = Self {
            scroll: ScrollHandle::default(),
            positions: self
                .positions
                .iter()
                .map(|(&key, saved)| {
                    let scroll = ScrollHandle::default();
                    scroll.set_offset(saved.offset());
                    (key, scroll)
                })
                .collect(),
            menu: Popup::default(),
            focus: None,
            item_focus: None,
            results_focus: None,
            ..self.clone()
        };
        copy.scroll.set_offset(self.scroll.offset());
        copy
    }

    fn select(&mut self, filter: Filter, kind: Option<Kind>, by_age: bool) {
        let old = (self.filter, self.kind, self.by_age);
        let next = (filter, kind, by_age);
        drop(self.menu.close());
        if old != next {
            self.positions.insert(old, self.scroll.clone());
            self.scroll = self.positions.remove(&next).unwrap_or_default();
            (self.filter, self.kind, self.by_age) = next;
            self.focus = None;
        }
        if filter == Filter::Open {
            self.open_kind = kind;
            if kind.is_none() {
                self.open_by_age = by_age;
            }
        }
    }

    fn queue_label(&self) -> &'static str {
        if self.filter == Filter::Open {
            self.kind.map_or("All decisions", Kind::label)
        } else {
            self.filter.label()
        }
    }

    pub(crate) fn visit_root(visit: &Visit) -> Option<&std::path::Path> {
        visit.target.as_ref().map(|target| target.root.as_path())
    }

    pub(crate) fn listing(&self) -> bool {
        self.state == State::List
    }

    pub(super) fn reading(&self) -> bool {
        self.state == State::Reader
    }

    pub(super) fn mail_reader(&self) -> bool {
        self.target
            .as_ref()
            .is_some_and(|target| target.kind == Kind::Mail)
    }

    pub(super) fn finish_mail(&mut self) {
        if self.mail_reader() {
            self.change(Event::Show);
        }
    }

    pub(crate) fn inspect(&mut self) {
        self.change(Event::Inspect);
    }

    fn change(&mut self, event: Event) {
        let Ok(next) = step(self.state, event) else {
            return;
        };
        self.state = next.to;
        drop(self.menu.close());
        if next.effects.contains(&Effect::ForgetItem) {
            self.target = None;
        }
    }
}

fn control(t: Theme, label: &'static str, selected: bool) -> gpui::Stateful<Div> {
    kit::control(
        t,
        SharedString::from(format!("needs-you-control:{label}")),
        label.into(),
        kit::Kind::Sort,
        t.accent,
        selected.into(),
    )
    .h(px(26.))
    .px(px(7.))
    .text_size(px(11.5))
    .aria_selected(selected)
    .map(crate::hit!(label))
}

impl Shell {
    pub(crate) fn restore_ledger_mail(&mut self) {
        if let Some(target) = self
            .desk
            .needs_you
            .target
            .as_ref()
            .filter(|target| target.kind == Kind::Mail)
        {
            self.desk.mail.folder = self.desk.needs_you.filter.folder();
            self.desk.mail.opened = Some(target.id.clone());
        }
    }

    pub(super) fn needs_you_detail(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let target = self.desk.needs_you.target.as_ref()?;
        let missing = || {
            stack()
                .p_3()
                .flex_1()
                .child("This item is no longer available.")
        };
        let content = match target.kind {
            Kind::Pull => return None,
            Kind::Question if self.desk.decision == NavState::Evidence => return None,
            Kind::Question => self.needs_you_question(&target.id, t, cx)?,
            Kind::Step if self.desk.layout.narrow() && self.desk.step_preview.is_open() => {
                self.step_document(t, cx)
            }
            Kind::Step => self
                .needs_you_step(self.decision_index()?, &target.id, t, cx)
                .unwrap_or_else(missing),
            Kind::Go => {
                let repo = self
                    .model
                    .as_ref()?
                    .repos
                    .get(self.decision_index()?)?
                    .readable()?;
                self.needs_you_go(repo, &target.id, t, cx)
            }
            Kind::Mail => self.mail_detail(&target.root, t, cx),
        };
        Some(content)
    }

    pub(super) fn local_ledger(&self) -> bool {
        self.machines.selected.is_none() && !self.watched()
    }

    pub(super) fn show_needs_you(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.pane(crate::desk::Event::Decisions).is_err() {
            return;
        }
        if self.decision_image() {
            drop(self.viewer_event(crate::viewer::Event::Close, None));
        }
        let board = self.saved_columns_view();
        let panel = &mut self.desk.needs_you;
        if board && panel.kind == Some(Kind::Go) {
            panel.select(Filter::Open, None, panel.open_by_age);
        }
        let focus = if self.desk.results {
            panel.results_focus.clone()
        } else {
            panel.focus.as_ref().map(|(_, focus)| focus.clone())
        };
        self.set_row(crate::scope::Row::List);
        self.desk.needs_you.change(Event::Show);
        self.desk.mail.active = false;
        self.desk.results = false;
        if let Some(focus) = focus {
            focus.focus(w, cx);
        }
        cx.notify();
    }

    fn desk_reader(&self, kind: Kind, id: &str) -> bool {
        self.local_ledger()
            && self
                .desk
                .needs_you
                .target
                .as_ref()
                .is_some_and(|target| target.kind == kind && target.id == id)
    }

    pub(crate) fn desk_question_reader(&self, id: &str) -> bool {
        self.desk_reader(Kind::Question, id)
    }

    pub(crate) fn desk_step_reader(&self, id: &str) -> bool {
        self.desk_reader(Kind::Step, id)
    }

    pub(crate) fn desk_go_reader(&self, id: &str) -> bool {
        self.desk_reader(Kind::Go, id)
    }

    pub(crate) fn desk_go_picture_ticket(
        &self,
    ) -> Option<(&docket_core::Repository, &docket_core::Ticket)> {
        let target = self.desk.needs_you.target.as_ref()?;
        if !self.decisions_visible() || !self.desk_go_reader(&target.id) {
            return None;
        }
        let repo = self
            .model
            .as_ref()?
            .repos
            .get(self.decision_index()?)?
            .readable()?;
        let ticket = repo
            .new_tickets()
            .into_iter()
            .chain(repo.waiting_go(self.live.as_ref()))
            .find(|row| row.id == target.id)?;
        Some((repo, ticket))
    }

    pub(crate) fn show_reopened_at_desk(&mut self, id: &str) {
        if !self.desk_answer_history() {
            return;
        }
        let Some(root) = self.decision_root().map(std::path::Path::to_owned) else {
            return;
        };
        let title = self
            .checkout_questions(&root)
            .iter()
            .find(|q| q.header.id == id)
            .map_or_else(|| id.to_owned(), |q| q.header.title.clone());
        let panel = &mut self.desk.needs_you;
        panel.select(Filter::Open, Some(Kind::Question), false);
        panel.change(Event::Open);
        panel.target = Some(Target {
            kind: Kind::Question,
            root,
            id: id.to_owned(),
            title,
        });
    }

    pub(crate) fn desk_answer_history(&self) -> bool {
        self.local_ledger() && self.desk.needs_you.filter == Filter::Answered
    }

    pub(crate) fn desk_open_pulls(&self) -> bool {
        self.local_ledger()
            && self.desk.needs_you.filter == Filter::Open
            && self.desk.needs_you.kind == Some(Kind::Pull)
    }

    pub(crate) fn ledger_listing(&self) -> bool {
        self.local_ledger() && self.desk.needs_you.listing()
    }

    pub(super) fn review_queue_visible(&self) -> bool {
        self.ledger_listing() || (self.local_ledger() && self.desk.needs_you.state == State::Peek)
    }

    pub(crate) fn ledger_work_root(&self) -> Option<&std::path::Path> {
        self.desk
            .needs_you
            .target
            .as_ref()
            .filter(|target| matches!(target.kind, Kind::Go | Kind::Step))
            .map(|target| target.root.as_path())
    }

    pub(crate) fn decision_index(&self) -> Option<usize> {
        let Some(root) = self.ledger_work_root() else {
            return Some(self.repo);
        };
        self.ledger_checkouts()
            .find(|(_, repo)| repo.root == root)
            .map(|(index, _)| index)
    }

    fn ledger_checkouts(&self) -> impl Iterator<Item = (usize, &crate::model::Checkout)> {
        self.model.iter().flat_map(|model| {
            model.repos.iter().enumerate().filter(|(index, checkout)| {
                if self.all_projects() {
                    !model.parked.contains(&checkout.root)
                } else {
                    *index == self.repo
                }
            })
        })
    }

    pub(crate) fn has_other_decision(&self, root: &std::path::Path) -> bool {
        self.model
            .as_ref()
            .and_then(|model| {
                model
                    .repos
                    .iter()
                    .find(|repo| repo.root == root)?
                    .readable()
            })
            .is_some_and(|repo| {
                self.work_evidence(repo).is_some()
                    && repo
                        .list(None, None)
                        .iter()
                        .any(|ticket| rows::listed_go(repo, &ticket.id))
            })
    }

    fn ledger_open(&mut self, target: &Target, w: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self
            .ledger_checkouts()
            .find(|(_, repo)| repo.root == target.root)
            .map(|(index, _)| index)
        else {
            return;
        };
        if self.desk.needs_you.state == State::Peek
            && self.desk.needs_you.target.as_ref() == Some(target)
        {
            self.resume_item(w, cx);
            return;
        }
        let id = &target.id;
        let nav = match target.kind {
            Kind::Question | Kind::Mail => Nav::ShowQuestions,
            Kind::Step => Nav::ShowSteps,
            Kind::Pull => Nav::ShowPulls,
            Kind::Go => Nav::ShowGo,
        };
        if self.pointer_transition(nav, None).is_err() {
            return;
        }
        match target.kind {
            Kind::Pull => {
                if self.desk.decision == NavState::PullReading {
                    drop(self.decision_transition(Nav::Close, None));
                }
                if self.all_projects() {
                    self.set_row(crate::scope::Row::Pull(target.root.clone(), id.clone()));
                }
                if !self.selectable_pull(id)
                    || self
                        .decision_transition(Nav::Pick, Some(id.clone()))
                        .is_err()
                {
                    self.show_needs_you(w, cx);
                    return;
                }
            }
            Kind::Question => {
                if self.all_projects() {
                    self.set_row(crate::scope::Row::Question(target.root.clone(), id.clone()));
                }
                self.desk.decision = NavState::Questions;
                self.desk.preview.clear();
                self.desk.question = Some(id.clone());
                self.desk.engaged = None;
                if self
                    .repo_questions(index)
                    .iter()
                    .any(|q| q.header.id == *id && crate::answered::listed(q))
                {
                    self.answer_view(crate::answered::Event::Open);
                }
                self.scroll.questions = ScrollHandle::default();
            }
            Kind::Step => {
                self.steps.open_in_desk(id);
            }
            Kind::Go => {}
            Kind::Mail => {
                self.desk.mail.folder = self.desk.needs_you.filter.folder();
                self.open_message(Some(&target.root), id, cx);
            }
        }
        let split = self.split_visible();
        let panel = &mut self.desk.needs_you;
        let row_focus = cx.focus_handle().tab_stop(true);
        let item_focus = cx.focus_handle().tab_stop(true);
        if split { &item_focus } else { &row_focus }.focus(w, cx);
        panel.focus = Some((target.clone(), row_focus));
        panel.item_focus = Some(item_focus);
        panel.change(Event::Open);
        panel.target = Some(target.clone());
        cx.notify();
    }

    fn peek_item(&mut self, restore_row: bool, w: &mut Window, cx: &mut Context<Self>) {
        let panel = &mut self.desk.needs_you;
        panel.change(Event::SeeQueue);
        if restore_row && let Some((_, focus)) = &panel.focus {
            focus.focus(w, cx);
        }
        cx.notify();
    }

    fn resume_item(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let split = self.split_visible();
        let panel = &mut self.desk.needs_you;
        panel.change(Event::Resume);
        if let Some(focus) = if split {
            panel.item_focus.as_ref()
        } else {
            panel.focus.as_ref().map(|(_, handle)| handle)
        } {
            focus.focus(w, cx);
        }
        cx.notify();
    }

    fn ledger_icon(entry: &Entry<'_>, t: Theme) -> Div {
        if entry.unread {
            div().w(px(14.)).child(Theme::spot(t.needs_you))
        } else {
            div().child(entry.kind.icon().draw(14., t.muted))
        }
        .flex_none()
    }

    fn ledger_text(entry: &Entry<'_>, project: String, small: bool, t: Theme) -> Div {
        let title = div()
            .min_w_0()
            .when(small, Styled::truncate)
            .when(!small, |d| {
                d.line_clamp(2).text_ellipsis().line_height(px(15.))
            })
            .child(entry.title.to_owned())
            .map(crate::hit!(format!("decision title {}", entry.title)));
        let mark = row()
            .gap_1()
            .min_w_0()
            .child(t.mark(&project))
            .child(div().truncate().child(project))
            .map(crate::hit!(format!("decision project {}", entry.title)));
        let meta = div()
            .text_size(px(11.5))
            .text_color(rgb(t.muted))
            .min_w_0()
            .when(small, Styled::truncate)
            .when(!small, |d| {
                d.line_clamp(2).text_ellipsis().line_height(px(13.))
            })
            .child(entry.meta.clone())
            .map(crate::hit!(format!("decision metadata {}", entry.meta)));
        if small {
            stack().gap_0().min_w_0().flex_1().child(title).child(
                row()
                    .gap_2()
                    .text_size(px(11.5))
                    .text_color(rgb(t.muted))
                    .child(mark)
                    .child(meta),
            )
        } else {
            row()
                .min_w_0()
                .flex_1()
                .child(title.flex_1())
                .child(meta.w(px(94.)).flex_none())
                .child(
                    mark.w(px(72.))
                        .flex_none()
                        .text_size(px(11.5))
                        .text_color(rgb(t.muted)),
                )
        }
    }

    fn ledger_row(&self, entry: &Entry<'_>, t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        let small = self.split_visible() || self.decision_width() < 380;
        let project = crate::model::name(entry.root);
        #[cfg(test)]
        let project_target = format!("decision {project} {}", entry.id);
        let target = Target {
            kind: entry.kind,
            root: entry.root.to_owned(),
            id: entry.id.to_owned(),
            title: entry.title.to_owned(),
        };
        let accessible = format!("{} · {project} · {}", entry.title, entry.meta);
        let text = Self::ledger_text(entry, project, small, t);
        let keyboard = target.clone();
        let title = entry.title.to_owned();
        let focus = self
            .desk
            .needs_you
            .focus
            .as_ref()
            .filter(|(saved, _)| *saved == target)
            .map(|(_, handle)| handle);
        row()
            .id(SharedString::from(format!(
                "decision:{}/{}/{}",
                entry.kind.label(),
                entry.root.display(),
                entry.id
            )))
            .map(crate::hit!(format!("decision {}", entry.title)))
            .map(crate::hit!(project_target))
            .when(entry.kind == Kind::Mail, |d| {
                d.map(crate::hit!(format!("mail {}", entry.title)))
            })
            .role(gpui::Role::Button)
            .aria_label(accessible)
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(title.clone(), t)).into())
            .h(px(if self.review_desk_wide() {
                51.
            } else if small {
                38.
            } else {
                34.
            }))
            .px_2()
            .flex_none()
            .w_full()
            .rounded_sm()
            .border_1()
            .when(
                self.desk.needs_you.target.as_ref() == Some(&target),
                |row| {
                    row.bg(rgb(t.wash(t.accent, 14)))
                        .border_color(rgb(t.accent))
                        .aria_selected(true)
                },
            )
            .when(
                self.desk.needs_you.target.as_ref() != Some(&target),
                |row| row.border_color(gpui::transparent_black()),
            )
            .text_size(px(13.))
            .cursor_pointer()
            .focusable()
            .when_some(focus, InteractiveElement::track_focus)
            .tab_stop(true)
            .hover(|d| d.bg(rgb(t.surface)))
            .focus_visible(move |d| kit::ring(d, t))
            .child(Self::ledger_icon(entry, t))
            .child(text)
            .child(Icon::Right.draw(12., t.muted))
            .on_click(cx.listener(move |s, _, w, cx| s.ledger_open(&target, w, cx)))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, w, cx| {
                if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    s.ledger_open(&keyboard, w, cx);
                    cx.stop_propagation();
                }
            }))
    }

    fn ledger_options(&self, t: Theme, cx: &Context<Self>) -> Option<gpui::Stateful<Div>> {
        let ledger = &self.desk.needs_you;
        let (label, nav) = if ledger.filter == Filter::Done {
            ("Review work approvals", Nav::ShowGo)
        } else if ledger.filter == Filter::Open {
            match ledger.kind? {
                Kind::Pull => ("Review pull requests", Nav::ShowPulls),
                Kind::Question => ("Review questions", Nav::ShowQuestions),
                Kind::Step => ("Review steps", Nav::ShowSteps),
                Kind::Go => ("Review work approvals", Nav::ShowGo),
                Kind::Mail => return None,
            }
        } else {
            return None;
        };
        Some(chrome::activate(
            control(t, label, false),
            cx,
            move |s, w, cx| {
                s.navigate(nav, cx);
                if let Some(focus) = s.desk_focus.as_ref() {
                    focus.focus(w, cx);
                }
            },
        ))
    }

    fn ledger_health(&self, t: Theme) -> Vec<Div> {
        let Some(model) = &self.model else {
            return Vec::new();
        };
        let mut notices = Vec::new();
        if self.all_projects()
            && !model.parked.is_empty()
            && self.ledger_checkouts().next().is_none()
        {
            return self.outage(t).into_iter().collect();
        }
        for (_, checkout) in self.ledger_checkouts() {
            let root = &checkout.root;
            let name = crate::model::name(root);
            if let Some(message) = checkout.message() {
                notices.push(message);
                continue;
            }
            if model.unreadable_questions.contains(root) || model.incomplete_steps(root) {
                notices.push(format!(
                    "{name} · Some decisions couldn’t be read. Counts may be incomplete."
                ));
            }
            if self.desk.needs_you.filter == Filter::Open {
                if let Some(error) = self.pulls.ledger_pull_error(root) {
                    notices.push(format!(
                        "{name} · Pull requests may be out of date: {error}"
                    ));
                } else if model
                    .remotes
                    .get(root)
                    .is_some_and(|remote| remote.repo().is_some())
                    && !self.pulls.settled(root)
                {
                    notices.push(format!("{name} · Checking pull requests…"));
                }
            }
        }
        notices
            .into_iter()
            .map(|notice| {
                div()
                    .px_3()
                    .py_1()
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child(notice)
            })
            .collect()
    }

    fn pull_listing_details(
        &self,
        waiting: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Option<String>, Option<Div>) {
        if !self.desk_open_pulls() {
            return (None, None);
        }
        let github = self.pulls.ledger_github_pulls(
            self.ledger_checkouts()
                .filter(|(_, checkout)| checkout.lists_pulls())
                .map(|(_, checkout)| checkout.root.as_path()),
        );
        let open = waiting.saturating_add(github.len());
        let summary = (open != 0 || !self.desk_pulls_incomplete())
            .then(|| format!("{waiting} waiting · {open} open on GitHub"));
        (summary, github.sections(self.all_projects(), t, cx))
    }

    fn empty_list_text(filter: Filter, kind: Option<Kind>) -> &'static str {
        match filter {
            Filter::Open => match kind {
                Some(Kind::Mail) => "No messages yet.",
                Some(Kind::Question) => "No open questions.",
                Some(Kind::Step) => "No open steps.",
                Some(Kind::Pull) => "No open pull requests.",
                Some(Kind::Go) => "Nothing is waiting for your approval.",
                None => "No open decisions.",
            },
            Filter::Answered => "No answered questions yet.",
            Filter::Done => "No finished decisions here yet.",
            Filter::SetAside => "No set-aside questions.",
            Filter::Saved => "Save a message to find it here.",
            Filter::Dismissed => "Dismissed messages stay here for 30 days.",
        }
    }

    pub(super) fn needs_you_body(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut entries = rows::entries(self);
        let ledger = &self.desk.needs_you;
        let (pull_summary, github_sections) = self.pull_listing_details(entries.len(), t, cx);
        entries.sort_by_key(|entry| (entry.at, entry.root, entry.id));
        let notices = self.ledger_health(t);
        let deliveries = self.delivery_rows(t, cx);
        let has_notices = !notices.is_empty();
        let has_deliveries = !deliveries.is_empty();
        if entries.is_empty()
            && !has_notices
            && !has_deliveries
            && ledger.filter == Filter::Open
            && ledger.kind.is_none()
        {
            return Self::review_desk_empty(t, cx);
        }
        let mut list = stack()
            .gap_0()
            .p_3()
            .flex_none()
            .children(deliveries)
            .children(notices);
        if entries.is_empty() {
            list = list.when(
                !has_notices && !has_deliveries && github_sections.is_none(),
                |list| list.child(Self::empty_list_text(ledger.filter, ledger.kind)),
            );
        } else {
            if ledger.by_age {
                list = list.children(
                    entries
                        .iter()
                        .filter(|entry| entry.kind != Kind::Mail)
                        .map(|entry| self.ledger_row(entry, t, cx)),
                );
            }
            for kind in Kind::ALL
                .into_iter()
                .filter(|kind| !ledger.by_age || *kind == Kind::Mail)
            {
                let count = entries.iter().filter(|e| e.kind == kind).count();
                if count != 0 {
                    let name = kind.label();
                    list = list
                        .when(ledger.kind.is_none(), |parent| {
                            parent.child(
                                row()
                                    .h(px(28.))
                                    .text_size(px(13.))
                                    .map(crate::hit!(format!("{name} {count}")))
                                    .child(name)
                                    .when(kind == Kind::Mail, |d| d.text_color(rgb(t.muted)))
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(rgb(t.muted))
                                            .child(count.to_string()),
                                    ),
                            )
                        })
                        .children({
                            let mut group: Vec<_> =
                                entries.iter().filter(|entry| entry.kind == kind).collect();
                            if kind == Kind::Mail && !ledger.by_age {
                                group.reverse();
                            }
                            group.into_iter().map(|entry| self.ledger_row(entry, t, cx))
                        });
                }
            }
        }
        list = list.children(github_sections);
        let body = stack()
            .gap_0()
            .flex_1()
            .min_h_0()
            .on_key_down(kit::tab_key)
            .child(self.review_desk_queue_tools(pull_summary, t, cx));
        let body = if matches!(
            ledger.filter,
            Filter::Open | Filter::Saved | Filter::Dismissed
        ) && ledger.kind.is_none_or(|kind| kind == Kind::Mail)
        {
            self.mail_feedback(body, t, cx)
        } else {
            body
        };
        body.child(Self::scroll_pane("needs-you-list", &ledger.scroll, list, t))
    }

    pub(super) fn ledger_reader(&self, body: Div, t: Theme, cx: &Context<Self>) -> Div {
        stack()
            .gap_0()
            .min_h_0()
            .flex_1()
            .on_key_down(kit::tab_key)
            .when(self.desk.results, |reader| {
                reader.child(self.results_back(t, cx))
            })
            .child(body)
    }
}
