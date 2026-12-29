use crate::{Shell, kit, theme::Theme, triage_page::Selection};
use docket_core::{
    Approval, Decision, FirstReceipt, Repository, Role, Status, Ticket, first::Move,
};
use gpui::{
    Div, FocusHandle, FontWeight, KeyDownEvent, Stateful, Window, div, prelude::*, px, rgb,
};
use std::{
    io::{self, Write as _},
    path::PathBuf,
    time::Instant,
};

docket_fsm::machine! {
    states { Idle, Preview, Saving, Failed }
    events { Open, Dismiss, Submit, Retry, Saved, Failed }
    effects { Focus, Write }
    refusals { Unavailable }
    transitions {
        Idle + Open => Preview / [Focus];
        Preview + Dismiss => Idle / [Focus];
        Idle | Preview + Submit => Saving / [Write];
        Failed + Retry => Saving / [Write];
        Saving + Saved => Idle / [];
        Saving + Failed => Failed / [];
        Failed + Dismiss => Idle / [];
    }
    refuse {
        Preview | Saving | Failed + Open => Unavailable;
        Idle | Saving + Dismiss => Unavailable;
        Saving | Failed + Submit => Unavailable;
        Idle | Preview | Saving + Retry => Unavailable;
        Idle | Preview | Failed + Saved => Unavailable;
        Idle | Preview | Failed + Failed => Unavailable;
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Target {
    root: PathBuf,
    id: String,
}

impl Target {
    fn new(repo: &Repository, ticket: &Ticket) -> Self {
        Self {
            root: repo.root.clone(),
            id: ticket.id.clone(),
        }
    }
}

#[derive(Clone)]
enum Write {
    Move(Move),
    Undo(FirstReceipt),
}

pub(super) struct Panel {
    state: State,
    target: Option<Target>,
    board_origin: Option<Target>,
    position: Option<FocusHandle>,
    pending: Option<Write>,
    receipt: Option<(FirstReceipt, &'static str)>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            state: State::Idle,
            target: None,
            board_origin: None,
            position: None,
            pending: None,
            receipt: None,
        }
    }
}

impl Panel {
    fn advance(&mut self, event: Event) -> Option<&'static [Effect]> {
        let Ok(transition) = step(self.state, event) else {
            return None;
        };
        self.state = transition.to;
        Some(transition.effects)
    }
}

fn activate(event: &KeyDownEvent) -> bool {
    !event.is_held && matches!(event.keystroke.key.as_str(), "enter" | "space")
}

fn button(t: Theme, id: &'static str, label: &str, enabled: bool) -> Stateful<Div> {
    kit::secondary(
        t,
        id,
        label.into(),
        if enabled {
            kit::State::Rest
        } else {
            kit::State::Disabled
        },
    )
}

fn notice(t: Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.background))
}

fn feedback(movement: &Move, receipt: &FirstReceipt, needs_approval: bool) -> &'static str {
    match movement {
        Move::Add if receipt.resumed() => "Resumed and added to First.",
        Move::Add if needs_approval => "Added to First. Still needs your approval.",
        Move::Add => "Added to First.",
        Move::Earlier if receipt.position().is_some_and(|(place, _)| place == 1) => {
            "Moved to the top of First."
        }
        Move::Earlier => "Moved earlier in First.",
        Move::Later => "Moved later in First.",
        Move::Remove => "Removed from First.",
        Move::Place(_) if receipt.resumed() => "Resumed and moved to First.",
        Move::Place(_) => "Moved in First.",
    }
}

impl Shell {
    fn first_target(&self) -> Option<Target> {
        if self.machines.selected.is_some() || self.screen.document() {
            return None;
        }
        let (repo, ticket) = if self.screen == crate::State::Triage {
            self.triage_ticket()?
        } else {
            let repo = self.repo()?;
            (repo, repo.get(self.ticket_id()?)?)
        };
        Some(Target::new(repo, ticket))
    }

