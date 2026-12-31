//! Inbox is a reader, not another source of pending decisions.
use super::{Shell, Theme, row, stack};
pub(crate) mod undo;

use crate::{kit, theme::Icon};
use docket_core::message::{Action, Mailbox, Message, Messages, State};
use gpui::{Div, ScrollHandle, SharedString, div, prelude::*, px, rgb};
use std::path::{Path, PathBuf};
mod reader;

pub(crate) fn load(root: &Path) -> Mailbox {
    Messages::open(root)
        .and_then(|s| s.list())
        .unwrap_or_else(|e| Mailbox {
            rows: vec![],
            errors: vec![e.to_string()],
        })
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Folder {
    #[default]
    Inbox,
    Saved,
    Dismissed,
}
impl Folder {
    fn contains(self, state: State) -> bool {
        matches!(
            (self, state),
            (Self::Inbox, State::Read | State::Unread)
                | (Self::Saved, State::Saved)
                | (Self::Dismissed, State::Dismissed)
        )
    }
}
#[derive(Clone)]
struct Receipt {
    root: PathBuf,
    row: Message,
    undo: Action,
    label: &'static str,
}
#[derive(Clone, Default)]
pub(crate) struct Panel {
    pub active: bool,
    pub folder: Folder,
    pub opened: Option<String>,
    cursor: Option<String>,
    list: ScrollHandle,
    reader: ScrollHandle,
    expanded: bool,
    receipt: Option<Receipt>,
    error: Option<String>,
    retry: Option<(PathBuf, Message, Action, bool)>,
}
impl Panel {
    fn select(&mut self, id: Option<String>) {
        self.opened = id;
        self.reader = ScrollHandle::default();
        self.expanded = false;
        self.error = None;
        self.retry = None;
    }
}
pub(super) type Entry<'a> = (&'a Path, &'a Message);
fn time(m: &Message) -> String {
    m.created.parse::<jiff::Timestamp>().map_or_else(
        |_| String::new(),
        |at| {
            let now = jiff::Zoned::now();
            let local = at.to_zoned(now.time_zone().clone());
            if now.date() == local.date() {
                local.strftime("%H:%M").to_string()
            } else {
                crate::answered::date(at, &now, false)
            }
        },
    )
}
fn label(text: impl Into<SharedString>, color: u32) -> Div {
    div().text_color(rgb(color)).child(text.into())
}
impl Shell {
    fn mailboxes(&self) -> impl Iterator<Item = (&Path, &Mailbox)> {
        self.model
            .iter()
            .flat_map(crate::Model::active_projects)
            .filter(|(i, _)| self.all_projects() || *i == self.repo)
            .filter_map(|(_, repo)| {
                let root = repo.root.as_path();
                Some((root, self.model.as_ref()?.messages.get(root)?))
            })
    }
    pub(crate) fn unread_messages(&self) -> usize {
        self.mailboxes()
            .flat_map(|(_, m)| &m.rows)
            .filter(|m| m.state == State::Unread)
            .count()
    }
    fn letters(&self) -> Vec<Entry<'_>> {
        self.letters_in(self.desk.mail.folder)
    }
    pub(super) fn letters_in(&self, folder: Folder) -> Vec<Entry<'_>> {
        let mut rows: Vec<_> = self
            .mailboxes()
            .flat_map(|(root, m)| m.rows.iter().map(move |r| (root, r)))
            .filter(|(_, r)| folder.contains(r.state))
            .collect();
        if self.all_projects() {
            rows.sort_by_cached_key(|(_, r)| {
                std::cmp::Reverse(
                    r.created
                        .parse::<jiff::Timestamp>()
                        .unwrap_or(jiff::Timestamp::MIN),
                )
            });
        }
        rows
    }
    pub(crate) fn show_messages(&mut self, cx: &mut Context<Self>) {
        if self
            .pointer_transition(crate::Event::ShowQuestions, None)
            .is_ok()
        {
            self.desk.decision = crate::State::Questions;
            self.desk.preview.clear();
            self.desk.mail.active = true;
            cx.notify();
        }
    }
    fn change_message(
        &mut self,
        root: &Path,
        m: &Message,
        action: Action,
        undo: bool,
        cx: &mut Context<Self>,
    ) {
        let result =
            Messages::open(root).and_then(|s| s.change(m, action, Some(docket_core::Role::Owner)));
        let panel = &mut self.desk.mail;
        match result {
            Err(e) => {
                let verb = match action {
                    Action::Open => "open",
                    Action::MarkUnread => "mark unread",
                    Action::Save => "save",
                    Action::Move => "move",
                    Action::Dismiss => "dismiss",
                    Action::Restore => "restore",
                };
                panel.error = Some(format!("Couldn’t {verb}: {e}"));
                panel.retry = Some((root.to_owned(), m.clone(), action, undo));
            }
            Ok(updated) => {
                if let Some(row) = self
                    .model
                    .as_mut()
                    .and_then(|model| model.messages.get_mut(root))
                    .and_then(|mail| mail.rows.iter_mut().find(|r| r.id == updated.id))
                {
                    row.clone_from(&updated);
                }
                panel.select((action == Action::Open).then(|| updated.id.clone()));
                if undo {
                    panel.receipt = None;
                } else if matches!(action, Action::Save | Action::Dismiss) {
                    let (label, inverse) = if action == Action::Save {
                        ("Saved.", Action::Move)
                    } else {
                        ("Dismissed.", Action::Restore)
                    };
                    panel.receipt = Some(Receipt {
                        root: root.into(),
                        row: updated,
                        undo: inverse,
                        label,
                    });
                } else if panel
                    .receipt
                    .as_ref()
                    .is_some_and(|r| r.row.id == updated.id)
                {
                    panel.receipt = None;
                }
            }
        }
        if self.desk.mail.opened.is_none() && self.desk.mail.error.is_none() {
            self.desk.needs_you.finish_mail();
        }
        cx.notify();
    }
    pub(super) fn open_message(
        &mut self,
        project: Option<&Path>,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        let Some((index, (root, m))) = self
            .letters()
            .into_iter()
            .enumerate()
            .find(|(_, (root, r))| r.id == id && project.is_none_or(|path| path == *root))
        else {
            return;
        };
        self.desk.mail.list.scroll_to_item(index);
        if m.state == State::Unread {
            let project = root.to_path_buf();
            let message = m.clone();
            self.change_message(&project, &message, Action::Open, false, cx);
        } else {
            self.desk.mail.select(Some(id.to_owned()));
            cx.notify();
        }
    }
    fn mail_key(&mut self, e: &gpui::KeyDownEvent, _: &mut gpui::Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.modified() {
            return;
        }
        let rows = self.letters();
        let current = rows
            .iter()
            .position(|(_, m)| Some(&m.id) == self.desk.mail.cursor.as_ref());
        let index = match e.keystroke.key.as_str() {
            "up" => current.unwrap_or_default().saturating_sub(1),
            "down" => current.map_or(0, |i| i.saturating_add(1).min(rows.len().saturating_sub(1))),
            "enter" => {
                if let Some((_, m)) = rows.get(current.unwrap_or_default()) {
                    self.open_message(None, &m.id.clone(), cx);
                }
                cx.stop_propagation();
                return;
            }
            _ => return,
        };
        if let Some((_, m)) = rows.get(index) {
            self.desk.mail.cursor = Some(m.id.clone());
            self.desk.mail.list.scroll_to_item(index);
            cx.stop_propagation();
            cx.notify();
        }
    }
    fn message_row(&self, m: &Message, t: Theme, cx: &Context<Self>) -> impl IntoElement + use<> {
        let id = m.id.clone();
        let selected = self.desk.mail.opened.as_ref() == Some(&id);
        let cursor = self.desk.mail.cursor.as_ref() == Some(&id);
        let unread = m.state == State::Unread;
        let icon = if selected {
            Icon::Down.draw(16., t.accent)
        } else if m.state == State::Saved {
            Icon::Pin.draw(16., t.colors[0])
        } else {
            Icon::Document.draw(16., t.muted)
        };
        row()
            .id(SharedString::from(id.clone()))
            .px_4()
            .h(px(39.))
            .flex_none()
            .border_b_1()
            .border_color(rgb(t.border))
            .when(selected, |d| d.bg(rgb(t.wash(t.accent, 15))))
            .when(cursor, |d| {
                kit::ring(d, t).map(crate::hit!("message cursor"))
            })
            .cursor_pointer()
            .hover(|d| d.bg(rgb(t.wash(t.accent, 10))))
            .child(div().w(px(16.)).flex_none().child(if unread {
                Theme::spot(t.needs_you)
            } else {
                div().child(icon)
            }))
            .child(
                label(m.content.author.clone(), t.identity)
                    .w(px(56.))
                    .flex_none()
                    .truncate()
                    .text_size(px(13.))
                    .map(crate::hit!(format!("sender {}", m.id))),
            )
            .child(
                label(
                    m.content.title.clone(),
                    if selected { t.accent } else { t.foreground },
                )
                .min_w_0()
                .flex_1()
                .truncate()
                .map(crate::hit!(format!("subject {}", m.id))),
            )
            .child(
                label(time(m), if selected { t.foreground } else { t.muted })
                    .flex_none()
                    .map(crate::hit!(format!("time {}", m.id))),
            )
            .map(crate::hit!(format!("mail {}", m.content.title)))
            .on_click(cx.listener(move |s, _, _, cx| {
                s.desk.mail.cursor = None;
                s.open_message(None, &id, cx);
            }))
    }
    fn mail_filters(&self, t: Theme, cx: &Context<Self>) -> Div {
        let panel = &self.desk.mail;
        let mut group = kit::group(t);
        for (folder, id, name) in [
            (Folder::Inbox, "mail-folder-inbox", "Inbox"),
            (Folder::Saved, "mail-folder-saved", "Saved"),
            (Folder::Dismissed, "mail-folder-dismissed", "Dismissed"),
        ] {
            let count = self
                .mailboxes()
                .flat_map(|(_, m)| &m.rows)
                .filter(|m| folder.contains(m.state))
                .count();
            let label = if folder == Folder::Dismissed || count == 0 {
                String::new()
            } else if count > 999 {
                "  999+".into()
            } else {
                format!("  {count}")
            };
            group = group.child(
                kit::choice(
                    t,
                    id,
                    name,
                    (panel.folder == folder).into(),
                    folder == Folder::Inbox,
                    folder == Folder::Dismissed,
                )
                .child(label)
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.desk.mail = Panel {
                        active: true,
                        folder,
                        ..Panel::default()
                    };
                    cx.notify();
                })),
            );
        }
        let n = self.unread_messages();
        row()
            .flex_none()
            .px_4()
            .py_2()
            .justify_between()
            .flex_wrap()
            .child(group)
            .when(n > 0, |d| {
                d.child(row().child(Theme::spot(t.needs_you)).child(label(
                    format!("{n} unread message{}", if n == 1 { "" } else { "s" }),
                    t.needs_you,
                )))
            })
    }
    pub(super) fn mail_feedback(&self, mut body: Div, t: Theme, cx: &Context<Self>) -> Div {
        let panel = &self.desk.mail;
        if let Some(receipt) = panel.receipt.clone() {
            body = body.child(undo::row(
                "message-undo".into(),
                receipt.label.into(),
                t,
                cx,
                move |s, cx| s.change_message(&receipt.root, &receipt.row, receipt.undo, true, cx),
            ));
        }
        if panel.error.is_some() || self.mailboxes().any(|(_, m)| !m.errors.is_empty()) {
            let roots: Vec<_> = self.mailboxes().map(|(p, _)| p.to_owned()).collect();
            body = body.child(
                row()
                    .px_2()
                    .child(div().flex_1().min_w_0().truncate().child(
                        panel.error.clone().unwrap_or_else(|| {
                            "Some messages couldn’t be read. Counts incomplete.".into()
                        }),
                    ))
                    .child(
                        kit::secondary(t, "mail-retry", "Retry".into(), false.into()).on_click(
                            cx.listener(move |s, _, _, cx| {
                                if let Some(model) = &mut s.model {
                                    for root in &roots {
                                        model.messages.insert(root.clone(), load(root));
                                    }
                                }
                                s.desk.mail.error = None;
                                if let Some((path, expected, action, undo)) =
                                    s.desk.mail.retry.take()
                                    && s.model
                                        .as_ref()
                                        .and_then(|model| model.messages.get(&path))
                                        .is_some_and(|mail| mail.rows.contains(&expected))
                                {
                                    s.change_message(&path, &expected, action, undo, cx);
                                }
                                cx.notify();
                            }),
                        ),
                    ),
            );
        }
        body
    }
    pub(super) fn mail_detail(&self, project: &Path, t: Theme, cx: &Context<Self>) -> Div {
        let opened = self
            .letters()
            .into_iter()
            .find(|(root, m)| *root == project && Some(&m.id) == self.desk.mail.opened.as_ref());
        let body = self.mail_feedback(stack().gap_0().min_h_0().flex_1(), t, cx);
        body.when_some(opened, |body, (root, mail)| {
            body.child(self.message_reader(root, mail, t, cx))
        })
    }
    pub(super) fn message_panel(&self, t: Theme, cx: &Context<Self>) -> Div {
        let panel = &self.desk.mail;
        let rows = self.letters();
        let opened = rows
            .iter()
            .find(|(_, m)| Some(&m.id) == panel.opened.as_ref());
        let body = self.mail_feedback(
            stack()
                .gap_0()
                .min_h_0()
                .flex_1()
                .overflow_hidden()
                .text_size(px(14.))
                .line_height(px(20.))
                .on_key_down(kit::tab_key)
                .capture_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                    if e.keystroke.key == "escape" && s.desk.mail.opened.is_some() {
                        s.desk.mail.select(None);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }))
                .child(self.mail_filters(t, cx)),
            t,
            cx,
        );
        if rows.is_empty() {
            return body.child(div().p_4().child(match panel.folder {
                Folder::Inbox => "No messages yet.",
                Folder::Saved => "Save a message to find it here.",
                Folder::Dismissed => "Dismissed messages stay here for 30 days.",
            }));
        }
        let max = if self.size.height < px(720.) {
            px(117.)
        } else {
            px(234.)
        };
        let list = stack()
            .gap_0()
            .id("message-list")
            .focusable()
            .tab_stop(true)
            .focus_visible(move |d| kit::ring(d, t))
            .on_key_down(cx.listener(Self::mail_key))
            .track_scroll(&panel.list)
            .overflow_y_scroll()
            .min_h(px(39.))
            .when(opened.is_some(), |d| d.max_h(max).flex_none())
            .when(opened.is_none(), Styled::flex_1)
            .map(crate::hit!("message list"))
            .children(rows.iter().map(|(_, m)| self.message_row(m, t, cx)));
        let list = crate::scroll_cue::wrap_fitted(list, &panel.list, t.background, t)
            .when(opened.is_some(), Styled::flex_none)
            .when(opened.is_none(), Styled::flex_1);
        body.child(list).when_some(opened, |d, (root, m)| {
            d.child(self.message_reader(root, m, t, cx))
        })
    }
}
