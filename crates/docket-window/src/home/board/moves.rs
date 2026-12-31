use super::{COLUMNS, Theme, column_ink, stack};
use crate::{Shell, editor::Editor};
use docket_core::{
    Repository, Ticket, TicketType,
    column::{self, Actor, Change, Column, Event, Move, Run},
};
use gpui::{Div, Entity, KeyDownEvent, Stateful, Window, div, prelude::*, px, rgb};
use std::path::PathBuf;

#[derive(Clone)]
pub(super) struct Card {
    pub(super) root: PathBuf,
    pub(super) id: String,
    title: String,
    column: Column,
    expected: Option<Move>,
    targets: Vec<Column>,
}

pub(super) struct Keyboard {
    card: Card,
    index: usize,
}

pub(super) struct Reason {
    card: Card,
    editor: Entity<Editor>,
}

struct Ghost(String, Theme);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(245.))
            .px_2()
            .py_1()
            .rounded(px(6.))
            .shadow_md()
            .border_1()
            .border_color(rgb(self.1.accent))
            .bg(rgb(self.1.surface))
            .text_color(rgb(self.1.foreground))
            .text_size(px(13.))
            .child(self.0.clone())
    }
}

fn owner_event(from: Column, to: Column, is_epic: bool, blocked: bool) -> Option<Event> {
    column::TABLE.iter().find_map(|row| {
        let Ok(next) = row.result else {
            return None;
        };
        let event = row.event;
        (row.from.contains(&from)
            && next.to == to
            && column::permits_actor(from, event, Actor::Owner)
            && (!matches!(event, Event::PickUp | Event::PickUpReview | Event::Complete) || is_epic)
            && (event != Event::ScheduleBlocked || blocked))
            .then_some(event)
    })
}

impl Shell {
    pub(super) fn move_card(&self, repo: &Repository, ticket: &Ticket) -> Card {
        let from = ticket.column();
        let is_epic = ticket.ticket_type == TicketType::Epic;
        let blocked = self.board_blocker(repo, ticket).is_some();
        Card {
            root: repo.root.clone(),
            id: ticket.id.clone(),
            title: ticket.title.clone(),
            column: from,
            expected: ticket.column_move().cloned(),
            targets: COLUMNS
                .into_iter()
                .filter(|&to| {
                    owner_event(from, to, is_epic, blocked).is_some_and(|event| {
                        ticket.schedulable()
                            || !matches!(event, Event::Schedule | Event::ScheduleBlocked)
                    })
                })
                .collect(),
        }
    }