    pub(super) fn reconcile_first_reader(&mut self) {
        let reader = self
            .first
            .board_origin
            .as_ref()
            .or(self.first.target.as_ref());
        if self.first.state != State::Saving && reader != self.first_target().as_ref() {
            self.first = Panel::default();
        }
    }

    fn toggle_first(&mut self, target: &Target, w: &mut Window, cx: &mut Context<Self>) {
        if self.first_target().as_ref() != Some(target) || self.first.state == State::Saving {
            return;
        }
        let event = if self.first.state == State::Preview {
            Event::Dismiss
        } else {
            Event::Open
        };
        if self
            .first
            .advance(event)
            .is_some_and(|effects| effects.contains(&Effect::Focus))
        {
            self.first.target = Some(target.clone());
            let focus = self.first.position.get_or_insert_with(|| cx.focus_handle());
            w.focus(focus, cx);
            cx.notify();
        }
    }

    pub(super) fn close_first_preview(&mut self) {
        if self.first.state == State::Preview {
            self.first.advance(Event::Dismiss);
        }
    }

    pub(super) fn first_open_key(
        &mut self,
        key: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !activate(key)
            || !matches!(self.first.state, State::Idle | State::Preview)
            || !self
                .first
                .position
                .as_ref()
                .is_some_and(|focus| focus.is_focused(w))
        {
            return false;
        }
        let Some(target) = self.first_target() else {
            return false;
        };
        self.toggle_first(&target, w, cx);
        true
    }

    pub(super) fn first_escape(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.first.state == State::Preview {
            self.dismiss_first(w, cx);
            true
        } else {
            false
        }
    }

    fn dismiss_first(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(effects) = self.first.advance(Event::Dismiss) {
            if effects.contains(&Effect::Focus)
                && let Some(focus) = &self.first.position
            {
                w.focus(focus, cx);
            }
            cx.notify();
        }
    }

    pub(super) fn triage_first_available(&self) -> bool {
        matches!(self.first.state, State::Idle | State::Preview)
    }

    pub(super) fn triage_move_first(
        &mut self,
        selection: Selection,
        movement: Move,
        cx: &mut Context<Self>,
    ) {
        if self.screen != crate::State::Triage || !self.triage_first_available() {
            return;
        }
        let Some(origin) = self.first_target() else {
            return;
        };
        self.write_first(
            Target {
                root: selection.root,
                id: selection.id,
            },
            Write::Move(movement),
            false,
            Some(origin),
            cx,
        );
    }

    fn save_first(&mut self, target: Target, write: Write, retry: bool, cx: &mut Context<Self>) {
        let origin = if (retry || matches!(write, Write::Undo(_)))
            && self.first.target.as_ref() == Some(&target)
        {
            self.first.board_origin.clone()
        } else {
            None
        };
        if self.first_target().as_ref() == Some(origin.as_ref().unwrap_or(&target)) {
            self.write_first(target, write, retry, origin, cx);
        }
    }

