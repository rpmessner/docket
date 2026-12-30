use super::{Filter, Kind, Shell, Target, Theme, chrome::activate, kit, row, stack};
use crate::{questions::AnswerDelivery, wake::receipt::State as Receipt};
use gpui::{Div, ElementId, Stateful, Window, div, prelude::*, rgb};
use std::path::Path;

impl Shell {
    pub(in crate::view) fn delivery_count(&self) -> usize {
        self.ledger_checkouts()
            .map(|(_, checkout)| {
                self.answer_deliveries(&checkout.root)
                    .count()
                    .saturating_add(self.approval_deliveries(checkout).count())
                    .saturating_add(
                        checkout
                            .readable()
                            .map_or(0, |repo| self.go_deliveries(repo).count()),
                    )
            })
            .fold(0, usize::saturating_add)
    }

    pub(super) fn delivery_rows(&self, t: Theme, cx: &Context<Self>) -> Vec<Div> {
        if self.desk.needs_you.filter != Filter::Open {
            return Vec::new();
        }
        let mut rows = Vec::new();
        for (_, checkout) in self.ledger_checkouts() {
            let root = checkout.root.as_path();
            let project = self.all_projects().then(|| crate::model::name(root));
            for (question, status) in self.answer_deliveries(root) {
                let id = question.header.id.clone();
                let title = &question.header.title;
                let label = if status == AnswerDelivery::FailedAgain {
                    "Still not delivered"
                } else {
                    "Answer not delivered"
                };
                let button = resend(
                    t,
                    key("answer", root, &id),
                    format!("Resend answer: {title}"),
                    status == AnswerDelivery::Resending,
                    cx,
                    {
                        let root = root.to_owned();
                        let id = id.clone();
                        move |s, cx| s.resend_desk_answer(&root, &id, cx)
                    },
                );
                let note = self
                    .question_view(root)
                    .and_then(|inbox| inbox.card_error(&id))
                    .unwrap_or("Your answer is saved.");
                rows.push(priority_row(
                    t,
                    label,
                    title,
                    note,
                    project.as_deref(),
                    button,
                ));
            }
            for notice in self.approval_deliveries(checkout) {
                let button = resend(
                    t,
                    key("approval", root, notice.url),
                    format!("Resend approval notice: {}", notice.title),
                    notice.resending,
                    cx,
                    {
                        let (root, url, head) = (
                            root.to_owned(),
                            notice.url.to_owned(),
                            notice.head.to_owned(),
                        );
                        move |s, cx| s.resend_desk_approval(&root, &url, &head, cx)
                    },
                );
                rows.push(priority_row(
                    t,
                    "Approval notice not confirmed",
                    notice.title,
                    "Your approval is saved.",
                    project.as_deref(),
                    button,
                ));
            }
            let Some(repo) = checkout.readable() else {
                continue;
            };
            rows.extend(
                self.go_deliveries(repo)
                    .map(|notice| Self::go_delivery_row(root, &notice, project.as_deref(), t, cx)),
            );
        }
        rows
    }

    fn go_delivery_row(
        root: &Path,
        notice: &crate::wake::GoDelivery<'_>,
        project: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = key("go", root, notice.id);
        let (label, note, button) = if notice.state == Receipt::Uncertain {
            let target = Target {
                kind: Kind::Go,
                root: root.to_owned(),
                id: notice.id.to_owned(),
                title: notice.title.to_owned(),
            };
            let button = activate(
                kit::navigation_link(
                    t,
                    id,
                    "Open decision".into(),
                    kit::LinkArrow::Forward,
                    kit::State::Rest,
                )
                .map(crate::hit!("Open decision"))
                .aria_label(format!("Open decision: {}", notice.title))
                .flex_none(),
                cx,
                move |s, w, cx| {
                    s.review_desk_history(Filter::Done, w, cx);
                    s.ledger_open(&target, w, cx);
                },
            );
            let note = notice.target.map_or_else(
                || "The Go mark may not have reached the coordinator.".to_owned(),
                |address| format!("The Go mark may not have reached {address}."),
            );
            ("Go mark delivery not confirmed", note, button)
        } else {
            let button = resend(
                t,
                id,
                format!("Resend Go notice: {}", notice.title),
                notice.state == Receipt::Resending,
                cx,
                {
                    let (root, id) = (root.to_owned(), notice.id.to_owned());
                    move |s, cx| s.resend_desk_go(&root, &id, cx)
                },
            );
            (
                "Go mark not delivered",
                "Your Go mark is saved.".into(),
                button,
            )
        };
        priority_row(t, label, notice.title, &note, project, button)
    }
}

fn key(kind: &str, root: &Path, subject: &str) -> ElementId {
    ElementId::Name(format!("delivery:{kind}:{}:{subject}", root.display()).into())
}

fn resend(
    t: Theme,
    id: ElementId,
    accessible: String,
    busy: bool,
    cx: &Context<Shell>,
    run: impl Fn(&mut Shell, &mut Context<Shell>) + Clone + 'static,
) -> Stateful<Div> {
    let action = if busy { "Resending…" } else { "Resend" };
    let button = kit::primary(
        t,
        id,
        action.into(),
        if busy {
            kit::State::Busy(action)
        } else {
            kit::State::Rest
        },
    )
    .map(crate::hit!(action))
    .aria_label(if busy { action.to_owned() } else { accessible })
    .flex_none();
    if busy {
        button
    } else {
        activate(button, cx, move |s, w: &mut Window, cx| {
            if let Some(focus) = &s.desk_focus {
                focus.focus(w, cx);
            }
            run(s, cx);
        })
    }
}

fn priority_row(
    t: Theme,
    label: &'static str,
    title: &str,
    note: &str,
    project: Option<&str>,
    button: Stateful<Div>,
) -> Div {
    row()
        .gap_3()
        .justify_between()
        .rounded_md()
        .border_l_2()
        .border_color(rgb(t.needs_you))
        .bg(rgb(t.wash(t.needs_you, 8)))
        .px_3()
        .py_2()
        .mb_2()
        .child(
            stack()
                .gap_0()
                .min_w_0()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(t.needs_you))
                        .map(crate::hit!(label))
                        .child(label),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .child(note.to_owned()),
                )
                .when_some(project, |d, name| {
                    d.child(
                        div()
                            .text_xs()
                            .text_color(rgb(t.muted))
                            .child(name.to_owned()),
                    )
                }),
        )
        .child(button)
}
