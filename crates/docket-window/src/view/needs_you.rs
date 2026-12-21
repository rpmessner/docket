//! The local decision ledger. Readers delegate writes to the owning queue.
mod rows;

use super::{Event as Nav, Shell, State as NavState, Theme, messages::Folder, row, stack};
use crate::{kit, theme::Icon};
use gpui::{Div, FocusHandle, ScrollHandle, SharedString, Window, div, prelude::*, px, rgb};
use std::path::PathBuf;

use rows::Entry;

docket_fsm::machine! {
    states { List, Reader, Queue }
    events { Show, Open, Inspect }
    effects { }
    refusals { }
    transitions {
        List | Reader | Queue + Show => List;
        List | Reader | Queue + Open => Reader;
        List | Reader | Queue + Inspect => Queue;
    }
    refuse { }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Filter {
    #[default]
    Open,
    Done,
    SetAside,
    Saved,
    Dismissed,
}
impl Filter {
    const ALL: [Self; 5] = [
        Self::Open,
        Self::Done,
        Self::SetAside,
        Self::Saved,
        Self::Dismissed,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Done => "Done",
            Self::SetAside => "Set aside",
            Self::Saved => "Saved",
            Self::Dismissed => "Dismissed",
        }
    }

    fn folder(self) -> Folder {
        match self {
            Self::Open | Self::Done | Self::SetAside => Folder::Inbox,
            Self::Saved => Folder::Saved,
            Self::Dismissed => Folder::Dismissed,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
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
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Visit {
    state: State,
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
    scroll: ScrollHandle,
    focus: Option<(Target, FocusHandle)>,
    target: Option<Target>,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            state: State::List,
            filter: Filter::Open,
            kind: None,
            by_age: false,
            scroll: ScrollHandle::default(),
            focus: None,
            target: None,
        }
    }
}
impl Panel {
    pub(crate) fn visit(&self) -> Visit {
        Visit {
            state: self.state,
            target: self.target.clone(),
        }
    }

    pub(crate) fn position(&self) -> Self {
        let copy = Self {
            scroll: ScrollHandle::default(),
            focus: None,
            ..self.clone()
        };
        copy.scroll.set_offset(self.scroll.offset());
        copy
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
        let Ok(next) = step(self.state, event);
        self.state = next.to;
        if self.state != State::Reader {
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
            Kind::Question => {
                let card = self.needs_you_question(&target.id, t, cx)?;
                Self::scroll_pane("needs-you-question", &self.scroll.questions, card, t)
            }
            Kind::Step if self.desk.layout.narrow() && self.desk.step_preview.is_open() => {
                self.step_document(t, cx)
            }
            Kind::Step => Self::scroll_pane(
                "needs-you-step",
                &self.steps.scroll,
                self.needs_you_step(self.decision_index()?, &target.id, t, cx)
                    .unwrap_or_else(missing),
                t,
            ),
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

    pub(super) fn ledger_tabs(&self) -> Vec<super::strip::Item> {
        let count = if self.all_projects() {
            self.all_counts().into_iter().fold(0, usize::saturating_add)
        } else {
            self.needs_you(self.repo)
        };
        let mut tabs = vec![super::strip::Item {
            label: "Needs you",
            event: Some(Nav::ShowQuestions),
            active: !self.desk.results,
            count,
            unread: self.unread_messages() > 0,
        }];
        if let Some(count) = self.results_tab() {
            tabs.push(super::strip::Item {
                label: "Results",
                event: Some(Nav::ShowQuestions),
                active: self.desk.results && self.desk.decision == NavState::Questions,
                count,
                unread: false,
            });
        }
        tabs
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
        self.set_row(crate::scope::Row::List);
        self.desk.needs_you.change(Event::Show);
        self.desk.mail.active = false;
        self.desk.results = false;
        if let Some((_, focus)) = &self.desk.needs_you.focus {
            focus.focus(w, cx);
        }
        cx.notify();
    }

    pub(crate) fn ledger_listing(&self) -> bool {
        self.local_ledger() && self.desk.needs_you.listing()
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

    fn ledger_open(&mut self, target: &Target, w: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self
            .ledger_checkouts()
            .find(|(_, repo)| repo.root == target.root)
            .map(|(index, _)| index)
        else {
            return;
        };
        let id = &target.id;
        let focus = w.focused(cx);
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
                self.steps.focus(Some(id.clone()));
            }
            Kind::Go => {}
            Kind::Mail => {
                self.desk.mail.folder = self.desk.needs_you.filter.folder();
                self.open_message(Some(&target.root), id, cx);
            }
        }
        self.desk.needs_you.focus = focus.map(|focus| (target.clone(), focus));
        self.desk.needs_you.change(Event::Open);
        self.desk.needs_you.target = Some(target.clone());
        cx.notify();
    }

    fn ledger_filter(&mut self, filter: Filter, cx: &mut Context<Self>) {
        let ledger = &mut self.desk.needs_you;
        if ledger.filter != filter {
            ledger.filter = filter;
            ledger.kind = None;
            ledger.scroll = ScrollHandle::default();
            ledger.focus = None;
        }
        cx.notify();
    }

    fn ledger_bar(&self, t: Theme, cx: &Context<Self>) -> Div {
        let ledger = &self.desk.needs_you;
        let mut filters = row().gap_1();
        for filter in Filter::ALL {
            filters = filters.child(
                control(t, filter.label(), ledger.filter == filter)
                    .map(crate::hit!(format!("Needs you filter {}", filter.label())))
                    .on_click(cx.listener(move |s, _, _, cx| s.ledger_filter(filter, cx))),
            );
        }
        let mut kinds = row().gap_1().flex_wrap();
        if matches!(ledger.filter, Filter::Open | Filter::Done) {
            for kind in std::iter::once(None).chain(Kind::ALL.into_iter().map(Some)) {
                kinds = kinds.child(
                    control(
                        t,
                        kind.map_or("All kinds", Kind::label),
                        ledger.kind == kind,
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.desk.needs_you.kind = kind;
                        s.desk.needs_you.scroll = ScrollHandle::default();
                        cx.notify();
                    })),
                );
            }
        }
        let mut order = row().gap_1();
        for (by_age, label) in [(false, "By kind"), (true, "By age")] {
            order = order.child(
                control(t, label, ledger.by_age == by_age).on_click(cx.listener(
                    move |s, _, _, cx| {
                        s.desk.needs_you.by_age = by_age;
                        s.desk.needs_you.scroll = ScrollHandle::default();
                        cx.notify();
                    },
                )),
            );
        }
        let bar = row()
            .px_3()
            .py_2()
            .gap(px(5.))
            .flex_wrap()
            .flex_none()
            .justify_between()
            .border_b_1()
            .border_color(rgb(t.border));
        if self.decision_width() < 690 {
            bar.child(
                row()
                    .w_full()
                    .flex_wrap()
                    .justify_between()
                    .gap(px(5.))
                    .child(filters)
                    .child(order),
            )
            .child(kinds)
        } else {
            bar.child(filters).child(kinds).child(order)
        }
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
        let small = self.decision_width() < 380;
        let project = crate::model::name(entry.root);
        #[cfg(test)]
        let project_target = format!("decision {project} {}", entry.id);
        let target = Target {
            kind: entry.kind,
            root: entry.root.to_owned(),
            id: entry.id.to_owned(),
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
            .h(px(if small { 38. } else { 34. }))
            .px_2()
            .flex_none()
            .w_full()
            .rounded_sm()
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
        let (label, nav) = match (ledger.filter, ledger.kind?) {
            (Filter::Done, Kind::Question) => ("Browse question history", None),
            (_, Kind::Pull) => ("Review pull requests", Some(Nav::ShowPulls)),
            (_, Kind::Question) => ("Review questions", Some(Nav::ShowQuestions)),
            (_, Kind::Step) => ("Review steps", Some(Nav::ShowSteps)),
            (_, Kind::Go) => ("Review work approvals", Some(Nav::ShowGo)),
            (_, Kind::Mail) => return None,
        };
        Some(
            control(t, label, false).on_click(cx.listener(move |s, _, _, cx| {
                if let Some(event) = nav {
                    s.navigate(event, cx);
                } else {
                    s.show_answers(cx);
                }
            })),
        )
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

    pub(super) fn needs_you_body(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut entries = rows::entries(self);
        let ledger = &self.desk.needs_you;
        entries.sort_by_key(|entry| (entry.at, entry.root, entry.id));
        let notices = self.ledger_health(t);
        let has_notices = !notices.is_empty();
        let mut list = stack().gap_0().p_3().flex_none().children(notices);
        if entries.is_empty() {
            list = list.when(!has_notices, |list| {
                list.child(match ledger.filter {
                    Filter::Open => "Nothing is waiting on you.",
                    Filter::Done => "No finished decisions here yet.",
                    Filter::SetAside => "No set-aside questions.",
                    Filter::Saved => "Save a message to find it here.",
                    Filter::Dismissed => "Dismissed messages stay here for 30 days.",
                })
            });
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
                        .child(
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
        let body = stack()
            .gap_0()
            .flex_1()
            .min_h_0()
            .on_key_down(kit::tab_key)
            .child(self.ledger_bar(t, cx))
            .children(
                self.ledger_options(t, cx)
                    .map(|button| row().p_2().justify_end().child(button)),
            );
        let body =
            if ledger.filter != Filter::Done && ledger.kind.is_none_or(|kind| kind == Kind::Mail) {
                self.mail_feedback(body, t, cx)
            } else {
                body
            };
        body.child(Self::scroll_pane("needs-you-list", &ledger.scroll, list, t))
    }

    pub(super) fn ledger_reader(body: Div, t: Theme, cx: &Context<Self>) -> Div {
        stack()
            .gap_0()
            .min_h_0()
            .flex_1()
            .on_key_down(kit::tab_key)
            .child(
                row().px_3().py_2().flex_none().child(
                    control(t, "Back to list", false)
                        .on_click(cx.listener(|s, _, w, cx| s.show_needs_you(w, cx))),
                ),
            )
            .child(body)
    }
}