    fn write_first(
        &mut self,
        target: Target,
        write: Write,
        retry: bool,
        board_origin: Option<Target>,
        cx: &mut Context<Self>,
    ) {
        let repo = if self.screen == crate::State::Triage {
            self.triage_lookup(&Selection {
                root: target.root.clone(),
                id: target.id.clone(),
            })
            .map(|(repo, _)| repo)
        } else {
            self.repo()
        };
        if repo.is_none() {
            return;
        }
        let needs_approval = repo
            .and_then(|repo| repo.get(&target.id))
            .is_some_and(|ticket| matches!(ticket.decision(), Decision::Undecided));
        let event = if retry { Event::Retry } else { Event::Submit };
        if !self
            .first
            .advance(event)
            .is_some_and(|effects| effects.contains(&Effect::Write))
        {
            return;
        }
        self.first.target = Some(target.clone());
        self.first.board_origin = board_origin;
        if matches!(write, Write::Move(_)) {
            self.first.receipt = None;
        }
        self.first.pending = Some(write.clone());
        let roots = self
            .model
            .as_ref()
            .map_or_else(Vec::new, |model| model.routing.repos.clone());
        cx.spawn(async move |this, cx| {
            let root = target.root.clone();
            let id = target.id.clone();
            let (result, snapshot) = cx
                .background_spawn(async move {
                    let result = match write {
                        Write::Move(movement) => Repository::move_first(
                            &root,
                            &id,
                            movement.clone(),
                            &roots,
                            Some(Role::Owner),
                        )
                        .map(|receipt| {
                            let text = feedback(&movement, &receipt, needs_approval);
                            Some((receipt, text))
                        }),
                        Write::Undo(receipt) => receipt.undo(Role::Owner).map(|()| None),
                    };
                    let snapshot = if result.is_ok() {
                        match Repository::load_with(&root, Some(&roots)) {
                            Ok(repo) => Some(repo),
                            Err(error) => {
                                drop(writeln!(
                                    io::stderr().lock(),
                                    "read after changing First: {error}"
                                ));
                                None
                            }
                        }
                    } else {
                        None
                    };
                    (result, snapshot)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                match result {
                    Ok(receipt) => {
                        shell.first.advance(Event::Saved);
                        shell.first.receipt = receipt;
                        shell.first.pending = None;
                        shell.last_write = Some(Instant::now());
                        if let Some(repo) = snapshot {
                            shell.install_triage_snapshot(repo);
                        }
                        shell.graph.invalidate();
                        shell.refresh_drawer();
                        shell.wake_ready(cx);
                    }
                    Err(error) => {
                        drop(writeln!(io::stderr().lock(), "First: {error}"));
                        shell.first.advance(Event::Failed);
                    }
                }
                shell.reconcile_first_reader();
                cx.notify();
            }));
        })
        .detach();
        cx.notify();
    }

    // Exclude confirmed inactive entries, not entries in unreadable projects.
    fn first_entries<'a>(&'a self, repo: &'a Repository) -> Vec<(&'a str, Option<&'a Ticket>)> {
        let repos = || {
            self.model.iter().flat_map(|model| {
                model
                    .repos
                    .iter()
                    .filter_map(crate::model::Checkout::readable)
            })
        };
        repo.first_list()
            .ids()
            .iter()
            .filter_map(|id| {
                let ticket = repo
                    .get(id)
                    .or_else(|| repos().find_map(|source| source.get(id)));
                ticket.is_none_or(eligible).then_some((id.as_str(), ticket))
            })
            .collect()
    }

    pub(super) fn triage_board_move_notice(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        self.first.board_origin.as_ref()?;
        let target = self.first.target.as_ref()?;
        let (repo, ticket) = self.triage_lookup(&Selection {
            root: target.root.clone(),
            id: target.id.clone(),
        })?;
        self.first_notice(repo, ticket, t, cx)
    }

    pub(super) fn triage_board_move_active(&self) -> bool {
        self.first.board_origin.is_some()
    }

    pub(crate) fn first_notice(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if !eligible(ticket) {
            return None;
        }
        let target = Target::new(repo, ticket);
        let listed = repo.first_list().index(&ticket.id).is_some();
        let in_triage = self.screen == crate::State::Triage;
        let pending = (listed && !in_triage)
            .then(|| self.first_pending_approval(repo, ticket))
            .flatten();
        if self.first.target.as_ref() == Some(&target) {
            let board_move = in_triage && self.triage_board_move_active();
            match self.first.state {
                State::Saving => return Some(notice(t).child("Saving…")),
                State::Failed => return self.first_failure(target, ticket, board_move, t, cx),
                State::Idle | State::Preview => (),
            }
            if let Some((receipt, text)) = &self.first.receipt {
                let paused = directly_paused(repo, ticket);
                if !paused && listed == receipt.position().is_some() {
                    let own_approval = pending.as_ref().is_some_and(|(_, id)| id == &ticket.id);
                    let label = if own_approval {
                        *text
                    } else {
                        "Needs your approval"
                    };
                    return Some(
                        notice(t)
                            .when(board_move, |d| {
                                d.border_color(rgb(t.accent))
                                    .bg(rgb(t.wash(t.accent, 8)))
                                    .py_2()
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .when(!own_approval, |row| {
                                        row.child(if board_move && *text == "Added to First." {
                                            format!("Put {} first.", ticket.title)
                                        } else {
                                            (*text).to_owned()
                                        })
                                    })
                                    .children(
                                        pending
                                            .map(|work| Self::first_approval_link(work, label, cx)),
                                    ),
                            )
                            .child(Self::first_button(
                                t,
                                "first-undo",
                                "Undo",
                                Some((target, Write::Undo(receipt.clone()))),
                                false,
                                cx,
                            )),
                    );
                }
            }
        }
        if let Some(work) = pending {
            return Some(notice(t).child(Self::first_approval_link(
                work,
                "Needs your approval",
                cx,
            )));
        }
        (!in_triage && directly_paused(repo, ticket)).then(|| {
            div()
                .text_right()
                .text_color(rgb(t.muted))
                .child("Do first also resumes this ticket.")
        })
    }

    fn first_failure(
        &self,
        target: Target,
        ticket: &Ticket,
        board_move: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let pending = self.first.pending.clone()?;
        let (text, action) = if board_move {
            (
                format!(
                    "Couldn’t save the move. “{}” is back where it was.",
                    ticket.title
                ),
                "Dismiss",
            )
        } else {
            ("Couldn't save that. Nothing changed.".into(), "Cancel")
        };
        Some(
            notice(t)
                .when(board_move, |d| {
                    d.border_color(rgb(t.needs_you))
                        .bg(rgb(t.wash(t.needs_you, 8)))
                        .py_2()
                })
                .child(div().flex_1().child(text))
                .child(
                    button(t, "first-cancel", action, true)
                        .on_click(cx.listener(|s, _, w, cx| s.dismiss_first(w, cx))),
                )
                .child(Self::first_button(
                    t,
                    "first-retry",
                    "Try again",
                    Some((target, pending)),
                    true,
                    cx,
                )),
        )
    }

    fn first_pending_approval(
        &self,
        repo: &Repository,
        ticket: &Ticket,
    ) -> Option<(usize, String)> {
        let sources: Vec<_> = self
            .model
            .as_ref()?
            .active_projects()
            .filter_map(|(index, checkout)| Some((index, checkout.readable()?)))
            .collect();
        if matches!(ticket.decision(), Decision::Undecided) {
            let index = sources
                .iter()
                .find(|(_, source)| source.root == repo.root)?
                .0;
            return Some((index, ticket.id.clone()));
        }
        let repos: Vec<_> = sources.iter().map(|(_, source)| *source).collect();
        docket_core::first::List::coverage(&repos, &ticket.id)
            .into_iter()
            .find_map(|id| {
                let (index, _) = sources.iter().find(|(_, source)| {
                    source.get(&id).is_some_and(|blocker| {
                        eligible(blocker) && matches!(blocker.decision(), Decision::Undecided)
                    })
                })?;
                Some((*index, id))
            })
    }

    fn first_approval_link(
        (project, id): (usize, String),
        text: &'static str,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let open = move |s: &mut Self, cx: &mut Context<Self>| {
            if s.ticket_index() != Some(project) || s.all_projects() {
                s.change_repo(project);
                if s.transition(crate::Event::Switch, None).is_err() {
                    return;
                }
            }
            s.activate(crate::Event::ShowGo, Some(id.clone()), cx);
        };
        let click = open.clone();
        kit::inline_link("first-work-approvals", text, "Open Work approvals")
            .on_click(cx.listener(move |s, _, _, cx| click(s, cx)))
            .on_key_down(cx.listener(move |s, key: &KeyDownEvent, _, cx| {
                if activate(key) {
                    open(s, cx);
                    cx.stop_propagation();
                }
            }))
    }

    pub(super) fn triage_first_controls(
        &self,
        (repo, ticket): (&Repository, &Ticket),
        position: Option<(usize, usize)>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let target = Target::new(repo, ticket);
        let write = |movement| self.first_write(target.clone(), movement);
        if let Some((index, total)) = position {
            vec![
                Self::first_button(
                    t,
                    "triage-not-first",
                    "Not first",
                    write(Move::Remove),
                    false,
                    cx,
                )
                .map(crate::hit!("Not first")),
                Self::first_button(
                    t,
                    "triage-earlier",
                    "↑",
                    (index > 0).then(|| write(Move::Earlier)).flatten(),
                    false,
                    cx,
                )
                .aria_label("Move earlier")
                .map(crate::hit!("Move earlier")),
                Self::first_button(
                    t,
                    "triage-later",
                    "↓",
                    (index.saturating_add(1) < total)
                        .then(|| write(Move::Later))
                        .flatten(),
                    false,
                    cx,
                )
                .aria_label("Move later")
                .map(crate::hit!("Move later")),
            ]
        } else {
            let write = write(Move::Add);
            let state = if write.is_some() {
                kit::State::Rest
            } else {
                kit::State::Disabled
            };
            let button = if directly_paused(repo, ticket) {
                kit::secondary(t, "triage-first", "Do first".into(), state)
            } else {
                kit::primary(t, "triage-first", "Do first".into(), state)
            };
            vec![
                button
                    .map(crate::hit!("Do first"))
                    .when_some(write, |b, write| Self::bind_first(b, write, false, cx)),
            ]
        }
    }

    pub(crate) fn first_control(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if !eligible(ticket) {
            return None;
        }
        let target = Target::new(repo, ticket);
        let entries = self.first_entries(repo);
        let Some(index) = entries.iter().position(|(id, _)| *id == ticket.id) else {
            return approved(ticket).then(|| {
                div().child(Self::first_button(
                    t,
                    "first-add",
                    "Do first",
                    self.first_write(target, Move::Add),
                    false,
                    cx,
                ))
            });
        };
        let own = self.first.target.as_ref() == Some(&target);
        let open = own && self.first.state == State::Preview;
        let state = if own && matches!(self.first.state, State::Saving | State::Failed) {
            kit::State::Disabled
        } else {
            open.into()
        };
        let place = index.saturating_add(1);
        let total = entries.len();
        let toggle = target.clone();
        let control = kit::dropdown(
            t,
            "first-position",
            Some("First:"),
            format!("{place} of {total}"),
            state,
        )
        .map(crate::hit!("First position"))
        .when_some(
            self.first.position.as_ref().filter(|_| own),
            InteractiveElement::track_focus,
        )
        .on_click(cx.listener(move |s, _, w, cx| {
            if state != kit::State::Disabled {
                s.toggle_first(&toggle, w, cx);
            }
        }));
        let toggle = target.clone();
        let control = control.on_key_down(cx.listener(move |s, key: &KeyDownEvent, w, cx| {
            if activate(key) && state != kit::State::Disabled {
                s.toggle_first(&toggle, w, cx);
                cx.stop_propagation();
            }
        }));
        Some(
            div()
                .relative()
                .flex_none()
                .on_key_down(cx.listener(|s, key: &KeyDownEvent, w, cx| {
                    if key.keystroke.key == "escape" && s.first_escape(w, cx) {
                        cx.stop_propagation();
                    }
                }))
                .child(control)
                .when(open, |parent| {
                    parent.child(gpui::deferred(
                        div()
                            .absolute()
                            .right_0()
                            .bottom_0()
                            .pb(px(36.))
                            .w(px(370.))
                            .child(Self::first_preview(&entries, index, &target, t, cx)),
                    ))
                }),
        )
    }

    fn first_preview(
        entries: &[(&str, Option<&Ticket>)],
        index: usize,
        target: &Target,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let neighbors = index.saturating_sub(1)..=index.saturating_add(1);
        let rows = entries
            .iter()
            .enumerate()
            .filter(|(i, _)| neighbors.contains(i));
        kit::menu_panel(t)
            .gap_1()
            .child(
                div()
                    .px_2()
                    .py_1()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("First across projects"),
            )
            .children(rows.map(|(i, (id, ticket))| {
                let project = id.split_once('-').map_or(*id, |(project, _)| project);
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .when(i == index, |row| {
                        row.bg(rgb(t.picker_fill(12)))
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(div().min_w(px(14.)).child(i.saturating_add(1).to_string()))
                    .child(
                        div().flex_1().child(
                            ticket
                                .map_or(*id, |ticket| ticket.title.as_str())
                                .to_owned(),
                        ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(t.muted))
                            .child(project.to_owned()),
                    )
            }))
            .child(
                div()
                    .px_2()
                    .py_1()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(Self::first_button(
                        t,
                        "first-earlier",
                        "Move earlier",
                        (index > 0).then(|| (target.clone(), Write::Move(Move::Earlier))),
                        false,
                        cx,
                    ))
                    .child(Self::first_button(
                        t,
                        "first-later",
                        "Move later",
                        (index.saturating_add(1) < entries.len())
                            .then(|| (target.clone(), Write::Move(Move::Later))),
                        false,
                        cx,
                    ))
                    .child(Self::first_button(
                        t,
                        "first-remove",
                        "Not first",
                        Some((target.clone(), Write::Move(Move::Remove))),
                        false,
                        cx,
                    )),
            )
    }

    pub(crate) fn first_menu(
        &self,
        repo: &Repository,
        ticket: &Ticket,
    ) -> Option<crate::menu::row::Item> {
        let target = Target::new(repo, ticket);
        if !eligible(ticket) || approved(ticket) || repo.first_list().index(&ticket.id).is_some() {
            return None;
        }
        let (target, write) = self.first_write(target, Move::Add)?;
        Some(crate::menu::row::Item::action(
            "Do first",
            crate::theme::Icon::Pin,
            move |s, _, cx| {
                s.save_first(target.clone(), write.clone(), false, cx);
            },
        ))
    }

    fn first_write(&self, target: Target, movement: Move) -> Option<(Target, Write)> {
        (!matches!(self.first.state, State::Saving | State::Failed))
            .then_some((target, Write::Move(movement)))
    }

    fn first_button(
        t: Theme,
        id: &'static str,
        label: &str,
        write: Option<(Target, Write)>,
        retry: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let button = button(t, id, label, write.is_some());
        if let Some(write) = write {
            Self::bind_first(button, write, retry, cx)
        } else {
            button
        }
    }

    fn bind_first(
        button: Stateful<Div>,
        (target, write): (Target, Write),
        retry: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let click = (target.clone(), write.clone());
        button
            .on_click(cx.listener(move |s, _, _, cx| {
                s.save_first(click.0.clone(), click.1.clone(), retry, cx);
            }))
            .on_key_down(cx.listener(move |s, key: &KeyDownEvent, _, cx| {
                if activate(key) {
                    s.save_first(target.clone(), write.clone(), retry, cx);
                    cx.stop_propagation();
                }
            }))
    }
}

fn eligible(ticket: &Ticket) -> bool {
    ticket.status() != Status::Closed && !ticket.is_backlogged()
}

fn approved(ticket: &Ticket) -> bool {
    matches!(
        ticket.decision(),
        Decision::Go(Approval::Own { .. } | Approval::Inherited { .. })
    )
}

fn directly_paused(repo: &Repository, ticket: &Ticket) -> bool {
    repo.pause_for(&ticket.id)
        .is_some_and(|pause| pause.ticket == ticket.id)
}