    fn board_blocker<'a>(&'a self, repo: &'a Repository, ticket: &'a Ticket) -> Option<&'a str> {
        ticket
            .blocked_by
            .iter()
            .find(|id| {
                repo.get(id)
                    .or_else(|| {
                        let root = ticket.foreign_blockers.get(*id)?.repo.as_deref()?;
                        self.home_status_repos().find(|r| r.root == root)?.get(id)
                    })
                    .is_none_or(|t| t.column() != Column::Done)
            })
            .map(String::as_str)
    }

    pub(super) fn board_card_input(
        &self,
        element: Stateful<Div>,
        card: Card,
        t: Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let carried = self
            .home
            .board
            .keyboard
            .as_ref()
            .is_some_and(|k| k.card.key() == card.key());
        let ghost = card.title.clone();
        element
            .aria_description("Enter opens the ticket. Space, arrow keys, then Enter moves it.")
            .when(carried, |el| el.border_color(rgb(t.accent)))
            .on_drag(card.clone(), move |_, _, _, cx| {
                cx.new(|_| Ghost(ghost.clone(), t))
            })
            .capture_key_down(cx.listener(move |s, e, w, cx| s.board_move_key(&card, e, t, w, cx)))
    }

    pub(super) fn board_drop_zone(
        &self,
        panel: Stateful<Div>,
        col: Column,
        t: Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let selected = self
            .home
            .board
            .keyboard
            .as_ref()
            .and_then(Keyboard::destination);
        panel
            .when(selected == Some(col), |el| {
                el.border_color(rgb(t.accent)).bg(rgb(t.wash(t.accent, 10)))
            })
            .drag_over::<Card>(move |style, card, _, _| {
                if card.targets.contains(&col) {
                    style
                        .border_color(rgb(t.accent))
                        .bg(rgb(t.wash(t.accent, 10)))
                } else {
                    style
                }
            })
            .on_drop(cx.listener(move |s, card: &Card, w, cx| {
                s.home.board.keyboard = None;
                s.request_column(card, col, t, w, cx);
                cx.stop_propagation();
            }))
    }

    fn board_move_key(
        &mut self,
        card: &Card,
        e: &KeyDownEvent,
        t: Theme,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if e.keystroke.modifiers.modified() {
            return;
        }
        let board = &mut self.home.board;
        let carrying = board
            .keyboard
            .as_ref()
            .is_some_and(|k| k.card.key() == card.key());
        match (carrying, e.keystroke.key.as_str()) {
            (false, "space") if !e.is_held && board.pending.is_none() && board.reason.is_none() => {
                if card.targets.is_empty() {
                    board.message = Some((true, "This card has no available moves.".into()));
                } else {
                    board.message = None;
                    let index = card
                        .targets
                        .iter()
                        .position(|&to| to == Column::Ready)
                        .unwrap_or_default();
                    board.keyboard = Some(Keyboard {
                        card: card.clone(),
                        index,
                    });
                }
            }
            (true, "left" | "right" | "up" | "down") => {
                if let Some(keyboard) = board.keyboard.as_mut() {
                    if matches!(e.keystroke.key.as_str(), "right" | "down") {
                        keyboard.index = keyboard
                            .index
                            .saturating_add(1)
                            .min(keyboard.card.targets.len().saturating_sub(1));
                    } else {
                        keyboard.index = keyboard.index.saturating_sub(1);
                    }
                }
            }
            (true, "enter" | "space") if !e.is_held => {
                if let Some(keyboard) = board.keyboard.take()
                    && let Some(col) = keyboard.destination()
                {
                    self.request_column(&keyboard.card, col, t, w, cx);
                }
            }
            (true, "escape") => board.keyboard = None,
            (true, "tab") => {
                board.keyboard = None;
                cx.notify();
                return;
            }
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
        cx.notify();
    }

    fn request_column(
        &mut self,
        card: &Card,
        to: Column,
        t: Theme,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if card.column == to
            || self.home.board.pending.is_some()
            || self.home.board.reason.is_some()
        {
            return;
        }
        match self.column_request(card, to) {
            Ok((Event::CloseWithoutDelivery, _, _)) => {
                let editor =
                    cx.new(|cx| Editor::settings_field(t, String::new(), "Public reason", cx));
                editor.read(cx).focus.clone().focus(w, cx);
                self.home.board.reason = Some(Reason {
                    card: card.clone(),
                    editor,
                });
                self.home.board.message = None;
            }
            Ok((event, run, reason)) => self.save_column(card, event, run, reason, cx),
            Err(error) => self.home.board.message = Some((true, error)),
        }
        cx.notify();
    }

    fn column_request(
        &self,
        card: &Card,
        to: Column,
    ) -> Result<(Event, Run, Option<String>), String> {
        let repo = self
            .ticket_repos()
            .into_iter()
            .find(|r| r.root == card.root)
            .ok_or("Project isn't available.")?;
        let ticket = repo.get(&card.id).ok_or("Ticket isn't available.")?;
        if ticket.column_move() != card.expected.as_ref() {
            return Err("The card moved. Try again from its new column.".into());
        }
        let blocker = self.board_blocker(repo, ticket);
        let from = ticket.column();
        let is_epic = ticket.ticket_type == TicketType::Epic;
        let mut event = owner_event(from, to, is_epic, blocker.is_some()).ok_or_else(|| {
            format!(
                "This card can't move from {} to {}.",
                from.label(),
                to.label()
            )
        })?;
        if event == Event::Schedule && blocker.is_some() {
            event = Event::ScheduleBlocked;
        }
        if event == Event::Complete
            && repo.list(None, None).iter().any(|child| {
                child.parent.as_deref() == Some(&ticket.id) && child.column() != Column::Done
            })
        {
            event = Event::CloseWithoutDelivery;
        }
        let run = self.board_run(repo, ticket);
        if run == Run::Running
            && matches!(
                event,
                Event::PutAside | Event::CloseWithoutDelivery | Event::Complete
            )
        {
            return Err(
                "Wait for the worker to hand off or acknowledge Stop before moving this card."
                    .into(),
            );
        }
        Ok((
            event,
            run,
            (event == Event::ScheduleBlocked)
                .then(|| format!("Waiting for {}", blocker.unwrap_or_default())),
        ))
    }

    fn board_run(&self, repo: &Repository, ticket: &Ticket) -> Run {
        use docket_core::board_evidence::{Herdr, Turn};
        let has_report = self
            .build_record(repo, ticket)
            .is_some_and(|record| record.report_at.is_some());
        match self.status_herdr(&ticket.id) {
            Herdr::Fresh(Some(build)) if build.turn == Turn::Ended && has_report => Run::HandedOff,
            Herdr::Fresh(Some(_)) | Herdr::Last { build: Some(_), .. } => Run::Running,
            Herdr::Last { .. } | Herdr::Unavailable
                if ticket.ticket_type != TicketType::Epic
                    && (ticket.status() == docket_core::Status::InProgress
                        || matches!(ticket.column(), Column::InProgress | Column::Review)) =>
            {
                Run::Running
            }
            Herdr::Fresh(None) | Herdr::Last { build: None, .. } | Herdr::Unavailable => Run::Idle,
        }
    }

    pub(in crate::home) fn prepare_backlog_move(
        &self,
        repo: &Repository,
        ticket: &Ticket,
    ) -> impl FnOnce() -> Result<Column, String> + use<> {
        let card = self.move_card(repo, ticket);
        let request = self.column_request(&card, Column::Ready);
        move || {
            let (event, run, reason) = request?;
            card.save(event, run, reason.as_deref())
                .map(|saved| saved.column())
                .map_err(|error| {
                    if matches!(&error, docket_core::RepositoryError::Invalid { reason, .. }
                        if reason == "column changed since read or move time is not newer")
                    {
                        "The card changed. Check its current column.".into()
                    } else {
                        crate::model::approval_error(&error)
                    }
                })
        }
    }

    fn save_column(
        &mut self,
        card: &Card,
        cause: Event,
        run: Run,
        reason: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.home.board.pending = Some(card.key());
        self.home.board.message = None;
        let card = card.clone();
        cx.spawn(async move |this, cx| {
            let key = card.key();
            let result = cx
                .background_spawn(async move { card.save(cause, run, reason.as_deref()) })
                .await;
            drop(this.update(cx, |s, cx| {
                s.home.board.pending = None;
                s.home.board.message = Some(match result {
                    Ok(saved) => (
                        false,
                        format!("{} moved to {}.", key.1, saved.column().label()),
                    ),
                    Err(error) => (true, crate::model::approval_error(&error)),
                });
                cx.notify();
            }));
        })
        .detach();
    }

    fn finish_reason(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(prompt) = self.home.board.reason.take() else {
            return;
        };
        let text = prompt.editor.read(cx).text.trim().to_owned();
        if text.is_empty() || text.contains(char::is_control) {
            self.home.board.message = Some((true, "Enter a one-line public reason.".into()));
            prompt.editor.read(cx).focus.clone().focus(w, cx);
            self.home.board.reason = Some(prompt);
        } else {
            match self.column_request(&prompt.card, Column::Done) {
                Ok((event, run, _)) => self.save_column(&prompt.card, event, run, Some(text), cx),
                Err(error) => self.home.board.message = Some((true, error)),
            }
        }
        cx.notify();
    }

    pub(crate) fn cancel_board_move(&mut self, cx: &mut Context<Self>) -> bool {
        let board = &mut self.home.board;
        let canceled = board.reason.take().is_some() | board.keyboard.take().is_some();
        if canceled {
            board.message = None;
            cx.notify();
        }
        canceled
    }

    pub(super) fn board_feedback(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let board = &self.home.board;
        let status = if let Some(keyboard) = &board.keyboard {
            let col = keyboard.destination()?;
            Some((
                false,
                format!(
                    "Move {} to {}?  ← / → choose · Enter move · Esc cancel",
                    keyboard.card.id,
                    col.label()
                ),
            ))
        } else if board.pending.is_some() {
            Some((false, "Saving move…".into()))
        } else {
            board.message.clone()
        };
        if status.is_none() && board.reason.is_none() {
            return None;
        }
        Some(
            stack()
                .absolute()
                .right_2()
                .bottom_2()
                .max_w(gpui::Pixels::from(f64::from(self.single_width().min(440))))
                .gap(px(4.))
                .px_3()
                .py_2()
                .when(board.reason.is_some(), InteractiveElement::occlude)
                .shadow_md()
                .rounded(px(6.))
                .border_1()
                .border_color(rgb(t.border))
                .bg(rgb(t.chrome))
                .when_some(board.reason.as_ref(), |banner, prompt| {
                    banner
                        .child(format!(
                            "Close {} without delivery. Give a reason that can be published.",
                            prompt.card.id
                        ))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().flex_1().min_w_0().child(prompt.editor.clone()))
                                .child(
                                    crate::kit::secondary(
                                        t,
                                        "board-reason-cancel",
                                        "Cancel".into(),
                                        false.into(),
                                    )
                                    .on_click(cx.listener(
                                        |s, _, _, cx| {
                                            s.cancel_board_move(cx);
                                        },
                                    )),
                                )
                                .child(
                                    crate::kit::primary(
                                        t,
                                        "board-reason-save",
                                        "Move to Done".into(),
                                        false.into(),
                                    )
                                    .on_click(cx.listener(|s, _, w, cx| s.finish_reason(w, cx))),
                                ),
                        )
                })
                .when_some(status, |banner, (error, text)| {
                    banner.child(
                        div()
                            .text_color(rgb(if error {
                                column_ink(Column::Blocked, t)
                            } else {
                                t.foreground
                            }))
                            .map(crate::hit!(text.clone()))
                            .child(text),
                    )
                }),
        )
    }
}

impl Keyboard {
    fn destination(&self) -> Option<Column> {
        self.card.targets.get(self.index).copied()
    }
}
impl Card {
    fn save(
        &self,
        cause: Event,
        run: Run,
        public_reason: Option<&str>,
    ) -> Result<Move, docket_core::RepositoryError> {
        Repository::move_column(
            &self.root,
            &self.id,
            self.expected.as_ref(),
            Change {
                cause,
                actor: Actor::Owner,
                run,
                public_reason,
                at: jiff::Timestamp::now(),
            },
        )
    }

    fn key(&self) -> (PathBuf, String) {
        (self.root.clone(), self.id.clone())
    }
}
